# Peer Discovery Capability

## Purpose
Discover candidate peers using configured UDP multicast, optional constrained IPv4 broadcast,
or a trusted service registry.

## Workflow
1. Emit/receive signed or integrity-protected discovery metadata where configured.
2. Treat every beacon as an unverified candidate.
3. Validate schema, freshness, nonce/lease and replay protections.
4. Add candidate to Agent Peer Directory with untrusted status.
5. Initiate authenticated unicast handshake before trusted session use.

## Constraints
TCP is not a broadcast mechanism. Discovery does not authenticate a peer and does not
create an operating-system routing-table entry.
