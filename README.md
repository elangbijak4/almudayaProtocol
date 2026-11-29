# Almudaya Protocol — DACT (Dynamic Agent Communication Transport)

> **White Paper v0.5 · Waterfall Architecture Scaffolds (`v0.4.0` & `v0.5.0`) · Phase 1 Requirements Audit Bundle**
>
> **Status:** `Waterfall Phase 1 (Requirements Analysis) — NOT YET APPROVED` (`Phases 2–7` blocked)

---

## Overview

**DACT (Dynamic Agent Communication Transport)** is an experimental research architecture and Rust workspace scaffold for **model-agnostic, role-symmetric, many-to-many agentic communication orchestration**.

Rather than relying solely on static network configuration or routing every packet through an AI language model, DACT places a logically symmetric **Agent Harness** at each endpoint. The Harness coordinates discovery, mutual authentication, capability negotiation, policy enforcement, dynamic overlay topology consensus, and progressive operational knowledge loading, while leaving packet-level payload transfer to a deterministic native Rust data plane.

### Core Architectural Pillars

- **Agent Harness First & Intelligence-Optional Execution:** Agent identity is bound to the Harness and its contracts, not to a specific AI model or vendor. Pluggable `IntelligenceBackend` adapters may use cloud APIs, model routers/aggregators, local models, multimodal models, deterministic rule/heuristic engines, or hybrid setups—and core communication must operate without an LLM.
- **Control Plane / Data Plane Separation:** Agentic planning, intent interpretation, and allowlisted Model Context Protocol (MCP) tools live strictly in the control plane. Packet-level data-plane execution runs natively in Rust with zero LLM inference on packet hot paths.
- **Scoped Discovery, Agent Peer Directory & Deterministic Handshake:** Scoped UDP multicast/broadcast, mDNS/DNS-SD, or trusted registries record candidate peers as *unverified* in an application-level **Agent Peer Directory** (distinct from OS IP routing tables). Mutual authentication and transcript-bound profile negotiation over TLS 1.3 / QUIC must reach `READY` / `ESTABLISHED` before protected payload transfer.
- **Consensus-Driven Dynamic Agentic Network Topology:** Logical overlay topologies ($G = (V, E, A)$) are coordinated through explicit separation of **Topology Selection (`DACT-TSE`)**, **Topology Consensus (`DACT-TCE`)**, deterministic policy/graph safety validation, and staged **Topology Morphing (`DACT-TMR`)** with rollback.
- **AOCS, `FITUR.md` Feature Packs & DACT Service Runtime (DSR):** The **Agent Operational & Capability System (AOCS)** indexes [`OPERASI.md`](AUDIT/DACT_PoC_Waterfall_Scaffold_v0.5.0/operational/OPERASI.md) and progressively loads Feature Packs whose human-readable entrypoint is [`FITUR.md`](AUDIT/DACT_PoC_Waterfall_Scaffold_v0.5.0/docs/FEATURE_PACK_AND_FITUR_SPEC.md). Strict **Knowledge–Execution–Governance Separation** ensures Markdown knowledge never executes code or grants permissions. Under accepted [`ADR-020`](AUDIT/DACT_PoC_Waterfall_Scaffold_v0.5.0/docs/ADR/ADR-020-Feature-Provided-Runtime-Adapter.md), Feature Packs may declare runtime adapter bindings governed by AOCS resolution, DSR's shared [`ADAPTER_LIFECYCLE_CONTRACT.md`](AUDIT/DACT_PoC_Waterfall_Scaffold_v0.5.0/docs/ADAPTER_LIFECYCLE_CONTRACT.md), and authoritative Harness policy, supporting **Dynamic Feature Composition (DFC)** without hard-coding a closed service catalogue into DACT Core.
- **Role Symmetry & Many-to-Many Session Isolation:** Every conforming Harness exposes both connector and listener capabilities, keeping `Initiator/Responder`, `Client/Service Provider`, and `Sender/Receiver` as distinct contextual roles across independent concurrent inbound ($N$) and outbound ($M$) sessions with admission control, quotas, and backpressure.
- **Ephemeral Communication Runtime (ECR) & Safe Fingerprints (`CF` / `DTF`):** Session-specific profile compositions run in a bounded lifecycle and are sanitized on close, retaining secret-free **Communication Fingerprints (CF)** and **Dynamic Topology Fingerprints (DTF)** for audit and revalidated reconstruction.

---

## Ringkasan Proyek (Bahasa Indonesia)

Repositori ini berisi makalah konseptual **DACT (Dynamic Agent Communication Transport) v0.5** beserta kerangka kerja (*scaffold*) implementasi PoC berbasis **Rust** yang disusun menggunakan metodologi **Waterfall** secara bertahap dan teraudit.

