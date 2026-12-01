# Phase 4 — Rust TLS Candidate Evaluation

- Baseline: DACT v0.5.1; ADR-021/022/023/024/025 approved
- Evaluation date: 2026-11-30
- Status: **RECOMMENDED DESIGN — OWNER APPROVAL REQUIRED**
- Scope: candidate assessment only; no networking implementation is authorized by this document.

## 1. Requirements

The initial DACT transport profile requires TLS 1.3 only, mutual authentication, ALPN `dact/0.5`, explicit trust anchors, certificate-to-Agent identity mapping, bounded handshake timeouts, deterministic failure behavior, and compatibility with the approved Rust/Tokio runtime. No custom TLS, PKI, or cryptographic protocol is permitted.

## 2. Candidates

| Candidate | Strengths | Costs / risks | Assessment |
|---|---|---|---|
| **Rustls + tokio-rustls** | Rust-native API; TLS 1.3; mTLS; explicit crypto provider; Tokio integration; no OpenSSL runtime dependency in the normal path | Provider/platform matrix must be validated; CRL and identity policy need explicit configuration; Rustls API/version changes need controlled upgrades | **Preferred** |
| OpenSSL via `tokio-openssl` / `openssl` | Mature ecosystem; broad interoperability; familiar operational tooling; useful where system OpenSSL or provider policy is mandated | Native library/toolchain packaging; platform-specific behavior; larger operational surface; more deployment variance | Qualified fallback |
| `native-tls` | Uses platform-native TLS implementation and can fit applications that require OS-native trust integration | Backend behavior differs by OS; less deterministic cross-platform policy; TLS feature parity and exact TLS 1.3 behavior need per-platform validation | Not preferred for deterministic PoC baseline |

## 3. Evidence snapshot

- Rustls stable documentation identified version **0.23.46**; the 0.24 line was prerelease at evaluation time. Rustls documents TLS 1.2/1.3 and supports client/server certificate configuration.
- Rustls documents `aws-lc-rs` and `ring` as first-party cryptographic providers; its project README recommends `aws-lc-rs` for feature completeness and performance, while noting platform build constraints.
- `tokio-rustls` **0.26.6** is an asynchronous Tokio integration and declares compatibility with Rustls `^0.23.27`.
- `rcgen` **0.14.10** provides X.509 certificate/CSR generation utilities; for DACT it is proposed only for test fixtures and controlled lab tooling, not as an implicit production CA.

Sources: [Rustls docs](https://docs.rs/rustls/latest/rustls/), [Rustls crate release](https://docs.rs/crate/rustls/latest), [Rustls project README](https://github.com/rustls/rustls), [tokio-rustls crate](https://docs.rs/crate/tokio-rustls/latest), [rcgen docs](https://docs.rs/rcgen/latest/rcgen/).

## 4. Proposed dependency baseline (subject to build validation)

| Crate | Proposed version | Purpose |
|---|---:|---|
| `rustls` | `=0.23.46` | TLS protocol engine and certificate verification |
| `tokio-rustls` | `=0.26.6` | Tokio async stream adapter |
| Crypto provider | `aws-lc-rs` via Rustls feature | Cryptographic primitives |
| `rcgen` | `=0.14.10` | Test-only certificate/CSR fixtures; not production CA |

Version numbers are an evaluation snapshot, not a substitute for `Cargo.lock`, checksum verification, advisory review, and target-matrix CI. Pin exact versions in the workspace only after build validation. Do not use Rustls 0.24 prereleases in the initial PoC. Disable TLS 1.2 at the Rustls configuration layer by explicitly configuring only `&rustls::version::TLS13`; do not rely only on default feature flags. The selected crypto provider must be explicitly installed or passed to configuration to avoid provider ambiguity.

`aws-lc-rs` is the preferred provider for evaluation, but must pass Windows/Linux build and runtime tests on the actual target matrix. If it fails supported-target requirements, evaluate `ring` as a documented alternative; do not silently switch providers. No FIPS compliance claim is made by choosing this provider.

## 5. Required DACT configuration profile

- Protocol versions: TLS 1.3 only.
- ALPN: exact match `dact/0.5`; no ALPN or mismatch => abort.
- Authentication: mTLS required for DACT peer sessions.
- Client and server certificate validation: chain to explicitly configured DACT trust anchors; validity period; key usage/EKU; SAN identity; CRL policy.
- Server name: verify expected DNS/IP identity when using a DNS/IP endpoint; DACT Agent identity is separately bound through SAN URI and authorization policy.
- No custom verifier that bypasses normal chain/name validation. No insecure mode, self-signed peer trust, or `dangerous()` verifier in production profile.
- Handshake deadline and connection resource limits are mandatory.

## 6. Decision recommendation

Adopt Rustls + tokio-rustls as the preferred DACT PoC stack, with `aws-lc-rs` as the first provider under evaluation. Record as proposed ADR-026. Final pinning is conditional on successful CI build, supported OS target checks, TLS 1.3-only negotiation tests, mTLS negative tests, and certificate lifecycle tests.

## 7. Non-goals

No custom cryptography, no custom TLS verifier that skips validation, no automatic public-CA trust, no certificate issuance service in DACT Core, no FIPS assertion, and no production security certification.
