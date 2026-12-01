# ADR-026 — TLS Stack for DACT PoC

- Status: **APPROVED BY PROJECT OWNER — 2026-11-30**
- Date: 2026-11-30

## Context
DACT requires TLS 1.3, mTLS, ALPN `dact/0.5`, explicit trust configuration, and integration with the Rust modular monolith and Tokio networking plan.

## Binding decision
Select Rustls as the TLS engine and tokio-rustls as the Tokio adapter. Use `aws-lc-rs` as the initial crypto-provider choice, subject to supported-target CI and security review. The evaluated versions `rustls = 0.23.46` and `tokio-rustls = 0.26.6` are candidate pins, not yet locked dependencies. Configure TLS 1.3 only explicitly. Final exact pins must be committed to `Cargo.toml` and `Cargo.lock` after reproducible CI validation. Do not use Rustls 0.24 prereleases in the initial PoC.

## Consequences
Positive: Rust-native integration, explicit security configuration, TLS 1.3 and mTLS support, consistent async interface. Negative: platform/provider build matrix and revocation integration must be verified.

## Conditions before binding the decision
1. Build on every supported OS/target in CI.
2. TLS 1.3-only negotiation and ALPN success/failure tests.
3. mTLS positive and negative tests.
4. CRL revocation and stale-CRL fail-closed tests.
5. Dependency advisory/license review and lockfile checksum validation.

No FIPS or security certification claim is implied.


## Owner approval
Approved without additional notes on 2026-11-30. Approval selects the Rustls/tokio-rustls architecture and aws-lc-rs provider direction; it does not certify builds, platform support, or security properties. The conditions above remain mandatory evidence gates.
