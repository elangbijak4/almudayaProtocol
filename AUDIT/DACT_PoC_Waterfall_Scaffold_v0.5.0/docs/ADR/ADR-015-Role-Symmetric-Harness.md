# ADR-015: Role-Symmetric Agent Harness

- Status: Proposed
- Context: The v0.5 architecture requires each Harness to be capable of initiating and accepting
  sessions, subject to deployment constraints.
- Decision: Use one Harness identity with connector and listener runtime capabilities. Model
  initiator/responder, requester/provider and sender/receiver as distinct contextual roles.
- Consequences: Shared lifecycle and policy; role context per session/transaction; no role-based
  privilege escalation. NAT/firewall reachability remains an operational constraint.
