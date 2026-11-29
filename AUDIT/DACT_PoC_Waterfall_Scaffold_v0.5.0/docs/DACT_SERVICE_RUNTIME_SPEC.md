# DACT Service Runtime (DSR) Specification

Version: 0.5.0  
Status: Architecture specification; implementation pending.

## Objective
Provide generic facilities for activating feature-bound service instances without embedding a
fixed catalogue of traditional server types into DACT Core. Feature Packs may declare adapter
bindings, while DSR supplies a common lifecycle and governance-enforcement boundary.

## Responsibility model
- **Feature Pack:** declares service contract, adapter reference, version/interface constraints,
  dependencies, permissions requested, resource profile and compatibility evidence.
- **AOCS:** discovers and resolves packs, validates metadata/provenance/dependencies, stages
  candidates and records lifecycle state. AOCS does not grant runtime privileges.
- **DSR:** registers eligible adapters, binds approved instances, dispatches requests, supervises
  lifecycle, enforces configured resource limits/isolation and emits telemetry.
- **Harness / Policy Engine:** authoritative identity, authorization and policy enforcement.
- **Adapter:** implements the declared interface using only explicitly granted capabilities.

## Adapter sourcing modes
1. **Deployment-registered native adapter:** installed and registered by the trusted operator.
2. **Separately distributed adapter artifact:** independently versioned, provenance-checked and
   explicitly approved before loading.
3. **Constrained sandbox artifact:** supported only when an approved sandbox runtime and policy
   profile exist; this is not implemented by the current scaffold.
4. **External service binding:** delegates to a separately managed service through an approved
   connector.

A Feature Pack may declare a binding or reference an adapter; this does not authorize arbitrary
native code bundled with the pack.

## Shared DSR contract
The shared runtime provides:
- Adapter registry and binding resolution.
- Instance registration and request dispatch against declared contracts.
- Lifecycle supervision: prepare, load, readiness, activate, drain, stop, unload and cleanup.
- Health/readiness checks and structured lifecycle events.
- Resource budgets, concurrency bounds, backpressure and per-instance isolation hooks.
- Version/interface compatibility checks and dependency binding.
- Observability with correlation IDs and safe metadata.
- Failure containment and controlled rollback/deactivation.

The exact mechanisms (process isolation, WASM sandboxing, OS-level controls, quotas) must be
selected and verified during detailed design. A logical interface alone is not evidence of
effective isolation.

## Adapter lifecycle
`DECLARED -> DISCOVERED -> RESOLVED -> INSPECTED -> VALIDATED
-> AUTHORIZATION_PENDING -> APPROVED -> STAGED -> LOADED -> READY -> ACTIVE`

Deactivation:
`ACTIVE -> DRAINING -> STOPPING -> UNLOADED -> CLEANED`

Failure states include `REJECTED`, `QUARANTINED` and `FAILED`. Revocation prevents new admission
as soon as the authoritative policy decision is applied. Drain/cancel behavior for in-flight work
must be explicit and auditable.

## Security and governance
- Discovery is not trust; validation is not authorization.
- DSR must not infer authorization from pack signatures, provenance or successful validation.
- Harness policy is authoritative; adapters and packs cannot self-authorize.
- No automatic remote installation or activation.
- Verify provenance, artifact integrity, version, interface compatibility and dependencies.
- Apply least privilege, explicit capability grants, bounded resources and isolation.
- Do not expose secrets in manifests, logs, fingerprints or telemetry. Use secret references.
- Adapter-provided instructions are data/knowledge, not executable authority.
- Native code execution and remote adapter installation are out of scope for the current scaffold.

## Compatibility declaration
Every service feature must declare whether it provides functional emulation, partial protocol
compatibility or tested protocol conformance. A listening port alone is not proof of compatibility.
Claims of conformance require reproducible protocol and interoperability evidence.

## Failure handling
DSR must define timeout, crash, overload, dependency-loss, revocation and shutdown behavior.
One adapter failure must not bypass session isolation or corrupt unrelated instances. Recovery
must be bounded and observable; automatic restart must not override revocation or policy denial.

## Non-goals
DSR is not a universal operating system, unrestricted plugin loader, trust authority, package
marketplace or replacement for the underlying network transport.

## Scaffold status
This document defines intended boundaries and requirements. The current `dact-service-runtime`
crate is a specification scaffold, not a functioning adapter runtime. No production sandbox,
signature verification, adapter loading, service dispatch or isolation claim is implemented.
