# Test Plan — DACT PoC v0.2.0

## Unit tests

- Beacon encode/decode, malformed fields, size limits, TTL and replay window.
- Peer lease refresh/expiry and state transitions.
- Handshake state machine, invalid transition and timeout.
- Capability intersection and deterministic profile negotiation.
- Topology graph constraints and policy validation.
- Consensus membership/quorum/epoch/idempotency.
- TSE hard-constraint filtering and deterministic scoring.
- DTF schema migration, secret scanning and reconstruction validation.
- TMR staged transition, failure injection and rollback.

## Integration tests

- Two agents discover each other on isolated LAN.
- Discovered peer remains unverified until authenticated.
- Successful mutual-auth handshake and READY barrier.
- Payload transfer integrity through secure transport adapter.
- Graceful CLOSE/CLOSE_ACK and forced close timeout.
- Three-agent topology proposal and quorum commit in controlled test setup.
- DTF archive, reload, revalidate and reconstruct.
- Morph mesh-to-relay overlay with health verification and rollback injection.

## Negative/security tests

- Forged/replayed/duplicate/oversized beacon.
- Beacon flood and response amplification.
- Invalid identity, expired/revoked identity, transcript mismatch.
- Unsupported version and attempted downgrade.
- Unauthorized tool or topology mutation.
- Stale epoch/manifest replay.
- Quorum loss, split network partition, duplicate vote and forged metric.
- Relay unavailable or untrusted.
- Partial deployment, failed rollback and storage corruption.
- Secret leakage scan in logs, test output, DTF and CF.

## System tests

Measure discovery latency, peer convergence, beacon overhead, handshake latency, payload RTT/throughput, consensus latency, topology formation time, morphing disruption, rollback success, reconstruction success, CPU/RAM and resource boundedness.

## Acceptance

Every result must include environment, versions, configuration, test command, observed result and artifact/log reference. No synthetic pass claims.
