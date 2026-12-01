# Operations Specification

Version: 0.5.1

CLI/daemon configuration is schema-validated. Safe defaults disable privileged mutation, remote pack
installation and unapproved listener exposure. Startup checks configuration, trust roots, resource caps
and required runtime dependencies. Shutdown drains sessions within configured timeout and records a
secret-safe audit event.

Acceptance: invalid configuration fails before network exposure; startup/shutdown, restart and safe
default tests pass.
