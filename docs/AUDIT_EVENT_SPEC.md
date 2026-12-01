# Audit Event Specification

Version: 0.5.1

Each security-relevant event records event ID/schema version, timestamp, actor identity, action,
target resource identity/version/digest, session/correlation reference, policy decision/reference,
scope, outcome and reason code. Events must distinguish proposal, approval, execution and verification.

Secrets and private payloads are prohibited. Credentials, private/session keys, access tokens and
sensitive payload content are represented only by non-secret references where necessary. Access to
audit records is policy-controlled. Retention and deletion periods are operator-configured and must
be documented for each deployment.

Acceptance includes schema validation, correlation tests, canary-secret scans, access-denial tests and
retention/deletion behavior tests.