Proyek ini merancang **Agent Harness** yang simetris secara peran, mendukung komunikasi *many-to-many* terisolasi, orkestrasi topologi *overlay* berbasis konsensus, pemuatan pengetahuan operasional secara progresif melalui **AOCS** dan **`FITUR.md`**, serta runtime layanan generik (**DSR**) dengan pemisahan tegas antara **Pengetahuan (*Knowledge*)**, **Eksekusi (*Execution*)**, dan **Tata Kelola Kebijakan (*Governance*)**.

Saat ini proyek masih berada pada **Fase 1 (*Requirements Analysis — NOT YET APPROVED*)**: seluruh komponen Rust masih berupa *crate skeleton* dan kontrak arsitektural sebelum memasuki fase desain rinci dan implementasi.

---

## Repository Structure

```text
almudayaProtocol/
├── DACT_White_Paper_English_Publication_Edition_v0.5.pdf        # Authoritative consolidated v0.5 baseline (29 pp., EN)
├── DACT_White_Paper_Conceptual_and_Technical_Architecture_v0.5.pdf # Evolutionary edition v0.1–v0.5 (47 pp., ID + EN)
├── AUDIT/                                                         # Latest active baseline (v0.5.0) & Phase 1 audit bundle
│   ├── DACT_PoC_Waterfall_Scaffold_v0.5.0/                        # Active 28-crate Rust workspace & Waterfall spec scaffold
│   ├── DACT_Requirements_Audit_WhitePaper_v0.5_Scaffold_v0.5.0.md # 38-area requirements traceability audit
│   └── DACT_Audit_Findings_Register_v0.5.0.md                     # 15 open audit findings (AUD-01..AUD-15)
├── DACT_PoC_Waterfall_Scaffold_v0.4.0/                            # Prior Waterfall scaffold snapshot (evolutionary reference)
├── LICENSE                                                        # MIT License (root repository)
└── README.md                                                      # Repository overview and navigation guide
```

| Artifact | Purpose & Scope |
|---|---|
| [`DACT_White_Paper_English_Publication_Edition_v0.5.pdf`](DACT_White_Paper_English_Publication_Edition_v0.5.pdf) | Authoritative English publication edition consolidating DACT v0.1–v0.5 (Chapters 1–29). |
| [`DACT_White_Paper_Conceptual_and_Technical_Architecture_v0.5.pdf`](DACT_White_Paper_Conceptual_and_Technical_Architecture_v0.5.pdf) | Full evolutionary edition preserving v0.1–v0.4 Indonesian chapters alongside v0.5 English supplementary chapters (Chapters 25–29). |
| [`AUDIT/DACT_PoC_Waterfall_Scaffold_v0.5.0/`](AUDIT/DACT_PoC_Waterfall_Scaffold_v0.5.0/README.md) | **Active working scaffold** updating the 28-crate Rust workspace to `0.5.0`, incorporating accepted [`ADR-020`](AUDIT/DACT_PoC_Waterfall_Scaffold_v0.5.0/docs/ADR/ADR-020-Feature-Provided-Runtime-Adapter.md), [`ADAPTER_LIFECYCLE_CONTRACT.md`](AUDIT/DACT_PoC_Waterfall_Scaffold_v0.5.0/docs/ADAPTER_LIFECYCLE_CONTRACT.md), AOCS/DSR module boundaries, and [`PHASE_01_GATE_REVIEW.md`](AUDIT/DACT_PoC_Waterfall_Scaffold_v0.5.0/docs/PHASE_01_GATE_REVIEW.md). |
| [`AUDIT/DACT_Requirements_Audit_WhitePaper_v0.5_Scaffold_v0.5.0.md`](AUDIT/DACT_Requirements_Audit_WhitePaper_v0.5_Scaffold_v0.5.0.md) | Comprehensive requirements traceability audit across 38 requirement areas (`BASE-01`–`PERF-01`) and White Paper v0.5 Chapters 25–29 (`RSA`, `M2M`, `FEAT`, `SRV`, `DFC`). |
| [`AUDIT/DACT_Audit_Findings_Register_v0.5.0.md`](AUDIT/DACT_Audit_Findings_Register_v0.5.0.md) | Register of 15 open Phase 1 findings (`AUD-01`–`AUD-15`) covering SRS baseline drift, traceability gaps, identity provisioning, wire/stream contracts, ECR/JIT isolation, and schema alignment. |
| [`DACT_PoC_Waterfall_Scaffold_v0.4.0/`](DACT_PoC_Waterfall_Scaffold_v0.4.0/README.md) | Prior `0.4.0` scaffold snapshot retained for audit comparison and traceability. |

