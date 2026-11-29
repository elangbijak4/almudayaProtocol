# Test Strategy

See `docs/TEST_PLAN.md`. Tests must be reproducible and evidence-backed. Use isolated network namespaces/VMs or a dedicated LAN. Never test discovery floods, scanning, routing mutation or relay behavior on networks without explicit authorization.

Every test report records:
- test ID and requirement IDs;
- platform/toolchain/configuration;
- setup and exact command;
- expected and observed results;
- logs/metrics artifact reference;
- pass/fail and defect link.
