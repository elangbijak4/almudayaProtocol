# Performance and Resource Acceptance Profile

Version: 0.5.1 — initial PoC test profile

The first repeatable profile uses an isolated operator-controlled LAN, 2–10 Harness instances and
at least 20 concurrent sessions per test Harness. Test both N=3/M=5 and N=5/M=2. Record CPU, peak
memory, socket count, queue depth, throughput and p50/p95/p99 latency with machine/runtime versions.

Hard bounds for the initial profile: discovery beacon <=1200 encoded bytes; application queue <=256
items/session; handshake timeout 5 seconds and at most 2 retries; idle session timeout 60 seconds.
These values are configurable test-profile defaults, not universal product guarantees.

Acceptance requires no unbounded queue growth, no configured resource-cap violation, no unauthorized
operation success in the negative suite and reproducible benchmark artifacts. Performance superiority
claims are prohibited absent controlled comparative experiments.
