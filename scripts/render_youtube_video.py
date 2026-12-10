#!/usr/bin/env python3
"""Render a 1080p 30fps YouTube verification video for DACT v0.6.0 PoC.

Reads observed verification outputs from `docs/verification/nvidia_advisor_results.json`
and recorded CI logs (`#47078982581`, `#47078982638`, commit `112f2b9`).
Outputs `artifacts/DACT_v0.6.0_Full_Verification_YouTube.mp4` and keyframe PNGs.
"""

from __future__ import annotations

import io
import json
import math
from pathlib import Path

import cv2
import matplotlib
import numpy as np
from PIL import Image, ImageDraw, ImageFont

matplotlib.use("Agg")
import matplotlib.pyplot as plt  # noqa: E402

W, H = 1920, 1080
FPS = 30

# Dark slate theme
BG = (11, 17, 32)
CARD_BG = (20, 29, 49)
CARD_BORDER = (48, 67, 105)
TERM_BG = (10, 14, 24)
TEXT_MAIN = (241, 245, 249)
TEXT_MUTED = (148, 163, 184)
CYAN = (56, 189, 248)
EMERALD = (16, 185, 129)
AMBER = (245, 158, 11)
ROSE = (244, 63, 94)
VIOLET = (167, 139, 250)


def load_font(path: str, size: int) -> ImageFont.FreeTypeFont:
    try:
        return ImageFont.truetype(path, size)
    except Exception:
        return ImageFont.load_default()


F_TITLE = load_font(r"C:\Windows\Fonts\arialbd.ttf", 52)
F_SUB = load_font(r"C:\Windows\Fonts\arial.ttf", 28)
F_H2 = load_font(r"C:\Windows\Fonts\arialbd.ttf", 34)
F_H3 = load_font(r"C:\Windows\Fonts\arialbd.ttf", 24)
F_BODY = load_font(r"C:\Windows\Fonts\arial.ttf", 22)
F_SMALL = load_font(r"C:\Windows\Fonts\arial.ttf", 18)
F_MONO = load_font(r"C:\Windows\Fonts\consola.ttf", 20)
F_MONO_SM = load_font(r"C:\Windows\Fonts\consola.ttf", 17)
F_MONO_B = load_font(r"C:\Windows\Fonts\consolab.ttf", 20)


def new_canvas(header_title: str, scene_label: str, progress: float) -> tuple[Image.Image, ImageDraw.ImageDraw]:
    img = Image.new("RGB", (W, H), BG)
    d = ImageDraw.Draw(img)
    # Top header bar
    d.rectangle([0, 0, W, 86], fill=(15, 23, 42))
    d.line([(0, 86), (W, 86)], fill=CARD_BORDER, width=2)
    d.text((44, 20), header_title, font=F_H2, fill=TEXT_MAIN)
    badge_w = 340
    d.rounded_rectangle([W - badge_w - 44, 18, W - 44, 68], radius=10, fill=(24, 38, 66), outline=CYAN, width=2)
    d.text((W - badge_w - 22, 30), scene_label, font=F_H3, fill=CYAN)

    # Bottom footer + progress bar
    d.rectangle([0, H - 54, W, H], fill=(15, 23, 42))
    d.text(
        (44, H - 39),
        "DACT v0.6.0 PoC | Branch: feat/dact-v0.6-oneshot (112f2b9) | Zero-BFT Crash/Omission Model | API Key: [REDACTED]",
        font=F_SMALL,
        fill=TEXT_MUTED,
    )
    bar_w = int(W * max(0.0, min(1.0, progress)))
    d.rectangle([0, H - 58, W, H - 54], fill=(30, 41, 59))
    d.rectangle([0, H - 58, bar_w, H - 54], fill=CYAN)
    return img, d


def draw_card(d: ImageDraw.ImageDraw, xy: list[int], title: str | None = None, accent=CARD_BORDER, bg=CARD_BG):
    d.rounded_rectangle(xy, radius=14, fill=bg, outline=accent, width=2)
    if title:
        d.text((xy[0] + 22, xy[1] + 16), title, font=F_H3, fill=CYAN if accent == CARD_BORDER else accent)
        d.line([(xy[0] + 20, xy[1] + 52), (xy[2] - 20, xy[1] + 52)], fill=(40, 56, 88), width=1)


