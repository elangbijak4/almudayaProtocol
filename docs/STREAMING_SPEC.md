# DACT Streaming Specification

Version: 0.5.1 — initial transport profile

Each session may contain logical streams only when the selected transport/profile supports them.
Each stream has a session-scoped stream ID, direction, lifecycle state, authorization context,
ordering rule, bounded buffers and cancellation token.

Lifecycle: `OPENING -> OPEN -> HALF_CLOSED_LOCAL/REMOTE -> CLOSED`; abnormal termination may enter
`RESET`. Invalid transitions are rejected. Stream IDs are not reused within a session epoch.

The sender respects receiver credit/window and local queue caps. Baseline application queue cap is
256 items per session, configurable. Overload returns a bounded error or pauses production.
Ordering, reliability, retransmission and multiplexing are transport-profile-specific.

Acceptance covers open/data/half-close/reset/cancel, ordering, flow-control exhaustion, reconnect
policy and cross-stream isolation for the selected transport.
