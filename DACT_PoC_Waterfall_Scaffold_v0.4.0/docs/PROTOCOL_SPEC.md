# DACT Protocol Specification — Draft v0.2

Status: non-normative design input; wire format is not frozen.

## Envelope

Every control message should have:
- protocol_id
- protocol_version
- message_type
- sender_agent_id
- recipient/scope (when applicable)
- message_id
- sequence/epoch
- issued_at and expiry/TTL
- correlation_id/session_id where relevant
- bounded payload
- authentication/integrity context supplied by the secure protocol where applicable

Do not assume that a beacon can be authenticated merely by encoding or obscuring its payload.

## Discovery messages

- ANNOUNCE: presence beacon with minimal metadata and endpoint candidates.
- QUERY: optional scoped discovery request.
- RESPONSE: optional response with bounded metadata.
- GOODBYE: best-effort graceful departure.
- No credentials, session keys, private keys or application payload in discovery.

## Handshake messages

- HELLO
- IDENTITY_PROOF / secure-channel authentication
- CAPABILITIES
- INTENT
- PROFILE_PROPOSAL
- ACCEPT / COUNTER / REJECT
- SESSION_COMMIT
- READY
- HEARTBEAT (optional, rate limited)
- CLOSE
- CLOSE_ACK
- ABORT

Exact cryptographic proof messages are delegated to the secure transport implementation; do not invent a new key exchange.

## Topology messages

- TOPOLOGY_PROPOSE
- TOPOLOGY_EVALUATE
- TOPOLOGY_VOTE / AGREE
- TOPOLOGY_COMMIT
- TOPOLOGY_ABORT
- TOPOLOGY_STATUS
- TOPOLOGY_RECONFIGURE
- TOPOLOGY_RETIRE

Topology consensus messages must bind topology ID, version, epoch, manifest hash, membership context and validity interval.

## Limits

All sizes, TTLs, retries, rate limits and timeouts must be explicit configuration with safe defaults. Reject unknown mandatory fields and unsupported critical versions. Preserve forward compatibility only where safe.
