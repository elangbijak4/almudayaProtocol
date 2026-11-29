# Core Agent Operations

- Maintain stable agent identity and explicit lifecycle state.
- Use an event-driven loop; do not poll with continuous LLM inference.
- Keep listeners, timers, discovery beacons and payload transfer asynchronous.
- Route control events to the event dispatcher.
- Apply bounded queues, cancellation, timeout, backpressure and idempotency.
- Continue deterministic operations when intelligence backends are unavailable.