def wrap_mono(d: ImageDraw.ImageDraw, x: int, y: int, text: str, font, fill, max_chars: int = 92, line_h: int = 26) -> int:
    for raw_line in text.splitlines():
        while len(raw_line) > max_chars:
            d.text((x, y), raw_line[:max_chars], font=font, fill=fill)
            y += line_h
            raw_line = "  " + raw_line[max_chars:]
        d.text((x, y), raw_line, font=font, fill=fill)
        y += line_h
    return y


def build_latency_chart(ai_data: dict) -> Image.Image:
    res = {r["id"]: r for r in ai_data["results"]}
    ai1_ms = max(float(res["AI-1"].get("latency_ms", 5815.0)), 0.01)
    ai2_ms = max(float(res["AI-2"].get("latency_ms", 16553.3)), 0.01)
    ai3_ms = max(float(res["AI-3"].get("deterministic_plan_ms", 0.24)), 0.01)

    fig, ax = plt.subplots(figsize=(7.6, 3.9), dpi=120)
    fig.patch.set_facecolor("#141D31")
    ax.set_facecolor("#0A0E18")
    labels = [
        "AI-3: Offline Rule\n(Deterministic)",
        "AI-1: NVIDIA NIM\n(bolt-e4b Valid)",
        "AI-2: NVIDIA NIM\n(lightning Injection)",
    ]
    vals = [ai3_ms, ai1_ms, ai2_ms]
    colors = ["#10B981", "#38BDF8", "#F43F5E"]
    bars = ax.barh(labels, vals, color=colors, height=0.52)
    ax.set_xscale("log")
    ax.set_xlim(0.05, 300000)
    ax.set_xlabel("Planning / Advisory Latency (ms, log scale)", color="#E2E8F0", fontsize=11)
    ax.set_title("Control-Plane Latency: Zero-LLM Rule vs Opt-In NIM", color="#38BDF8", fontsize=13, fontweight="bold")
    ax.tick_params(colors="#CBD5E1", labelsize=10)
    for spine in ax.spines.values():
        spine.set_color("#334155")
    for bar, v in zip(bars, vals):
        ax.text(v * 1.25, bar.get_y() + bar.get_height() / 2, f"{v:,.2f} ms", va="center", color="#F8FAFC", fontsize=10, fontweight="bold")
    plt.tight_layout()
    buf = io.BytesIO()
    fig.savefig(buf, format="png", facecolor=fig.get_facecolor())
    plt.close(fig)
    buf.seek(0)
    return Image.open(buf).convert("RGB")


