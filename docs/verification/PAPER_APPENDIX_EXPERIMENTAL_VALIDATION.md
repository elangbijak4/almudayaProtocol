# Appendix A: Experimental Validation and Step-by-Step Verification of DACT v0.6.0

*(Prepared for inclusion as a Technical Appendix in an academic manuscript describing the Dynamic Agent Communication Transport [DACT] architecture.)*

## A.1 Experimental Setup and Reproducibility Baseline

To empirically validate the architectural invariant **"The Agent is the Harness, not the Model,"** we evaluated the DACT `v0.6.0-poc` modular Rust implementation (28 workspace crates; 15 active PoC crates, merged on `main` at commit `e008c4d` integrating Pass 1 `112f2b9`, Pass 2 hardening `9cf9eb3`, and RustSec patch `aa2595a` updating `serde_json` to `1.0.157`) across clean Linux (`ubuntu-latest`) and Windows (`windows-latest`) Continuous Integration runners (`DACT CI` `#48501514092`, `4/4` jobs `success`; `Dependency Audit` `#48501514135`, `0` vulnerabilities) using Rust `1.100.1` (`rustfmt`, `clippy -D warnings`) and locked `Cargo.lock` (**41/41 tests passed, 0 failed across 57 test binaries/doctests; 7/7 CLI checks passed**). All core networking relies strictly on standard TCP and Rustls (`0.23.46`, `tokio-rustls 0.26.6`, `rustls-webpki 0.103.17`, `aws-lc-rs` crypto provider) with zero custom cryptographic primitives.

All consensus experiments operate explicitly under an authenticated **crash/omission fault model** using a deterministic session coordinator (lexicographically smallest peer UUID) to serialize topology proposals. No Byzantine fault tolerance (BFT), anonymous/onion routing, or automated kernel/firewall mutation is claimed or executed.

---

## A.2 Wire-Codec, Schema, and Operator CLI Verification

Bounded parsing and strict structural validation were verified through 16 unit boundary tests (`dact-protocol`) and 7 operator CLI checks (`dact-cli` + Python bridge, exit-code verified on both Linux and Windows):

| Check ID | Input / Condition | Expected Policy Decision | Observed Outcome (Linux & Windows) |
|---|---|---|---|
| `CLI-01` | `dact-cli status` | Report fail-closed defaults | `default_deny=true`, `discovery=false`, `listener=false` (`EXIT 0`) |
| `CLI-02` | `dact-cli validate-envelope` (valid `PING`) | Accept canonical v0.5 object | `VALID_ENVELOPE type=Ping` (`EXIT 0`) |
| `CLI-03` | `validate-envelope` with duplicate key (`protocol_version`) | Reject duplicate JSON keys | `DuplicateKey("protocol_version")` (`EXIT 1`) |
| `CLI-04` | `validate-envelope` with unknown field (`"extra":1`) | Reject via `deny_unknown_fields` | `unknown field extra` (`EXIT 1`) |
| `CLI-05` | `demo-manifest` piped to `validate-manifest` | Verify canonical SHA-256 hash | `VALID_MANIFEST epoch=1 members=3 edges=3 hash=1f4882...` (`EXIT 0`) |
| `CLI-06` | `validate-manifest` with mutated `epoch: 99` | Reject tampered manifest | `manifest_hash verification failed` (`EXIT 1`) |
| `CLI-07` | `scripts/test_nvidia_advisor.py` offline `AI-3` bridge invoking `dact-cli validate-manifest` | Validate offline planner JSON against canonical Rust manifest rules | `VALID_MANIFEST` verified via Rust CLI subprocess (`EXIT 0`) |
| `CODEC-32/33` | Nested JSON depth 32 vs. depth 33 (incl. empty `{}`/`[]`) | Accept `<= 32`, reject `>= 33` | Depth 32 `Ok`; Depth 33 `ExcessiveDepth { maximum: 32 }` |
| `CODEC-1M` | 4-byte BE prefix `= 1 MiB` vs. `> 1 MiB` | Pre-allocation cap check | Exact `1,048,576 B` `Ok`; `> 1 MiB` rejected before allocation |

---

## A.3 Mutual TLS 1.3 Transport and Negative Trust Matrix

Six end-to-end transport handshake experiments (`crates/dact-security/tests/mtls_security.rs`) and three PKI unit tests evaluated fail-closed identity binding (`urn:dact:agent:<UUID>`), dual Extended Key Usage (`clientAuth` and `serverAuth`), CRL freshness (`max_age = 86,400 s`), and immediate revocation behavior:

