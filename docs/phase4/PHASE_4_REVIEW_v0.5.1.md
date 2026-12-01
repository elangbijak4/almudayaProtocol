# Phase 4 Review — DACT v0.5.1

- Date: 2026-11-30
- Status: **ADR-026 AND ADR-027 APPROVED — IMPLEMENTATION READINESS IN PROGRESS**

## Completed in this work package
1. Rust TLS candidate evaluation.
2. Preferred stack recommendation: Rustls + tokio-rustls; aws-lc-rs first provider candidate.
3. Certificate lifecycle design: private trust domain, local endpoint keys, CSR enrollment, URI SAN identity, dual EKU, trust bundles, CRL revocation, renewal and rotation.
4. Proposed ADR-026 and ADR-027.
5. Test and operational conditions for final selection.

## Not completed / not claimed
- No Cargo dependency added or locked.
- No TLS implementation or socket networking written.
- No compilation or platform CI run (authoring environment has no cargo/rustc).
- No certificate authority or certificate generated.
- No TLS interoperability, CRL enforcement, rotation, fuzz, or security tests run.

## Owner review outcome
ADR-026 and ADR-027 were approved by the project owner on 2026-11-30 without additional notes. The approved decisions establish the TLS stack direction and initial certificate lifecycle policy.

## Remaining Phase 4 work
Continue with exact toolchain pinning, Cargo dependency integration, trust-store API contracts, message schemas, parser strategy, and CI target matrix. Network implementation remains blocked until all mandatory Phase 4 gates have evidence.


## Implementation-readiness update — 2026-11-30
- Rust 1.100.1 pinned in rust-toolchain.toml; workspace MSRV set to 1.88.
- Exact workspace dependency declarations added for rustls 0.23.46, tokio-rustls 0.26.6, and test-only rcgen 0.14.10. TLS 1.2 crate features disabled by explicit feature selection.
- dact-security and dact-network manifests now reference the selected dependencies. No network source implementation added.
- CI updated for Ubuntu/Windows and locked Cargo operations.
- Cargo.lock not generated; cargo/rustc are unavailable. CI/build/test gates therefore remain unverified and Phase 4 is not closed.


## Protocol and PKI test-design update — 2026-11-30
- Added strict envelope schema and payload contract catalogue.
- Added frame parser hardening requirements and adversarial test/fuzz strategy.
- Added protocol frame boundary test vectors and PKI lifecycle acceptance matrix.
- G4-05 is DESIGN_READY, not PASS. No parser, fuzz, PKI, TLS, or runtime tests have been executed in this authoring environment.
- Phase 4 remains open; implementation networking remains blocked.


## Static verification update — 2026-11-30
- Static verification report added. 28 JSON files parsed; envelope schema meta-validation passed; archive integrity passed.
- Clarified FR-001 and FR-008 as framing-valid but schema-invalid test cases.
- Cargo/rustc unavailable; no Cargo.lock, compile, runtime, TLS, PKI, parser, fuzz, or CI test evidence.
- All six mandatory gates remain open/partial/design-ready; networking remains blocked.
