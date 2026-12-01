//! Security scaffold tests for the approved Rustls cryptographic provider.
//! Certificate issuance policy and peer identity verification remain separate
//! work items; these tests create local fixtures only.

#[cfg(test)]
mod tests {
    use rcgen::string::Ia5String;
    use rcgen::{CertificateParams, ExtendedKeyUsagePurpose, KeyPair, SanType};

    #[test]
    fn aws_lc_provider_is_available() {
        let provider = rustls::crypto::aws_lc_rs::default_provider();
        assert!(!provider.cipher_suites.is_empty());
        assert!(!provider.kx_groups.is_empty());
    }

    #[test]
    fn certificate_fixture_has_agent_uri_san_and_dual_eku() {
        let agent_id = "urn:dact:agent:123e4567-e89b-12d3-a456-426614174000";
        let mut params = CertificateParams::new(Vec::<String>::new()).unwrap();
        params.subject_alt_names = vec![SanType::URI(Ia5String::try_from(agent_id).unwrap())];
        params.extended_key_usages = vec![
            ExtendedKeyUsagePurpose::ClientAuth,
            ExtendedKeyUsagePurpose::ServerAuth,
        ];

        let key_pair = KeyPair::generate().unwrap();
        let certificate = params.self_signed(&key_pair).unwrap();

        assert!(!certificate.der().as_ref().is_empty());
        assert_eq!(params.subject_alt_names.len(), 1);
        assert_eq!(params.extended_key_usages.len(), 2);
        // Deliberately do not serialize or export the private key.
    }
}
