# ADR-013: Separate Knowledge, Execution and Governance

Status: Proposed for Phase 1 review

Decision: Markdown and manifests describe capability behavior; runtime adapters execute;
policy and authorization independently determine what is allowed. No document or model output
may grant itself permissions. This separation is a non-negotiable safety boundary.
