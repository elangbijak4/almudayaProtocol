# Phase 3 Acceptance Test Plan

## Protocol parser
- Accept valid minimum and maximum permitted frames.
- Reject zero length, >1 MiB, truncated prefix/body, invalid UTF-8, duplicate JSON keys, trailing JSON value, nesting >32, excessive members and invalid UUIDs.
- Fuzz decoder with arbitrary byte streams; invariant: no panic, no unbounded allocation, bounded execution.

## TLS and identity
- Accept valid TLS 1.3 and correct ALPN only.
- Reject TLS 1.2, plaintext, ALPN mismatch, expired certificate, untrusted issuer, identity/certificate mismatch and revoked identity where revocation is configured.

## Handshake and policy
- Happy-path reaches ESTABLISHED only after policy allow and SESSION_READY.
- Policy deny, unsupported profile, timeout, malformed message and duplicate side-effecting message never reach ESTABLISHED.
- Discovery-only peer remains UNVERIFIED.

## Session lifecycle
- One transport connection creates at most one session.
- Session quotas enforce admission control.
- CLOSE drains/cancels work and frees transport/session resources.
- Abrupt transport loss transitions to CLOSED with bounded cleanup.

## Governance boundaries
- No remote pack install endpoint or code transfer in v0.5.
- No untrusted adapter execution.
- No protocol/security/policy/data-plane dependency on intelligence crate.
- No sensitive material in logs or audit records.

## Execution status
Plan only. Tests have not been executed; Cargo/rustc are unavailable in the current work environment.
