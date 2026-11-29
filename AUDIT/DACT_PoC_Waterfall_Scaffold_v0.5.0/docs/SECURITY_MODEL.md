# Security Model

## Assets

Agent identity, trust roots, session keys, payload confidentiality/integrity, topology manifest, membership state, DTF/CF history, policy, audit log and network availability.

## Trust boundaries

Untrusted network; unverified beacon sender; authenticated peer; authorized peer; optional intelligence provider; MCP server/tool; relay node; local operator; storage.

## Threats

Spoofed beacon, replay, peer-directory poisoning, Sybil identities, malformed/oversized packets, discovery flooding, amplification, endpoint substitution, handshake downgrade, transcript tampering, credential leakage, malicious MCP result, forged network metrics, topology poisoning, quorum manipulation, stale manifest replay, split-brain, relay compromise, partial morphing, rollback failure and resource exhaustion.

## Controls

Mutual authentication; bounded schemas; sequence/epoch/TTL; rate limits; allowlisted discovery scope; secure transport; transcript binding; explicit version negotiation; capability authorization; deterministic policy; signed/versioned manifests; monotonic epochs; staged deployment; rollback; secret-safe logs; dependency audit; least privilege.

## Security invariants

1. Discovery never implies trust.
2. No protected payload before ESTABLISHED.
3. No commit without valid membership/quorum and policy authorization.
4. No topology deployment without graph safety validation.
5. DTF reuse never bypasses fresh authentication.
6. AI output never grants permission.
7. No network mutation outside authorized scope.
8. Failure is fail-closed for security-critical operations.

## Initial threat-model assumptions

Controlled LAN; operator-managed trust roots; small known set of test agents; no hostile administrator; no guarantee against compromised host kernel. These assumptions must be revisited before WAN or adversarial deployment.
