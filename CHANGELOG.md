# Changelog

## 0.6.0-poc (Pass 1 & Pass 2 Remediation — 2026-12-10)
- Implemented 15 active v0.6.0 PoC crates (`dact-core`, `dact-protocol`, `dact-policy`, `dact-security`, `dact-network`, `dact-handshake`, `dact-peer-directory`, `dact-session-manager`, `dact-topology-model`, `dact-topology-consensus`, `dact-topology-runtime`, `dact-intelligence`, `dact-intelligence-rule`, `dact-harness`, `dact-cli`) with `Cargo.lock` committed (`135` dependencies).
- Pass 1 verified on cross-platform GitHub Actions CI (`ubuntu-latest` + `windows-latest`: `rustfmt`, `clippy -- -D warnings`, 36/36 tests including 3-peer E2E and `mtls_security.rs`, `dact-cli` checks, and `cargo audit` 0 vulnerabilities).
- Pass 2 security & isolation remediation:
  - Fixed 4 fail-closed authorization/verification gaps in `dact-harness` (`EmergencySharedPropose` local/inbound policy checks, strict coordinator/hash/epoch/quorum verification on `TopologyCommit`, and symmetric `SessionEstablished` contract verification in `accept()`).
  - Isolated `ConsensusEngine` and `TopologyRuntime` per session/group in `dact-harness` and added `SessionManager::baseline_contract_hash`.
  - Added 5 negative security, isolation, and wire counter-proposal tests in `crates/dact-harness/tests/security_remediation.rs` (including `MessageType::TopologyCounterPropose` wire handling in `dact-harness`).
  - Integrated real Rust `dact-cli validate-manifest` checks into `scripts/test_nvidia_advisor.py` and `.github/workflows/ci.yml`.
- White Paper v0.6.0 & governance normalization:
  - Registered `reference/DACT_White_Paper_v0.6.0_English_Edition.pdf` (10 December 2026) and created `docs/WP_v0.6.0_TO_CODE_CROSSWALK.md`.
  - Formally approved `ADR-028`, `ADR-029`, and `ADR-030` (2026-12-10).
  - Normalized root `LICENSE` to Apache License 2.0 matching `Cargo.toml`.
  - Synchronized `README.md`, `AGENTS.md`, `PROJECT_STATUS.md`, `CARGO_LOCK_STATUS.md`, `docs/ADR/README.md`, and `docs/phase4/PHASE_4_GATE_REGISTER_v0.5.1.csv`.

## 0.5.0
- Accepted ADR-020: Feature-Provided Runtime Adapter with Shared Runtime Governance.
- Established shared Adapter Lifecycle Contract.
- Clarified AOCS resolution/validation, DSR lifecycle/supervision and Harness policy authority.
- Added DSR and AOCS scaffold module boundaries for adapter registry, lifecycle, supervision,
  dispatch, binding resolution and provenance inspection.
- Added adapter-runtime architecture acceptance criteria and updated traceability.
- Explicitly retained non-execution, no-auto-install, no-self-authorization and no-production-sandbox
  limitations.
- No claim of runtime implementation or test completion.

## 0.4.0
- Updated baseline to DACT White Paper v0.5 English Publication Edition.
- Added role symmetry and many-to-many session specifications.
- Added `dact-session-manager` and `dact-service-runtime` crate boundaries.
- Added canonical FITUR.md entrypoints and generic feature manifests.
- Added documentation-only web-service and mail-service examples.
- Added DSR, feature composition, audit, ADR and traceability documentation.
- Clarified Waterfall naming, phase gates and verification limitations.

## 0.3.0
- Added AOCS, operational knowledge tree, example capability packs and supporting specs.


## Requirements audit addendum — 2026-11-29 (v0.5.0 audit bundle)
- Added comprehensive White Paper v0.5 ↔ Scaffold v0.5.0 requirements audit.
- Added 15-item findings register and Phase 1 gate review.
- Audit conclusion: requirements traceability remains incomplete; Phase 1 approval is not recommended.
- The underlying scaffold remains v0.5.0; this addendum does not claim new runtime implementation.


## Requirements baseline update v0.5.1 — 2026-11-29
- Consolidated White Paper v0.5 and legacy SRS FR/NFR requirements into 59 atomic requirements.
- Added SRS v0.5.1 and full Markdown/CSV traceability.
- Added normative contracts for identity/trust, protocol envelope, streaming, ECR, coordinator topology,
  Feature Pack schema, adapter binding, service identity, DFC, audit, approvals and performance.
- Migrated 10 illustrative Feature Pack manifests to schema_version 0.5.1.
- Closed 13 audit findings and explicitly deferred 2 critical items by disabling remote artifact trust
  and untrusted adapter execution in the initial PoC.
- Phase 1 is ready for project-owner review, not formally approved.


## Phase 2 architecture candidate v0.5.1 — 2026-11-29
- Added Software Architecture Description v0.5.1.
- Added component, trust-boundary, deployment, session-sequence and crate-dependency diagrams.
- Added dependency-direction policy and explicit subsystem ownership.
- Proposed ADR-021 (UDP multicast discovery + TCP/TLS 1.3 session transport), ADR-022 (modular monolith),
  and ADR-023 (one DACT session per secure transport connection).
- Phase 2 is prepared for owner review; proposed ADRs are not accepted until explicit approval.
- No compilation, integration, security, load or interoperability validation is claimed.
