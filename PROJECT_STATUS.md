# DACT PoC Project Status

- Active baseline: v0.6.0-poc (aligned with `reference/DACT_White_Paper_v0.6.0_English_Edition.pdf`, `docs/WP_v0.6.0_TO_CODE_CROSSWALK.md`, v0.5.1 Waterfall baseline, and `ADR-028..030`)
- Phase 1: **APPROVED BY PROJECT OWNER — 2026-11-29** (scope deferrals AUD-05 and AUD-06 accepted)
- Phase 2: **APPROVED BY PROJECT OWNER — 2026-11-29** (ADR-021, ADR-022, ADR-023)
- Phase 3: **APPROVED BY PROJECT OWNER — 2026-11-30** (ADR-024, ADR-025, Technical Gates accepted)
- Phase 4: **ADR-026..030 APPROVED BY PROJECT OWNER (2026-11-30 / 2026-12-10); Pass 1 & Pass 2 CI VERIFIED on `main` (`e008c4d`: 41/41 tests, 7 CLI steps, 0 vulnerabilities)**; 13 out-of-scope scaffold crates remain deferred.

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

## v0.6.0-poc Pass 1, Pass 2 Remediation & `main` CI Verification Update (2026-12-10)

- **Toolchain & Lockfile:** Rust `1.100.1` (`rust-toolchain.toml`, workspace MSRV `1.88`) and committed `Cargo.lock` verified via `cargo metadata --locked` and `cargo audit` (`0` vulnerabilities after `aa2595a` updating `serde_json` to `1.0.157` and `serde*` to `1.0.230` for `RUSTSEC-2026-0649/0650/0659`).
- **Formal Approvals & License Normalization:** Project Owner formally approved `ADR-028`, `ADR-029`, and `ADR-030` on `2026-12-10`, and normalized the root `LICENSE` to **Apache License 2.0** matching `Cargo.toml`.
- **Pass 1 Cross-Platform Verification:** 15 active PoC crates implemented and verified on GitHub Actions CI (`ubuntu-latest` + `windows-latest`: `cargo fmt --check`, `clippy -- -D warnings`, 36/36 tests passing, `dact-cli` positive/negative checks, 3-peer E2E scenario, NVIDIA NIM `AI-1..3`, and `cargo audit`). See `IMPLEMENTATION_REPORT.md`.
- **Pass 2 Remediation Applied & Verified on `main` (`e008c4d`, PR #1, 2026-12-10):**
  - Fixed 4 fail-closed authorization and verification gaps in `crates/dact-harness/src/lib.rs` (propagate `EmergencySharedPropose` policy denial, separate `EmergencySharedPropose` inbound check, strict coordinator/hash/epoch/quorum validation on `TopologyCommit`, and symmetric `SessionEstablished` contract verification in `accept()`).
  - Replaced single global `ConsensusEngine` / `TopologyRuntime` state in `Harness` with isolated per-group maps (`consensus_groups` / `topology_runtimes`) and added `SessionManager::baseline_contract_hash`.
  - Added `MessageType::TopologyCounterPropose` wire handling (`send_counter_proposal` + TLS identity/deadline checks) and 5 negative security, isolation, and counter-proposal integration tests in `crates/dact-harness/tests/security_remediation.rs`.
  - Registered `reference/DACT_White_Paper_v0.6.0_English_Edition.pdf` (10 December 2026) as active white-paper baseline with `docs/WP_v0.6.0_TO_CODE_CROSSWALK.md`.
  - Integrated real Rust `dact-cli validate-manifest` checks into `scripts/test_nvidia_advisor.py` and `.github/workflows/ci.yml` (`CLI STEP 7`).
  - **Authoritative `main` CI Verification (`e008c4d`):** `DACT CI` [`#48501514092`](https://github.com/elangbijak4/almudayaProtocol/actions/runs/48501514092) passed **4/4 jobs** (`lint` & `test` on `ubuntu-latest` + `windows-latest`: **57 binaries/doctests, 41/41 tests passed, 0 failed**, **7/7 CLI steps passed**); `Dependency Audit` [`#48501514135`](https://github.com/elangbijak4/almudayaProtocol/actions/runs/48501514135) passed with **0 vulnerabilities**.
- **Explicitly Deferred / Residual `PARTIAL` Gates:**
  - **Gate `G4-05` continuous fuzzing** (`cargo-fuzz` harness) and **Gate `G4-04` full CSR enrollment/rotation tooling** remain `PARTIAL` / deferred.
  - **13 deferred scaffold crates** (`dact-aocs`, `dact-service-runtime`, `dact-discovery`, `dact-ecr`, `dact-fingerprint`, `dact-jit`, `dact-mcp`, `dact-negotiation`, `dact-overlay`, `dact-storage`, `dact-daemon`, `dact-topology-fingerprint`, `dact-topology-selection`) remain unimplemented by scope freeze.
