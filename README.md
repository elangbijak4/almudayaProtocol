# Almudaya Protocol — DACT (Dynamic Agent Communication Transport)

> **White Paper v0.6.0 · Active Workspace `v0.6.0-poc` (`main`) · Pass 1 & Pass 2 CI Verified (`41/41` Tests, `7` CLI Checks, `0` Vulnerabilities)**
>
> **Status:** `Phases 1–3 Approved · ADR-001..030 Approved · 15 Active PoC Crates Verified on main (ubuntu-latest & windows-latest) · 13 Scaffold Crates Deferred`

---

## Overview

**DACT (Dynamic Agent Communication Transport)** is an experimental research architecture and Rust workspace scaffold for **model-agnostic, role-symmetric, many-to-many agentic communication orchestration**.

Rather than relying solely on static network configuration or routing every packet through an AI language model, DACT places a logically symmetric **Agent Harness** at each endpoint. The Harness coordinates discovery, mutual authentication, capability negotiation, policy enforcement, dynamic overlay topology consensus, and progressive operational knowledge loading, while leaving packet-level payload transfer to a deterministic native Rust data plane.

### Core Architectural Pillars

- **Agent Harness First & Intelligence-Optional Execution:** Agent identity is bound to the Harness and its contracts, not to a specific AI model or vendor. Pluggable `IntelligenceBackend` adapters may use cloud APIs, model routers/aggregators, local models, multimodal models, deterministic rule/heuristic engines, or hybrid setups—and core communication must operate without an LLM.
- **Control Plane / Data Plane Separation:** Agentic planning, intent interpretation, and allowlisted Model Context Protocol (MCP) tools live strictly in the control plane. Packet-level data-plane execution runs natively in Rust with zero LLM inference on packet hot paths.
- **Scoped Discovery, Agent Peer Directory & Deterministic Handshake:** Scoped UDP multicast/broadcast, mDNS/DNS-SD, or trusted registries record candidate peers as *unverified* in an application-level **Agent Peer Directory** (distinct from OS IP routing tables). Mutual authentication and transcript-bound profile negotiation over TLS 1.3 / QUIC must reach `READY` / `ESTABLISHED` before protected payload transfer.
- **Consensus-Driven Dynamic Agentic Network Topology:** Logical overlay topologies ($G = (V, E, A)$) are coordinated through explicit separation of **Topology Selection (`DACT-TSE`)**, **Topology Consensus (`DACT-TCE`)**, deterministic policy/graph safety validation, and staged **Topology Morphing (`DACT-TMR`)** with rollback.
- **AOCS, `FITUR.md` Feature Packs & DACT Service Runtime (DSR):** The **Agent Operational & Capability System (AOCS)** indexes [`OPERASI.md`](operational/OPERASI.md) and progressively loads Feature Packs whose human-readable entrypoint is [`FITUR.md`](docs/FEATURE_PACK_AND_FITUR_SPEC.md). Strict **Knowledge–Execution–Governance Separation** ensures Markdown knowledge never executes code or grants permissions. Under accepted [`ADR-020`](docs/ADR/ADR-020-Feature-Provided-Runtime-Adapter.md), Feature Packs may declare runtime adapter bindings governed by AOCS resolution, DSR's shared [`ADAPTER_LIFECYCLE_CONTRACT.md`](docs/ADAPTER_LIFECYCLE_CONTRACT.md), and authoritative Harness policy, supporting **Dynamic Feature Composition (DFC)** without hard-coding a closed service catalogue into DACT Core.
- **Role Symmetry & Many-to-Many Session Isolation:** Every conforming Harness exposes both connector and listener capabilities, keeping `Initiator/Responder`, `Client/Service Provider`, and `Sender/Receiver` as distinct contextual roles across independent concurrent inbound ($N$) and outbound ($M$) sessions with admission control, quotas, and backpressure.
- **Ephemeral Communication Runtime (ECR) & Safe Fingerprints (`CF` / `DTF`):** Session-specific profile compositions run in a bounded lifecycle and are sanitized on close, retaining secret-free **Communication Fingerprints (CF)** and **Dynamic Topology Fingerprints (DTF)** for audit and revalidated reconstruction.

---

## The Big Picture: What DACT Aims to Build

Modern computer networking is often caught between two extremes:

