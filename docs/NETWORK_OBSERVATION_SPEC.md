# Network Observation and Evidence Specification

Version: 0.5.1

Every network observation includes metric name/value/unit, source identity, measurement method,
timestamp, sampling window, confidence/quality and staleness limit. Measured, inferred and peer-advertised
values are distinguished. Peer-advertised metrics are untrusted and cannot independently satisfy hard
security constraints.

Stale, missing, forged or implausible metrics are excluded or downgraded to advisory evidence.
Topology selection filters hard constraints before scoring.

Acceptance: tests inject stale, forged, missing and out-of-range observations and verify safe exclusion.
