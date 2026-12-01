# Capability and Session Negotiation Specification

Version: 0.5.1

Both endpoints exchange versioned capability contracts and constraints. Each capability declares ID,
version, required/optional status, dependencies, resource needs and security properties. Negotiation
selects only the intersection compatible with both endpoints and local policy.

Unknown mandatory capability/version, incompatible security profile, malformed schema or unmet resource
constraint causes rejection. Optional features may be omitted only when declared optional. No silent
security downgrade is permitted. AI may propose parameters but deterministic code validates and resolves
conflicts.

Acceptance: matrix tests cover exact match, compatible range, optional omission, missing mandatory
capability, malformed schema, downgrade attempt and resource mismatch.
