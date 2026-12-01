# Discovery & Presence Specification

## Scope

Discovery is a scoped control-plane service for finding DACT agents. It is not global Internet broadcast and not a covert message channel.

## Transport

- Primary LAN experiment: UDP multicast, configured interface/group/port.
- Optional adapter: IPv4 limited/directed broadcast only where permitted and supported.
- Future adapters: mDNS/DNS-SD, registry/rendezvous, authorized relay.
- TCP is point-to-point and is not a broadcast discovery mechanism.

## Beacon fields

Agent pseudonymous/public identifier, protocol version, endpoint candidates, capability summary, sequence/epoch, nonce, issued-at, TTL and optional signature/proof reference. Keep metadata minimal.

## Lifecycle

Startup announcement → periodic beacon with jitter → peer candidate registration → lease refresh → stale marking on expiry → optional GOODBYE.

## Safety controls

Interface allowlist, scope allowlist, bounded datagram, rate limiting, jitter, deduplication, replay window, TTL, no arbitrary network scan, no automatic trust, and no response amplification.

## Peer Directory status

DISCOVERED_UNVERIFIED, AUTHENTICATING, VERIFIED, REACHABLE, STALE, REVOKED, BLOCKED. Define transitions and expiry semantics.

## Open decisions

Multicast group allocation, IPv4/IPv6 support, beacon signature strategy, rotating identifiers/privacy, clock-skew tolerance and cross-subnet registry adapter.
