# ADR-024 — DACT v0.5 Wire Framing

- Status: **APPROVED BY PROJECT OWNER — 2026-11-30**
- Date: 2026-11-29

## Context
DACT needs deterministic framing over the approved TCP/TLS stream. The initial PoC prioritizes bounded parsing, inspectability and ease of test over compactness.

## Decision
Use a 4-byte unsigned big-endian length prefix followed by one UTF-8 JSON envelope. Maximum body length is 1 MiB. JSON nesting depth is 32; duplicate keys and trailing values are rejected. No compression or multiplexing in profile 0.5. ALPN is `dact/0.5`.

## Consequences
Simple implementation and diagnostics, at the cost of JSON parsing overhead and larger messages. Future binary encoding requires a new negotiated profile/version; no silent encoding switch. Length and parser limits are mandatory security controls.

## Rejected alternatives
Unframed JSON (ambiguous stream boundaries); newline-delimited JSON (escaping and framing ambiguity); custom binary schema (more implementation burden before requirements stabilize).


## Approval record
Approved by the project owner on 2026-11-30. This decision is binding for the DACT v0.5.1 baseline. Any incompatible change requires a superseding ADR.
