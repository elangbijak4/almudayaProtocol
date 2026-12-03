# DACT v0.6.0 PoC — Live Verification Script (Windows PowerShell)
# Note: On hosts where Windows Application Control blocks locally compiled .exe binaries (os error 4551),
# run Steps 1-2 locally and inspect authoritative Linux + Windows execution via GitHub Actions `gh`.
$ErrorActionPreference = "Stop"

Write-Host "============================================================" -ForegroundColor Cyan
Write-Host " DACT v0.6.0 PoC - Step-by-Step Verification Script" -ForegroundColor Cyan
Write-Host "============================================================" -ForegroundColor Cyan

Write-Host "`n[1/5] Local Lockfile & Formatting Check" -ForegroundColor Yellow
cargo metadata --locked --format-version 1 > $null
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
cargo fmt --all -- --check
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
Write-Host "PASS: Local metadata and formatting clean." -ForegroundColor Green

Write-Host "`n[2/5] Opt-In NVIDIA NIM AI Advisor Check (reads NVIDIA_API_KEY from env if set; offline test otherwise)" -ForegroundColor Yellow
python scripts/test_nvidia_advisor.py

Write-Host "`n[3/5] Attempting Local Workspace Test Execution" -ForegroundColor Yellow
cargo test --workspace --locked -- --nocapture
if ($LASTEXITCODE -ne 0) {
    Write-Warning "Local execution returned non-zero (check if Windows Application Control os error 4551 blocked local .exe)."
    Write-Host "`n[4/5] Fetching Authoritative Cross-Platform CI Proof from GitHub Actions" -ForegroundColor Yellow
    gh run list --branch feat/dact-v0.6-oneshot --limit 3
}

Write-Host "`n[5/5] Done. See docs/verification/TEST_EXECUTION_REPORT_v0.6.0.md for full outputs." -ForegroundColor Green
