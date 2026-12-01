# Event-Driven Runtime Specification

Event sources include user input, stream lifecycle, discovery, peer/session state, network
observations, timers and administrative actions. Dispatch events to deterministic handlers.
Use bounded queues, backpressure, cancellation, timeouts, retries and idempotency keys.

LLM inference is an optional high-level operation, never a per-packet requirement. Payload data
plane processing must remain independent of AOCS model calls.
