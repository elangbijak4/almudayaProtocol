# DACT v0.5.1 — Phase 3 Detailed Design

- Status: **DESIGN CANDIDATE — OWNER REVIEW REQUIRED**
- Date: 2026-11-29
- Baseline: SRS v0.5.1; SAD v0.5.1; ADR-021, ADR-022, ADR-023 (approved 2026-11-29)
- Scope: controlled-LAN PoC; one Rust process per Harness; UDP multicast discovery; TCP/TLS 1.3; one DACT session per authenticated transport connection.

## 1. Normative language and status

The terms MUST, MUST NOT, SHOULD, SHOULD NOT and MAY express requirements within this candidate. This document does not claim protocol standardization, implementation, security certification, or interoperability. Items marked `TBD-GATE` require explicit closure before implementation or release.

## 2. Protocol profile

Profile identifier: `dact/0.5`. The TLS ALPN value is `dact/0.5`. The application protocol is carried only inside an authenticated TLS 1.3 stream. Cleartext TCP fallback is forbidden. TLS 1.2 fallback is forbidden for this profile.

### 2.1 Framing

Each frame is:

| Field | Size | Encoding | Rule |
|---|---:|---|---|
| frame_length | 4 bytes | unsigned big-endian | Number of bytes following this field; MUST be 1..1,048,576 |
| envelope | frame_length | UTF-8 JSON | One JSON object; no trailing bytes or concatenated JSON values |

Maximum envelope: 1 MiB. Maximum nesting depth: 32. Maximum JSON object members: 128. Maximum string length: 262,144 UTF-8 bytes. Implementations MUST reject invalid UTF-8, duplicate object keys, unknown major versions, malformed identifiers, oversized frames, and truncated frames. No unbounded allocation based on peer-provided lengths. No compression in profile 0.5.

### 2.2 Envelope

Required fields: `protocol`, `message_id`, `kind`, `sent_at_unix_ms`, `payload`. `session_id` is required after session establishment and absent for initial HELLO messages. `protocol` MUST equal `dact/0.5`. `message_id` is a UUID string. `sent_at_unix_ms` is an unsigned integer; it is advisory and MUST NOT be used alone for authorization or replay protection. Payload schemas are selected by `kind`.

Kinds in initial profile: `HELLO`, `HELLO_ACK`, `CAPABILITY_OFFER`, `CAPABILITY_ACCEPT`, `POLICY_RESULT`, `SESSION_COMMIT`, `SESSION_READY`, `PING`, `PONG`, `CLOSE`, `CLOSE_ACK`, `ERROR`. No remote feature execution, adapter code transfer, topology mutation, or privileged MCP mutation is defined in this profile.

### 2.3 Error behavior

Errors use stable machine-readable `code`, bounded human-readable `message`, and `retryable` boolean. Do not include credentials, private keys, stack traces, local filesystem paths, or raw sensitive payloads. Unknown optional fields MAY be ignored only where the schema explicitly allows them. Unknown message kinds MUST cause a protocol error and orderly close; no silent downgrade.

## 3. Discovery profile

Discovery is candidate finding only. UDP multicast is enabled only on operator-configured interfaces and multicast group/port. IPv4 broadcast is disabled by default. Beacon payload MUST be <= 1,200 bytes and MUST NOT contain secrets, credentials, authorization claims, or private endpoint data. Fields: protocol profile, ephemeral beacon ID, advertised peer identity reference, endpoint candidates, capability summary digest, issued time, expiry/lease, and optional human label. Beacon authenticity is not assumed. Receiver MUST mark the peer `UNVERIFIED`; discovery MUST NOT create an authenticated peer or session. Rate limit by interface and source; discard expired beacons; cap peer-candidate table.

## 4. Handshake state machine

`DISCOVERED -> CONNECTING -> TLS_AUTHENTICATING -> HELLO_EXCHANGE -> CAPABILITY_EXCHANGE -> POLICY_CHECK -> NEGOTIATING -> COMMITTING -> CHANNEL_SETUP -> READY -> ESTABLISHED`.

Any pre-established state may transition to `ABORTING -> CLOSED`. Established sessions transition `ESTABLISHED -> DRAINING -> CLOSING -> CLOSED`. Unexpected message, timeout, certificate failure, identity mismatch, policy denial, negotiation mismatch, resource exhaustion, or malformed frame MUST fail closed. A session MUST NOT be marked established before mutual authentication (or configured authenticated server identity plus client authorization model), protocol/profile validation, policy approval, and commit confirmation.

Timeouts are bounded and configurable within operator-defined hard maxima. Retries MUST use bounded exponential backoff with jitter and a finite attempt budget. A duplicate `message_id` within the replay window MUST be rejected or idempotently handled according to message kind; side-effecting messages are never blindly replayed.

## 5. Session and role model

One authenticated TCP/TLS connection maps to exactly one DACT session. The Session Manager owns session state and context; network adapter owns socket/TLS resources. A session context contains session ID, authenticated peer identity, local identity, negotiated profile, initiator/responder context, authorization scope, state, timestamps, quotas, and transport handle reference. Requester/provider and sender/receiver roles are transaction/message contextual and do not imply trust or permission. Session close stops admission, drains or cancels in-flight work under policy, exchanges CLOSE/CLOSE_ACK when possible, closes transport, releases ephemeral resources, and records a redacted audit event.

