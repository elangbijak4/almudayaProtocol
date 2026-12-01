# DACT PoC Project Status

- Active baseline: v0.5.1
- Phase 1: **APPROVED BY PROJECT OWNER — 2026-11-29** (scope deferrals AUD-05 and AUD-06 accepted)
- Phase 2: **APPROVED BY PROJECT OWNER — 2026-11-29** (ADR-021, ADR-022, ADR-023)
- Phase 3: **APPROVED BY PROJECT OWNER — 2026-11-30** (ADR-024, ADR-025, Technical Gates accepted)
- Phase 4: **ADR-026 AND ADR-027 APPROVED BY PROJECT OWNER — 2026-11-30; IMPLEMENTATION READINESS IN PROGRESS**; no network implementation until mandatory technical gates are closed.

## Binding Phase 2 decisions
1. UDP multicast discovery on configured LAN only; TCP/TLS 1.3 for sessions.
2. Rust modular monolith; one process per Agent Harness.
3. One DACT session per authenticated TCP/TLS connection.

## Current Phase 3 scope
Detailed wire framing and envelope, module/API contracts, handshake/session state machines, runtime configuration schema, threat-model refinement, and acceptance-test plan.

## Binding Phase 3 decisions
4. Four-byte unsigned big-endian length prefix followed by one UTF-8 JSON envelope; maximum body 1 MiB; nesting depth 32; duplicate keys and trailing values rejected; no compression or multiplexing; ALPN `dact/0.5`.
5. Versioned strict local configuration; discovery/listening opt-in; TLS mandatory; default-deny policy; no remote Feature Pack installation or untrusted adapter execution; secrets external-reference only.
6. TLS dependency selection, trust-store integration, certificate-to-agent identity mapping, certificate issuance/rotation/revocation/expiry handling, and supported-platform validation are mandatory gates before Phase 4 network implementation.

## Phase 4 entry constraints
- Begin with dependency and implementation-readiness closure, not feature coding.
- Pin TLS implementation and versions only after compatibility/security review and reproducible CI validation.
- Define operational certificate lifecycle and trust-store ownership before enabling listener/session networking.
- Complete payload schemas and parser dependency/fuzzing strategy before wire implementation is accepted.
- Preserve Phase 1 deferrals: remote pack distribution and untrusted adapter execution remain disabled.

## Verification status
Documentation/schema structural checks and archive integrity are performed for this package. Rust compilation and runtime tests are not claimed; current authoring environment has no `cargo` or `rustc` executable.


## Phase 4 work package (2026-11-30)
- TLS candidate evaluation recommends Rustls + tokio-rustls; aws-lc-rs is the first provider candidate. Proposed pins: rustls 0.23.46 and tokio-rustls 0.26.6, conditional on CI and security review.
- Certificate lifecycle design proposes operator-managed private DACT PKI, local endpoint key generation, CSR enrollment, URI SAN `urn:dact:agent:<UUID>`, dual clientAuth/serverAuth EKU, versioned trust bundles, and signed CRLs.
- ADR-026 (TLS stack) and ADR-027 (certificate lifecycle) are proposed and await owner approval.
- No dependencies have been added/locked and no networking implementation has been written.


## Binding Phase 4 decisions (2026-11-30)
7. ADR-026 approved: Rustls TLS engine + tokio-rustls adapter; aws-lc-rs selected as initial provider direction. Evaluated versions rustls 0.23.46 and tokio-rustls 0.26.6 remain candidate pins until reproducible CI and security review; final versions must be locked in Cargo.lock. TLS 1.3 only, mTLS, and ALPN dact/0.5 remain required.
8. ADR-027 approved: operator-managed private DACT PKI; local endpoint key generation; operator-authorized CSR enrollment; canonical URI SAN `urn:dact:agent:<UUID>`; clientAuth and serverAuth EKUs; versioned trust bundles and signed CRLs. Initial controlled-LAN policy defaults: 30-day certificate validity, renewal from day 20, CRL maximum age 24 hours, fail-closed for missing/invalid/stale revocation data on new sessions.

## Phase 4 approval record
- Owner approved ADR-026 and ADR-027 without additional notes on 2026-11-30.
- Approval is architectural; it does not mean dependencies are installed/locked, code is implemented, or builds/security/interoperability tests have passed.
- Networking implementation remains blocked until all mandatory Phase 4 gates have verifiable evidence.


## Phase 4 implementation-readiness update (2026-11-30)
- Added pinned toolchain declaration: Rust 1.100.1; workspace MSRV raised to 1.88 for selected test tooling compatibility.
- Added exact workspace dependency declarations: rustls 0.23.46 and tokio-rustls 0.26.6 with default features disabled and aws_lc_rs selected; rcgen 0.14.10 is test-only. TLS 1.2 is not enabled through crate feature defaults.
- Added dependency declarations to dact-security and dact-network; no Rust source networking implementation added.
- CI now defines Ubuntu and Windows build matrix and requires committed Cargo.lock with --locked checks.
- Cargo.lock is intentionally absent: cargo/rustc are unavailable in this authoring environment, so dependency resolution and checksum generation cannot be truthfully claimed.
- Phase 4 remains PARTIAL/BLOCKED. Mandatory evidence still required: committed lockfile, CI build, mTLS/ALPN tests, both-direction CRL tests, certificate lifecycle tests, parser/fuzz evidence, dependency audit.


## Phase 4 protocol and PKI test-design update — 2026-11-30
- Added candidate strict envelope JSON Schema, message payload contract catalogue, parser hardening/fuzz strategy, protocol frame test vectors, and PKI lifecycle acceptance matrix.
- G4-05 advanced from OPEN to DESIGN_READY: design artifacts exist, but parser implementation, boundary tests, fuzzing, and CI evidence remain outstanding.
- PKI matrix defines chain, URI SAN binding, EKU, CRL signature/freshness, CSR authorization, renewal, rotation, emergency revocation, and key-protection acceptance cases. No PKI implementation or test execution is claimed.
- Phase 4 remains PARTIAL/BLOCKED. Networking implementation remains prohibited until all mandatory gates have verifiable evidence.


## Phase 4 static verification update (2026-11-30)
- Static checks: ZIP integrity PASS; 28 JSON files parse PASS; envelope schema Draft 2020-12 meta-validation PASS.
- FR-001/FR-008 classifications clarified to framing-valid/schema-invalid.
- No cargo/rustc available; Cargo.lock absent; no compilation, dependency audit, CI, TLS/PKI runtime, parser, or fuzz tests claimed.
- All six mandatory Phase 4 gates remain open/partial/design-ready. Networking remains blocked.


## Phase 4 — Manifest Remediation and Executable Test Candidate

Owner authorized remediation and test-suite preparation. Manifest cleanup and executable test sources have been added. Hosted Windows/Linux CI, cargo audit, PKI behavior tests, and fuzzing remain pending. Phase 4 is OPEN; Phase 5 remains BLOCKED.
