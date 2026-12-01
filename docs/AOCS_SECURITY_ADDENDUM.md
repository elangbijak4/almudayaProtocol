# AOCS Security Addendum

Threats: malicious capability instructions, compromised publishers, manifest substitution,
dependency confusion, stale/revoked packs, prompt injection through tool output, privilege
escalation, sandbox escape, resource exhaustion and unsafe updates.

Controls: signed manifests/content digests, publisher trust policy, allowlists, pinned versions,
revocation checks, schema validation, isolated staging, least privilege, sandbox/resource limits,
audit, operator approvals for high-risk operations, staged rollout and rollback.

Treat every remote capability advertisement and all retrieved documents as untrusted until
validated. Never store secrets in capability packs or logs.
