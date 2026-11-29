# Many-to-Many Session Specification

## Objective
Support multiple concurrent inbound and outbound sessions per Harness. For a Harness A,
`S_in = N` accepted sessions and `S_out = M` initiated sessions; N and M are independent,
bounded by policy, resource quotas and transport capabilities.

## Session context
Every session has its own peer identity, negotiated profile, role context, authorization
scope, lifecycle state, resource budget, timers, cancellation token and observability context.

## Required runtime responsibilities
- Session Manager: create, track, close and recover sessions.
- Connection Pool Manager: reuse eligible transport connections without conflating sessions.
- Admission Control: enforce configured inbound/outbound limits.
- Backpressure: bounded queues, overload signaling and producer throttling.
- Isolation: no cross-session access to credentials, payload state or authorization context.
- Scheduler: fairness, priority, cancellation and bounded work execution.
- Multiplexing: optional and transport-specific; never assume every transport has identical
  ordering, reliability or multiplexing semantics.

## Failure and overload behavior
Reject, defer, rate-limit or shed work when quotas are reached. Define timeouts, retries,
duplicate handling, graceful drain, peer churn and resource reclamation.

## Acceptance criteria
- Configurable inbound and outbound concurrency limits.
- N and M can differ.
- Per-session cancellation and close do not corrupt other sessions.
- Load tests cover saturation, churn, partial failure and recovery.
- No unbounded queues or unbounded peer-controlled resource allocation.
