//! Network adapter boundary. No socket listener, connector, or DACT handshake
//! is implemented.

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
