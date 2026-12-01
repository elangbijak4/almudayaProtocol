# ADR-006: LAN Discovery Transport

Status: Proposed  
Decision: Prefer configured UDP multicast for initial LAN discovery; allow IPv4 broadcast as an optional adapter. TCP payload inspection is rejected as a discovery mechanism.

Rationale: TCP is point-to-point. Multicast/broadcast have explicit network scope and do not imply peer trust.

Consequences: Discovery port/interface/group are configurable; cross-subnet discovery requires an explicit registry/relay adapter. Beacon security and rate limits are mandatory.
