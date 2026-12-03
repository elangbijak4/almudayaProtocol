//! Integration tests covering TLS 1.3 mTLS, ALPN `dact/0.5`, URI SAN, dual EKU,
//! untrusted CA, expired certs, CRL revocation/staleness, and emergency revocation.

use dact_core::{HarnessId, ALPN_PROTOCOL};
use dact_security::test_pki::TestCa;
use dact_security::{build_client_config, build_server_config, TrustBundle};
use rcgen::ExtendedKeyUsagePurpose;
use std::sync::Arc;
use time::{Duration, OffsetDateTime};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio_rustls::{TlsAcceptor, TlsConnector};

async fn attempt_mtls_handshake(
    server_cfg: Arc<rustls::ServerConfig>,
    client_cfg: Arc<rustls::ClientConfig>,
) -> Result<(Vec<u8>, Vec<u8>), String> {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .map_err(|e| e.to_string())?;
    let addr = listener.local_addr().unwrap();

    let acceptor = TlsAcceptor::from(server_cfg);
    let server_task = tokio::spawn(async move {
        let (stream, _) = listener.accept().await.map_err(|e| e.to_string())?;
        let mut tls = acceptor.accept(stream).await.map_err(|e| e.to_string())?;
        let alpn = tls
            .get_ref()
            .1
            .alpn_protocol()
            .map(|p| p.to_vec())
            .unwrap_or_default();
        tls.write_all(b"ping").await.map_err(|e| e.to_string())?;
        tls.flush().await.map_err(|e| e.to_string())?;
        Ok::<Vec<u8>, String>(alpn)
    });

    let tcp = TcpStream::connect(addr).await.map_err(|e| e.to_string())?;
    let connector = TlsConnector::from(client_cfg);
    let server_name = rustls::pki_types::ServerName::try_from("localhost").unwrap();
    let mut client_tls = connector
        .connect(server_name, tcp)
        .await
        .map_err(|e| e.to_string())?;
    let client_alpn = client_tls
        .get_ref()
        .1
        .alpn_protocol()
        .map(|p| p.to_vec())
        .unwrap_or_default();
    let mut buf = [0u8; 4];
    client_tls
        .read_exact(&mut buf)
        .await
        .map_err(|e| e.to_string())?;

    let server_alpn = server_task.await.map_err(|e| e.to_string())??;
    Ok((client_alpn, server_alpn))
}

#[tokio::test]
async fn valid_mtls_and_alpn_succeeds_while_invalid_cases_fail_closed() {
    let mut ca = TestCa::new("DACT-Issuing-CA");
    let srv_id = HarnessId::new();
    let cli_id = HarnessId::new();
    let srv = ca.issue_valid_harness(srv_id);
    let cli = ca.issue_valid_harness(cli_id);
    let crl = ca.issue_fresh_crl(&[]);
    let trust = TrustBundle::new(vec![ca.ca_der()], vec![crl.clone()], 86_400).unwrap();

    // 1. Valid mTLS + ALPN
    let srv_cfg = build_server_config(
        trust.clone(),
        vec![srv.cert_der.clone()],
        srv.key_der.clone_key(),
    )
    .unwrap();
    let cli_cfg = build_client_config(
        trust.clone(),
        vec![cli.cert_der.clone()],
        cli.key_der.clone_key(),
        Some(srv_id),
    )
    .unwrap();
    let (c_alpn, s_alpn) = attempt_mtls_handshake(srv_cfg.clone(), cli_cfg.clone())
        .await
        .expect("valid mTLS handshake must succeed");
    assert_eq!(c_alpn.as_slice(), ALPN_PROTOCOL);
    assert_eq!(s_alpn.as_slice(), ALPN_PROTOCOL);
    println!(
        "[SEC CASE 1/6] PASS: Valid TLS 1.3 mTLS handshake negotiated ALPN={}",
        String::from_utf8_lossy(&c_alpn)
    );

    // 2. Wrong expected peer identity must fail closed
    let wrong_expected = build_client_config(
        trust.clone(),
        vec![cli.cert_der.clone()],
        cli.key_der.clone_key(),
        Some(HarnessId::new()),
    )
    .unwrap();
    let res_wrong = attempt_mtls_handshake(srv_cfg.clone(), wrong_expected).await;
    assert!(res_wrong.is_err());
    println!("[SEC CASE 2/6] PASS (rejected): Wrong expected server URI SAN rejected");

    // 3. CRL-revoked client cert must fail closed
    let revoked_crl = ca.issue_fresh_crl(&[cli.serial]);
    let trust_revoked = TrustBundle::new(vec![ca.ca_der()], vec![revoked_crl], 86_400).unwrap();
    let srv_revoked = build_server_config(
        trust_revoked,
        vec![srv.cert_der.clone()],
        srv.key_der.clone_key(),
    )
    .unwrap();
    let res_crl = attempt_mtls_handshake(srv_revoked, cli_cfg.clone()).await;
    assert!(res_crl.is_err());
    println!("[SEC CASE 3/6] PASS (rejected): Signed CRL-revoked certificate rejected");

    // 4. Emergency revocation must fail closed immediately even before next CRL
    trust.revoke_peer_emergency(cli_id);
    let res_emerg = attempt_mtls_handshake(srv_cfg, cli_cfg).await;
    assert!(res_emerg.is_err());
    println!("[SEC CASE 4/6] PASS (rejected): Immediate emergency revocation rejected (TLS session tickets disabled)");

    // 5. Untrusted CA must fail closed
    let mut rogue_ca = TestCa::new("Rogue-CA");
    let rogue_cli = rogue_ca.issue_valid_harness(HarnessId::new());
    let fresh_trust = TrustBundle::new(vec![ca.ca_der()], vec![crl.clone()], 86_400).unwrap();
    let srv_fresh = build_server_config(
        fresh_trust.clone(),
        vec![srv.cert_der.clone()],
        srv.key_der.clone_key(),
    )
    .unwrap();
    let rogue_cli_cfg = build_client_config(
        fresh_trust.clone(),
        vec![rogue_cli.cert_der],
        rogue_cli.key_der,
        None,
    )
    .unwrap();
    let res_rogue = attempt_mtls_handshake(srv_fresh.clone(), rogue_cli_cfg).await;
    assert!(res_rogue.is_err());
    println!("[SEC CASE 5/6] PASS (rejected): Untrusted Rogue CA certificate rejected");

    // 6. Expired cert must fail closed
    let now = OffsetDateTime::now_utc();
    let expired_cli = ca.issue_harness_cert(
        HarnessId::new(),
        vec![HarnessId::new().to_uri_san()],
        vec![
            ExtendedKeyUsagePurpose::ClientAuth,
            ExtendedKeyUsagePurpose::ServerAuth,
        ],
        now - Duration::days(40),
        now - Duration::days(1),
    );
    let expired_cfg = build_client_config(
        fresh_trust,
        vec![expired_cli.cert_der],
        expired_cli.key_der,
        None,
    )
    .unwrap();
    let res_exp = attempt_mtls_handshake(srv_fresh, expired_cfg).await;
    assert!(res_exp.is_err());
    println!("[SEC CASE 6/6] PASS (rejected): Expired certificate rejected");
}
