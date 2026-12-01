# Adapter Binding Specification

Version: 0.5.1 — operator-registered adapter baseline

A Feature Pack declares adapter ID, version, interface contract, requested capabilities, dependencies
and resource profile. AOCS resolves the binding; DSR stages and supervises the approved adapter;
Harness policy makes the authorization decision.

Only deployment-registered, reviewed and operator-approved adapters may be bound in the initial PoC.
Feature Packs cannot ship executable native code for automatic loading. Remote adapter artifacts and
third-party publisher trust are deferred. Unregistered adapters are rejected.

Approval binds to adapter ID/version/digest, Feature Pack ID/version/digest, requested capabilities,
service/session scope, configuration digest, expiry and approving policy/operator reference. Any
material change invalidates approval and requires revalidation and reauthorization.

No production sandbox or isolation guarantee is claimed. Adapter execution remains disabled unless
a reviewed execution boundary and tests demonstrate declared limits. The PoC may test registry,
resolution and lifecycle using inert mock adapters.

Revocation blocks new dispatch immediately after policy application. Existing work follows explicit
drain/cancel policy. Restart and retry cannot reactivate a revoked binding.
