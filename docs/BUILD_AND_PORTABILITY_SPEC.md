# Build and Portability Specification

Version: 0.5.1

The initial PoC release declares an explicit Rust toolchain and OS target matrix. No Windows/Linux
portability claim is made until each declared target builds and passes the relevant test suite.
Platform-specific secret storage, process isolation, sockets and shutdown behavior must be documented.

Acceptance: reproducible build metadata and CI build/test evidence for every declared target.
