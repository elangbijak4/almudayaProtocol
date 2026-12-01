# ADR-021: Initial Secure Transport Profile

- Status: **Proposed for Phase 2 owner approval**
- Date: 2026-11-29

## Context
DACT requires scoped LAN discovery and authenticated unicast sessions. The first PoC must avoid custom
cryptography and avoid assuming that all transports have equivalent multiplexing semantics.

## Decision
1. Use UDP multicast for configured LAN discovery only.
2. Use TCP unicast protected by TLS 1.3 for the initial session transport.
3. Map one DACT session to one authenticated TCP/TLS connection in the baseline.
4. Do not require application-level multiplexing in the first implementation.
5. Use a versioned DACT envelope and strict bounded parsing above the secure transport.
6. Defer QUIC to a future transport adapter/profile ADR.
7. Delegate TLS cryptography and certificate validation to a reviewed maintained implementation;
   select and pin its concrete Rust crate/version in Phase 3.

The proposed ALPN/application identifier is `dact/0.5`; final registration and compatibility behavior
must be frozen alongside the wire schema before implementation.

## Consequences
- Simple, explicit session-to-connection ownership and easier isolation testing.
- TCP head-of-line blocking is accepted for the first controlled-LAN PoC.
- Multiplexing, migration and QUIC-specific benefits are deferred.
- Discovery beacons never authenticate peers.
- No custom cryptographic protocol is introduced.

## Security constraints
TLS certificate identity must be bound to the provisioned Harness identity. Unknown, expired, wrong-name
or revoked credentials fail closed. No payload is accepted before authenticated handshake and policy.

## Revisit when
Measured performance or deployment constraints justify QUIC, multiple logical streams per connection,
or a different transport. Any change requires interoperability and security review.
