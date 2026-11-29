# ADR-008: Deterministic Handshake Lifecycle

Status: Proposed  
Decision: Use explicit state machine and secure transport adapter; establish session only after mutual validation and READY from both endpoints.

Rationale: Prevent unauthenticated payload transfer and ambiguous half-open sessions.

Consequences: Timeouts, transcript binding, fail-closed abort and cleanup are required.
