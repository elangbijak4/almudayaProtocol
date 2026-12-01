# Service Identity and Endpoint Specification

Version: 0.5.1

A service instance is identified independently from its owning Harness and peer identity. The minimum
record includes service ID, owner Harness ID, Feature Pack ID/version/digest, adapter ID/version/digest,
service contract/version, endpoint candidate(s), exposure policy, lifecycle state and provenance.

Endpoint advertisement is a claim, not proof of reachability or authorization. A peer must authenticate
the owning Harness and receive service-level authorization before invoking the service. Endpoint
binding is restricted to configured interfaces/ports and operator-approved exposure policy.

Service contract negotiation declares major/minor version and required/optional capabilities. Unknown
major versions or missing required capabilities fail closed. Duplicate active service IDs and endpoint
collisions are rejected.

Acceptance covers duplicate IDs, unauthorized exposure, stale advertisement, incompatible contracts
and owner identity mismatch.