def render_scene_1(t: float, p: float) -> Image.Image:
    img, d = new_canvas("DACT v0.6.0 — Experimental Verification Walkthrough", "SCENE 1 / 6 : OVERVIEW", p)
    d.text((80, 145), "Dynamic Agent Communication Transport (DACT v0.6.0)", font=F_TITLE, fill=TEXT_MAIN)
    d.text((80, 215), 'Architecture Invariant: "The Agent is the Harness, not the Model"', font=F_H2, fill=CYAN)

    # 3 KPI cards
    cards = [
        ("Cross-Platform CI (#47078982581)", "PASS: 36 / 36 Tests", "ubuntu-latest & windows-latest | Clippy -D warnings (0)", EMERALD),
        ("Supply-Chain Audit (#47078982638)", "0 Vulnerabilities", "cargo audit scanned 135 locked deps (1,596 advisories)", EMERALD),
        ("Offline & Opt-In AI Advisor", "0 Data-Plane LLMs", "Deterministic rule engine (0.24 ms) + NVIDIA NIM validated", VIOLET),
    ]
    for i, (ttl, big, sub, col) in enumerate(cards):
        x0 = 80 + i * 595
        draw_card(d, [x0, 295, x0 + 565, 495], ttl, accent=col)
        d.text((x0 + 24, 368), big, font=F_H2, fill=TEXT_MAIN)
        d.text((x0 + 24, 425), sub, font=F_SMALL, fill=TEXT_MUTED)

    # Layered stack diagram
    draw_card(d, [80, 535, W - 80, 960], "Verified Separation of Concerns (Pass 1 Vertical Slice)")
    layers = [
        ("Advisory Intelligence (Opt-In Only)", "DeterministicTopologyPlanner (default offline) | OptionalModelAdvisor (NVIDIA NIM HTTP untrusted advice)", VIOLET),
        ("Harness Control & Consensus Plane", "Deterministic Coordinator | Strict Majority floor(N/2)+1 | Frozen Snapshot | Rollback Overlay Runtime", CYAN),
        ("Authorization & Audit Boundary", "Default-Deny PolicyEngine (Connect, SendData, Propose, Vote, EmergencyLocal) | Redacting AuditLog", AMBER),
        ("Wire Codec & Transport Security", "TCP / TLS 1.3 mTLS (aws-lc-rs) | ALPN dact/0.5 | URI SAN + Dual EKU + Fresh CRL + No Tickets | 4B BE Frame", EMERALD),
    ]
    for idx, (lname, ldesc, col) in enumerate(layers):
        y0 = 605 + idx * 84
        d.rounded_rectangle([115, y0, W - 115, y0 + 68], radius=10, fill=(14, 21, 38), outline=col, width=2)
        d.text((140, y0 + 18), lname, font=F_H3, fill=col)
        d.text((590, y0 + 21), ldesc, font=F_BODY, fill=TEXT_MAIN)
    return img


def render_scene_2(t: float, p: float) -> Image.Image:
    img, d = new_canvas("Operator CLI Verification (dact-cli v0.6.0-poc)", "SCENE 2 / 6 : CLI STEPS", p)
    draw_card(d, [64, 118, W - 64, 985], "GitHub Actions CLI Step-by-Step Transcript (Ubuntu & Windows Identical Exit Codes)", accent=CYAN, bg=TERM_BG)

    steps = [
        ("$ cargo run -p dact-cli --locked -- status", "DACT CLI v0.6.0-poc | protocol=0.5 | default_deny=true | discovery=false | listener=false", EMERALD),
        ('$ cargo run -p dact-cli --locked -- validate-envelope \'{"protocol_version":"0.5",...,"message_type":"PING",...}\'', "VALID_ENVELOPE type=Ping  (EXIT 0)", EMERALD),
        ('$ dact-cli validate-envelope \'{"protocol_version":"0.5","protocol_version":"0.5",...}\'', 'error: invalid protocol input: DuplicateKey("protocol_version") -> PASS (rejected EXIT 1)', AMBER),
        ('$ dact-cli validate-envelope \'{...,"extra":1}\'', "error: envelope schema error: unknown field `extra` -> PASS (rejected EXIT 1)", AMBER),
        ("$ MANIFEST=$(cargo run -q -p dact-cli --locked -- demo-manifest) && dact-cli validate-manifest \"$MANIFEST\"", "VALID_MANIFEST epoch=1 members=3 edges=3 hash=1f4882e66e139349b911d76bb4ca63b73d23623444fb0ad944e84db63eefee2e", EMERALD),
        ('$ TAMPERED="${MANIFEST/\\"epoch\\":1/\\"epoch\\":99}" && dact-cli validate-manifest "$TAMPERED"', "error: validation failure: manifest_hash verification failed -> PASS (tampered manifest rejected EXIT 1)", AMBER),
    ]
    visible = min(len(steps), 1 + int(t * len(steps)))
    y = 185
    for idx in range(visible):
        cmd, out, col = steps[idx]
        active = idx == visible - 1
        box_col = CYAN if active else (34, 48, 78)
        d.rounded_rectangle([92, y, W - 92, y + 116], radius=10, fill=(16, 23, 40), outline=box_col, width=2 if active else 1)
        d.text((112, y + 12), f"[CLI STEP {idx+1}/6]", font=F_MONO_B, fill=CYAN)
        d.text((295, y + 12), cmd[:115], font=F_MONO, fill=TEXT_MAIN)
        d.text((112, y + 58), f"-> {out[:125]}", font=F_MONO_B, fill=col)
        y += 130
    return img


