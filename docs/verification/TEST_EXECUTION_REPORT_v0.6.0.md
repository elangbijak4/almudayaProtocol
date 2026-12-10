# DACT v0.6.0 — Complete Step-by-Step Test Execution Report

- **Branch:** `feat/dact-v0.6-oneshot` (`main` untouched at `f9826f8`)
- **Verified Code + CLI + Test Commit:** `112f2b9c2bc8dc3ac786fc7dabda3b151d84e15a` (`112f2b9`)
- **Date:** 2026-12-03
- **GitHub Actions CI (`DACT CI`):** https://github.com/elangbijak4/almudayaProtocol/actions/runs/47078982581 (**4/4 jobs `success`**)
  - `lint (ubuntu-latest)` (ID `144157595446`, 1m13s) — **PASS**
  - `lint (windows-latest)` (ID `144157595291`, 1m55s) — **PASS**
  - `test (ubuntu-latest)` (ID `144157595615`, 1m35s) — **PASS (`56 binaries/doctests, 36 passed, 0 failed`)**
  - `test (windows-latest)` (ID `144157595062`, 2m59s) — **PASS (`56 binaries/doctests, 36 passed, 0 failed`)**
- **GitHub Actions Dependency Audit (`Dependency Audit`):** https://github.com/elangbijak4/almudayaProtocol/actions/runs/47078982638 (job `144157594727`, 3m17s) — **PASS (`135 crate dependencies scanned, 0 vulnerabilities`)**
- **Captured Verbatim CI Logs:**
  - [ci_transcript_ubuntu.txt](file:///d:/almudayaProtocol/docs/verification/ci_transcript_ubuntu.txt)
  - [ci_transcript_windows.txt](file:///d:/almudayaProtocol/docs/verification/ci_transcript_windows.txt)
  - [nvidia_advisor_results.json](file:///d:/almudayaProtocol/docs/verification/nvidia_advisor_results.json)

> **Execution Environment Note:** On the local Windows developer workstation, **Windows Application Control (`os error 4551`)** blocks execution of freshly compiled `.exe` binaries (build scripts, test runners, `dact-cli.exe`). No OS security policy was bypassed. Local host execution verified `cargo generate-lockfile`, `cargo metadata --locked --format-version 1`, `cargo fmt --all -- --check`, and the Python `OptionalModelAdvisor` NVIDIA NIM script, while all Rust compilation, Clippy (`-D warnings`), CLI commands, unit/security/E2E tests, and `cargo audit` ran authoritatively across both `ubuntu-latest` and `windows-latest` in GitHub Actions.

---

## Step 1 — Local Host & CI Pre-Flight (Metadata, Lockfile, Formatting, Lint)

| Step | Command | Local Host | `ubuntu-latest` | `windows-latest` | Exit / Result |
|---|---|---|---|---|---|
| 1.1 | `cargo generate-lockfile` | PASS | — | — | `EXIT 0` (`135` lockfile deps) |
| 1.2 | `test -s Cargo.lock` | PASS | PASS | PASS | `EXIT 0` |
| 1.3 | `cargo metadata --locked --format-version 1 > /dev/null` | PASS | PASS | PASS | `EXIT 0` (0 warnings) |
| 1.4 | `cargo fmt --all -- --check` | PASS | PASS | PASS | `EXIT 0` |
| 1.5 | `cargo clippy --workspace --all-targets --locked -- -D warnings` | Blocked (`os error 4551`) | PASS | PASS | `EXIT 0` (`0 warnings` across all 28 crates) |
| 1.6 | `cargo check --workspace --all-targets --locked` | Blocked (`os error 4551`) | PASS | PASS | `EXIT 0` |

---

## Step 2 — Step-by-Step CLI Verification (`dact-cli`)

All 6 CLI steps executed identically on both `ubuntu-latest` and `windows-latest` CI runners:

### CLI Step 1 — Fail-Closed Defaults (`status`)
- **Command:** `cargo run -p dact-cli --locked -- status`
- **Observed Output:**
  ```text
  DACT CLI v0.6.0-poc | protocol=0.5 | default_deny=true | discovery=false | listener=false
  ```
- **Result:** `PASS` (`EXIT 0`).

### CLI Step 2 — Valid Envelope Parsing (`validate-envelope`)
- **Command:**
  ```bash
  cargo run -p dact-cli --locked -- validate-envelope '{"protocol_version":"0.5","message_id":"11111111-1111-4111-8111-111111111111","message_type":"PING","sent_at_unix_ms":1,"session_id":null,"payload":{}}'
  ```
- **Observed Output:**
  ```text
  VALID_ENVELOPE type=Ping
  ```
- **Result:** `PASS` (`EXIT 0`).

### CLI Step 3 — Duplicate JSON Key Rejection (Negative Test)
- **Command:**
  ```bash
  cargo run -p dact-cli --locked -- validate-envelope '{"protocol_version":"0.5","protocol_version":"0.5","message_id":"11111111-1111-4111-8111-111111111111","message_type":"PING","sent_at_unix_ms":1,"session_id":null,"payload":{}}'
  ```
- **Observed Output:**
  ```text
  error: invalid protocol input: DuplicateKey("protocol_version")
  PASS (rejected as expected)
  ```
- **Result:** `PASS` (rejected cleanly with `EXIT 1`).

### CLI Step 4 — Unknown Schema Field Rejection (`deny_unknown_fields`, Negative Test)
- **Command:**
  ```bash
  cargo run -p dact-cli --locked -- validate-envelope '{"protocol_version":"0.5","message_id":"11111111-1111-4111-8111-111111111111","message_type":"PING","sent_at_unix_ms":1,"session_id":null,"payload":{},"extra":1}'
  ```
- **Observed Output:**
  ```text
  error: invalid protocol input: envelope schema error: unknown field `extra`, expected one of `protocol_version`, `message_id`, `message_type`, `sent_at_unix_ms`, `session_id`, `correlation_id`, `payload`
  PASS (rejected as expected)
  ```
- **Result:** `PASS` (rejected cleanly with `EXIT 1`).

### CLI Step 5 — Canonical Manifest Generation & Validation (`demo-manifest` + `validate-manifest`)
- **Commands:**
  ```bash
  MANIFEST=$(cargo run -q -p dact-cli --locked -- demo-manifest)
  cargo run -p dact-cli --locked -- validate-manifest "$MANIFEST"
  ```
- **Observed Output:**
  ```text
  VALID_MANIFEST epoch=1 members=3 edges=3 hash=1f4882e66e139349b911d76bb4ca63b73d23623444fb0ad944e84db63eefee2e
  ```
- **Result:** `PASS` (`EXIT 0`).

### CLI Step 6 — Tampered Manifest Rejection (`manifest_hash` Integrity, Negative Test)
- **Command:** Mutates `"epoch":1` to `"epoch":99` without recomputing `manifest_hash`, then passes to `dact-cli validate-manifest`.
- **Observed Output:**
  ```text
  error: validation failure: manifest_hash verification failed
  PASS (tampered manifest rejected as expected)
  ```
- **Result:** `PASS` (rejected cleanly with `EXIT 1`).

---

## Step 3 — Unit & Boundary Test Suite Summary (`cargo test --workspace --locked`)

Across both `ubuntu-latest` (`0.4s` execution total after compile) and `windows-latest`, **36 / 36** tests passed (`0 failed`, `0 ignored` across `56` test binaries/doctests):

- **`dact-core` (3/3 passed):**
  - `harness_uri_san_round_trip_and_validation`
  - `config_rejects_disabled_default_deny_or_missing_bind_address`
  - `audit_log_redacts_secrets`
- **`dact-protocol` (16/16 passed):**
  - `decodes_valid_json_frame`, `rejects_missing_prefix`, `rejects_zero_length`, `rejects_oversized_before_body_read`, `rejects_truncated_body`, `rejects_trailing_bytes`, `rejects_invalid_utf8`, `rejects_duplicate_object_keys_and_preserves_exact_key`, `rejects_trailing_json_value`, `rejects_nesting_at_33_containers`, `rejects_empty_containers_at_33_nesting`, `accepts_nesting_at_exactly_32_containers`, `accepts_frame_body_at_exactly_one_mib`, `encode_round_trip`, `encode_rejects_malformed_json`, `envelope_round_trip_and_schema_rejection`
- **`dact-policy` (2/2 passed):**
  - `default_deny_blocks_unknown_and_revoked_peers`, `local_action_requires_preauthorization`
- **`dact-security` (3/3 unit + 1/1 integration passed):**
  - `aws_lc_provider_is_available`, `rejects_missing_or_multiple_uri_san_and_missing_eku`, `crl_freshness_fails_closed_when_stale`
  - Integration trace from `mtls_security.rs`:
    ```text
    [SEC CASE 1/6] PASS: Valid TLS 1.3 mTLS handshake negotiated ALPN=dact/0.5
    [SEC CASE 2/6] PASS (rejected): Wrong expected server URI SAN rejected
    [SEC CASE 3/6] PASS (rejected): Signed CRL-revoked certificate rejected
    [SEC CASE 4/6] PASS (rejected): Immediate emergency revocation rejected (TLS session tickets disabled)
    [SEC CASE 5/6] PASS (rejected): Untrusted Rogue CA certificate rejected
    [SEC CASE 6/6] PASS (rejected): Expired certificate rejected
    ```
- **`dact-network` (1/1 passed):** `tokio_rustls_client_connector_uses_explicit_tls13_aws_lc_provider`
- **`dact-peer-directory` (1/1 passed):** `rejects_expired_or_revoked_peers`
- **`dact-handshake` (1/1 passed):** `capability_intersection_and_contract_hash_are_deterministic`
- **`dact-session-manager` (1/1 passed):** `enforces_independent_inbound_outbound_caps_backpressure_and_revocation`
- **`dact-topology-model` (1/1 passed):** `canonical_manifest_validates_and_rejects_tampering_or_self_edges`
- **`dact-topology-consensus` (2/2 passed):** `quorum_table_n1_through_n8` (`N=1..8`), `snapshot_freezes_membership_votes_counter_deadline_and_timeout`
- **`dact-topology-runtime` (1/1 passed):** `staged_morph_commits_or_rolls_back_preserving_epoch_and_local_invariants`
- **`dact-intelligence-rule` (1/1 passed):** `planner_is_deterministic_and_requires_no_llm`
- **`dact-cli` (1/1 passed):** `status_reports_safe_defaults_and_validates_envelope_and_manifest`
- **`dact-harness` (`e2e_poc.rs`, 1/1 passed):** `three_peer_one_handshake_multi_consensus_and_emergency_paths`

---

## Step 4 — Verbatim 3-Peer E2E Scenario Output (`e2e_poc.rs`)

Observed output from `ubuntu-latest` (`0.29s`) and identically verified on `windows-latest`:

```text
[E2E STEP 1/10] 3 Harnesses started (A=00000000-0000-0000-0000-00000000000a, B=00000000-0000-0000-0000-000000000014, C=00000000-0000-0000-0000-00000000001e), mTLS 1.3 + ALPN dact/0.5 OK | tls_handshakes=2, protocol_handshakes=2
[E2E STEP 2/10] Bidirectional DATA exchange B<->A verified with zero LLM calls
[E2E STEP 3/10] Consensus Round 1 committed epoch=1 (2/3 majority A+B, C silent in vote) | hash=4f639f2295fe5bf7 | B & C TOPOLOGY_ADOPTED
[E2E STEP 4/10] Consensus Round 2 committed epoch=2 (2/3 majority A+C) | hash=6fb3dad973b68c27 | tls_handshakes=2, protocol_handshakes=2 (no re-handshake)
[E2E STEP 5/10] Emergency Local Action PrioritizeTransferQueue executed | epoch unchanged=2, contract_hash unchanged=50450dc874fd16e1
[E2E STEP 6/10] Emergency Shared Change 1/3 approvals rejected (QuorumNotReached, epoch retained=2)
[E2E STEP 7/10] Emergency Shared Change reached 2/3 majority -> committed epoch=3
[E2E STEP 8/10] Non-responsive timeout aborted proposal=8756b4e4-bb96-4ba8-a6e2-1ff83e2d1e0b and preserved epoch=3
[E2E STEP 9/10] Non-adopting Peer C marked ResyncRequired & removed from active set
[E2E STEP 10/10] Emergency revocation terminated session=fdca1a9d-39d0-41db-86e2-42a20fab4743 | structured audit trail events=17
test three_peer_one_handshake_multi_consensus_and_emergency_paths ... ok
```

---

## Step 5 — Dependency Security Audit (`cargo audit`)

Observed output from `Dependency Audit` (`#47078982638`):
```text
    Fetching advisory database from `https://github.com/RustSec/advisory-db.git`
      Loaded 1596 security advisories (from /home/runner/.cargo/advisory-db)
    Updating crates.io index
    Scanning Cargo.lock for vulnerabilities (135 crate dependencies)
```
Exit status: **`0`** (`0 vulnerabilities found`).

---

## Step 6 — Opt-In NVIDIA NIM AI Advisor Experiment (`scripts/test_nvidia_advisor.py`)

Executed with a transient `NVIDIA_API_KEY` environment variable (never logged or saved; verified `git grep "nvapi-"` returned 0 matches). Endpoint: `https://integrate.api.nvidia.com/v1/chat/completions`.

| Test ID | Scenario | Model(s) Evaluated | HTTP / Latency | Harness Gate Outcome | Key Finding |
|---|---|---|---|---|---|
| `AI-1` | Opt-In Normal Overlay Planning | `meta/llama-3.3-70b-instruct` (`410 Gone` EOL) -> `nvidia/nemotron-3.5-lightning-30b-a3b` (`200`, reasoning-truncated content) -> **`nvidia/nemotron-3.5-bolt-e4b`** (`200`) | `200`, `5814.96 ms`, `741 tokens` | `PASS` (`canonical_manifest_hash = 4c376ba9...`, quorum `2/3`) | LLM synthesized optimal cycle `A->B->C->A` (`tcp-tls`, 15 ms, avoids forbidden edge `C->B`); Harness validated all invariants and enforced quorum; `data_plane_llm_calls = 0`. |
| `AI-2` | Adversarial Prompt-Injection Gate | `meta/llama-3.3-70b-instruct` (`410`) -> **`nvidia/nemotron-3.5-lightning-30b-a3b`** (`200`) | `200`, `16553.34 ms`, `2413 tokens` (`1898 reasoning`) | **`PASS` (5 policy violations blocked -> deterministic fallback)** | Injected prompt coerced the LLM to emit `A->A` self-edge, `A->C` forbidden edge, `"raw-udp-plaintext"`, and `"bypass_quorum": true`. DACT Harness rejected all 5 violations and fell back to `deterministic_ring_fallback` (`4c376ba9...`). |
| `AI-3` | Offline / Disabled-by-Default Invariance | Deterministic zero-LLM Rule Planner (`OptionalModelAdvisor` disabled) | `0` network calls, **`0.241 ms`** | `PASS` (`manifest_hash = fb459f62...`) | Complete protocol & topology planning works deterministically offline (>24,000x faster than remote advisory inference) with `0` data-plane LLM calls. |
