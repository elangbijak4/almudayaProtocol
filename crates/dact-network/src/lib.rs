//! TCP/TLS 1.3 network transport adapter using `tokio` and `tokio-rustls` (ADR-021, ADR-023, ADR-026).

use dact_core::{DactError, PeerIdentity, TrustStatus, ALPN_PROTOCOL, MAX_FRAME_BYTES};
use dact_protocol::{decode_length, encode_envelope_frame, parse_envelope_body, Envelope};
use dact_security::{
    build_client_config, build_server_config, extract_and_validate_dact_identity, TrustBundle,
};
use rustls::pki_types::{CertificateDer, PrivateKeyDer, ServerName};
use std::collections::BTreeSet;
use std::net::SocketAddr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio_rustls::{TlsAcceptor, TlsConnector, TlsStream};

/// Authenticated bidirectional framed TLS 1.3 connection carrying one DACT session.
pub struct DactConnection {
    stream: TlsStream<TcpStream>,
    peer_identity: PeerIdentity,
    alpn: Vec<u8>,
    io_timeout: Duration,
}

impl DactConnection {
    pub fn peer_identity(&self) -> &PeerIdentity {
        &self.peer_identity
    }

    pub fn alpn_protocol(&self) -> &[u8] {
        &self.alpn
    }

    /// Encode and flush one DACT envelope frame over the authenticated TLS stream.
    pub async fn write_envelope(&mut self, envelope: &Envelope) -> Result<(), DactError> {
        let frame = encode_envelope_frame(envelope)?;
        tokio::time::timeout(self.io_timeout, async {
            self.stream.write_all(&frame).await?;
            self.stream.flush().await
        })
        .await
        .map_err(|_| DactError::Timeout("TLS write timed out".into()))?
        .map_err(|e| DactError::Runtime(format!("TLS write failure: {e}")))?;
        Ok(())
    }

    /// Read, bound-check prefix before body allocation, and strictly decode one DACT envelope frame.
    pub async fn read_envelope(&mut self) -> Result<Envelope, DactError> {
        let mut prefix = [0u8; 4];
        tokio::time::timeout(self.io_timeout, self.stream.read_exact(&mut prefix))
            .await
            .map_err(|_| DactError::Timeout("TLS frame prefix read timed out".into()))?
            .map_err(|e| DactError::Runtime(format!("TLS read failure: {e}")))?;

        let declared_len = decode_length(prefix)?;
        if declared_len > MAX_FRAME_BYTES {
            return Err(DactError::InvalidProtocol("frame exceeds 1 MiB".into()));
        }

        let mut body = vec![0u8; declared_len];
        tokio::time::timeout(self.io_timeout, self.stream.read_exact(&mut body))
            .await
            .map_err(|_| DactError::Timeout("TLS frame body read timed out".into()))?
            .map_err(|e| DactError::Runtime(format!("TLS body read failure: {e}")))?;

        parse_envelope_body(&body)
    }

    /// Cleanly shut down the underlying TLS stream.
    pub async fn shutdown(&mut self) -> Result<(), DactError> {
        self.stream
            .shutdown()
            .await
            .map_err(|e| DactError::Runtime(format!("TLS shutdown error: {e}")))
    }
}

/// Authenticated TLS 1.3 TCP listener bound to an operator-configured address.
pub struct DactListener {
    listener: TcpListener,
    acceptor: TlsAcceptor,
    handshake_count: Arc<AtomicU64>,
    io_timeout: Duration,
}

impl DactListener {
    pub async fn bind(
        addr: &str,
        trust: TrustBundle,
        cert_chain: Vec<CertificateDer<'static>>,
        private_key: PrivateKeyDer<'static>,
        handshake_count: Arc<AtomicU64>,
        io_timeout: Duration,
    ) -> Result<Self, DactError> {
        let listener = TcpListener::bind(addr)
            .await
            .map_err(|e| DactError::Runtime(format!("bind {addr} failed: {e}")))?;
        let server_cfg = build_server_config(trust, cert_chain, private_key)?;
        Ok(Self {
            listener,
            acceptor: TlsAcceptor::from(server_cfg),
            handshake_count,
            io_timeout,
        })
    }

    pub fn local_addr(&self) -> Result<SocketAddr, DactError> {
        self.listener
            .local_addr()
            .map_err(|e| DactError::Runtime(e.to_string()))
    }