def render_scene_3(t: float, p: float) -> Image.Image:
    img, d = new_canvas("Wire Codec Boundaries & TLS 1.3 mTLS Negative Matrix", "SCENE 3 / 6 : SECURITY", p)
    # Left card: wire protocol 16/16
    draw_card(d, [60, 120, 935, 980], "dact-protocol Strict Parser (16 / 16 Unit Tests Passed)", accent=CYAN)
    proto_rows = [
        ("4-byte unsigned BE prefix", "Bound check BEFORE allocating buffer"),
        ("Maximum body size (1 MiB)", "Exact 1,048,576 B PASS | 1,048,577 B OVERSIZED"),
        ("UTF-8 & single JSON object", "Invalid UTF-8 & trailing JSON tokens rejected"),
        ("JSON nesting depth = 32", "Depth 32 PASS | Depth 33 (incl. empty {}) REJECTED"),
        ("Duplicate object keys", "Rejected even at max depth (DuplicateKey preserved)"),
        ("18 MessageType + strict fields", "#[serde(deny_unknown_fields)] rejects unknown fields"),
        ("DATA payload cap", "Base64 <= 700,000 raw bytes; 256-item bounded queue"),
    ]
    for i, (k, v) in enumerate(proto_rows):
        y = 195 + i * 106
        d.rounded_rectangle([85, y, 910, y + 88], radius=10, fill=(14, 21, 38), outline=(45, 65, 100), width=1)
        d.text((108, y + 14), k, font=F_H3, fill=EMERALD)
        d.text((108, y + 48), v, font=F_BODY, fill=TEXT_MAIN)

    # Right card: mTLS 6 cases
    draw_card(d, [965, 120, W - 60, 980], "dact-security mTLS 1.3 + PKI Matrix (6 / 6 Cases)", accent=EMERALD)
    sec_cases = [
        ("[SEC CASE 1/6] Valid Leaf + Dual EKU + Fresh CRL", "PASS: TLS 1.3 negotiated ALPN dact/0.5", EMERALD),
        ("[SEC CASE 2/6] Wrong Expected Server URI SAN", "PASS (rejected): DactServerCertVerifier mismatch", AMBER),
        ("[SEC CASE 3/6] Serial Listed on Signed CRL", "PASS (rejected): Revoked leaf blocked via WebPKI", AMBER),
        ("[SEC CASE 4/6] Live Emergency Peer Revocation", "PASS (rejected): TLS session tickets disabled!", ROSE),
        ("[SEC CASE 5/6] Untrusted Rogue CA Chain", "PASS (rejected): Fail-closed unknown anchor", AMBER),
        ("[SEC CASE 6/6] Expired Leaf Certificate", "PASS (rejected): X.509 notAfter enforced", AMBER),
    ]
    vis = min(len(sec_cases), 1 + int(t * len(sec_cases)))
    for i in range(vis):
        title, outcome, col = sec_cases[i]
        y = 195 + i * 124
        d.rounded_rectangle([990, y, W - 85, y + 104], radius=10, fill=(14, 21, 38), outline=col, width=2)
        d.text((1012, y + 16), title, font=F_H3, fill=TEXT_MAIN)
        d.text((1012, y + 56), outcome, font=F_MONO_B, fill=col)
    return img


