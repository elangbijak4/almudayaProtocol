# ADR-004: Control Plane / Data Plane Separation

Status: Proposed

## Context
LLM inference and tool orchestration introduce latency and nondeterminism.

## Decision
Use agentic reasoning for planning and negotiation; use validated native runtime for payload transfer.

## Consequences
Requires explicit session/profile contracts and safe transition from control to data plane.
