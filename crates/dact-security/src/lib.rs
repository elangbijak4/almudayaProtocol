//! DACT TLS 1.3 mTLS trust validation, URI SAN identity binding, dual EKU checks,
//! CRL freshness enforcement, and emergency revocation controls (ADR-026 & ADR-027).

use dact_core::{DactError, HarnessId, ALPN_PROTOCOL};
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::{verify_tls13_signature, CryptoProvider};
use rustls::server::danger::{ClientCertVerified, ClientCertVerifier};
use rustls::server::WebPkiClientVerifier;
use rustls::{
    ClientConfig, DigitallySignedStruct, DistinguishedName, Error as TlsError, RootCertStore,
    ServerConfig, SignatureScheme,
};
use rustls_pki_types::{
    CertificateDer, CertificateRevocationListDer, PrivateKeyDer, ServerName, TrustAnchor, UnixTime,
};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::sync::{Arc, RwLock};
use webpki::{
    anchor_from_trusted_cert, BorrowedCertRevocationList, CertRevocationList, EndEntityCert,
    ExpirationPolicy, KeyUsage, RevocationCheckDepth, RevocationOptionsBuilder,
    UnknownStatusPolicy,
};
use x509_parser::extensions::{GeneralName, ParsedExtension};
use x509_parser::prelude::{CertificateRevocationList as ParsedCrl, FromDer, X509Certificate};

/// Cryptographic identity extracted from a validated peer certificate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedCertIdentity {
    pub harness_id: HarnessId,
    pub uri_san: String,
    pub fingerprint_sha256: String,
}

/// Extract canonical `urn:dact:agent:<UUID>` URI SAN and enforce both clientAuth & serverAuth EKUs.
pub fn extract_and_validate_dact_identity(
    cert_der: &[u8],
) -> Result<ValidatedCertIdentity, DactError> {
    let (_, cert) = X509Certificate::from_der(cert_der)
        .map_err(|_| DactError::Authentication("malformed X.509 certificate".into()))?;

    let eku = cert
        .extended_key_usage()
        .map_err(|_| DactError::Authentication("invalid EKU extension".into()))?
        .ok_or_else(|| DactError::Authentication("missing EKU extension".into()))?;
    if !eku.value.client_auth || !eku.value.server_auth {
        return Err(DactError::Authentication(
            "certificate must include both clientAuth and serverAuth EKUs".into(),
        ));
    }

    let san = cert
        .subject_alternative_name()
        .map_err(|_| DactError::Authentication("invalid SAN extension".into()))?
        .ok_or_else(|| DactError::Authentication("missing SAN extension".into()))?;

    let mut dact_uris = Vec::new();
    for name in &san.value.general_names {
        if let GeneralName::URI(uri) = name {
            dact_uris.push((*uri).to_owned());
        }
    }

    if dact_uris.len() != 1 {
        return Err(DactError::Authentication(format!(
            "certificate must have exactly one URI SAN, found {}",
            dact_uris.len()
        )));
    }

    let uri_san = dact_uris.remove(0);
    let harness_id = HarnessId::from_uri_san(&uri_san)?;

    let mut hasher = Sha256::new();
    hasher.update(cert_der);
    let digest = hasher.finalize();
    let fingerprint_sha256 = digest
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>();

    Ok(ValidatedCertIdentity {
        harness_id,
        uri_san,
        fingerprint_sha256,
    })
}

/// Operator-managed trust material, signed CRLs, and live emergency revocation set.
#[derive(Debug, Clone)]
pub struct TrustBundle {
    pub ca_certs: Vec<CertificateDer<'static>>,
    pub crls: Vec<CertificateRevocationListDer<'static>>,
    pub crl_max_age_secs: u64,
    pub emergency_revoked: Arc<RwLock<BTreeSet<HarnessId>>>,
}