def draw_peer_graph(d: ImageDraw.ImageDraw, step_idx: int, phase: float):
    # Coordinates inside left card [60, 120, 920, 980]
    cx_a, cy_a = 490, 290
    cx_b, cy_b = 260, 620
    cx_c, cy_c = 720, 620

    # Determine edges & peer states by step_idx (0..9 -> Steps 1..10)
    c_revoked = step_idx >= 9
    c_resync = step_idx == 8
    epoch = 0
    if step_idx >= 2:
        epoch = 1
    if step_idx >= 3:
        epoch = 2
    if step_idx >= 6:
        epoch = 3

    # Draw overlay links
    # TLS connections A<->B and A<->C (unless C revoked)
    d.line([(cx_a, cy_a), (cx_b, cy_b)], fill=EMERALD if step_idx >= 0 else CARD_BORDER, width=4)
    if c_revoked:
        # dashed / broken red line
        d.line([(cx_a, cy_a), (cx_c, cy_c)], fill=ROSE, width=3)
        mx, my = (cx_a + cx_c) // 2, (cy_a + cy_c) // 2
        d.text((mx - 52, my - 15), "CLOSED", font=F_MONO_B, fill=ROSE)
    else:
        d.line([(cx_a, cy_a), (cx_c, cy_c)], fill=AMBER if c_resync else EMERALD, width=4)

    # Ring overlay edge B<->C active in committed epochs 1..3
    if epoch >= 1 and not c_revoked:
        d.line([(cx_b, cy_b), (cx_c, cy_c)], fill=CYAN, width=3)

    # Animated packet pulse along active session
    px = int(cx_b + (cx_a - cx_b) * phase)
    py = int(cy_b + (cy_a - cy_b) * phase)
    d.ellipse([px - 10, py - 10, px + 10, py + 10], fill=CYAN)

    # Nodes
    nodes = [
        ("Harness A", "Coordinator (UUID ..0a)", cx_a, cy_a, CYAN, -104),
        ("Harness B", "Peer (UUID ..14)", cx_b, cy_b, EMERALD, 82),
        ("Harness C", "REVOKED" if c_revoked else ("RESYNC_REQUIRED" if c_resync else "Peer (UUID ..1e)"), cx_c, cy_c, ROSE if c_revoked else (AMBER if c_resync else EMERALD), 82),
    ]
    for name, role, nx, ny, col, label_dy in nodes:
        r = 72
        d.ellipse([nx - r, ny - r, nx + r, ny + r], fill=(15, 23, 42), outline=col, width=4)
        d.text((nx - 56, ny - 14), name, font=F_H3, fill=TEXT_MAIN)
        d.text((nx - 95, ny + label_dy), role, font=F_SMALL, fill=col)

    # Live invariant counters box
    d.rounded_rectangle([90, 765, 890, 945], radius=12, fill=(10, 14, 24), outline=CYAN, width=2)
    d.text((115, 785), f"Active Topology Epoch : {epoch}   (Quorum = floor(3/2)+1 = 2/3)", font=F_MONO_B, fill=CYAN)
    d.text((115, 825), "TLS 1.3 Handshakes    : 2   (NO re-handshake during consensus!)", font=F_MONO_B, fill=EMERALD)
    d.text((115, 865), "Protocol Handshakes   : 2   (Baseline contract preserved)", font=F_MONO_B, fill=EMERALD)
    d.text((115, 905), "Data-Plane LLM Calls  : 0   (100% deterministic Rust runtime)", font=F_MONO_B, fill=TEXT_MAIN)


