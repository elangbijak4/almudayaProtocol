# Topology Selection Engine (TSE) Specification

## Inputs

User/application intent, data criticality, confidentiality/integrity/availability/privacy requirements, peer trust, observed network metrics, capabilities, resource budgets and operator policy.

## Selection model

First filter hard constraints. Only then score eligible candidates across latency, throughput, resilience, cost, privacy, complexity and availability. A candidate that violates a mandatory security policy must never win due to a high aggregate score.

## AI boundary

Intelligence backend may summarize evidence and propose candidates. Deterministic policy and validators enforce requirements. Model output cannot authorize, weaken policy, or invent capabilities.

## Explainability

Record selected candidate, rejected candidates, constraint failures, evidence timestamps and trade-offs. Do not present a topology as “secure” without a defined threat model and validation evidence.
