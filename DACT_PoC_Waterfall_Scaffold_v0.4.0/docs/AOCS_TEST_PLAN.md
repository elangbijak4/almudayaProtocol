# AOCS Test Plan

1. Parse valid/invalid capability manifests.
2. Reject unknown schema versions and malformed IDs.
3. Detect dependency cycles, missing dependencies and version conflicts.
4. Verify digest/signature failure and revoked publisher rejection.
5. Ensure remote discovery never activates a pack automatically.
6. Ensure capability documents cannot grant permissions.
7. Verify progressive loading reads only required documents.
8. Test deterministic workflow operation with intelligence backend disabled.
9. Test event idempotency, timeout, cancellation and backpressure.
10. Test staged update, rollback and audit completeness.
11. Verify no LLM invocation occurs in packet-level payload handling.
12. Test firewall capability remains proposal-only in baseline.