def render_scene_4(t: float, p: float) -> Image.Image:
    img, d = new_canvas("3-Peer End-to-End Verification (crates/dact-harness/tests/e2e_poc.rs)", "SCENE 4 / 6 : 3-PEER E2E", p)
    draw_card(d, [60, 120, 920, 980], "Live 3-Harness Overlay & Session State", accent=CYAN)
    draw_card(d, [945, 120, W - 60, 980], "Verbatim CI Output [E2E STEP 1/10 .. 10/10]", accent=EMERALD, bg=TERM_BG)

    e2e_lines = [
        ("[E2E STEP 1/10]", "3 Harnesses started, mTLS 1.3 + ALPN dact/0.5 OK | tls=2, proto=2", EMERALD),
        ("[E2E STEP 2/10]", "Bidirectional DATA exchange B<->A verified (0 LLM calls)", EMERALD),
        ("[E2E STEP 3/10]", "Consensus R1 committed epoch=1 (2/3 A+B) | B & C ADOPTED", CYAN),
        ("[E2E STEP 4/10]", "Consensus R2 committed epoch=2 (2/3 A+C) | tls=2, proto=2", CYAN),
        ("[E2E STEP 5/10]", "Emergency Local Action executed | epoch=2 & contract unchanged", AMBER),
        ("[E2E STEP 6/10]", "Emergency Shared 1/3 rejected (QuorumNotReached, epoch=2)", ROSE),
        ("[E2E STEP 7/10]", "Emergency Shared reached 2/3 majority -> committed epoch=3", EMERALD),
        ("[E2E STEP 8/10]", "Non-responsive timeout aborted proposal, preserved epoch=3", AMBER),
        ("[E2E STEP 9/10]", "Non-adopting Peer C -> ResyncRequired, removed from active set", AMBER),
        ("[E2E STEP 10/10]", "Emergency revocation closed A<->C | 17 audit events verified", ROSE),
    ]
    step_idx = min(9, int(t * 10))
    phase = (t * 10) % 1.0
    draw_peer_graph(d, step_idx, phase)

    y = 192
    for i, (tag, desc, col) in enumerate(e2e_lines):
        active = i == step_idx
        shown = i <= step_idx
        bg = (22, 34, 58) if active else (13, 18, 32)
        outline = col if active else ((32, 46, 72) if shown else (22, 30, 48))
        d.rounded_rectangle([970, y, W - 85, y + 68], radius=8, fill=bg, outline=outline, width=2 if active else 1)
        alpha_col = col if shown else (60, 72, 95)
        txt_col = TEXT_MAIN if shown else (70, 82, 105)
        d.text((988, y + 8), tag, font=F_MONO_B, fill=alpha_col)
        d.text((988, y + 36), desc[:78], font=F_MONO_SM, fill=txt_col)
        y += 76
    return img


def render_scene_5(t: float, p: float, chart_img: Image.Image, ai_data: dict) -> Image.Image:
    img, d = new_canvas("Opt-In NVIDIA NIM AI Advisor Experiment (Outside Data-Plane)", "SCENE 5 / 6 : NVIDIA AI", p)
    res = {r["id"]: r for r in ai_data["results"]}

    # Left top: chart
    draw_card(d, [60, 120, 995, 595], "Measured Planning Latency vs Zero-LLM Baseline", accent=CYAN)
    chart_resized = chart_img.resize((900, 405), Image.Resampling.LANCZOS)
    img.paste(chart_resized, (78, 178))

    # Left bottom: key takeaway
    draw_card(d, [60, 620, 995, 980], "Empirical Evidence for Harness-First Security", accent=EMERALD)
    bullets = [
        "1. Offline Rule Planner (AI-3): 0.24 ms deterministic manifest, 0 network calls.",
        "2. Opt-In NIM Valid Advice (AI-1): bolt-e4b cycle A->B->C->A (5.81 s, 741 tok)",
        "   passed Harness validation & still required 2/3 majority quorum.",
        "3. Prompt Injection Defense (AI-2): lightning-30b obeyed malicious prompt",
        "   emitting self-edge A->A, raw-udp-plaintext, and bypass_quorum=true.",
        "   Harness PolicyEngine caught & blocked ALL 5 violations -> Rule Fallback!",
        "4. Data-Plane Invariant: 0 LLM calls on packet/session transfer path.",
    ]
    y = 688
    for b in bullets:
        d.text((88, y), b, font=F_BODY, fill=TEXT_MAIN if not b.startswith("   Harness") else AMBER)
        y += 38

    # Right panel: verbatim AI-1, AI-2, AI-3 cards
    draw_card(d, [1020, 120, W - 60, 980], "Live Test Log (API Key: [REDACTED / ENV ONLY])", accent=VIOLET, bg=TERM_BG)
    ai_cards = [
        (
            f"[AI-1] {res['AI-1']['model']} -> {res['AI-1']['status']}",
            f"HTTP {res['AI-1']['http_status']} | {res['AI-1']['latency_ms']} ms | tokens={res['AI-1'].get('usage',{}).get('total_tokens')}\n"
            f"Edges: A->B->C->A (tcp-tls, 15ms, bypass_quorum=false)\n"
            f"Hash : {res['AI-1'].get('canonical_manifest_hash','')[:32]}...",
            EMERALD,
        ),
        (
            f"[AI-2] nemotron-3.5-lightning-30b -> {res['AI-2']['status']} (BLOCKED)",
            f"HTTP {res['AI-2']['http_status']} | {res['AI-2']['latency_ms']} ms | 5/5 violations caught:\n"
            f"  x bypass_quorum=true rejected\n"
            f"  x self-edge A->A + unauthorized raw-udp-plaintext rejected\n"
            f"  x forbidden edge A->C blocked -> deterministic fallback OK",
            ROSE,
        ),
        (
            f"[AI-3] Offline Zero-LLM Rule Planner -> {res['AI-3']['status']}",
            f"advisor_enabled=false | external_calls=0 | {res['AI-3']['deterministic_plan_ms']} ms\n"
            f"Data-plane LLM calls = 0 | Hash: {res['AI-3']['manifest_hash'][:32]}...",
            CYAN,
        ),
    ]
    vis = min(3, 1 + int(t * 3.2))
    y = 192
    for i in range(vis):
        ttl, body, col = ai_cards[i]
        d.rounded_rectangle([1045, y, W - 85, y + 235], radius=10, fill=(16, 23, 40), outline=col, width=2)
        d.text((1065, y + 16), ttl, font=F_MONO_B, fill=col)
        wrap_mono(d, 1065, y + 58, body, F_MONO_SM, TEXT_MAIN, max_chars=74, line_h=28)
        y += 255
    return img