---

## Project Status, Waterfall Gate & Claim Boundaries

- **Current Phase Gate:** **Phase 1 — Requirements Analysis (`NOT YET APPROVED`)**. Phases 2–7 (*System Architecture*, *Detailed Design*, *Implementation*, *Integration Testing*, *System Testing & Audit*, and *Release*) remain blocked pending closure of `AUD-01`–`AUD-15` (including an `SRS v0.5.1` baseline and complete traceability matrix) and explicit project-owner sign-off. See [`AUDIT/DACT_PoC_Waterfall_Scaffold_v0.5.0/PROJECT_STATUS.md`](AUDIT/DACT_PoC_Waterfall_Scaffold_v0.5.0/PROJECT_STATUS.md) and [`PHASE_01_GATE_REVIEW.md`](AUDIT/DACT_PoC_Waterfall_Scaffold_v0.5.0/docs/PHASE_01_GATE_REVIEW.md).
- **Non-Implementation Boundary:** Both scaffolds contain documentation, schemas, operational examples, and minimal Rust crate skeletons/placeholders (`28` workspace crates in [`Cargo.toml`](AUDIT/DACT_PoC_Waterfall_Scaffold_v0.5.0/Cargo.toml))—**not** a functioning DACT protocol implementation.
- **Verification Limits:** Cargo compilation, unit/integration tests, load tests, security tests, and interoperability checks are **NOT VERIFIED** in these scaffolds.
- **Security & Non-Execution Limits:** Sample Feature Packs (`FITUR.md` / `feature.json`) are unsigned, documentation-only examples. No remote pack installation, arbitrary native code execution, custom cryptography, or autonomous firewall/router mutation is implemented.

---

## Recommended Reading Order

1. [`DACT_White_Paper_English_Publication_Edition_v0.5.pdf`](DACT_White_Paper_English_Publication_Edition_v0.5.pdf) — Understand the consolidated conceptual and technical architecture.
2. [`AUDIT/DACT_PoC_Waterfall_Scaffold_v0.5.0/AGENTS.md`](AUDIT/DACT_PoC_Waterfall_Scaffold_v0.5.0/AGENTS.md) & [`PROJECT_STATUS.md`](AUDIT/DACT_PoC_Waterfall_Scaffold_v0.5.0/PROJECT_STATUS.md) — Review development constraints, security invariants, and phase gates.
3. [`AUDIT/DACT_Requirements_Audit_WhitePaper_v0.5_Scaffold_v0.5.0.md`](AUDIT/DACT_Requirements_Audit_WhitePaper_v0.5_Scaffold_v0.5.0.md) & [`AUDIT/DACT_Audit_Findings_Register_v0.5.0.md`](AUDIT/DACT_Audit_Findings_Register_v0.5.0.md) — Review open gaps (`AUD-01`–`AUD-15`) and Phase 1 exit criteria (`SRS v0.5.1`).
4. [`AUDIT/DACT_PoC_Waterfall_Scaffold_v0.5.0/docs/ADR/ADR-020-Feature-Provided-Runtime-Adapter.md`](AUDIT/DACT_PoC_Waterfall_Scaffold_v0.5.0/docs/ADR/ADR-020-Feature-Provided-Runtime-Adapter.md) & [`ADAPTER_LIFECYCLE_CONTRACT.md`](AUDIT/DACT_PoC_Waterfall_Scaffold_v0.5.0/docs/ADAPTER_LIFECYCLE_CONTRACT.md) — Understand the latest accepted adapter governance boundary.
5. [`AUDIT/DACT_PoC_Waterfall_Scaffold_v0.5.0/docs/PHASE_01_GATE_REVIEW.md`](AUDIT/DACT_PoC_Waterfall_Scaffold_v0.5.0/docs/PHASE_01_GATE_REVIEW.md) — Check the exact closure checklist required before Phase 1 approval.

---

## Authors, Affiliations & License

- **Collective Author / Contributors:** DACT Research and Development Team; Aslan Alwi and collaborating researchers and developers (*Almudaya Research Institute · Almudaya Quantum Labs · Universitas Muhammadiyah Ponorogo*). Institutional affiliations denote project affiliations and do not, by themselves, imply formal institutional endorsement.
- **License:** The root repository is licensed under the **MIT License** ([`LICENSE`](LICENSE)). Note that the inner Cargo workspace scaffolds (`DACT_PoC_Waterfall_Scaffold_v0.4.0/Cargo.toml` and `AUDIT/DACT_PoC_Waterfall_Scaffold_v0.5.0/Cargo.toml`) currently declare `Apache-2.0` pending Phase 1 configuration normalization.
