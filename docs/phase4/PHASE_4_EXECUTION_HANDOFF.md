# Phase 4 Execution Handoff — AUDIT10 Remediation

Run all commands from the root of this exact AUDIT10 scaffold.

1. Generate a **new** lockfile for the AUDIT10 manifests. Do not copy the AUDIT9 lockfile and do not hand-edit the lockfile:

   ```powershell
   cargo generate-lockfile
   ```

2. Review and commit `Cargo.lock` together with the manifest changes.
3. Verify formatting:

   ```powershell
   cargo fmt --all -- --check
   ```

4. Verify the locked dependency graph and compile all targets:

   ```powershell
   cargo metadata --locked --format-version 1 > $null
   cargo check --workspace --all-targets --locked
   ```

5. Run Clippy and executable tests:

   ```powershell
   cargo clippy --workspace --all-targets --locked -- -D warnings
   cargo test --workspace --locked
   ```

6. Install the audit CLI with a locked installation, then audit the committed lockfile. `cargo audit` does not accept `--locked` as a CLI option:

   ```powershell
   cargo install cargo-audit --locked
   cargo audit --file Cargo.lock
   ```

7. Push the exact commit and retain successful Ubuntu and Windows Actions run URLs/logs as G4-01, G4-02, and G4-06 evidence.
8. If Windows Application Control blocks a test executable, do not disable or bypass policy. Use an approved CI runner or administrator-approved signing/allowlisting.
9. Confirm the test runner reports actual tests executed. Compilation alone is not test execution.

Phase 4 remains open until Windows/Linux CI, dependency audit, PKI behavior tests, and parser fuzzing are evidenced.