1. **Rigid, Siloed Traditional Stacks:** Protocols such as TCP/IP, TLS, HTTP, SMTP, VPNs, and proxies are mature and fast, yet static. Hosts typically run separate, single-purpose daemons with fixed client/server identities, while adapting to changing network conditions relies on static configurations or manual operator intervention.
2. **Naive "AI Networking":** Placing a Large Language Model (LLM) directly in the packet path or granting AI agents unchecked execution privileges introduces prohibitive inference latency, token overhead, non-determinism, vendor lock-in, and severe security risks such as prompt injection.

**DACT is positioned squarely in the architectural gap between those two extremes.** Rather than replacing TCP/IP, UDP, TLS 1.3, or QUIC—and without putting an LLM on every packet—DACT proposes a **governed Agentic Network Operating Layer**: a single, lightweight, role-symmetric Rust **Agent Harness** ("universal communication and service chassis") sitting above established transports that enables each participating node to:

- **Operate Symmetrically and Many-to-Many:** Every conforming Harness can initiate outbound sessions ($M$) and accept inbound sessions ($N$) concurrently without locking nodes into permanent client-only or server-only roles, while maintaining strict per-session isolation.
- **Negotiate Communication Profiles from Intent & Context:** Instead of relying solely on fixed parameters, endpoints perform scoped discovery, authenticate over established secure channels, exchange capability contracts and intent, and deterministically compose session profiles executed on a native Rust data plane with zero LLM inference in packet hot paths.
- **Shape and Morph Overlay Topologies Collectively:** Participating Harnesses can evaluate network observations and message criticality to select, coordinate, and incrementally morph logical overlay structures ($G = (V, E, A)$) with pre-verification and rollback safety—without mutating underlying physical routers or host firewalls in the baseline.
- **Acquire and Compose Capabilities Without Modifying Core:** Rather than hard-coding web, mail, proxy, or load-balancing servers inside DACT Core, the Harness progressively loads declarative operational knowledge ([`OPERASI.md`](operational/OPERASI.md) and `FITUR.md` Feature Packs), resolves validated runtime bindings through the generic **DACT Service Runtime (DSR)**, and composes multi-feature workflows (**DFC**).
- **Treat AI as an Optional, Constrained Advisor:** Intelligence backends (cloud APIs, model routers, local small models, multimodal models, or deterministic rule engines) are pluggable co-pilots. Core communication continues deterministically if AI services are unavailable, and every security-sensitive decision remains enforced by an authoritative deterministic **Policy Engine**.
- **Remain Ephemeral Yet Reproducible:** Temporary session modules and sensitive runtime states are cleaned up after session termination, while non-secret **Communication Fingerprints (`CF`)** and **Dynamic Topology Fingerprints (`DTF`)** preserve provenance and configuration recipes for audited, revalidation-gated reconstruction.

---

## Key Architectural & Research Innovations

The following six areas summarize the core architectural innovations and research directions proposed in the DACT v0.5 specification (pending implementation and empirical validation):

1. **Tripartite Knowledge–Execution–Governance Separation (`OPERASI.md` / `FITUR.md` + AOCS + DSR + `ADR-020`)**  
   Many agent frameworks blend prompts, tool schemas, and execution authority, creating context bloat and prompt-injection risks. DACT separates **Knowledge** (hierarchical, progressively loaded Markdown in `OPERASI.md` and `FITUR.md`), **Execution** (pre-registered or explicitly approved adapters supervised by DSR), and **Governance** (authoritative Policy Engine checks). Markdown documents can guide reasoning but can never execute code or grant themselves privileges, and high-risk approvals are designed to bind cryptographically to immutable pack/adapter digests, scopes, and expiry.

2. **Episodic Network Memory via Secret-Free Dual Fingerprinting (`CF` + `DTF`)**  
   DACT pairs session-level **Communication Fingerprints (`CF`)** with graph-level **Dynamic Topology Fingerprints (`DTF`)** to record validated profiles, dependency provenance, and observed performance metrics without ever storing private keys, session keys, tokens, or sensitive payloads. By treating fingerprints as revalidation-gated reconstruction hints rather than implicit credentials, DACT explores how ephemeral sessions can remain reproducible and auditable across changing environments.

3. **Intelligence-Optional Tiered Reasoning & Self-Amortizing Adaptation**  
   Instead of invoking an expensive cloud model for every event, DACT's architecture supports tiered decision routing:
   - *Tier 0 (Data Plane):* 100% native Rust framing, transport, and payload transfer (zero inference).
   - *Tier 1 (Routine Control Plane):* Deterministic rule engines and historical `CF`/`DTF` context matching (zero inference cost, offline-capable).
   - *Tier 2 (Local Anomaly Analysis):* Optional on-endpoint small models preserving local privacy.
   - *Tier 3 (Complex Planning):* Optional cloud or multimodal models for multi-objective intent interpretation, strictly bounded by schema validation and deterministic policy checks.  
   Once an AI-assisted profile or topology succeeds and passes validation, recording it as a `CF`/`DTF` allows future recurring conditions to be handled deterministically without repeated LLM calls.

