# Topology Morphing Runtime (TMR) Specification

## Purpose

Transition an active DACT overlay from source manifest to an approved target manifest.

## Lifecycle

PREPARE → VALIDATE → STAGE → ACTIVATE → VERIFY → COMMIT → RETIRE_OLD. On failure: ABORT → ROLLBACK → VERIFY_ROLLBACK.

## Requirements

- Precondition checks and explicit authorization.
- Bounded operations, timeout and cancellation.
- Make-before-break where feasible.
- Health checks and connectivity validation.
- Idempotent actions or compensating rollback.
- Audit events for each transition.
- No physical route/firewall mutation in baseline.
- No arbitrary peer-supplied code execution.
- Partial deployment and recovery semantics specified.

## Safety invariant

Never remove the last authorized management/control path unless an approved recovery path is verified.
