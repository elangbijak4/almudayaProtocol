# Authenticated Handshake Capability

## Workflow
DISCOVERED -> HELLO -> AUTHENTICATING -> CAPABILITY_EXCHANGE -> POLICY_CHECK
-> NEGOTIATING -> COMMITTING -> CHANNEL_SETUP -> READY -> ESTABLISHED.

Use established secure protocols such as TLS 1.3/mTLS or QUIC/TLS 1.3.
Bind negotiation transcript to authenticated session. Validate peer identity, freshness,
capability compatibility and policy before committing session parameters.

Failure transitions to ABORTED and cleans up provisional state. A topology or communication
fingerprint is a reuse hint, never an authentication credential.
