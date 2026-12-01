# MCP Specification — DACT Tool Boundary

MCP is a control/tool interface, not the payload data plane.

Tool classes:
- Read-only: network state, interface inventory, authorized reachability and metrics.
- Proposal: route/topology analysis and configuration proposal.
- Mutation: disabled in initial PoC; future use requires explicit operator approval, allowlist, least privilege, preconditions, audit and rollback.

All tool inputs use schema validation. All tool outputs are untrusted data. No unrestricted shell tool. Do not let a model directly invoke privileged mutation without deterministic policy authorization.
