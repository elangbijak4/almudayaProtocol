#!/usr/bin/env bash
# DACT v0.6.0 PoC — Live Step-by-Step Verification Demo (Linux / WSL / macOS / Codespaces)
set -euo pipefail

echo "============================================================"
echo " DACT v0.6.0 PoC — Full End-to-End Verification Walkthrough"
echo " Invariant: The Agent is the Harness, not the Model"
echo "============================================================"

echo ""
echo "[1/6] Workspace Metadata & Formatting"
cargo metadata --locked --format-version 1 > /dev/null
cargo fmt --all -- --check
echo "PASS: Cargo.lock and formatting verified."

echo ""
echo "[2/6] Strict Clippy Lint Check (-D warnings)"
cargo clippy --workspace --all-targets --locked -- -D warnings

echo ""
echo "[3/6] CLI Checks (status, envelope positive/negative, manifest positive/negative)"
cargo run -p dact-cli --locked -- status

VALID_PING='{"protocol_version":"0.5","message_id":"11111111-1111-4111-8111-111111111111","message_type":"PING","sent_at_unix_ms":1,"session_id":null,"payload":{}}'
cargo run -p dact-cli --locked -- validate-envelope "$VALID_PING"

DUP_PING='{"protocol_version":"0.5","protocol_version":"0.5","message_id":"11111111-1111-4111-8111-111111111111","message_type":"PING","sent_at_unix_ms":1,"session_id":null,"payload":{}}'
if cargo run -p dact-cli --locked -- validate-envelope "$DUP_PING"; then
  echo "ERROR: Duplicate JSON key should have been rejected"
  exit 1
fi
echo "PASS: Duplicate JSON key rejected."

MANIFEST=$(cargo run -q -p dact-cli --locked -- demo-manifest)
echo "Generated canonical manifest: $MANIFEST"
cargo run -p dact-cli --locked -- validate-manifest "$MANIFEST"

TAMPERED="${MANIFEST/\"epoch\":1/\"epoch\":99}"
if cargo run -p dact-cli --locked -- validate-manifest "$TAMPERED"; then
  echo "ERROR: Tampered manifest should have been rejected"
  exit 1
fi
echo "PASS: Tampered manifest hash rejected."

echo ""
echo "[4/6] Unit, Wire-Codec, Consensus & mTLS 1.3 Negative Security Tests"
cargo test -p dact-core -p dact-protocol -p dact-policy -p dact-topology-model -p dact-topology-consensus -p dact-topology-runtime -p dact-intelligence-rule -p dact-peer-directory -p dact-handshake -p dact-session-manager -p dact-network -p dact-security --locked -- --nocapture

echo ""
echo "[5/6] Three-Peer One-Handshake Multi-Consensus E2E Scenario (Offline / Zero LLM)"
cargo test -p dact-harness --test e2e_poc --locked -- --nocapture

echo ""
echo "[6/6] Optional AI Advisor Check (Deterministic offline default, opt-in NVIDIA NIM if NVIDIA_API_KEY set)"
python3 scripts/test_nvidia_advisor.py

echo ""
echo "============================================================"
echo " ALL DACT v0.6.0 VERIFICATION STEPS COMPLETED SUCCESSFULLY"
echo "============================================================"
