# Phase 2 — System Architecture

## Objective
Approve component boundaries, dependency direction, planes, trust boundaries, deployment topology and failure domains.

## Activities
- Finalize modular-monolith architecture and crate ownership.
- Define control/data-plane interfaces.
- Define discovery adapters and Peer Directory lifecycle.
- Define handshake/security transport boundary.
- Define topology graph/manifest model.
- Separate TCE, TSE, DTF and TMR responsibilities.
- Define overlay-only deployment and future privileged adapter boundary.
- Review all architecture risks and ADRs.

## Deliverables
Approved SAD, component diagrams, deployment diagram, data-flow/trust-boundary diagrams, crate dependency graph, updated ADRs and Phase 2 report.

## Exit gate
No unresolved critical architecture ambiguity; dependency graph is acyclic; security boundaries are explicit; owner approves.
