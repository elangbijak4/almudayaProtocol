# ADR-009: Topology Consensus and Authorization Separation

- Status: **Accepted for initial PoC scope**
- Decision date: 2026-11-29

Topology agreement, trust validation, authorization and graph safety validation remain separate gates.
The initial PoC uses one deterministic authenticated coordinator. This is a coordination mechanism,
not distributed consensus and not Byzantine fault tolerant (BFT).

If the coordinator is unavailable, partitioned or its state is ambiguous, new topology commits stop.
No competing coordinator may commit the same topology epoch. Multi-node quorum/BFT is deferred and
requires a new ADR, threat model, membership-change protocol, fault assumptions and adversarial tests.

Acceptance: coordinator loss, stale epoch, replay, duplicate/conflicting proposal and fail-closed tests.