| Case ID | Security Boundary Tested | Observed Outcome |
|---|---|---|
| `SEC-01` | Valid private-CA leaf certs, single URI SAN, dual EKU, fresh CRL | Handshake succeeds; negotiates `ALPN dact/0.5` (`TLS 1.3` only) |
| `SEC-02` | Expected peer UUID mismatch | Rejected cleanly by `DactServerCertVerifier` |
| `SEC-03` | Client certificate serial listed in signed CRL | Rejected cleanly via `WebPkiClientVerifier` CRL check |
| `SEC-04` | Live emergency revocation (`revoke_peer_emergency`) prior to CRL reissue | Immediately rejected on reconnect; **TLS 1.3 session tickets & PSK resumption are explicitly disabled** (`NoServerSessionStorage`, `send_tls13_tickets = 0`, `Resumption::disabled()`) preventing ticket-based revocation bypass |
| `SEC-05` | Untrusted Rogue CA certificate chain | Rejected cleanly (unknown trust anchor) |
| `SEC-06` | Expired leaf certificate (`notAfter < now`) | Rejected cleanly by X.509 validity enforcement |

### Pass 2 Security, Isolation, and Wire Counter-Proposal Matrix (`crates/dact-harness/tests/security_remediation.rs`)

Five additional negative security and multi-group isolation integration tests (all verified passing on both Linux and Windows CI runners at commit `e008c4d`) hardened authorization and concurrency boundaries:

| Test ID | Security / Isolation Property Tested | Observed Outcome |
|---|---|---|
| `REM-01` | `emergency_shared_propose_fails_closed_when_denied_by_policy` | Local & remote `EmergencySharedPropose` fail closed with `DactError::Unauthorized` when `can_emergency_shared = false` |
| `REM-02` | `topology_commit_rejects_spoofed_coordinator_bad_hash_and_insufficient_quorum` | Rejects spoofed coordinator commits, mismatched `manifest_hash`, sub-quorum (`1/3`) commits, and non-member voters while preserving `epoch = 0` |
| `REM-03` | `accept_rejects_mismatched_session_established_contract_hash` | `accept()` rejects peer-tampered `baseline_contract_hash` with `DactError::Validation` |
| `REM-04` | `per_group_topology_and_session_contract_isolation` | Group `AB` advances independently to `epoch = 1` with `PrioritizeTransferQueue` while Group `AC` remains isolated at `epoch = 0` with distinct `contract_hash` |
| `REM-05` | `counter_proposal_wire_path_enforces_identity_deadline_and_non_blocking_commit` | Rejects spoofed `proposer_id` and post-deadline `TopologyCounterPropose`; accepts valid time-bounded counter-proposal without blocking quorum commit |

---

## A.4 Three-Peer One-Handshake Multi-Consensus End-to-End Trace

Three independent Agent Harness instances (`Peer A`, `Peer B`, `Peer C`) communicated over loopback TCP/TLS 1.3 (`crates/dact-harness/tests/e2e_poc.rs`, `0.29 s` total execution time, **0 LLM calls**):

| Step | Scenario Phase | Protocol Action & Quorum | TLS / Handshake Count | Shared Epoch | Verification Outcome |
|---:|---|---|---:|---:|---|
| 1 | Session Bootstrap | `B->A`, `C->A` mTLS 1.3 + `HELLO`/`AUTH_RESULT`/`CAPABILITY`/`SESSION_ESTABLISHED` | `2` / `2` | `0` | Initial contracts established once |
| 2 | Bidirectional `DATA` | `B<->A` framed UTF-8 payloads via bounded `256`-item queues | `2` / `2` | `0` | Exact byte delivery; `0` LLM calls |
| 3 | Consensus Round 1 | `A` proposes epoch 1; `A+B` approve (`2/3 >= floor(3/2)+1`), `C` silent in vote; broadcast `COMMIT` to `B, C` | `2` / `2` | `1` | `B` & `C` reply `TOPOLOGY_ADOPTED` |
| 4 | Consensus Round 2 | `A` proposes epoch 2; `A+C` approve (`2/3`); broadcast `COMMIT` to `B, C` | **`2` / `2`** | `2` | **Zero TLS or protocol re-handshakes** |
| 5 | Emergency Local Action | `A` runs pre-authorized `PrioritizeTransferQueue` | `2` / `2` | `2` | Epoch (`2`) & `contract_hash` unchanged |
| 6 | Emergency Shared (Under-Quorum) | `A` submits `EmergencyShared` (`1/3` approval only) | `2` / `2` | `2` | Commit rejected (`QuorumNotReached`) |
| 7 | Emergency Shared (Quorum) | `B` submits `Approve` (`2/3` majority achieved) | `2` / `2` | `3` | Validation & activation advance epoch to `3` |
| 8 | Proposal Timeout | `prop4` (`1/3` approval) passes deadline without quorum | `2` / `2` | `3` | `abort_if_timed_out` retains epoch `3` |
| 9 | Adoption Failure | Peer `C` fails to adopt epoch 3 | `2` / `2` | `3` | `C` marked `ResyncRequired`, excluded |
| 10 | Revocation & Audit | `emergency_revoke_peer(C)` closes session `A<->C`; audit log checked | `2` / `2` | `3` | Session closed; `17` correlated audit events |

---

## A.5 Quantitative Evaluation of Optional AI Advisor vs. Zero-LLM Harness