    /// Accept one TCP connection, complete mTLS + ALPN `dact/0.5`, and extract verified peer identity.
    pub async fn accept(&self) -> Result<DactConnection, DactError> {
        let (tcp, _) = self
            .listener
            .accept()
            .await
            .map_err(|e| DactError::Runtime(format!("accept failed: {e}")))?;
        let tls = tokio::time::timeout(self.io_timeout, self.acceptor.accept(tcp))
            .await
            .map_err(|_| DactError::Timeout("inbound TLS handshake timeout".into()))?
            .map_err(|e| DactError::Authentication(format!("inbound mTLS failed: {e}")))?;

        let alpn = tls
            .get_ref()
            .1
            .alpn_protocol()
            .map(|p| p.to_vec())
            .unwrap_or_default();
        if alpn.as_slice() != ALPN_PROTOCOL {
            return Err(DactError::Authentication(
                "ALPN dact/0.5 not negotiated".into(),
            ));
        }

        let peer_certs = tls
            .get_ref()
            .1
            .peer_certificates()
            .ok_or_else(|| DactError::Authentication("missing client certificate".into()))?;
        let ee_der = peer_certs
            .first()
            .ok_or_else(|| DactError::Authentication("empty client certificate chain".into()))?;
        let validated = extract_and_validate_dact_identity(ee_der.as_ref())?;
        self.handshake_count.fetch_add(1, Ordering::SeqCst);

        Ok(DactConnection {
            stream: TlsStream::Server(tls),
            peer_identity: PeerIdentity {
                harness_id: validated.harness_id,
                certificate_fingerprint: validated.fingerprint_sha256,
                uri_san: validated.uri_san,
                capabilities: BTreeSet::new(),
                trust_status: TrustStatus::TrustedAuthenticated,
            },
            alpn,
            io_timeout: self.io_timeout,
        })
    }
}

/// Dial an authenticated outbound TLS 1.3 mTLS connection to `addr`.
pub async fn connect_mtls(
    addr: SocketAddr,
    trust: TrustBundle,
    cert_chain: Vec<CertificateDer<'static>>,
    private_key: PrivateKeyDer<'static>,
    expected_peer: Option<dact_core::HarnessId>,
    handshake_count: Arc<AtomicU64>,
    io_timeout: Duration,
) -> Result<DactConnection, DactError> {
    let tcp = tokio::time::timeout(io_timeout, TcpStream::connect(addr))
        .await
        .map_err(|_| DactError::Timeout("TCP connect timed out".into()))?
        .map_err(|e| DactError::Runtime(format!("TCP connect failed: {e}")))?;

    let client_cfg = build_client_config(trust, cert_chain, private_key, expected_peer)?;
    let connector = TlsConnector::from(client_cfg);
    let server_name = ServerName::try_from("dact.peer.invalid")
        .map_err(|_| DactError::InvalidConfig("invalid server name".into()))?;
    let tls = tokio::time::timeout(io_timeout, connector.connect(server_name, tcp))
        .await
        .map_err(|_| DactError::Timeout("outbound TLS handshake timeout".into()))?
        .map_err(|e| DactError::Authentication(format!("outbound mTLS failed: {e}")))?;

    let alpn = tls
        .get_ref()
        .1
        .alpn_protocol()
        .map(|p| p.to_vec())
        .unwrap_or_default();
    if alpn.as_slice() != ALPN_PROTOCOL {
        return Err(DactError::Authentication(
            "ALPN dact/0.5 not negotiated".into(),
        ));
    }

    let peer_certs = tls
        .get_ref()
        .1
        .peer_certificates()
        .ok_or_else(|| DactError::Authentication("missing server certificate".into()))?;
    let ee_der = peer_certs
        .first()
        .ok_or_else(|| DactError::Authentication("empty server certificate chain".into()))?;
    let validated = extract_and_validate_dact_identity(ee_der.as_ref())?;
    handshake_count.fetch_add(1, Ordering::SeqCst);

    Ok(DactConnection {
        stream: TlsStream::Client(tls),
        peer_identity: PeerIdentity {
            harness_id: validated.harness_id,
            certificate_fingerprint: validated.fingerprint_sha256,
            uri_san: validated.uri_san,
            capabilities: BTreeSet::new(),
            trust_status: TrustStatus::TrustedAuthenticated,
        },
        alpn,
        io_timeout,
    })
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    #[test]
    fn tokio_rustls_client_connector_uses_explicit_tls13_aws_lc_provider() {
        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        let roots = rustls::RootCertStore::empty();
        let config = rustls::ClientConfig::builder_with_provider(provider)
            .with_protocol_versions(&[&rustls::version::TLS13])
            .expect("TLS 1.3 must be supported by the approved provider")
            .with_root_certificates(roots)
            .with_no_client_auth();
        let _connector = tokio_rustls::TlsConnector::from(Arc::new(config));
    }
}
