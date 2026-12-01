# Intelligence Backend Contract

Version: 0.5.1

A backend declares backend ID/version, modality, capabilities, context limits, health, privacy/data
handling class and invocation interface. Backend replacement must not alter Harness identity, policy,
active session authorization or valid history. Backend responses are untrusted advisory outputs and
must be schema-validated. A backend cannot grant permissions or invoke privileged actions directly.

Acceptance: deterministic/rule backend operates with network inference unavailable; contract tests cover
health failure, malformed response, timeout, fallback and backend replacement.
