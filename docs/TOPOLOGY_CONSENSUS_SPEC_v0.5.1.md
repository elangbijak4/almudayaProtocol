# Topology Consensus Specification — Initial Coordinator Profile

Version: 0.5.1

The initial PoC uses one deterministic, authenticated topology coordinator. This is a coordination
baseline, not distributed consensus and not BFT. No quorum-based fault-tolerance claim is made.

A topology commit requires authenticated membership, valid monotonic epoch, manifest integrity,
graph safety validation, explicit policy authorization and coordinator availability. Agreement does
not replace trust, authorization or safety checks.

If the coordinator is unavailable, ambiguous, partitioned or its state cannot be verified, new topology
commits stop. Existing verified overlay remains active where safe; no competing coordinator may commit
the same topology epoch. Recovery requires operator-controlled state reconciliation.

Future multi-node quorum/BFT requires a separate ADR, threat model, membership-change protocol,
fault assumptions and adversarial tests.

Acceptance covers duplicate proposals, stale epochs, coordinator loss, replay, conflicting proposals
and fail-closed behavior during ambiguous coordinator state.
