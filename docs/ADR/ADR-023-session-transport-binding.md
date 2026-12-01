# ADR-023: One DACT Session per Secure Transport Connection

- Status: **Proposed for Phase 2 owner approval**
- Date: 2026-11-29

## Context
Many-to-many DACT requires independent per-session identity, authorization, lifecycle and resource
contexts. Transport multiplexing semantics differ by transport and must not be assumed.

## Decision
For the initial TCP/TLS 1.3 profile, bind one DACT session to one authenticated transport connection.
The Session Manager owns the DACT session context and lifecycle; the network adapter owns socket and
TLS connection lifecycle. Connection pooling and multiple logical DACT sessions per transport connection
are deferred.

## Consequences
- Clear isolation and close semantics.
- Higher connection overhead than multiplexed designs.
- Independent inbound/outbound session quotas remain straightforward.
- Future QUIC or multiplexed profiles must define stream/session mapping, flow control, cancellation,
  failure coupling and authorization isolation before activation.

## Revisit when
Load testing demonstrates a need for multiplexing or transport connection reuse.
