# Dynamic Agentic Topology Specification

## Graph model

G=(V,E,A). V: agent/relay nodes. E: authorized logical overlay links. A: node/edge attributes and policy metadata.

## Manifest

topology_id, schema_version, topology_version, epoch, membership, node_roles, allowed_edges, path_constraints, transport/security adapter references, policy_ref, intent_class, resource limits, validity interval, provenance, approval evidence and manifest_hash.

## Topology classes

Direct mesh, hub-and-spoke, hierarchical/clustered, multi-hop relay, multipath/redundant, secure tunnel overlay. Names describe shapes/behaviors, not inherited security guarantees.

## Validation

Check authenticated membership, allowed edge policy, reachability constraints, no prohibited path, version compatibility, resource bounds, relay trust, expiry and manifest integrity.

## Consensus separation

Topology agreement ≠ trust validation ≠ topology authorization ≠ safety validation. All gates must pass before deployment.

## Epoch and history

Monotonic epoch/term per topology lineage. Reject stale commit/replay. Record supersedes/derived-from links. Define partition and split-brain behavior before production.

## Baseline

Overlay only. Physical routing, firewall and router mutation excluded from initial PoC.