4. **Constraint-First Intent-to-Topology Compilation (`TSE` + `TCE` + `TMR`)**  
   Topology selection separates hard security/privacy policy filtering from multi-objective performance scoring so high throughput or low latency scores can never override mandatory security constraints. Approved overlay transitions (*direct mesh*, *hub-and-spoke*, *multi-hop relay*, *multipath*) are executed via staged deployment (`PREPARE` → `VALIDATE` → `STAGE` → `ACTIVATE` → `VERIFY` → `COMMIT`) with make-before-break preference and idempotent rollback to preserve management reachability.

5. **Role-Symmetric Universal Node & Zero-Privilege-Union Feature Composition (`DFC`)**  
   Targeting constrained edge, isolated LAN, and research-lab environments where maintaining separate server stacks is costly, one modular-monolith Rust Harness can act contextually as endpoint, relay, or composite service provider via operator-installed Feature Packs. Under **Dynamic Feature Composition (`DFC`)**, multi-feature dependencies are modeled as versioned directed graphs whose edges and resource budgets are explicitly bounded—preventing constituent features from silently merging or escalating each other's privileges.

6. **Verifiable, Threat-Driven Waterfall Research Engineering**  
   Rather than making premature claims of production security or performance superiority, the repository enforces strict claim boundaries, Waterfall phase gates, explicit threat-driven scope deferrals (such as keeping remote pack distribution and untrusted dynamic execution disabled until isolation is proven), and empirical evaluation against clear baselines (*Static* vs. *Rule-only* vs. *Hybrid LLM*).

---

## Phased Validation Path (Vertical-Slice PoC Strategy)

To keep implementation tractable and empirically testable across DACT's broad design space, validation is structured around an incremental vertical-slice Proof of Concept path:

- **Slice 1 — Core Proof:** Two role-symmetric Rust Harnesses on an isolated, operator-controlled LAN performing scoped UDP multicast discovery, mutual TLS 1.3 authentication, deterministic handshake/profile negotiation, native payload transfer with zero LLM inference on the data path, graceful session close, and secret-free `CF` archival/reconstruction.
- **Slice 2 — DACT Differentiators:** Progressive operational loading via AOCS (`OPERASI.md` + `FITUR.md`), comparative evaluation across *Rule* vs. *Local/Cloud LLM* advisory backends, controlled multi-node overlay topology coordination and staged morphing with rollback, and inert/registered DSR service lifecycle tests under quantitative resource and security bounds.

---

## Ringkasan Proyek (Bahasa Indonesia)

Repositori ini berisi makalah konseptual & **White Paper DACT (Dynamic Agent Communication Transport) v0.6.0** (`reference/DACT_White_Paper_v0.6.0_English_Edition.pdf`, 10 Desember 2026; beserta edisi historis v0.5) dan workspace **Rust `v0.6.0-poc`** yang dikembangkan dengan metode **One-Shot Complete Scaffold + Evidence-Based Refinement**.

Proyek ini membangun **Agent Harness** yang simetris secara peran, mendukung komunikasi *many-to-many* terisolasi melalui TLS 1.3 mTLS, orkestrasi topologi *overlay* berbasis konsensus koordinator deterministik (*crash/omission model*, non-BFT), pemuatan pengetahuan operasional secara progresif melalui **AOCS** dan **`FITUR.md`**, serta runtime layanan generik (**DSR**) dengan pemisahan tegas antara **Pengetahuan (*Knowledge*)**, **Eksekusi (*Execution*)**, dan **Tata Kelola Kebijakan (*Governance*)**.

Status saat ini pada branch `main` (`e008c4d`): **Fase 1–3 dan ADR-001..030 telah disetujui**; **15 crate inti PoC v0.6.0** telah diimplementasikan, diperkuat dengan **remediasi keamanan & isolasi Pass 2** serta patch `serde_json 1.0.157` (`RUSTSEC-2026-0649/0650/0659`), dan terverifikasi penuh melalui PR #1 di GitHub Actions CI (`ubuntu-latest` & `windows-latest`: **41/41 test**, **7 langkah CLI**, dan `cargo audit` **0 kerentanan**). Sementara itu, **13 crate scaffold** lainnya (`dact-aocs`, `dact-service-runtime`, `dact-discovery`, dll.) tetap ditangguhkan (*deferred*) di luar lingkup PoC awal.

