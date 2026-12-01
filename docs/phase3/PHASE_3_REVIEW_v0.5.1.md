# Phase 3 — Detailed Design Review and Owner Approval

- Status: **APPROVED BY PROJECT OWNER — 2026-11-30**
- Approved inputs: Phase 1 gate; Phase 2 SAD; ADR-021, ADR-022, ADR-023.
- Owner decisions: ADR-024 APPROVE; ADR-025 APPROVE; Technical Gates APPROVE.
- Formal record: `PHASE_3_OWNER_APPROVAL_2026-11-30.md`.

## Deliverables accepted

1. Detailed protocol profile: framing, envelope, bounds, message kinds and errors.
2. Discovery profile and unverified-candidate semantics.
3. Handshake/session lifecycle state machine and fail-closed transitions.
4. Logical Rust module/API ownership contracts and dependency restrictions.
5. Runtime configuration JSON Schema with secure defaults.
6. Envelope JSON Schema.
7. Threat model refinement and observability/audit constraints.
8. ADR-024 — wire framing, approved.
9. ADR-025 — configuration and fail-closed defaults, approved.
10. Acceptance-test plan for parser, TLS, identity, handshake, session lifecycle and governance.

## Binding decisions

- Four-byte unsigned big-endian length prefix and UTF-8 JSON envelope.
- Maximum body length 1 MiB; JSON nesting depth 32; duplicate keys and trailing values rejected.
- No compression or application-level multiplexing in profile 0.5; ALPN `dact/0.5`.
- Strict versioned local configuration; discovery/listening opt-in; TLS mandatory; default-deny policy.
- Remote Feature Pack installation and untrusted adapter execution remain disabled.
- Secrets are external references, not ordinary configuration literals.

## Mandatory technical gates accepted by owner

TLS dependency selection/pinning, trust-store integration, certificate identity mapping, certificate lifecycle, supported-platform validation, complete payload schemas, and parser/fuzzing strategy are mandatory preconditions for network implementation. Approval accepts these as gates; it does not claim they are already closed.

## Phase 3 exit review

| Criterion | Status |
|---|---|
| Detailed design package | Accepted |
| ADR-024 | Approved |
| ADR-025 | Approved |
| Technical gate policy | Approved |
| TLS dependency/platform evidence | Open — Phase 4 GATE-01/GATE-06 |
| Certificate lifecycle and identity mapping | Open — Phase 4 GATE-02/GATE-03 |
| Payload schemas and parser/fuzzing | Open — Phase 4 GATE-04/GATE-05 |

## Verification caveat

Archive and structural validation do not constitute compilation or runtime validation. No Rust compilation, TLS interoperability, certificate lifecycle, fuzzing, security, load or production-readiness tests are claimed by this approval record.

## Next phase

Phase 4 begins with implementation-readiness and dependency closure. Network implementation is blocked until all mandatory gates have evidence and are explicitly passed.