impl TrustBundle {
    pub fn new(
        ca_certs: Vec<CertificateDer<'static>>,
        crls: Vec<CertificateRevocationListDer<'static>>,
        crl_max_age_secs: u64,
    ) -> Result<Self, DactError> {
        if ca_certs.is_empty() {
            return Err(DactError::InvalidConfig(
                "at least one CA trust anchor is required".into(),
            ));
        }
        if crls.is_empty() {
            return Err(DactError::Authentication(
                "fail-closed: at least one signed CRL is required".into(),
            ));
        }
        if crl_max_age_secs == 0 {
            return Err(DactError::InvalidConfig(
                "crl_max_age_secs must be > 0".into(),
            ));
        }
        Ok(Self {
            ca_certs,
            crls,
            crl_max_age_secs,
            emergency_revoked: Arc::new(RwLock::new(BTreeSet::new())),
        })
    }

    pub fn revoke_peer_emergency(&self, peer_id: HarnessId) {
        let mut guard = self
            .emergency_revoked
            .write()
            .unwrap_or_else(|e| e.into_inner());
        guard.insert(peer_id);
    }

    pub fn is_emergency_revoked(&self, peer_id: HarnessId) -> bool {
        let guard = self
            .emergency_revoked
            .read()
            .unwrap_or_else(|e| e.into_inner());
        guard.contains(&peer_id)
    }

    fn root_cert_store(&self) -> Result<RootCertStore, DactError> {
        let mut roots = RootCertStore::empty();
        for cert in &self.ca_certs {
            roots
                .add(cert.clone())
                .map_err(|e| DactError::Authentication(format!("invalid CA cert: {e}")))?;
        }
        Ok(roots)
    }

    /// Enforce ADR-027 fail-closed CRL freshness:
    /// non-empty CRLs, parseable, nextUpdate present, `thisUpdate <= now < nextUpdate`,
    /// `now - thisUpdate <= crl_max_age_secs`, and issuer matches a trusted CA subject.
    pub fn validate_crl_freshness(&self, now: UnixTime) -> Result<(), DactError> {
        if self.crls.is_empty() {
            return Err(DactError::Authentication("CRL missing".into()));
        }

        let mut ca_subjects = Vec::new();
        for ca_der in &self.ca_certs {
            let (_, ca) = X509Certificate::from_der(ca_der.as_ref())
                .map_err(|_| DactError::Authentication("invalid CA DER".into()))?;
            ca_subjects.push(ca.subject().as_raw().to_vec());
        }

        let now_secs = i64::try_from(now.as_secs())
            .map_err(|_| DactError::Authentication("clock overflow".into()))?;
        let max_age = i64::try_from(self.crl_max_age_secs)
            .map_err(|_| DactError::Authentication("max age overflow".into()))?;

        for crl_der in &self.crls {
            let (_, parsed) = ParsedCrl::from_der(crl_der.as_ref())
                .map_err(|_| DactError::Authentication("malformed CRL DER".into()))?;

            let issuer_raw = parsed.issuer().as_raw();
            if !ca_subjects.iter().any(|subj| subj.as_slice() == issuer_raw) {
                return Err(DactError::Authentication(
                    "CRL issuer does not match trusted CA".into(),
                ));
            }

            let this_update = parsed.last_update().timestamp();
            let next_update = parsed
                .next_update()
                .ok_or_else(|| DactError::Authentication("CRL missing nextUpdate".into()))?
                .timestamp();

            if now_secs < this_update {
                return Err(DactError::Authentication(
                    "CRL thisUpdate is in the future".into(),
                ));
            }
            if now_secs >= next_update {
                return Err(DactError::Authentication("CRL is past nextUpdate".into()));
            }
            if now_secs.saturating_sub(this_update) > max_age {
                return Err(DactError::Authentication(
                    "CRL exceeds configured maximum age".into(),
                ));
            }
        }
        Ok(())
    }
}

/// Server-side mTLS client certificate verifier enforcing WebPKI + CRL + DACT URI SAN + dual EKU.
#[derive(Debug)]
pub struct DactClientCertVerifier {
    inner: Arc<dyn ClientCertVerifier>,
    trust: TrustBundle,
}

