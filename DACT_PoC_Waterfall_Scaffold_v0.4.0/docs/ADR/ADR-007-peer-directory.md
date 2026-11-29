# ADR-007: Agent Peer Directory

Status: Proposed  
Decision: Maintain a DACT application-level Peer Directory distinct from OS routing tables.

Rationale: DACT needs identity, lease, trust, capability and topology membership state, not merely IP next-hop entries.

Consequences: Peer records are endpoint candidates and lifecycle state; OS routing remains outside initial PoC.
