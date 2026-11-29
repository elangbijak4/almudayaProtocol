# Phase 3 — Detailed Design

## Objective
Define wire schemas, Rust interfaces, state machines, persistence, consensus semantics, policy and test fixtures before implementation.

## Activities
- Specify beacon and control-message envelope.
- Specify peer state and lease transitions.
- Specify handshake states, transcript binding, timeout and abort.
- Select secure transport adapter and identity model.
- Define canonical topology manifest serialization.
- Define consensus membership, quorum, epoch, idempotency, partition and recovery semantics.
- Define deterministic TSE hard constraints and scoring.
- Define DTF schema, lineage and reconstruction validation.
- Define TMR staged transitions and rollback contract.
- Define storage migration, audit event schema and observability.
- Conduct design-level threat review.

## Deliverables
Approved TDD, Protocol/Discovery/Handshake/Topology specs, schemas, interface contracts, state-machine diagrams, persistence schema, test plan and ADRs.

## Exit gate
All interfaces and failure semantics are testable; security design review is complete; owner approves.