impl DactClientCertVerifier {
    pub fn new(trust: TrustBundle) -> Result<Self, DactError> {
        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        let roots = Arc::new(trust.root_cert_store()?);
        let inner = WebPkiClientVerifier::builder_with_provider(roots, provider)
            .with_crls(trust.crls.clone())
            .only_check_end_entity_revocation()
            .enforce_revocation_expiration()
            .build()
            .map_err(|e| DactError::InvalidConfig(format!("client verifier build error: {e}")))?;
        Ok(Self { inner, trust })
    }
}

impl ClientCertVerifier for DactClientCertVerifier {
    fn offer_client_auth(&self) -> bool {
        true
    }

    fn client_auth_mandatory(&self) -> bool {
        true
    }

    fn root_hint_subjects(&self) -> &[DistinguishedName] {
        self.inner.root_hint_subjects()
    }

    fn verify_client_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        now: UnixTime,
    ) -> Result<ClientCertVerified, TlsError> {
        self.trust
            .validate_crl_freshness(now)
            .map_err(|e| TlsError::General(e.to_string()))?;

        let verified = self
            .inner
            .verify_client_cert(end_entity, intermediates, now)?;

        let identity = extract_and_validate_dact_identity(end_entity.as_ref())
            .map_err(|e| TlsError::General(e.to_string()))?;

        if self.trust.is_emergency_revoked(identity.harness_id) {
            return Err(TlsError::General(
                "peer revoked via emergency action".into(),
            ));
        }

        Ok(verified)
    }

    fn verify_tls12_signature(
        &self,
        _message: &[u8],
        _cert: &CertificateDer<'_>,
        _dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, TlsError> {
        Err(TlsError::General("TLS 1.2 disabled by ADR-026".into()))
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, TlsError> {
        self.inner.verify_tls13_signature(message, cert, dss)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.inner.supported_verify_schemes()
    }
}

/// Client-side mTLS server certificate verifier enforcing WebPKI + CRL + DACT URI SAN + dual EKU.
#[derive(Debug)]
pub struct DactServerCertVerifier {
    trust: TrustBundle,
    provider: Arc<CryptoProvider>,
    expected_peer: Option<HarnessId>,
}

impl DactServerCertVerifier {
    pub fn new(trust: TrustBundle, expected_peer: Option<HarnessId>) -> Self {
        Self {
            trust,
            provider: Arc::new(rustls::crypto::aws_lc_rs::default_provider()),
            expected_peer,
        }
    }
}

impl ServerCertVerifier for DactServerCertVerifier {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        _server_name: &ServerName<'_>,
        _ocsp_response: &[u8],
        now: UnixTime,
    ) -> Result<ServerCertVerified, TlsError> {
        self.trust
            .validate_crl_freshness(now)
            .map_err(|e| TlsError::General(e.to_string()))?;

        let anchors: Vec<TrustAnchor<'_>> = self
            .trust
            .ca_certs
            .iter()
            .map(|c| anchor_from_trusted_cert(c).map(|a| a.to_owned()))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| TlsError::General(format!("invalid trust anchor: {e}")))?;

        let parsed_crls: Vec<CertRevocationList<'_>> = self
            .trust
            .crls
            .iter()
            .map(|crl| {
                BorrowedCertRevocationList::from_der(crl.as_ref()).map(CertRevocationList::Borrowed)
            })
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| TlsError::General(format!("invalid CRL: {e}")))?;

        let crl_refs: Vec<&CertRevocationList<'_>> = parsed_crls.iter().collect();
        let rev_opts = RevocationOptionsBuilder::new(&crl_refs)
            .map_err(|_| TlsError::General("CRL required".into()))?
            .with_depth(RevocationCheckDepth::EndEntity)
            .with_status_policy(UnknownStatusPolicy::Deny)
            .with_expiration_policy(ExpirationPolicy::Enforce)
            .build();

        let ee = EndEntityCert::try_from(end_entity)
            .map_err(|e| TlsError::General(format!("invalid server cert: {e}")))?;
        ee.verify_for_usage(
            self.provider.signature_verification_algorithms.all,
            &anchors,
            intermediates,
            now,
            KeyUsage::server_auth(),
            Some(rev_opts),
            None,
        )
        .map_err(|e| TlsError::General(format!("WebPKI verification failed: {e}")))?;

        let identity = extract_and_validate_dact_identity(end_entity.as_ref())
            .map_err(|e| TlsError::General(e.to_string()))?;

        if self.trust.is_emergency_revoked(identity.harness_id) {
            return Err(TlsError::General(
                "server peer revoked via emergency action".into(),
            ));
        }

        if let Some(expected) = self.expected_peer {
            if identity.harness_id != expected {
                return Err(TlsError::General(format!(
                    "expected server identity {expected}, got {}",
                    identity.harness_id
                )));
            }
        }

        Ok(ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, TlsError> {
        let _ = (message, cert, dss);
        Err(TlsError::General("TLS 1.2 disabled by ADR-026".into()))
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, TlsError> {
        verify_tls13_signature(
            message,
            cert,
            dss,
            &self.provider.signature_verification_algorithms,
        )
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.provider
            .signature_verification_algorithms
            .supported_schemes()
    }
}

/// Build an ADR-026/027 compliant `ServerConfig` (TLS 1.3 only, mandatory mTLS, ALPN `dact/0.5`).
pub fn build_server_config(
    trust: TrustBundle,
    cert_chain: Vec<CertificateDer<'static>>,
    private_key: PrivateKeyDer<'static>,
) -> Result<Arc<ServerConfig>, DactError> {
    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    let client_verifier = Arc::new(DactClientCertVerifier::new(trust)?);
    let mut cfg = ServerConfig::builder_with_provider(provider)
        .with_protocol_versions(&[&rustls::version::TLS13])
        .map_err(|e| DactError::InvalidConfig(e.to_string()))?
        .with_client_cert_verifier(client_verifier)
        .with_single_cert(cert_chain, private_key)
        .map_err(|e| DactError::InvalidConfig(format!("server cert/key mismatch: {e}")))?;
    // Enforce full X.509/CRL/emergency-revocation verification on every connection.
    cfg.session_storage = Arc::new(rustls::server::NoServerSessionStorage {});
    cfg.send_tls13_tickets = 0;
    cfg.max_tls13_tickets = 0;
    cfg.alpn_protocols = vec![ALPN_PROTOCOL.to_vec()];
    Ok(Arc::new(cfg))
}

/// Build an ADR-026/027 compliant `ClientConfig` (TLS 1.3 only, mandatory client auth, ALPN `dact/0.5`).
pub fn build_client_config(
    trust: TrustBundle,
    cert_chain: Vec<CertificateDer<'static>>,
    private_key: PrivateKeyDer<'static>,
    expected_peer: Option<HarnessId>,
) -> Result<Arc<ClientConfig>, DactError> {
    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    let server_verifier = Arc::new(DactServerCertVerifier::new(trust, expected_peer));
    let mut cfg = ClientConfig::builder_with_provider(provider)
        .with_protocol_versions(&[&rustls::version::TLS13])
        .map_err(|e| DactError::InvalidConfig(e.to_string()))?
        .dangerous()
        .with_custom_certificate_verifier(server_verifier)
        .with_client_auth_cert(cert_chain, private_key)
        .map_err(|e| DactError::InvalidConfig(format!("client cert/key mismatch: {e}")))?;
    cfg.resumption = rustls::client::Resumption::disabled();
    cfg.alpn_protocols = vec![ALPN_PROTOCOL.to_vec()];
    Ok(Arc::new(cfg))
}

/// Helper to check whether a parsed X.509 extension is a URI SAN (exported for diagnostics).
pub fn list_uri_sans(cert_der: &[u8]) -> Result<Vec<String>, DactError> {
    let (_, cert) = X509Certificate::from_der(cert_der)
        .map_err(|_| DactError::Authentication("malformed X.509 certificate".into()))?;
    let mut out = Vec::new();
    for ext in cert.extensions() {
        if let ParsedExtension::SubjectAlternativeName(san) = ext.parsed_extension() {
            for gn in &san.general_names {
                if let GeneralName::URI(u) = gn {
                    out.push((*u).to_owned());
                }
            }
        }
    }
    Ok(out)
}

#[cfg(any(test, feature = "test-pki"))]
pub mod test_pki {
    //! Ephemeral PKI generator strictly for PoC integration/unit tests (never production defaults).

    use super::*;
    use rcgen::string::Ia5String;
    use rcgen::{
        BasicConstraints, Certificate, CertificateParams, CertificateRevocationListParams, DnType,
        ExtendedKeyUsagePurpose, IsCa, Issuer, KeyPair, KeyUsagePurpose,
        RevocationReason as RcgenRevocationReason, RevokedCertParams, SanType, SerialNumber,
    };
    use time::{Duration, OffsetDateTime};

    pub struct TestCa {
        pub issuer_cert: Certificate,
        pub issuer_key: KeyPair,
        pub issuer_params: CertificateParams,
        next_serial: u64,
    }

    pub struct IssuedHarnessCert {
        pub harness_id: HarnessId,
        pub cert_der: CertificateDer<'static>,
        pub ca_der: CertificateDer<'static>,
        pub key_der: PrivateKeyDer<'static>,
        pub serial: u64,
    }

    impl TestCa {
        pub fn new(cn: &str) -> Self {
            let mut params = CertificateParams::new(Vec::<String>::new()).unwrap();
            params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
            params.key_usages = vec![KeyUsagePurpose::KeyCertSign, KeyUsagePurpose::CrlSign];
            params.distinguished_name.push(DnType::CommonName, cn);
            let now = OffsetDateTime::now_utc();
            params.not_before = now - Duration::hours(1);
            params.not_after = now + Duration::days(365);

            let key = KeyPair::generate().unwrap();
            let cert = params.self_signed(&key).unwrap();
            Self {
                issuer_cert: cert,
                issuer_key: key,
                issuer_params: params,
                next_serial: 100,
            }
        }

        pub fn ca_der(&self) -> CertificateDer<'static> {
            self.issuer_cert.der().clone()
        }

        pub fn issue_harness_cert(
            &mut self,
            harness_id: HarnessId,
            uris: Vec<String>,
            ekus: Vec<ExtendedKeyUsagePurpose>,
            not_before: OffsetDateTime,
            not_after: OffsetDateTime,
        ) -> IssuedHarnessCert {
            let serial = self.next_serial;
            self.next_serial += 1;
            let mut params = CertificateParams::new(Vec::<String>::new()).unwrap();
            params.serial_number = Some(SerialNumber::from(serial));
            params.subject_alt_names = uris
                .into_iter()
                .map(|u| SanType::URI(Ia5String::try_from(u).unwrap()))
                .collect();
            params.extended_key_usages = ekus;
            params.key_usages = vec![KeyUsagePurpose::DigitalSignature];
            params.not_before = not_before;
            params.not_after = not_after;

            let key = KeyPair::generate().unwrap();
            let issuer = Issuer::from_params(&self.issuer_params, &self.issuer_key);
            let cert = params.signed_by(&key, &issuer).unwrap();
            IssuedHarnessCert {
                harness_id,
                cert_der: cert.der().clone(),
                ca_der: self.ca_der(),
                key_der: PrivateKeyDer::Pkcs8(key.serialize_der().into()),
                serial,
            }
        }

        pub fn issue_valid_harness(&mut self, harness_id: HarnessId) -> IssuedHarnessCert {
            let now = OffsetDateTime::now_utc();
            self.issue_harness_cert(
                harness_id,
                vec![harness_id.to_uri_san()],
                vec![
                    ExtendedKeyUsagePurpose::ClientAuth,
                    ExtendedKeyUsagePurpose::ServerAuth,
                ],
                now - Duration::minutes(10),
                now + Duration::days(30),
            )
        }

        pub fn issue_crl(
            &self,
            revoked_serials: &[u64],
            this_update: OffsetDateTime,
            next_update: OffsetDateTime,
        ) -> CertificateRevocationListDer<'static> {
            let revoked_certs = revoked_serials
                .iter()
                .map(|s| RevokedCertParams {
                    serial_number: SerialNumber::from(*s),
                    revocation_time: this_update - Duration::minutes(1),
                    reason_code: Some(RcgenRevocationReason::KeyCompromise),
                    invalidity_date: None,
                })
                .collect();

            let crl_params = CertificateRevocationListParams {
                this_update,
                next_update,
                crl_number: SerialNumber::from(1u64),
                issuing_distribution_point: None,
                revoked_certs,
                key_identifier_method: rcgen::KeyIdMethod::Sha256,
            };
            let issuer = Issuer::from_params(&self.issuer_params, &self.issuer_key);
            let crl = crl_params.signed_by(&issuer).unwrap();
            crl.der().clone()
        }

        pub fn issue_fresh_crl(
            &self,
            revoked_serials: &[u64],
        ) -> CertificateRevocationListDer<'static> {
            let now = OffsetDateTime::now_utc();
            self.issue_crl(
                revoked_serials,
                now - Duration::minutes(5),
                now + Duration::hours(24),
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::test_pki::TestCa;
    use super::*;
    use rcgen::ExtendedKeyUsagePurpose;
    use time::{Duration, OffsetDateTime};

    #[test]
    fn aws_lc_provider_is_available() {
        let provider = rustls::crypto::aws_lc_rs::default_provider();
        assert!(!provider.cipher_suites.is_empty());
        assert!(!provider.kx_groups.is_empty());
    }

    #[test]
    fn rejects_missing_or_multiple_uri_san_and_missing_eku() {
        let mut ca = TestCa::new("DACT-Test-CA");
        let id = HarnessId::new();
        let now = OffsetDateTime::now_utc();

        // Valid cert passes
        let valid = ca.issue_valid_harness(id);
        let parsed = extract_and_validate_dact_identity(valid.cert_der.as_ref()).unwrap();
        assert_eq!(parsed.harness_id, id);

        // Missing URI SAN
        let no_san = ca.issue_harness_cert(
            id,
            vec![],
            vec![
                ExtendedKeyUsagePurpose::ClientAuth,
                ExtendedKeyUsagePurpose::ServerAuth,
            ],
            now - Duration::minutes(5),
            now + Duration::days(30),
        );
        assert!(extract_and_validate_dact_identity(no_san.cert_der.as_ref()).is_err());

        // Duplicate URI SAN
        let dup_san = ca.issue_harness_cert(
            id,
            vec![id.to_uri_san(), HarnessId::new().to_uri_san()],
            vec![
                ExtendedKeyUsagePurpose::ClientAuth,
                ExtendedKeyUsagePurpose::ServerAuth,
            ],
            now - Duration::minutes(5),
            now + Duration::days(30),
        );
        assert!(extract_and_validate_dact_identity(dup_san.cert_der.as_ref()).is_err());

        // ClientAuth only (missing ServerAuth)
        let partial_eku = ca.issue_harness_cert(
            id,
            vec![id.to_uri_san()],
            vec![ExtendedKeyUsagePurpose::ClientAuth],
            now - Duration::minutes(5),
            now + Duration::days(30),
        );
        assert!(extract_and_validate_dact_identity(partial_eku.cert_der.as_ref()).is_err());
    }

    #[test]
    fn crl_freshness_fails_closed_when_stale() {
        let ca = TestCa::new("DACT-CRL-CA");
        let now = OffsetDateTime::now_utc();
        let stale_crl = ca.issue_crl(&[], now - Duration::hours(30), now + Duration::hours(1));
        let trust = TrustBundle::new(vec![ca.ca_der()], vec![stale_crl], 86_400).unwrap();
        assert!(trust.validate_crl_freshness(UnixTime::now()).is_err());
    }
}
