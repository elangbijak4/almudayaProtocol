# Firewall Capability — Proposal-Only Baseline

1. Observe firewall state through read-only authorized tools.
2. Explain the intended rule and its scope, direction, ports, protocol and expiry.
3. Produce a proposed diff and assess lockout/availability risks.
4. Require explicit operator authorization before any mutation.
5. If a future adapter applies changes, use staged/transactional application, audit and rollback.
The baseline PoC MUST NOT autonomously alter host or perimeter firewall rules.
