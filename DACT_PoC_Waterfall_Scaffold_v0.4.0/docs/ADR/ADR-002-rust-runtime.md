# ADR-002: Rust Runtime

Status: Proposed

## Context
DACT requires a lightweight asynchronous runtime and controlled systems integration.

## Decision
Use stable Rust for the core and data-plane runtime.

## Consequences
Strong type and memory-safety benefits; dependency and platform compatibility must be verified.
