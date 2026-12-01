# DACT Traceability Matrix — White Paper v0.5 / Scaffold v0.5.0

| ID | Requirement / invariant | Primary specification | Runtime owner | Acceptance evidence |
|---|---|---|---|---|
| TR-001 | Role-symmetric Harness; roles are contextual | ROLE_SYMMETRY_SPEC.md | Harness / Session Manager | Initiator/responder and requester/provider role tests |
| TR-002 | Many-to-many sessions with isolation and quotas | MANY_TO_MANY_SESSION_SPEC.md | Session Manager | Admission, quota, backpressure and isolation tests |
| TR-003 | FITUR.md is canonical knowledge entrypoint | FEATURE_PACK_AND_FITUR_SPEC.md | AOCS | Pack structure and progressive-loading tests |
| TR-004 | Core has no closed service-type catalogue | DACT_SERVICE_RUNTIME_SPEC.md | DSR / Core | New feature binding without Core enum/branch |
| TR-005 | Feature Pack may declare/provide adapter binding | ADR/ADR-020-Feature-Provided-Runtime-Adapter.md | AOCS / DSR | Adapter declaration and resolution tests |
| TR-006 | Shared lifecycle contract for adapters | ADAPTER_LIFECYCLE_CONTRACT.md | DSR | State-transition and cleanup tests |
| TR-007 | Policy authority remains in Harness governance | ADR-020; SECURITY_ARCHITECTURE.md | Harness / Policy | Denial, revocation and privilege-boundary tests |
| TR-008 | Discovery != trust; validation != authorization | FEATURE_PACK_AND_FITUR_SPEC.md | AOCS / Policy | Untrusted candidate and explicit-approval tests |
| TR-009 | No remote auto-install or self-authorization | ADR-020 | AOCS / Policy | Negative tests for auto-install/self-grant |
| TR-010 | Adapter failure is isolated | ADAPTER_LIFECYCLE_CONTRACT.md | DSR | Crash, timeout and dependency-loss tests |
| TR-011 | Service compatibility claims require evidence | DACT_SERVICE_RUNTIME_SPEC.md | DSR / Test Harness | Protocol conformance/interoperability suite |
| TR-012 | Dynamic Feature Composition preserves least privilege | ADR/ADR-019-Feature-Composition.md | AOCS / Policy | Dependency graph and privilege non-escalation tests |

## Evidence status
This matrix records intended traceability, not test completion. Acceptance tests are planned; no
runtime, security, load or interoperability evidence is claimed by this scaffold.
