# DACT Protocol Envelope Specification

Version: 0.5.1 — baseline wire-contract requirements

## Envelope
The initial application envelope contains `magic`, `major_version`, `minor_version`, `message_type`,
`flags`, `message_id`, `correlation_id`, `session_id`, optional `stream_id`, `payload_length` and
payload bytes. Exact binary encoding, byte order and field widths must be frozen in a versioned schema
and ADR before implementation. Parsers must validate lengths before allocation.

## Version behavior
Unknown major versions and unknown critical message types are rejected. Unknown optional extensions may
be ignored only when explicitly registered as safe to ignore. Negotiation must not silently downgrade
mandatory security requirements.

## Message classes
Control messages include handshake, negotiation, session lifecycle and topology coordination.
Data messages carry application payload. Control and data handling have separate admission/resource
budgets. No model inference occurs in parser or payload fast path.

## Acceptance
Golden fixtures cover each message class and version. Fuzzing covers truncated, oversized, malformed
and contradictory fields. Negative fixtures fail closed without panic or unbounded allocation.
