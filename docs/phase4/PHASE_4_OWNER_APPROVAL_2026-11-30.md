# Phase 4 Owner Approval Record — DACT v0.5.1

- Approval date: 2026-11-30
- Decision authority: Project Owner
- Overall result: **ADR-026 APPROVED; ADR-027 APPROVED**
- Additional notes: None

## Approved decisions

### ADR-026 — TLS Stack
Rustls is selected as the TLS engine, tokio-rustls as the Tokio adapter, and aws-lc-rs as the initial crypto-provider direction. TLS 1.3-only, mTLS, and ALPN `dact/0.5` are required. The evaluated dependency versions are candidate pins until supported-target CI and security review pass; exact versions must then be committed and locked.

### ADR-027 — Certificate Lifecycle
The initial PoC uses an operator-managed private DACT PKI, local endpoint key generation, operator-authorized CSR enrollment, URI SAN `urn:dact:agent:<UUID>`, both clientAuth and serverAuth EKUs, versioned trust bundles, and signed CRLs. Initial controlled-LAN defaults are 30-day certificate validity, renewal from day 20, and CRL maximum age 24 hours. New sessions fail closed when revocation data is missing, invalid, or stale.

## Approval boundary

This approval makes the architecture decisions binding. It does not assert that dependencies have been integrated, Cargo.lock has been generated, certificates or a CA have been provisioned, or compilation, interoperability, security, lifecycle, or platform tests have passed.

## Remaining mandatory Phase 4 gates

1. Pin Rust toolchain and target matrix.
2. Integrate and lock TLS dependencies after reproducible CI validation.
3. Implement and test trust-store and certificate identity contracts.
4. Validate issuance, renewal, rotation, revocation, expiry, compromise response, and stale-CRL fail-closed behavior.
5. Freeze payload schemas and parser limits; establish fuzzing strategy.
6. Complete CI and security evidence before networking implementation is authorized.
