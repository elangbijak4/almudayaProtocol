# Architecture Acceptance Test Plan (Planned)

These are planned acceptance tests, not executed tests.

## Role symmetry
- Same Harness supports connect and listen APIs under allowed deployment conditions.
- Initiator/responder and requester/provider contexts are independent.
- Role changes do not grant permissions.

## Many-to-many
- N inbound and M outbound sessions can coexist.
- Per-session cancellation and closure do not affect other sessions.
- Admission limits, bounded queues, backpressure and fairness are enforced.
- Session state and secret references are isolated.

## Feature packs
- Every feature has FITUR.md and a valid feature.json.
- Markdown cannot trigger execution or authorize itself.
- Invalid/revoked/untrusted packs are rejected.
- Dependency conflict and incompatible runtime binding are rejected.

## Service runtime
- No service-specific catalogue is required in DACT Core.
- Service activation requires an approved runtime binding and policy.
- Compatibility declarations are checked against adapter conformance evidence.
- Service drain/stop/rollback behavior is tested.
