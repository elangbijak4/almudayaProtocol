# ADR-016: Many-to-Many Session Management

- Status: Proposed
- Context: A Harness must support N inbound and M outbound peer sessions independently.
- Decision: Introduce a dedicated session-manager boundary with per-session context, admission
  control, quotas, backpressure, cancellation, and isolation.
- Consequences: Resource limits are mandatory; multiplexing remains transport-specific.
