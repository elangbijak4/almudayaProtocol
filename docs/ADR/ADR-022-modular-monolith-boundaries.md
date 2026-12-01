# ADR-022: Modular Monolith and Crate Ownership

- Status: **Proposed for Phase 2 owner approval**
- Date: 2026-11-29

## Context
The PoC needs explicit module boundaries without prematurely introducing distributed deployment,
network service discovery between internal subsystems, or microservice operational overhead.

## Decision
Use one Rust process per Agent Harness with asynchronous subsystems and modular Cargo crates.
`dact-harness` is the composition root. CLI and daemon are outer entrypoints. Domain crates do not
depend on entrypoints or concrete platform adapters. `dact-core` remains the lowest-level shared
contract crate. No cyclic crate dependencies are allowed.

## Consequences
- Local calls and typed interfaces between subsystems.
- Single-process lifecycle and observability for the first PoC.
- Crate boundaries support test isolation and future extraction if evidence warrants it.
- Failure isolation between crates is logical, not OS-process isolation.
- Adapter execution isolation must not be inferred from modular crate separation.

## Revisit when
Independent scaling, deployment, fault isolation or trust boundaries require process/service extraction.
