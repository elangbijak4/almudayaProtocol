# ADR-001: Modular Monolith

Status: Proposed

## Context
PoC needs clear subsystem boundaries without distributed deployment overhead.

## Decision
Use a Rust workspace with independently testable crates in one deployable modular monolith.

## Consequences
Simpler development and testing; crate boundaries must be enforced. Microservices are deferred.
