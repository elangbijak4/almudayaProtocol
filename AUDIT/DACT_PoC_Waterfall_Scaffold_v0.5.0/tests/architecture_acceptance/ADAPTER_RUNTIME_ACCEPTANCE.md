# Adapter Runtime Architecture Acceptance Criteria

Status: **Planned — not executed**

## A. Declaration and resolution
- [ ] A Feature Pack can declare an adapter ID, version, interface contract and dependencies.
- [ ] AOCS resolves an exact compatible adapter binding or fails closed.
- [ ] Missing, ambiguous or incompatible dependencies prevent staging.
- [ ] A pack cannot override the deployment's adapter registry.

## B. Trust and authorization
- [ ] Discovery alone never permits loading.
- [ ] Successful validation alone never permits activation.
- [ ] Harness policy is the only authorization authority.
- [ ] Requested capabilities are distinct from granted capabilities.
- [ ] Remote pack/adapter auto-install is rejected by default.
- [ ] Revoked or quarantined adapters cannot receive new work.

## C. Lifecycle
- [ ] Adapter transitions follow the lifecycle contract.
- [ ] Invalid transitions fail closed.
- [ ] Readiness must pass before activation.
- [ ] Drain/cancel behavior is bounded and configurable.
- [ ] Cleanup is idempotent and leaves an auditable record.

## D. Isolation and resilience
- [ ] Adapter instances have explicit scopes, budgets and concurrency limits.
- [ ] Crash, timeout, overload and dependency-loss are contained.
- [ ] One adapter cannot access another instance's session or secrets.
- [ ] Restart/retry cannot bypass policy denial or revocation.

## E. Compatibility and observability
- [ ] Compatibility claims are linked to reproducible test evidence.
- [ ] Lifecycle events carry adapter/version and correlation identifiers.
- [ ] Logs and telemetry do not contain credentials, keys or sensitive payloads.

## Test status
No criteria above are marked complete. These are planned acceptance requirements for implementation
and verification phases.
