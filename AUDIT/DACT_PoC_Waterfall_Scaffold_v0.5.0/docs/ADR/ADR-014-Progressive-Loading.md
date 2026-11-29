# ADR-014: Progressive Operational Knowledge Loading

Status: Proposed for Phase 1 review

Decision: Load OPERASI.md and core indexes first, then capability-specific instructions,
schemas and references only as needed. Avoid loading the full operational tree into model
context. Unload temporary context after task completion while preserving safe state.
