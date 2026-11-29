# ADR-003: Pluggable Intelligence Backend

Status: Proposed

## Context
DACT must not be coupled to a model vendor or require an LLM for basic communication.

## Decision
Define a provider-neutral IntelligenceBackend contract with cloud, router, local, multimodal, rule and hybrid adapters.

## Consequences
Adapter contracts and capability declarations require versioning; provider-specific features must not leak into core.