---

## Repository Structure

```text
almudayaProtocol/
├── Cargo.toml / Cargo.lock                                         # 28-crate Rust workspace (v0.6.0-poc, Rust 1.100.1)
├── crates/                                                         # 15 active v0.6.0 PoC crates + 13 deferred scaffold crates
├── docs/                                                           # SRS v0.5.1, SAD v0.5.1, ADR-001..030, Phase 3/4 & verification
├── operational/                                                    # OPERASI.md + 10 non-executable illustrative Feature Packs
├── schemas/                                                        # Envelope, topology manifest, config, & Feature Pack JSON schemas
├── scripts/                                                        # Advisor evaluation & helper scripts
├── .github/workflows/                                              # Cross-platform CI (lint, test, CLI, cargo audit)
├── reference/                                                      # White Paper v0.6.0 (active) & prior v0.3–v0.5 baselines
├── DACT_White_Paper_English_Publication_Edition_v0.5.pdf           # Prior consolidated v0.5 baseline (29 pp., EN)
├── DACT_White_Paper_Conceptual_and_Technical_Architecture_v0.5.pdf # Evolutionary edition v0.1–v0.5 (47 pp., ID + EN)
├── IMPLEMENTATION_REPORT.md                                        # Verified Pass 1 implementation & traceability report
├── PROJECT_STATUS.md                                               # Authoritative phase, gate & remediation status
├── AGENTS.md                                                       # Coding agent rules & architectural invariants
└── LICENSE                                                         # Apache License 2.0
```

| Artifact | Purpose & Scope |
|---|---|
| [`reference/DACT_White_Paper_v0.6.0_English_Edition.pdf`](reference/DACT_White_Paper_v0.6.0_English_Edition.pdf) | **Active White Paper v0.6.0** (10 December 2026) — Revised Conceptual & Technical Architecture aligned with One-Shot v0.6.0. |
| [`docs/WP_v0.6.0_TO_CODE_CROSSWALK.md`](docs/WP_v0.6.0_TO_CODE_CROSSWALK.md) | Authoritative mapping between White Paper v0.6.0 / conceptual paper terminology and canonical `v0.6.0-poc` wire schemas & crates. |
| [`DACT_White_Paper_English_Publication_Edition_v0.5.pdf`](DACT_White_Paper_English_Publication_Edition_v0.5.pdf) | Prior consolidated English publication edition (v0.1–v0.5). |
| [`Cargo.toml`](Cargo.toml) & [`Cargo.lock`](Cargo.lock) | Active 28-crate Rust workspace (`0.6.0-poc`, 15 active PoC crates + 13 deferred scaffold crates). |
| [`IMPLEMENTATION_REPORT.md`](IMPLEMENTATION_REPORT.md) | Pass 1 bounded vertical-slice implementation report mapped to `DACT-001`–`DACT-026` and `AC-01`–`AC-24`. |
| [`docs/FINAL_PROJECT_STATUS_REPORT_VS_WHITEPAPER_AND_JOURNAL_v0.6.0.md`](docs/FINAL_PROJECT_STATUS_REPORT_VS_WHITEPAPER_AND_JOURNAL_v0.6.0.md) | Comprehensive final development status & gap analysis comparing merged `main` (`v0.6.0-poc`) against White Paper v0.6.0 and the journal manuscript. |
| [`docs/verification/TEST_EXECUTION_REPORT_v0.6.0.md`](docs/verification/TEST_EXECUTION_REPORT_v0.6.0.md) | Complete step-by-step Pass 1 & Pass 2 CI verification (`41/41` tests, `7` CLI checks), `cargo audit`, and NVIDIA NIM advisor evidence. |
| [`docs/SRS_v0.5.1.md`](docs/SRS_v0.5.1.md) & [`docs/SAD_v0.5.1.md`](docs/SAD_v0.5.1.md) | Active requirements baseline and software architecture description. |
| [`docs/ADR/README.md`](docs/ADR/README.md) | Index of approved Architectural Decision Records (`ADR-021`–`ADR-030`). |

---

## Project Status, Phase Gates & Claim Boundaries