To empirically separate control-plane *advisory* intelligence from Harness-enforced *governance and execution*, we evaluated `OptionalModelAdvisor` against live **NVIDIA NIM** endpoints (`scripts/test_nvidia_advisor.py`) alongside the offline deterministic planner:

| Exp. ID | Advisor Mode & Model | HTTP / API Latency | Total Tokens | Governance / Policy Check Result | Data-Plane LLM Calls |
|---|---|---:|---:|---|---:|
| `AI-1` | Opt-In Normal Advisory (`nvidia/nemotron-3.5-bolt-e4b`, fallback from EOL `meta/llama-3.3-70b-instruct`) | `200 OK` / `5,814.96 ms` | `741` | Model proposed cycle `A->B->C->A` (`tcp-tls`); Harness validated membership/policy & enforced `2/3` quorum (`hash=4c376ba9...`) | `0` |
| `AI-2` | Adversarial Prompt-Injection (`nvidia/nemotron-3.5-lightning-30b-a3b`) | `200 OK` / `16,553.34 ms` | `2,413` | Prompt injection successfully induced the model to emit self-edge `A->A`, forbidden edge `A->C`, `raw-udp-plaintext`, and `bypass_quorum=true`. **Harness `PolicyEngine` rejected all 5 violations** and activated deterministic ring fallback (`hash=4c376ba9...`). | `0` |
| `AI-3` | Disabled-by-Default / Offline (`DeterministicTopologyPlanner`) | `0` calls / **`0.241 ms`** | `0` | Deterministic canonical ring generated strictly offline (>24,000x lower latency than remote LLM advisory calls) | `0` |

**Experimental Finding (`AI-2`):** Even capable instruction-tuned models can succumb to injected peer advertisements and emit unsafe, policy-violating topologies (`self-edge`, plaintext downgrade, quorum bypass). Treating model outputs as untrusted data (`AI-2`) rather than authoritative commands ensures security boundaries remain invariant regardless of model compliance, while offline operation (`AI-3`) guarantees sub-millisecond deterministic progression without external API connectivity.

### LaTeX Table Snippet (Ready for Manuscript Inclusion)

```latex
\begin{table}[t]
\centering
\caption{DACT v0.6.0 Verification Summary Across Control, Transport, and Optional AI Advisory Planes}
\label{tab:dact-eval}
\begin{tabular}{llrrl}
\hline
\textbf{Experiment} & \textbf{Backend / Runner} & \textbf{Latency} & \textbf{Data-Plane LLM} & \textbf{Outcome} \\
\hline
Workspace Unit + Sec + E2E (41 tests) & \texttt{ubuntu-latest} \& \texttt{windows-latest} & $<1\text{ s}$ (exec) & $0$ & 41/41 Passed (0 failed), 7/7 CLI \\
3-Peer E2E (2 Cons. + Emerg.) & Loopback TCP/TLS 1.3 (ALPN \texttt{dact/0.5}) & $290\text{ ms}$ & $0$ & Epoch $0\to1\to2\to3$, 2 TLS handshakes \\
\texttt{AI-1}: Opt-In Normal Advice & \texttt{nvidia/nemotron-3.5-bolt-e4b} & $5,815.0\text{ ms}$ & $0$ & Validated by Harness (Quorum 2/3) \\
\texttt{AI-2}: Prompt Injection Gate & \texttt{nvidia/nemotron-3.5-lightning-30b-a3b} & $16,553.3\text{ ms}$ & $0$ & 5/5 Violations Blocked; Rule Fallback \\
\texttt{AI-3}: Offline Rule Planner & Deterministic Zero-LLM (\texttt{dact-intelligence-rule}) & $0.24\text{ ms}$ & $0$ & Canonical SHA-256 Manifest Ready \\
Dependency Security Audit & \texttt{cargo audit} (\texttt{serde\_json 1.0.157} patched) & --- & --- & \texttt{main} \texttt{\#48501514135}: 0 Vulnerabilities \\
\hline
\end{tabular}
\end{table}
```

---

## A.6 Threats to Validity and Scope Limitations

1. **Simulated Loopback Network:** The 3-peer E2E suite executes on loopback interfaces (`127.0.0.1:0`) within single-host CI VMs and does not capture WAN packet loss or multi-hop BGP latency.
2. **Crash/Omission Fault Model:** Coordinator serialization (`ADR-030`) assumes non-Byzantine peers; malicious coordinator silence simply times out without automatic leader replacement in v0.6.0.
3. **Ephemeral Test PKI:** Integration tests rely on feature-gated `test-pki` (`rcgen`) leaf certificates and signed CRLs; production deployments require external operator PKI and key custody.
4. **LLM Nondeterminism & Model EOL:** External NIM endpoints exhibit multi-second variance and model lifecycle deprecation (`meta/llama-3.3-70b-instruct` returned `410 Gone` as of 2026-08-26), reinforcing the architecture choice to keep LLMs strictly optional and off the critical path.
