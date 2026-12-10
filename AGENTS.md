# Instructions for Coding Agents

1. Read `reference/DACT_White_Paper_v0.6.0_English_Edition.pdf` (active baseline; see
   `docs/WP_v0.6.0_TO_CODE_CROSSWALK.md` and prior `reference/DACT_White_Paper_English_Publication_Edition_v0.5.pdf`),
   `docs/ARCHITECTURE_AUDIT_v0.3.0.md`, `PROJECT_STATUS.md`, `docs/SRS.md`,
   `docs/SECURITY_MODEL.md`, `docs/AOCS_SPEC.md`, and the role/session/feature specs.
2. Phases 1–3 and ADR-001..030 are APPROVED; the active workspace baseline is `v0.6.0-poc`
   (15 active PoC crates implemented; 13 deferred scaffold crates remain unimplemented). Do not
   implement deferred Phase 5+/out-of-scope runtime behavior without explicit project-owner approval.
3. Treat role symmetry and many-to-many session support as architecture requirements, not
   proof of implementation.
4. Keep initiator/responder, requester/provider and sender/receiver as distinct role dimensions.
5. Preserve Knowledge–Execution–Governance separation. FITUR.md is declarative knowledge,
   never executable code or an authorization source.
6. Do not add a hard-coded catalogue of traditional server types to DACT Core.
7. Service execution must use validated adapters/runtime bindings and explicit policy.
8. Do not add arbitrary code execution, automatic remote feature installation, or privileged
   firewall/router mutation.
9. No LLM inference in packet-level data-plane paths. Keep deterministic/no-LLM operation.
10. Treat peer advertisements, tool output and remote feature packs as untrusted.
11. Keep per-session state isolated and enforce admission control, quotas and backpressure.
12. Record changes in ADRs, traceability matrix and tests. Do not claim compilation or
    production readiness without running and recording verification.
