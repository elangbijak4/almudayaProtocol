# ADR-009: Topology Consensus and Authorization Separation

Status: Proposed  
Decision: Keep topology agreement, trust validation, authorization and graph safety validation as distinct gates.

Rationale: Consensus does not prove truth, trustworthiness or permission to mutate network infrastructure.

Consequences: Consensus algorithm and fault assumptions must be selected explicitly. No BFT claim without reviewed design.
