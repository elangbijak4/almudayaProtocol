# DACT Parser Hardening and Fuzz Strategy v0.5.1

Status: design and test specification. No parser implementation or fuzz run is claimed.

## Processing pipeline
1. Read exactly 4 prefix bytes into a fixed-size buffer.
2. Decode unsigned big-endian length; reject 0 or > 1 MiB before allocation.
3. Read exactly the declared number of bytes with an I/O deadline and cancellation support.
4. Validate UTF-8.
5. Parse exactly one JSON value with depth limit 32, duplicate-key rejection, and trailing-value rejection.
6. Validate envelope schema and message-specific payload schema.
7. Validate state-machine legality before dispatch.
8. Apply policy; never dispatch based only on syntactic validity.

## Required parser properties
- No unbounded allocation based on peer input.
- No lossy UTF-8 replacement.
- Duplicate keys are rejected, not last-key-wins.
- No permissive coercion (string-to-number, number-to-string, etc.).
- Unknown fields rejected at every contract boundary unless explicitly marked extensible in a future version.
- Parse errors close the session; error responses are rate-limited and do not echo attacker-controlled payloads.
- Per-connection byte, time, and error budgets are enforced.

## Adversarial test classes
- Length prefix: 0, 1, 1 MiB, 1 MiB+1, 0xffffffff, partial prefix, truncated body.
- UTF-8: invalid continuation, overlong encodings, truncated multibyte sequence, embedded NUL.
- JSON: duplicate keys, trailing second value, excessive depth, huge string, huge array, invalid escapes, malformed numbers, NaN/Infinity.
- Envelope: missing required field, unknown field, wrong protocol, unknown message type, malformed UUID, invalid timestamp.
- State machine: out-of-order message, duplicate commit, CLOSE before READY, replayed message id/nonce.
- Resource exhaustion: slowloris body, repeated malformed frames, many concurrent unauthenticated peers.

## Fuzzing plan
- Use cargo-fuzz/libFuzzer for length-prefix decoder, strict JSON parser adapter, envelope validator, and state-machine event reducer.
- Seed corpus with valid messages for every message type and boundary-invalid examples.
- Run deterministic regression corpus on every CI build; scheduled fuzz jobs run separately with bounded time.
- Preserve every crash as a minimized regression test.
- Acceptance: no panic, memory-safety issue, unbounded allocation, or hang under configured timeout; all malformed inputs fail closed.

## Implementation selection gate
Choose a JSON parser only after verifying documented support for duplicate-key detection, depth limits, single-value parsing, and bounded input. If the selected parser cannot enforce these properties directly, add a reviewed validation layer; do not silently accept weaker semantics.
