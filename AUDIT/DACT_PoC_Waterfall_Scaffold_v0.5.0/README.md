# DACT PoC Waterfall Scaffold v0.5.0

This revision updates the v0.3.0 scaffold against the DACT White Paper v0.5 English
Publication Edition.

## v0.5.0 changes
- Role-symmetric Agent Harness: connector and listener capabilities; contextual roles.
- Many-to-many session model: independent inbound N and outbound M sessions, isolation,
  quotas, admission control and backpressure.
- Canonical `FITUR.md` entrypoint for every feature pack; `CAPABILITY.md` retained as a
  temporary compatibility alias.
- Generic Feature Pack manifest and lifecycle; no hard-coded service catalogue in DACT Core.
- Generic DACT Service Runtime (DSR) specification and crate boundary.
- Documentation-only web-service and mail-service feature examples.
- Audit report, new ADRs, traceability matrix and Waterfall updates.
- Embedded English Publication Edition of White Paper v0.5.

## Start here
1. Read `reference/DACT_White_Paper_English_Publication_Edition_v0.5.pdf`.
2. Read `docs/ARCHITECTURE_AUDIT_v0.3.0.md`, `AGENTS.md` and `PROJECT_STATUS.md`.
3. Continue Phase 1 requirements analysis only.
4. Obtain explicit human approval before Phase 2.

## Important
This is a documentation and workspace scaffold with minimal Rust crate skeletons. It is not
a functioning DACT protocol implementation. New session-manager and service-runtime crates
are boundaries/placeholders only. Feature packs are unsigned documentation examples; no
service is executable. No remote pack installation, arbitrary code execution, or privileged
network mutation is implemented. Cargo compilation was not verified in this environment.


## v0.5.0 architecture decision
Feature Packs may declare adapter bindings, but adapter loading and activation are governed by
AOCS validation, DSR's shared lifecycle boundary and authoritative Harness policy. See
`docs/ADR/ADR-020-Feature-Provided-Runtime-Adapter.md`,
`docs/ADAPTER_LIFECYCLE_CONTRACT.md` and `docs/DACT_SERVICE_RUNTIME_SPEC.md`.


## Comprehensive requirements audit (2026-11-29)
The White Paper v0.5 ↔ Scaffold v0.5.0 requirements audit is recorded in:
- `docs/REQUIREMENTS_AUDIT_v0.5.0.md`
- `docs/AUDIT_FINDINGS_REGISTER.md`
- `docs/PHASE_01_GATE_REVIEW.md`

Audit result: **Phase 1 is NOT READY FOR APPROVAL**. The audit is a requirements review,
not evidence of implementation or runtime verification.