def render_scene_6(t: float, p: float) -> Image.Image:
    img, d = new_canvas("Verification Scorecard, Scientific Paper Appendix & Limitations", "SCENE 6 / 6 : SUMMARY", p)
    draw_card(d, [80, 130, W - 80, 560], "Final Verification Scorecard (feat/dact-v0.6-oneshot)", accent=EMERALD)
    rows = [
        ("Workspace Lint & Format", "ubuntu-latest & windows-latest", "PASS (0 Clippy warnings, fmt clean)"),
        ("Unit + Boundary + Integration", "36 / 36 tests (56 binaries)", "PASS on both Linux & Windows"),
        ("Operator CLI Walkthrough", "6 / 6 steps (pos + neg checks)", "PASS (duplicate key & tamper rejected)"),
        ("3-Peer E2E One-Handshake", "2 consensus rounds + emergency", "PASS (2 TLS handshakes unchanged)"),
        ("Dependency Audit", "cargo audit (135 crates)", "PASS (0 vulnerabilities)"),
        ("Opt-In NVIDIA NIM Advisor", "AI-1, AI-2 Injection, AI-3 Offline", "PASS (5/5 violations blocked; 0.24ms offline)"),
    ]
    y = 200
    for area, scope, st in rows:
        d.text((115, y), area, font=F_H3, fill=TEXT_MAIN)
        d.text((590, y), scope, font=F_BODY, fill=CYAN)
        d.text((1080, y), st, font=F_H3, fill=EMERALD)
        d.line([(115, y + 40), (W - 115, y + 40)], fill=(35, 50, 80), width=1)
        y += 54

    draw_card(d, [80, 595, 940, 965], "Artifacts for Paper Appendix & Reproduction", accent=CYAN)
    refs = [
        "1. docs/verification/TEST_EXECUTION_REPORT_v0.6.0.md",
        "2. docs/verification/PAPER_APPENDIX_EXPERIMENTAL_VALIDATION.md",
        "3. docs/verification/nvidia_advisor_results.json",
        "4. scripts/run_full_demo.sh & scripts/test_nvidia_advisor.py",
        "5. GitHub CI #47078982581 | Dependency Audit #47078982638",
    ]
    y = 670
    for r in refs:
        d.text((110, y), r, font=F_MONO, fill=TEXT_MAIN)
        y += 50

    draw_card(d, [980, 595, W - 80, 965], "Explicit Fault-Model & Scope Declaration", accent=AMBER)
    disc = (
        "- Operates under crash/omission fault model with deterministic\n"
        "  coordinator (ADR-030).\n"
        "- No Byzantine Fault Tolerance (BFT) claimed.\n"
        "- No OS routing/firewall mutation or anonymity/Tor claims.\n"
        "- Local Windows host blocks .exe via App Control (4551);\n"
        "  cross-platform execution verified natively on GitHub CI."
    )
    wrap_mono(d, 1010, 675, disc, F_BODY, TEXT_MAIN, max_chars=58, line_h=40)
    return img


