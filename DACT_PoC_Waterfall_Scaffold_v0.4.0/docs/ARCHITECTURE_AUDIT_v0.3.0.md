# Architecture Audit Report — Scaffold v0.3.0

## Audit scope
Static inspection of the v0.3.0 ZIP contents, workspace manifests, crate skeletons, AOCS
documentation, operational knowledge tree, Waterfall phase documents and white-paper references.
This is a documentation/structure audit, not a security penetration test or full source-code audit.

## Summary
The v0.3.0 scaffold already established useful foundations for AOCS, capability packs,
progressive loading, event-driven operation, topology and governance. However, it did not yet
make the latest v0.5 publication decisions explicit in the scaffold.

## Findings

### A-01 — White-paper baseline is stale (High)
The scaffold referenced and embedded White Paper v0.5 English Publication Edition while the current baseline is v0.5
English Publication Edition. This creates traceability drift.
**Action:** embed the v0.5 English publication PDF and update all baseline references.

### A-02 — Client/server role symmetry is not specified (High)
The Harness crate is a placeholder and the specifications do not clearly distinguish
initiator/responder from requester/provider and sender/receiver roles.
**Action:** add a role-symmetry specification and connector/listener contract requirements.

### A-03 — Many-to-many session cardinality is not specified (High)
The previous scaffold did not define independent inbound/outbound concurrency, per-session
isolation, admission control, quotas or backpressure.
**Action:** add a many-to-many session specification and dedicated session-manager crate boundary.

### A-04 — Feature entrypoint convention is inconsistent (High)
Existing packs use `CAPABILITY.md`; the latest white paper requires `FITUR.md` as the
human-readable feature entrypoint.
**Action:** add FITUR.md to each existing pack while retaining CAPABILITY.md as a compatibility
alias during migration. Define precedence and deprecation policy.

### A-05 — Traditional server emulation needs a generic runtime boundary (High)
Existing proxy and load-balancing examples are operational documents, not a generic service
runtime contract. No explicit service-runtime crate existed.
**Action:** define DSR and add a generic dact-service-runtime crate skeleton. Do not hard-code
HTTP, SMTP, database or proxy service types into core.

### A-06 — Waterfall phase document naming is duplicated (Medium)
Two phase-document naming families coexist (PHASE_01...PHASE_07 and PHASE_1...PHASE_7),
which can create ambiguity about the canonical lifecycle.
**Action:** designate PHASE_01...PHASE_07 as canonical and mark the shorter legacy family as
compatibility/reference documents pending consolidation.

### A-07 — Workspace and crate contents are scaffolding only (Critical claim boundary)
Most crates contain marker comments or minimal types; this is not a functioning protocol.
Cargo was unavailable in the audit environment (permission denied), so compilation could not
be verified.
**Action:** keep Phase 1 pending, do not claim compile success or runtime functionality.

### A-08 — Capability examples are unsigned and non-executable (High)
The packs are illustrative; no signing, remote installation, sandboxed execution or adapter
validation is implemented.
**Action:** retain local documentation-only packs, explicitly mark examples as non-executable.

## Audit conclusion
v0.3.0 is a coherent documentation/workspace scaffold for the v0.4 white paper, but it is not
yet traceable to the v0.5 architecture in role symmetry, many-to-many sessions, FITUR.md,
or generic service runtime. Version 0.4.0 addresses these documentation and crate-boundary gaps.
The Waterfall Phase 1 gate remains NOT APPROVED.