## 6. Rust module/API contracts

The following are logical contracts; concrete Rust signatures may be refined while preserving semantics.

- `dact-core`: opaque IDs, bounded types, shared errors, clock abstraction, policy decision types. No network, TLS, filesystem, or LLM dependency.
- `dact-protocol`: `FrameDecoder`, `FrameEncoder`, `Envelope`, `MessageKind`, payload validation. Pure bounded parsing/serialization; no socket ownership.
- `dact-security`: identity mapping, certificate validation policy, peer authorization inputs. No custom cryptography.
- `dact-network`: async TCP listener/connector and TLS stream adapter. Owns transport I/O; does not decide application authorization.
- `dact-discovery`: configured multicast send/receive, beacon parser, rate limits. Emits unverified candidate observations only.
- `dact-peer-directory`: candidate/verified peer records, leases, bounded observations. Does not convert discovery into trust.
- `dact-handshake`: protocol state machine and timeout orchestration. Calls security and policy interfaces; cannot bypass them.
- `dact-policy`: deterministic authorization decisions; default deny; explicit policy inputs and reason codes.
- `dact-session-manager`: session lifecycle, admission, quotas, close/drain. One session per transport connection in v0.5.
- `dact-harness`: composition root and dependency injection; owns lifecycle coordination.
- `dact-intelligence`: optional advisory proposal interface only. No dependency from protocol, security, policy, network, or session-manager into intelligence.
- `dact-aocs`, `dact-service-runtime`, `dact-ecr`, `dact-jit`: remain constrained by Phase 1 deferrals; no remote pack installation and no untrusted executable adapter loading.

All async operations MUST accept cancellation and bounded deadlines. No module may block an async executor with unbounded CPU or filesystem work. Shared interfaces use typed errors; no stringly-typed security decisions.

## 7. Configuration contract

Configuration is loaded from a local operator-controlled file and/or explicit CLI overrides. Environment variables are limited to documented non-secret operational overrides. Secrets are referenced from OS credential store or protected file paths; they MUST NOT be embedded in ordinary config, logs, examples, or source control. Unknown config keys fail validation in strict mode. Defaults are secure: discovery disabled until interface/group configured; listener disabled unless explicitly enabled; no plaintext mode; no remote pack distribution; no adapter execution.

## 8. Security and threat model refinement

Threat actors: unauthenticated LAN peer, malicious authenticated peer, compromised local process/user, malformed or resource-exhausting peer, spoofed discovery beacon, misconfigured operator, and dependency/supply-chain compromise.

Controls: TLS 1.3 certificate validation; explicit identity-to-certificate mapping; allowlist/trust policy; default-deny authorization; bounded framing/parser; connection and candidate quotas; rate limits; handshake deadlines; no code transfer; no arbitrary adapter execution; redacted audit; dependency pinning and vulnerability review; explicit bind-interface configuration.

Out of scope for baseline: Internet-wide discovery, NAT traversal, anonymity, Byzantine consensus, arbitrary remote code, router/firewall mutation, end-to-end payload semantics for arbitrary services, and formal verification.

## 9. Observability and audit

Structured events include timestamp, local peer reference, remote peer reference where authenticated, session ID where available, state transition, outcome code, duration, and correlation ID. Do not log raw payloads, credentials, private key material, bearer tokens, or full certificates. Metrics include candidate count, active sessions, handshake outcomes/duration, frame rejection counts, quota rejections, transport errors, and close reasons. Cardinality MUST be bounded; peer-controlled strings MUST NOT become unbounded metric labels.

## 10. Acceptance criteria

1. Frame parser rejects zero, oversized, truncated, invalid UTF-8, duplicate-key and malformed JSON frames without panic or unbounded allocation.
2. TLS 1.3 only; ALPN mismatch fails; invalid/expired/untrusted certificate fails.
3. Discovery candidate remains unverified until authenticated handshake and policy approval.
4. Invalid identity mapping and policy denial never produce ESTABLISHED.
5. One TLS connection creates at most one DACT session.
6. Session close drains/cancels according to policy and releases transport/session resources.
7. No protocol/security/policy/data-plane crate depends on intelligence backend.
8. Remote pack installation and untrusted adapter execution remain disabled.
9. Config rejects insecure/unknown values and never accepts inline private keys in ordinary config.
10. Integration tests verify handshake success, denial, timeout, malformed frame, duplicate message, and close behavior.

## 11. TBD gates

- `TBD-GATE-01`: exact TLS implementation crate/version and supported platform matrix.
- `TBD-GATE-02`: certificate provisioning, rotation, revocation and identity mapping operational procedure.
- `TBD-GATE-03`: final beacon group/port and interface selection defaults.
- `TBD-GATE-04`: exact payload schemas for every message kind and compatibility policy.
- `TBD-GATE-05`: parser implementation/library selection and fuzzing corpus.
- `TBD-GATE-06`: persistent peer directory and audit retention policy.

Phase 3 design is not implementation approval. Phase 4 implementation planning should begin only after owner review and closure/explicit acceptance of these gates.