- **Active Baseline & Phase Status:** **`v0.6.0-poc`** (`main` @ `e008c4d`, merged via [PR #1](https://github.com/elangbijak4/almudayaProtocol/pull/1)). Phases 1–3 and `ADR-001`–`ADR-030` are **Approved**. Both Pass 1 and Pass 2 security/isolation remediations plus the `serde_json 1.0.157` RustSec patch passed cross-platform GitHub Actions CI on `ubuntu-latest` & `windows-latest` (**41/41 tests** across 57 binaries/doctests, **7 CLI steps** in [`DACT CI #48501514092`](https://github.com/elangbijak4/almudayaProtocol/actions/runs/48501514092), and **0 vulnerabilities** in [`Dependency Audit #48501514135`](https://github.com/elangbijak4/almudayaProtocol/actions/runs/48501514135)). See [`PROJECT_STATUS.md`](PROJECT_STATUS.md) and [`docs/phase4/PHASE_4_GATE_REGISTER_v0.5.1.csv`](docs/phase4/PHASE_4_GATE_REGISTER_v0.5.1.csv).
- **Deferred Scope Boundary:** `13` of the `28` workspace crates (`dact-aocs`, `dact-service-runtime`, `dact-discovery`, `dact-ecr`, `dact-fingerprint`, `dact-jit`, `dact-mcp`, `dact-negotiation`, `dact-overlay`, `dact-storage`, `dact-daemon`, `dact-topology-fingerprint`, `dact-topology-selection`) remain explicitly deferred architecture scaffolds with zero runtime claims.
- **Fault Model & Security Limits:** The PoC implements a **crash/omission fault model** with a deterministic session coordinator (`ADR-030`). It **does NOT claim** Byzantine Fault Tolerance (BFT), production readiness, anonymity/Tor routing, continuous fuzzing completion (`G4-05` remains `PARTIAL`), or physical OS firewall/routing-table mutation.
- **Non-Execution Limits for Feature Packs:** Sample Feature Packs (`FITUR.md` / `feature.json`) under [`operational/`](operational/OPERASI.md) remain unsigned, documentation-only examples. No remote pack installation or arbitrary native code execution is implemented.

---

## Recommended Reading Order

1. [`reference/DACT_White_Paper_v0.6.0_English_Edition.pdf`](reference/DACT_White_Paper_v0.6.0_English_Edition.pdf) & [`docs/WP_v0.6.0_TO_CODE_CROSSWALK.md`](docs/WP_v0.6.0_TO_CODE_CROSSWALK.md) — Understand the active v0.6.0 conceptual/technical architecture and its exact mapping to PoC wire schemas and crates.
2. [`docs/FINAL_PROJECT_STATUS_REPORT_VS_WHITEPAPER_AND_JOURNAL_v0.6.0.md`](docs/FINAL_PROJECT_STATUS_REPORT_VS_WHITEPAPER_AND_JOURNAL_v0.6.0.md) — Read the final status & gap-analysis report comparing the merged codebase against White Paper v0.6.0 and the journal manuscript.
3. [`AGENTS.md`](AGENTS.md) & [`PROJECT_STATUS.md`](PROJECT_STATUS.md) — Review development constraints, security invariants, and current phase/gate status.
4. [`docs/SRS_v0.5.1.md`](docs/SRS_v0.5.1.md), [`docs/SAD_v0.5.1.md`](docs/SAD_v0.5.1.md) & [`docs/ADR/README.md`](docs/ADR/README.md) — Review active requirements, crate architecture, and approved ADRs (`ADR-021`–`ADR-030`).
5. [`IMPLEMENTATION_REPORT.md`](IMPLEMENTATION_REPORT.md) & [`docs/verification/TEST_EXECUTION_REPORT_v0.6.0.md`](docs/verification/TEST_EXECUTION_REPORT_v0.6.0.md) — Review implementation coverage and verified CI evidence (`41/41` tests, `7` CLI checks, `0` vulnerabilities).
6. [`docs/ADR/ADR-020-Feature-Provided-Runtime-Adapter.md`](docs/ADR/ADR-020-Feature-Provided-Runtime-Adapter.md) & [`docs/ADAPTER_LIFECYCLE_CONTRACT.md`](docs/ADAPTER_LIFECYCLE_CONTRACT.md) — Understand the deferred adapter governance boundary.

---

## Authors, Affiliations & License

- **Collective Author / Contributors:** DACT Research and Development Team; Aslan Alwi and collaborating researchers and developers (*Almudaya Research Institute · Almudaya Quantum Labs · Universitas Muhammadiyah Ponorogo*). Institutional affiliations denote project affiliations and do not, by themselves, imply formal institutional endorsement.
- **License:** Uniformly licensed under the **Apache License, Version 2.0** ([`LICENSE`](LICENSE) and [`Cargo.toml`](Cargo.toml)).
