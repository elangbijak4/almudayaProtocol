# Phase 4 — Implementation Readiness Evidence (Candidate)

- Date: 2026-11-30
- Baseline: DACT v0.5.1
- Owner approvals: ADR-026 and ADR-027 approved 2026-11-30
- Status: **PARTIAL — BLOCKED ON RUST BUILD, LOCKFILE, PKI VALIDATION AND PROTOCOL TEST EVIDENCE**

## 1. Toolchain decision

The workspace is pinned to Rust 1.100.1 in `rust-toolchain.toml`; workspace `rust-version` is raised to 1.88 to accommodate the selected certificate test tooling (`rcgen` 0.14.10). CI targets Ubuntu and Windows. The toolchain pin is a reproducibility baseline, not proof that both targets build in this authoring environment.

## 2. TLS dependency declarations

Workspace pins:

- `rustls = =0.23.46`, default features disabled, `std` and `aws_lc_rs` only.
- `tokio-rustls = =0.26.6`, default features disabled, `aws_lc_rs` only.
- `rcgen = =0.14.10` as test-only tooling in `dact-security`, with `aws_lc_rs` and `pem`.

TLS 1.2 is intentionally not enabled by these feature declarations. Application configuration must still explicitly restrict enabled protocol versions to TLS 1.3. The `prefer-post-quantum` Rustls feature is not enabled: hybrid PQ key exchange is a separate compatibility/security decision and must not be inferred from DACT's wider post-quantum research interests.

Crate ownership:
- `dact-security`: Rustls configuration, trust anchors, certificate verifier construction, certificate identity extraction/validation contracts.
- `dact-network`: Tokio TCP stream wrapping with `tokio-rustls`; no policy decisions or trust-root mutation.

## 3. Lockfile and dependency integrity

No `Cargo.lock` is generated or fabricated because `cargo`/`rustc` are unavailable in the authoring environment. The CI workflow deliberately fails until a Rust-enabled maintainer runs `cargo generate-lockfile`, reviews the resolved graph and checksums, and commits `Cargo.lock`. Thereafter all CI checks use `--locked`.

## 4. PKI lifecycle contracts

- Offline Root CA; operator-controlled Issuing CA.
- Harness generates its private key locally; private key never leaves the endpoint.
- CSR enrollment is authenticated and explicitly approved by an operator.
- Certificate identity: exactly one canonical URI SAN `urn:dact:agent:<UUID>`.
- EKU: both `clientAuth` and `serverAuth`; key usage and algorithms are fixed by a separately reviewed certificate profile.
- Initial validity: 30 days; renewal begins on day 20; CRL max age 24 hours. These are bounded PoC defaults, not general PKI advice.
- Trust bundles and CRLs are versioned, integrity-protected, signed by the issuing authority, atomically replaced, and auditable.
- Revocation state is fail-closed for new sessions if missing, invalid, signature-invalid, issuer-mismatched, or stale.
- Existing sessions require explicit revocation response: terminate affected sessions after a verified revocation event; do not wait for normal TLS reconnect.
- Rotation uses overlap: issue and validate new certificate, distribute updated trust/identity state, switch new sessions, then retire old certificate after a bounded overlap.
- CA private keys are offline/HSM or operator-secured assets; they are never stored in the Harness config or repository.

## 5. Important CRL implementation caveat

Rustls WebPKI verifier APIs provide CRL-aware verifier builders. DACT must verify the exact 0.23.46 API behavior for both client-certificate validation on the server and server-certificate validation on the client. CRL freshness, issuer binding, signature verification, `thisUpdate`/`nextUpdate`, and atomic reload policy must be enforced by DACT's trust-material manager; merely passing a CRL list is not sufficient to establish freshness policy. No custom certificate verifier may bypass normal chain, name/SAN, EKU, validity, or signature checks.

## 6. Identity mapping

After successful TLS verification, DACT extracts the peer's single canonical URI SAN and maps it to a stable AgentId. The identity is then checked against the Peer Directory and authorization policy. TLS authentication does not itself authorize capabilities, services, topology membership, or arbitrary operations. Ambiguous/multiple DACT URI SAN values, malformed UUIDs, missing URI SAN, wrong EKU, untrusted chain, or revoked certificate cause rejection.

## 7. Required evidence before networking implementation

1. Generate and commit Cargo.lock with exact crate versions and checksums.
2. Ubuntu and Windows CI pass with pinned Rust 1.100.1.
3. TLS 1.3-only negotiation and ALPN `dact/0.5` positive/negative tests.
4. mTLS required-client-cert tests; missing/untrusted/expired/wrong-EKU certificate rejection.
5. URI SAN identity parsing and authorization separation tests.
6. CRL valid/revoked/stale/missing/invalid-signature/wrong-issuer tests on both verifier directions.
7. Renewal and overlap rotation tests; emergency session termination test.
8. Parser boundary, malformed frame, duplicate JSON key, trailing JSON value, nesting depth and oversized body tests; fuzz target and corpus policy.
9. `cargo audit --file Cargo.lock` and license/advisory review.

## 8. Current execution evidence

- Static manifest and documentation edits: prepared.
- Rust toolchain installed in authoring environment: **NO** (`cargo` and `rustc` unavailable).
- Cargo lockfile: **NOT GENERATED**.
- Compilation / clippy / tests: **NOT RUN**.
- Certificate generation / validation: **NOT RUN**.
- TLS/CRL interoperability: **NOT RUN**.

Therefore Phase 4 is not closed. Networking implementation remains blocked.
