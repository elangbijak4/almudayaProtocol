# ADR-012: Introduce Agent Operational & Capability System

Status: Proposed for Phase 1 review

Context: Agent Harness must support extensible operational knowledge without embedding all
feature knowledge or workflows into core code or a monolithic prompt.

Decision: Introduce dact-aocs and an operational knowledge tree. AOCS performs registry,
discovery, progressive loading, dependency resolution, workflow coordination and validation.
Execution remains in registered adapters/runtime; governance remains independent.

Consequences: New capability packs can be added with less core coupling, but supply-chain,
versioning, provenance, policy and sandbox requirements become mandatory.
