# Agent-to-Agent Handshake & Session Lifecycle

## Required states

DISCOVERED, HELLO_SENT, HELLO_RECEIVED, AUTHENTICATING, CAPABILITY_EXCHANGE, POLICY_CHECK, NEGOTIATING, COMMITTING, CHANNEL_SETUP, READY, ESTABLISHED, CLOSING, CLOSED, ABORTED.

## OPEN

1. Initiator selects unverified peer candidate.
2. Exchange HELLO with version, nonce, bounded capabilities and correlation identifier.
3. Authenticate peer using established secure transport identity.
4. Bind handshake transcript to peer identities and nonces.
5. Exchange capabilities and communication intent.
6. Run deterministic policy checks on both endpoints.
7. Negotiate mutually supported profile.
8. Commit session parameters and transcript hash.
9. Establish secure unicast channel.
10. Both sides send READY; only then ESTABLISHED.

## ACTIVE

Monitor liveness and resource limits. Re-negotiation is explicit and authenticated. No LLM on packet fast path.

## CLOSE

CLOSE → stop new transfers → drain/cancel according to policy → CLOSE_ACK → close transport → cleanup ephemeral state → archive safe fingerprint.

## ABORT

Any authentication, transcript, version, policy, timeout or resource failure before establishment leads to ABORTED and cleanup. Fail closed; no silent downgrade.

## Security

Prefer TLS 1.3/mTLS or QUIC/TLS 1.3 adapter. Exact identity provisioning, trust roots, revocation and resumption policy remain Phase 3 design decisions.
