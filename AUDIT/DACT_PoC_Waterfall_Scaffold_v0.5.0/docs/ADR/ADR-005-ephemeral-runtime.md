# ADR-005: Ephemeral Runtime Strategy

Status: Proposed

## Context
DACT explores JIT communication composition and temporary execution.

## Decision
Start with composition of tested profiles. Add sandboxed module loading only after threat model and validation pipeline are approved.

## Consequences
Safer PoC scope; arbitrary native code generation is explicitly deferred.
