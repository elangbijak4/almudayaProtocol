# Changelog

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
