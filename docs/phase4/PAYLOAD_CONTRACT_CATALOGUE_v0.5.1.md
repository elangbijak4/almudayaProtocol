# DACT v0.5.1 Payload Contract Catalogue — Candidate

Status: Phase 4 design artifact; not yet frozen as implementation contract.

## Common rules
- The 4-byte unsigned big-endian prefix counts UTF-8 JSON body bytes only; it excludes the prefix itself.
- Body length MUST be 1..1,048,576 bytes. Zero-length and oversized frames are rejected before allocation.
- Exactly one JSON value is allowed. Trailing non-whitespace bytes, duplicate object keys, invalid UTF-8, non-finite numbers, and nesting deeper than 32 are rejected.
- Unknown envelope fields and unknown message types are rejected. Payload validation is message-type-specific and versioned.
- `message_id` is a UUID. `correlation_id` is optional and references a prior request.
- Timestamps are RFC 3339 UTC (`Z`) and are informational; they MUST NOT be used alone for authorization or replay prevention.
- No compression, fragmentation, multiplexing, or implicit streaming in this profile.

## Message payload requirements
| Message type | Required payload members | Notes |
|---|---|---|
| HELLO | `agent_id`, `protocol_versions`, `nonce`, `capabilities` | Unauthenticated discovery claim; identity is not trusted yet.
| HELLO_ACK | `agent_id`, `protocol_version`, `nonce`, `peer_nonce` | Sent only within TLS session.
| AUTH_RESULT | `result`, `reason_code` | TLS peer authentication precedes application authorization.
| CAPABILITY_OFFER | `capability_refs` | References only; no executable content transfer.
| CAPABILITY_ACCEPT | `accepted_refs`, `rejected_refs` | Acceptance is not authorization to execute.
| POLICY_RESULT | `decision`, `policy_ref` | `decision` is `allow` or `deny`.
| NEGOTIATION_COMMIT | `session_id`, `profile_ref` | Commit only after validation and policy checks.
| SESSION_READY | `session_id`, `profile_ref` | Confirms application session state.
| ERROR | `code`, `retryable` | No secrets or sensitive parser details in peer-visible text.
| CLOSE | `session_id`, `reason_code` | Stops new application work.
| CLOSE_ACK | `session_id` | Acknowledges close.

## Bounds
- `agent_id`: canonical `urn:dact:agent:<UUID>`, maximum 64 UTF-8 bytes.
- `nonce`: 32 random bytes encoded base64url without padding.
- `protocol_versions`: 1..8 entries; duplicates rejected.
- `capabilities` / reference arrays: maximum 128 entries each; each reference maximum 256 bytes.
- `reason_code` and `code`: stable enumerations, maximum 64 ASCII characters.
- Nested payload depth shares the global maximum of 32.

## Security semantics
- HELLO fields are untrusted until bound to the authenticated TLS certificate identity.
- `agent_id` MUST exactly match the certificate URI SAN identity after canonical parsing.
- Peer-provided capability metadata never grants permissions. Authorization remains local policy-controlled.
- Nonce uniqueness and handshake state are checked by the handshake state machine; timestamp alone is insufficient.
- Payload schemas are selected from the negotiated protocol version, never from a peer-supplied arbitrary schema URI.
