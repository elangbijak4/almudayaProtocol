# Session Lifecycle Specification

Version: 0.5.1

Session lifecycle:
`NEW -> CONNECTING -> AUTHENTICATING -> NEGOTIATING -> POLICY_CHECK -> PREPARING
-> READY -> ESTABLISHED -> DRAINING -> CLOSING -> CLOSED`.
Failure paths enter `ABORTED` or `FAILED` and perform bounded cleanup.

No application payload is admitted before ESTABLISHED. Each session owns peer identity reference,
negotiated profile, role context, authorization scope, resource budget, timers, cancellation token and
observability context. Close/abort must not corrupt other sessions.

Acceptance: tests cover valid and invalid transitions, timeout, duplicate close, cancellation, peer
loss, restart recovery and resource cleanup.
