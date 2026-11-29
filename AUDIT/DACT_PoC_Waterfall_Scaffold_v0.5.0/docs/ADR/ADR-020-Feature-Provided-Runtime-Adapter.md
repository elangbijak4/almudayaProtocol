# ADR-020: Feature-Provided Runtime Adapter with Shared Runtime Governance

- Status: **Accepted architectural decision**
- Decision date: 2026-11-29
- Scope: Feature Pack, AOCS, DACT Service Runtime (DSR), Harness and policy boundaries
- Supersedes: No prior ADR; refines ADR-018 and ADR-019

## Context
DACT must support extensible service features without introducing a closed, service-specific
catalogue into DACT Core. A single monolithic runtime implementation would constrain extension,
while unrestricted adapter-provided execution would create unacceptable trust and isolation risks.

## Decision
A Feature Pack may declare or provide a runtime adapter binding appropriate to its feature.
The adapter is not trusted or executable merely because it is present in a pack. AOCS resolves
and validates the pack and its dependencies; DSR supplies shared lifecycle, dispatch, supervision,
resource isolation and observability; Harness policy remains authoritative for authorization.

The adapter implementation may be:
1. A pre-registered native adapter supplied by the trusted deployment.
2. A separately distributed, signed and approved adapter artifact.
3. A constrained sandbox artifact supported by an explicitly approved runtime.

A pack may alternatively bind to an external service. DACT Core does not embed every service
implementation or protocol adapter.

## Responsibility boundaries
- Feature Pack: declares adapter identity, version constraint, interface contract, required
  permissions, dependencies, resource profile and compatibility evidence.
- AOCS: discovers, resolves, validates, stages and tracks provenance/lifecycle.
- DSR: verifies runtime eligibility, binds the approved adapter, dispatches requests, supervises
  lifecycle, enforces resource limits and emits lifecycle/health telemetry.
- Harness / Policy Engine: makes the authoritative authorization decision and enforces the
  effective policy.
- Adapter: implements only its declared contract and receives only explicitly granted capabilities.

## Mandatory invariants
1. Discovery is not trust.
2. Validation is not authorization.
3. A Feature Pack or adapter cannot self-authorize, self-install or expand its privileges.
4. No remote pack or adapter is automatically installed or activated.
5. Adapter loading occurs only through an approved runtime boundary.
6. Provenance, integrity, version, interface compatibility and policy checks precede activation.
7. Least privilege, resource budgets, isolation and bounded concurrency are mandatory design
   requirements; exact enforcement mechanisms are implementation-phase deliverables.
8. Adapter failure must not bypass session isolation or corrupt unrelated service instances.
9. Revocation and unload must prevent new work, drain or cancel in-flight work according to policy,
   release resources and leave an auditable lifecycle record.
10. Markdown instructions are knowledge, not executable code or permission grants.

## Adapter lifecycle contract
`DECLARED -> DISCOVERED -> RESOLVED -> INSPECTED -> VALIDATED -> AUTHORIZATION_PENDING
-> APPROVED -> STAGED -> LOADED -> READY -> ACTIVE`

Failure may transition to `REJECTED`, `QUARANTINED` or `FAILED`. Deactivation follows:
`DRAINING -> STOPPING -> UNLOADED -> CLEANED`. Revocation must block new admissions immediately
after the policy decision and then execute the configured drain/cancel procedure.

## Rejected alternatives
- **One built-in adapter per service type in DACT Core:** rejected because it creates a closed
  service catalogue and couples Core releases to service expansion.
- **Unrestricted adapter code supplied and executed by any Feature Pack:** rejected because pack
  discovery cannot establish trust and unrestricted execution defeats the security boundary.
- **Adapter-owned authorization:** rejected because authorization must remain under deployment
  policy and Harness governance.

## Consequences
Positive:
- Extensible service ecosystem without service-specific Core branches.
- Shared operational controls and consistent lifecycle semantics.
- Clear separation between feature knowledge, adapter implementation and authorization.

Trade-offs:
- Requires stable adapter contracts, compatibility negotiation and dependency resolution.
- Runtime isolation and artifact verification add implementation complexity.
- Native adapters may require deployment-time registration and explicit operator approval.

## Implementation constraints
This ADR defines architecture and acceptance requirements, not a completed implementation.
The baseline scaffold does not execute adapters, install remote packs, provide a production
sandbox, or certify signatures. Those capabilities remain gated by Waterfall phase approval.
