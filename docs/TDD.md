# Technical Design Document — Initial Design Constraints

## Coding conventions

Rust stable, safe Rust, typed domain models, explicit errors, bounded async tasks, cancellation, structured tracing, deterministic tests and minimal dependencies.

## Interfaces to design in Phase 3

- `DiscoveryTransport`: receive/send scoped discovery datagrams.
- `PeerDirectory`: upsert candidate, authenticate, refresh lease, expire, revoke.
- `HandshakeMachine`: event-driven deterministic state transitions.
- `SecureChannel`: authenticated unicast send/receive abstraction.
- `TopologyValidator`: validate graph manifest against constraints.
- `ConsensusEngine`: propose, vote, commit, abort with epoch semantics.
- `TopologySelector`: filter hard constraints and rank candidates.
- `TopologyStore`: save/load manifests and DTF lineage.
- `TopologyRuntime`: prepare, stage, activate, verify, rollback.
- `PolicyEngine`: deterministic allow/deny/require-approval result.

Do not finalize signatures until SRS and SAD are approved. Avoid implementing all modules before interfaces and ownership are reviewed.

## Data handling

Separate public discovery metadata, authenticated identity data, operational metrics, secret material and payload. Each class has explicit retention and logging rules.
