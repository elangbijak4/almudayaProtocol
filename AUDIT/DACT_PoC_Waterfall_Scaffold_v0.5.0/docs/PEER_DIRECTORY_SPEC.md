# Agent Peer Directory Specification

## Purpose

Maintain a local directory of discovered and authenticated DACT peers. This is not the kernel IP routing table.

## Record fields

agent_id, identity_fingerprint, endpoint_candidates, transport_capabilities, protocol_versions, first_seen, last_seen, lease_expiry, sequence, discovery_source, trust_state, reachability_state, observed_metrics, capability_summary, active_sessions and topology memberships.

## Rules

- Beacon creates unverified candidate only.
- Endpoint address is mutable and is not identity.
- Peer record expires by lease policy.
- Authenticated identity can be revoked.
- Metrics are observations with timestamp/provenance, not unquestionable facts.
- Do not store secrets or sensitive payloads.
- Directory poisoning and duplicate identity handling must be tested.
