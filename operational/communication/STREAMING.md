# Streaming Capability

Separate control events from payload frames. Use bounded buffers, backpressure, cancellation,
timeouts, integrity checks and explicit stream lifecycle events. Payload chunks are processed
by deterministic data-plane code; invoke an LLM only for higher-level interpretation or
decision support when required. Define ordering, retry and idempotency semantics per stream.