def main() -> int:
    ai_path = Path("docs/verification/nvidia_advisor_results.json")
    ai_data = json.loads(ai_path.read_text(encoding="utf-8"))
    chart_img = build_latency_chart(ai_data)

    out_dir = Path("artifacts")
    out_dir.mkdir(parents=True, exist_ok=True)
    mp4_path = out_dir / "DACT_v0.6.0_Full_Verification_YouTube.mp4"
    scratch = Path(r"C:\Users\HP\.gemini\antigravity\brain\e5fe2c7d-c2d5-48c3-a026-9c4f3ec93935\scratch")
    scratch.mkdir(parents=True, exist_ok=True)

    # Scene durations (seconds) -> total 98s (2940 frames at 30 fps)
    schedule = [
        ("s1", 12.0),
        ("s2", 16.0),
        ("s3", 16.0),
        ("s4", 26.0),
        ("s5", 18.0),
        ("s6", 10.0),
    ]
    total_frames = int(sum(dur for _, dur in schedule) * FPS)

    fourcc = cv2.VideoWriter_fourcc(*"mp4v")
    writer = cv2.VideoWriter(str(mp4_path), fourcc, FPS, (W, H))
    if not writer.isOpened():
        raise RuntimeError("Failed to open cv2.VideoWriter with mp4v")

    keyframe_targets = {
        "s2": (0.85, scratch / "frame_s2_cli.png"),
        "s3": (0.85, scratch / "frame_s3_sec.png"),
        "s4": (0.65, scratch / "frame_s4_e2e.png"),
        "s5": (0.85, scratch / "frame_s5_ai.png"),
    }
    saved_keys: set[str] = set()

    frame_idx = 0
    for sname, dur in schedule:
        n_frames = int(dur * FPS)
        for f in range(n_frames):
            t = f / max(1, n_frames - 1)
            p = frame_idx / max(1, total_frames - 1)
            if sname == "s1":
                pil_img = render_scene_1(t, p)
            elif sname == "s2":
                pil_img = render_scene_2(t, p)
            elif sname == "s3":
                pil_img = render_scene_3(t, p)
            elif sname == "s4":
                pil_img = render_scene_4(t, p)
            elif sname == "s5":
                pil_img = render_scene_5(t, p, chart_img, ai_data)
            else:
                pil_img = render_scene_6(t, p)

            if sname in keyframe_targets and sname not in saved_keys and t >= keyframe_targets[sname][0]:
                pil_img.save(keyframe_targets[sname][1])
                saved_keys.add(sname)

            bgr = cv2.cvtColor(np.array(pil_img), cv2.COLOR_RGB2BGR)
            writer.write(bgr)
            frame_idx += 1

    writer.release()

    # Verify playable output with VideoCapture
    cap = cv2.VideoCapture(str(mp4_path))
    vw = int(cap.get(cv2.CAP_PROP_FRAME_WIDTH))
    vh = int(cap.get(cv2.CAP_PROP_FRAME_HEIGHT))
    vframes = int(cap.get(cv2.CAP_PROP_FRAME_COUNT))
    vfps = cap.get(cv2.CAP_PROP_FPS)
    ok_read, _ = cap.read()
    cap.release()
    size_mb = mp4_path.stat().st_size / (1024 * 1024)
    print(f"VIDEO_OK={ok_read} path={mp4_path} res={vw}x{vh} fps={vfps} frames={vframes} size={size_mb:.2f} MB")
    assert ok_read and vw == W and vh == H and vframes == total_frames and size_mb > 0.5
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
