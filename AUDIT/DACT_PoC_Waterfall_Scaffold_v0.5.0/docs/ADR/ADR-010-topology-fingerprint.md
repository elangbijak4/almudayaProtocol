# ADR-010: Dynamic Topology Fingerprint

Status: Proposed  
Decision: DTF stores versioned manifest references, provenance and validation evidence; never secrets or payloads.

Rationale: Enable audited reconstruction without turning historical configuration into a credential.

Consequences: Reuse requires fresh identity, compatibility, policy and safety validation.
