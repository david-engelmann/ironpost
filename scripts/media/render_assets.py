#!/usr/bin/env python3
"""Deterministic brand SVG, social preview PNG, and real-output demo GIF generator for ironpost."""

from __future__ import annotations

import argparse
import json
import os
from pathlib import Path
import shutil
import struct
import subprocess
import tempfile
import time
import xml.etree.ElementTree as ET

REPO_ROOT = Path(__file__).resolve().parents[2]
DOCS_MEDIA = REPO_ROOT / "docs" / "media"
DOCS_ASSETS = REPO_ROOT / "docs" / "assets"
VERSION = "0.4.0"
VERSION_TAG = f"v{VERSION}"

THEMES = {
    "dark": {
        "bg0": "#0b101b",
        "bg1": "#0f172a",
        "bg2": "#0b1120",
        "surface": "#151f32",
        "surface2": "#131c2e",
        "frame": "#243247",
        "stroke": "#334155",
        "title": "#f8fafc",
        "head": "#e2e8f0",
        "body": "#cbd5e1",
        "muted": "#94a3b8",
        "accent": "#38bdf8",
        "accent2": "#818cf8",
        "blue_bg": "#0d2538",
        "blue_ink": "#7dd3fc",
        "teal_bg": "#112625",
        "teal_ink": "#5eead4",
        "green_bg": "#0c291a",
        "green_ink": "#86efac",
        "red_bg": "#311217",
        "red_ink": "#fca5a5",
        "purple_bg": "#1e1538",
        "purple_ink": "#ddd6fe",
        "amber_bg": "#2a2009",
        "amber_ink": "#fde68a",
    },
    "light": {
        "bg0": "#f8fafc",
        "bg1": "#f1f5f9",
        "bg2": "#e2e8f0",
        "surface": "#ffffff",
        "surface2": "#f1f5f9",
        "frame": "#cbd5e1",
        "stroke": "#cbd5e1",
        "title": "#0f172a",
        "head": "#1e293b",
        "body": "#334155",
        "muted": "#475569",
        "accent": "#0284c7",
        "accent2": "#4f46e5",
        "blue_bg": "#f0f9ff",
        "blue_ink": "#0369a1",
        "teal_bg": "#f0fdfa",
        "teal_ink": "#0f766e",
        "green_bg": "#f0fdf4",
        "green_ink": "#15803d",
        "red_bg": "#fef2f2",
        "red_ink": "#b91c1c",
        "purple_bg": "#f5f3ff",
        "purple_ink": "#6d28d9",
        "amber_bg": "#fffbeb",
        "amber_ink": "#b45309",
    },
}

FONT_SANS = 'ui-sans-serif, -apple-system, BlinkMacSystemFont, "Segoe UI", Helvetica, Arial, sans-serif'
FONT_MONO = 'ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, "Liberation Mono", monospace'


def render_lockup_svg(mode: str) -> str:
    p = THEMES[mode]
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 960 168" width="960" height="168" role="img" aria-label="ironpost {VERSION_TAG} brand lockup">
  <defs>
    <linearGradient id="ip-lk-bg-{mode}" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="{p['bg0']}"/>
      <stop offset="55%" stop-color="{p['bg1']}"/>
      <stop offset="100%" stop-color="{p['bg2']}"/>
    </linearGradient>
    <linearGradient id="ip-lk-acc-{mode}" x1="0" y1="0" x2="1" y2="0">
      <stop offset="0%" stop-color="{p['accent']}"/>
      <stop offset="100%" stop-color="{p['accent2']}"/>
    </linearGradient>
    <pattern id="ip-lk-grid-{mode}" width="24" height="24" patternUnits="userSpaceOnUse">
      <circle cx="2" cy="2" r="1" fill="{p['muted']}" fill-opacity="0.12"/>
    </pattern>
  </defs>
  <rect x="4" y="4" width="952" height="160" rx="18" fill="url(#ip-lk-bg-{mode})" stroke="{p['frame']}" stroke-width="1.5"/>
  <rect x="4" y="4" width="952" height="160" rx="18" fill="url(#ip-lk-grid-{mode})"/>
  <path d="M 24 4.75 L 936 4.75" stroke="url(#ip-lk-acc-{mode})" stroke-width="2.5" stroke-linecap="round"/>

  <rect x="34" y="34" width="84" height="84" rx="20" fill="{p['blue_bg']}" stroke="{p['accent']}" stroke-width="2"/>
  <path d="M 55 52 L 97 52 M 55 68 L 97 68 M 62 49 L 62 100 M 76 49 L 76 103 M 90 49 L 90 100" fill="none" stroke="{p['accent']}" stroke-width="3.2" stroke-linecap="round"/>

  <text x="142" y="78" font-family='{FONT_SANS}' font-size="44" font-weight="800" fill="{p['title']}" letter-spacing="-1.2">ironpost</text>
  <rect x="328" y="49" width="76" height="26" rx="13" fill="{p['blue_bg']}" stroke="{p['accent']}" stroke-width="1.2"/>
  <text x="366" y="66" text-anchor="middle" font-family='{FONT_MONO}' font-size="13" font-weight="700" fill="{p['blue_ink']}">{VERSION_TAG}</text>

  <text x="142" y="114" font-family='{FONT_SANS}' font-size="17" font-weight="500" fill="{p['muted']}">Deny-first tool-call firewall for shell, file, and network calls.</text>

  <rect x="650" y="42" width="276" height="32" rx="10" fill="{p['green_bg']}" stroke="{p['green_ink']}" stroke-width="1"/>
  <text x="788" y="62" text-anchor="middle" font-family='{FONT_MONO}' font-size="12.5" font-weight="700" fill="{p['green_ink']}">169 ns normpath | 7.1 us allow</text>
  <rect x="650" y="88" width="276" height="32" rx="10" fill="{p['teal_bg']}" stroke="{p['teal_ink']}" stroke-width="1"/>
  <text x="788" y="108" text-anchor="middle" font-family='{FONT_MONO}' font-size="12.5" font-weight="700" fill="{p['teal_ink']}">Executes 0 calls | Fails closed</text>
</svg>
"""


def render_how_it_works_svg(mode: str) -> str:
    p = THEMES[mode]
    stages = [
        ("1. STRICT PARSE", "Reject duplicate keys", "732 ns / call", p["blue_bg"], p["blue_ink"], p["accent"]),
        ("2. POLICY SCHEMA", "Validate rules &amp; limits", "169 ns normpath", p["teal_bg"], p["teal_ink"], p["teal_ink"]),
        ("3. DENY RULES", "Preempt allow &amp; judge", "No shadow bypass", p["red_bg"], p["red_ink"], p["red_ink"]),
        ("4. ALLOW / REWRITE", "Settle or rewrite path", "2.8 - 8.4 us eval", p["purple_bg"], p["purple_ink"], p["accent2"]),
        ("5. JUDGE / AUDIT", "System One &amp; lock log", "SHA-256 JSONL", p["amber_bg"], p["amber_ink"], p["amber_ink"]),
    ]
    cards = []
    for idx, (title, sub, metric, bg, ink, border) in enumerate(stages):
        x = 32 + idx * 230
        cards.append(
            f'  <rect x="{x}" y="94" width="210" height="214" rx="14" fill="{p["surface"]}" stroke="{border}" stroke-width="1.4"/>\n'
            f'  <rect x="{x + 14}" y="112" width="182" height="30" rx="8" fill="{bg}"/>\n'
            f'  <text x="{x + 105}" y="131" text-anchor="middle" font-family=\'{FONT_MONO}\' font-size="12" font-weight="700" fill="{ink}">{title}</text>\n'
            f'  <text x="{x + 105}" y="178" text-anchor="middle" font-family=\'{FONT_SANS}\' font-size="14" font-weight="600" fill="{p["head"]}">{sub}</text>\n'
            f'  <rect x="{x + 22}" y="246" width="166" height="34" rx="17" fill="{p["surface2"]}" stroke="{p["stroke"]}" stroke-width="1"/>\n'
            f'  <text x="{x + 105}" y="267" text-anchor="middle" font-family=\'{FONT_MONO}\' font-size="12" font-weight="600" fill="{p["body"]}">{metric}</text>'
        )
        if idx < 4:
            ax1 = x + 212
            ax2 = x + 228
            cards.append(
                f'  <line x1="{ax1}" y1="201" x2="{ax2}" y2="201" stroke="{p["accent"]}" stroke-width="2" stroke-linecap="round"/>'
            )
    body = "\n".join(cards)
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1200 350" width="1200" height="350" role="img" aria-label="ironpost five-stage decision pipeline">
  <defs>
    <linearGradient id="ip-hw-bg-{mode}" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="{p['bg0']}"/>
      <stop offset="55%" stop-color="{p['bg1']}"/>
      <stop offset="100%" stop-color="{p['bg2']}"/>
    </linearGradient>
    <pattern id="ip-hw-grid-{mode}" width="24" height="24" patternUnits="userSpaceOnUse">
      <circle cx="2" cy="2" r="1" fill="{p['muted']}" fill-opacity="0.12"/>
    </pattern>
  </defs>
  <rect x="4" y="4" width="1192" height="342" rx="18" fill="url(#ip-hw-bg-{mode})" stroke="{p['frame']}" stroke-width="1.5"/>
  <rect x="4" y="4" width="1192" height="342" rx="18" fill="url(#ip-hw-grid-{mode})"/>
  <text x="34" y="44" font-family='{FONT_SANS}' font-size="22" font-weight="700" fill="{p['title']}">How Ironpost Evaluates Every Tool Call</text>
  <text x="34" y="68" font-family='{FONT_SANS}' font-size="14" fill="{p['muted']}">Fixed five-stage pipeline with zero network calls and zero process execution in the core firewall.</text>
{body}
</svg>
"""


def render_referral_svg(mode: str) -> str:
    p = THEMES[mode]
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1200 330" width="1200" height="330" role="img" aria-label="ironpost System One referral envelope">
  <defs>
    <linearGradient id="ip-rf-bg-{mode}" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="{p['bg0']}"/>
      <stop offset="55%" stop-color="{p['bg1']}"/>
      <stop offset="100%" stop-color="{p['bg2']}"/>
    </linearGradient>
    <pattern id="ip-rf-grid-{mode}" width="24" height="24" patternUnits="userSpaceOnUse">
      <circle cx="2" cy="2" r="1" fill="{p['muted']}" fill-opacity="0.12"/>
    </pattern>
  </defs>
  <rect x="4" y="4" width="1192" height="322" rx="18" fill="url(#ip-rf-bg-{mode})" stroke="{p['frame']}" stroke-width="1.5"/>
  <rect x="4" y="4" width="1192" height="322" rx="18" fill="url(#ip-rf-grid-{mode})"/>
  <text x="34" y="44" font-family='{FONT_SANS}' font-size="22" font-weight="700" fill="{p['title']}">System One Referral Envelope (ironpost-decision/2)</text>
  <text x="34" y="68" font-family='{FONT_SANS}' font-size="14" fill="{p['muted']}">Gray-zone calls refer via JudgeTransport under threshold 0.75 with calibrated 1-to-10 audit sampling risk.</text>

  <rect x="34" y="96" width="356" height="196" rx="14" fill="{p['surface']}" stroke="{p['accent']}" stroke-width="1.4"/>
  <rect x="52" y="114" width="320" height="28" rx="8" fill="{p['blue_bg']}"/>
  <text x="212" y="132" text-anchor="middle" font-family='{FONT_MONO}' font-size="12" font-weight="700" fill="{p['blue_ink']}">CANONICAL REQUEST DIGEST</text>
  <text x="52" y="172" font-family='{FONT_SANS}' font-size="14" font-weight="600" fill="{p['head']}">Five pure provider wire codecs</text>
  <text x="52" y="198" font-family='{FONT_MONO}' font-size="12" fill="{p['body']}">TypeSafe jev-1.14.0 (default)</text>
  <text x="52" y="220" font-family='{FONT_MONO}' font-size="12" fill="{p['body']}">Google gemini-decision-1</text>
  <text x="52" y="242" font-family='{FONT_MONO}' font-size="12" fill="{p['body']}">OpenAI | Perplexity | Cloudflare</text>
  <text x="52" y="270" font-family='{FONT_MONO}' font-size="11.5" fill="{p['muted']}">30s subprocess bound in CLI transport</text>

  <rect x="422" y="96" width="356" height="196" rx="14" fill="{p['surface']}" stroke="{p['amber_ink']}" stroke-width="1.4"/>
  <rect x="440" y="114" width="320" height="28" rx="8" fill="{p['amber_bg']}"/>
  <text x="600" y="132" text-anchor="middle" font-family='{FONT_MONO}' font-size="12" font-weight="700" fill="{p['amber_ink']}">THRESHOLD &amp; FAILURE GATE</text>
  <text x="440" y="172" font-family='{FONT_SANS}' font-size="14" font-weight="600" fill="{p['head']}">Deterministic verdict combination</text>
  <text x="440" y="200" font-family='{FONT_MONO}' font-size="12.5" fill="{p['green_ink']}">confidence &gt;= 0.75 -&gt; model choice</text>
  <text x="440" y="224" font-family='{FONT_MONO}' font-size="12.5" fill="{p['amber_ink']}">below threshold  -&gt; escalate | deny</text>
  <text x="440" y="248" font-family='{FONT_MONO}' font-size="12.5" fill="{p['red_ink']}">timeout / silent / bad JSON -&gt; fail closed</text>
  <text x="440" y="272" font-family='{FONT_MONO}' font-size="11.5" fill="{p['muted']}">60/60 induced failure cases verified</text>

  <rect x="810" y="96" width="356" height="196" rx="14" fill="{p['surface']}" stroke="{p['teal_ink']}" stroke-width="1.4"/>
  <rect x="828" y="114" width="320" height="28" rx="8" fill="{p['teal_bg']}"/>
  <text x="988" y="132" text-anchor="middle" font-family='{FONT_MONO}' font-size="12" font-weight="700" fill="{p['teal_ink']}">RISK-RANKED AUDIT LOG</text>
  <text x="828" y="172" font-family='{FONT_SANS}' font-size="14" font-weight="600" fill="{p['head']}">Append-only locked JSONL ledger</text>
  <text x="828" y="200" font-family='{FONT_MONO}' font-size="12" fill="{p['body']}">ironpost log   -&gt; line-numbered check</text>
  <text x="828" y="224" font-family='{FONT_MONO}' font-size="12" fill="{p['body']}">ironpost audit -&gt; top N risky allows</text>
  <text x="828" y="248" font-family='{FONT_MONO}' font-size="12" fill="{p['body']}">risk_score 1..10 never widens rules</text>
  <text x="828" y="272" font-family='{FONT_MONO}' font-size="11.5" fill="{p['muted']}">Exclusive file lock via fs2 on append</text>
</svg>
"""


def render_safety_stack_media_svg(mode: str) -> str:
    p = THEMES[mode]
    layers = [
        ("HARNESS INTEGRATIONS", "ironpost mcp | Claude Code PreToolUse | Codex | Cursor | Python SDK", p["blue_bg"], p["blue_ink"]),
        ("IRONPOST CORE ENGINE", "Strict parse | Deny-first rules | Path2 normpath | Explain &amp; validate | WASM", p["teal_bg"], p["teal_ink"]),
        ("SYSTEM ONE &amp; AUDIT", "5 provider dialects | Failure-class fail-closed | Risk-ranked audit sampling", p["purple_bg"], p["purple_ink"]),
    ]
    rows = []
    for idx, (label, detail, bg, ink) in enumerate(layers):
        y = 90 + idx * 54
        rows.append(
            f'  <rect x="34" y="{y}" width="1132" height="44" rx="10" fill="{bg}" stroke="{p["stroke"]}" stroke-width="1"/>\n'
            f'  <text x="54" y="{y + 27}" font-family=\'{FONT_MONO}\' font-size="13" font-weight="700" fill="{ink}">{label}</text>\n'
            f'  <text x="1146" y="{y + 27}" text-anchor="end" font-family=\'{FONT_SANS}\' font-size="13.5" font-weight="600" fill="{p["head"]}">{detail}</text>'
        )
    joined = "\n".join(rows)
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1200 264" width="1200" height="264" role="img" aria-label="ironpost defense stack">
  <defs>
    <linearGradient id="ip-st-bg-{mode}" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="{p['bg0']}"/>
      <stop offset="55%" stop-color="{p['bg1']}"/>
      <stop offset="100%" stop-color="{p['bg2']}"/>
    </linearGradient>
    <pattern id="ip-st-grid-{mode}" width="24" height="24" patternUnits="userSpaceOnUse">
      <circle cx="2" cy="2" r="1" fill="{p['muted']}" fill-opacity="0.12"/>
    </pattern>
  </defs>
  <rect x="4" y="4" width="1192" height="256" rx="18" fill="url(#ip-st-bg-{mode})" stroke="{p['frame']}" stroke-width="1.5"/>
  <rect x="4" y="4" width="1192" height="256" rx="18" fill="url(#ip-st-grid-{mode})"/>
  <text x="34" y="44" font-family='{FONT_SANS}' font-size="21" font-weight="700" fill="{p['title']}">Standalone Admission Gate with Native Client Surfaces</text>
  <text x="34" y="68" font-family='{FONT_SANS}' font-size="13.5" fill="{p['muted']}">Zero runtime dependencies in core Rust and Python packages with optional sibling harness composition.</text>
{joined}
</svg>
"""


SOCIAL_CARD_HTML = f"""<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<style>
  * {{ box-sizing: border-box; margin: 0; padding: 0; }}
  html, body {{
    width: 1280px;
    height: 640px;
    overflow: hidden;
    background: #0b101b;
    color: #f8fafc;
    font-family: ui-sans-serif, -apple-system, BlinkMacSystemFont, "Segoe UI", Helvetica, Arial, sans-serif;
  }}
  .canvas {{
    position: relative;
    width: 1280px;
    height: 640px;
    background:
      radial-gradient(circle at 82% 20%, rgba(56, 189, 248, 0.16), transparent 45%),
      radial-gradient(circle at 18% 85%, rgba(45, 212, 191, 0.12), transparent 45%),
      linear-gradient(135deg, #0b101b 0%, #0f172a 60%, #0b1120 100%);
    padding: 46px 56px;
    display: flex;
    flex-direction: column;
    justify-content: space-between;
  }}
  .grid-overlay {{
    position: absolute;
    inset: 0;
    background-image: radial-gradient(rgba(148, 163, 184, 0.14) 1px, transparent 1px);
    background-size: 26px 26px;
    pointer-events: none;
  }}
  .top-rule {{
    position: relative;
    display: flex;
    justify-content: space-between;
    align-items: center;
    z-index: 1;
  }}
  .repo {{
    font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
    font-size: 17px;
    color: #94a3b8;
    font-weight: 600;
  }}
  .ver-badge {{
    padding: 6px 16px;
    border-radius: 999px;
    background: #0d2538;
    border: 1.5px solid #38bdf8;
    color: #7dd3fc;
    font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
    font-size: 16px;
    font-weight: 700;
  }}
  .main-grid {{
    position: relative;
    z-index: 1;
    display: grid;
    grid-template-columns: 1.12fr 0.88fr;
    gap: 38px;
    align-items: center;
  }}
  .brand-row {{
    display: flex;
    align-items: center;
    gap: 20px;
    margin-bottom: 22px;
  }}
  h1 {{
    font-size: 72px;
    font-weight: 800;
    letter-spacing: -2px;
    line-height: 1;
  }}
  .headline {{
    font-size: 29px;
    font-weight: 700;
    color: #e2e8f0;
    line-height: 1.25;
    margin-bottom: 14px;
  }}
  .sub {{
    font-size: 19px;
    color: #94a3b8;
    line-height: 1.48;
  }}
  .panel {{
    background: rgba(15, 23, 42, 0.92);
    border: 1.5px solid #293548;
    border-radius: 18px;
    padding: 20px;
    display: flex;
    flex-direction: column;
    gap: 12px;
    box-shadow: 0 24px 60px rgba(0, 0, 0, 0.45);
  }}
  .row {{
    border-radius: 10px;
    padding: 12px 15px;
    display: flex;
    justify-content: space-between;
    align-items: center;
    font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
    font-size: 14px;
  }}
  .r-deny {{ background: #311217; border: 1px solid #ef4444; color: #fca5a5; }}
  .r-rew {{ background: #1e1538; border: 1px solid #a855f7; color: #ddd6fe; }}
  .r-allow {{ background: #0c291a; border: 1px solid #22c55e; color: #86efac; }}
  .r-judge {{ background: #0d2538; border: 1px solid #38bdf8; color: #7dd3fc; }}
  .tag {{ font-weight: 800; letter-spacing: 0.04em; }}
  .footer {{
    position: relative;
    z-index: 1;
    display: flex;
    gap: 14px;
    flex-wrap: wrap;
  }}
  .pill {{
    padding: 10px 18px;
    border-radius: 999px;
    background: #131c2e;
    border: 1px solid #334155;
    font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
    font-size: 15px;
    color: #cbd5e1;
    font-weight: 600;
  }}
  .pill.acc {{
    background: #0d2538;
    border-color: #38bdf8;
    color: #7dd3fc;
  }}
</style>
</head>
<body>
  <div class="canvas">
    <div class="grid-overlay"></div>
    <div class="top-rule">
      <div class="repo">github.com/david-engelmann/ironpost</div>
      <div class="ver-badge">{VERSION_TAG}</div>
    </div>
    <div class="main-grid">
      <div>
        <div class="brand-row">
          <svg width="78" height="78" viewBox="0 0 84 84">
            <rect x="2" y="2" width="80" height="80" rx="18" fill="#0d2538" stroke="#38bdf8" stroke-width="2.5"/>
            <path d="M 22 20 L 62 20 M 22 36 L 62 36 M 28 17 L 28 65 M 42 17 L 42 68 M 56 17 L 56 65" fill="none" stroke="#38bdf8" stroke-width="3.5" stroke-linecap="round"/>
          </svg>
          <h1>ironpost</h1>
        </div>
        <div class="headline">Local tool-call firewall for shell, file, and network calls</div>
        <div class="sub">Deny-first five-stage evaluation, normpath guards, System One model referrals, read-only MCP server, and live WASM playground.</div>
      </div>
      <div class="panel">
        <div class="row r-deny"><span>file /work/../etc/passwd</span><span class="tag">DENY (169 ns)</span></div>
        <div class="row r-rew"><span>file /work/out/report.txt</span><span class="tag">REWRITE -&gt; staging</span></div>
        <div class="row r-allow"><span>file /work/src/lib.rs</span><span class="tag">ALLOW (7.1 us)</span></div>
        <div class="row r-judge"><span>shell pytest -q (jev-1.14.0)</span><span class="tag">MODEL 0.91 ALLOW</span></div>
      </div>
    </div>
    <div class="footer">
      <div class="pill acc">cargo install ironpost</div>
      <div class="pill">pip install ironpost</div>
      <div class="pill">ironpost mcp</div>
      <div class="pill">100/100 HOL Plugin</div>
      <div class="pill">Zero Network Core</div>
    </div>
  </div>
</body>
</html>
"""


def png_dimensions(path: Path) -> tuple[int, int]:
    raw = path.read_bytes()
    assert raw[:8] == b"\x89PNG\r\n\x1a\n", f"{path} is not a valid PNG"
    width, height = struct.unpack(">II", raw[16:24])
    return width, height


def update_docs_assets_versions() -> None:
    for rel in ("hero.svg", "hero-dark.svg", "hero-light.svg", "social-card.svg"):
        path = DOCS_ASSETS / rel
        if path.exists():
            text = path.read_text(encoding="utf-8").replace(">v0.3.0</text>", f">{VERSION_TAG}</text>")
            path.write_text(text, encoding="utf-8")


def render_social_card_png() -> None:
    chrome = Path("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome")
    if not chrome.exists():
        raise FileNotFoundError("Google Chrome not found for PNG rendering")
    with tempfile.TemporaryDirectory(dir=REPO_ROOT) as tmpdir:
        tmp = Path(tmpdir)
        html_path = tmp / "social-card.html"
        out_png = tmp / "social-card-dark.png"
        html_path.write_text(SOCIAL_CARD_HTML, encoding="utf-8")
        subprocess.run(
            [
                str(chrome),
                "--headless=new",
                "--disable-gpu",
                "--no-sandbox",
                "--hide-scrollbars",
                "--window-size=1280,640",
                f"--screenshot={out_png}",
                f"file://{html_path}",
            ],
            check=True,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        w, h = png_dimensions(out_png)
        assert (w, h) == (1280, 640), f"expected 1280x640, got {w}x{h}"
        shutil.copyfile(out_png, DOCS_MEDIA / "social-card-dark.png")
        shutil.copyfile(out_png, DOCS_ASSETS / "social-card.png")


def build_real_demo_cast(binary: Path, scratch: Path) -> Path:
    """Run real ironpost commands to produce an authentic asciinema v2 cast."""
    policy = REPO_ROOT / "examples" / "policies" / "coding_agent_policy.json"
    audit_log = scratch / "demo-audit.jsonl"

    def run_cli(args: list[str], stdin_data: str | None = None) -> tuple[int, str]:
        proc = subprocess.run(
            [str(binary), *args],
            input=stdin_data,
            text=True,
            capture_output=True,
            cwd=REPO_ROOT,
        )
        return proc.returncode, (proc.stdout or proc.stderr).rstrip()

    _, ver_out = run_cli(["--version"])
    _, val_out = run_cli(["validate", "--policy", "examples/policies/coding_agent_policy.json"])
    _, exp_out = run_cli(
        ["explain", "--policy", "examples/policies/coding_agent_policy.json"],
        '{"format":"ironpost-call/1","kind":"file","operation":"read","path":"/work/../etc/passwd"}',
    )
    _, rew_out = run_cli(
        ["check", "--policy", "examples/policies/coding_agent_policy.json", "--log", str(audit_log)],
        '{"format":"ironpost-call/1","kind":"file","operation":"write","path":"/work/out/report.txt"}',
    )
    _, allow_out = run_cli(
        ["check", "--policy", "examples/policies/coding_agent_policy.json", "--log", str(audit_log)],
        '{"format":"ironpost-call/1","kind":"file","operation":"read","path":"/work/src/lib.rs"}',
    )
    _, log_out = run_cli(["log", "--log", str(audit_log)])

    events: list[list[object]] = []
    t = 0.0

    def emit(text: str, dt: float = 0.04) -> None:
        nonlocal t
        t = round(t + dt, 3)
        events.append([t, "o", text.replace("\n", "\r\n")])

    def type_cmd(cmd: str) -> None:
        emit("\x1b[1;36m$\x1b[0m ", 0.25)
        for ch in cmd:
            emit(ch, 0.022)
        emit("\r\n", 0.14)

    emit("\x1b[2J\x1b[H\x1b[1;34m# ironpost v0.4.0 | local deterministic firewall demo\x1b[0m\r\n\r\n", 0.1)

    type_cmd("ironpost --version")
    emit(f"\x1b[1;32m{ver_out}\x1b[0m\r\n\r\n", 0.4)

    val_summary = json.loads(val_out)
    type_cmd("ironpost validate --policy examples/policies/coding_agent_policy.json")
    emit(
        f'\x1b[32m{{"default":"{val_summary["default"]}","rule_count":{val_summary["rule_count"]},"warnings":{json.dumps(val_summary["warnings"])}}}\x1b[0m\r\n\r\n',
        0.9,
    )

    exp_obj = json.loads(exp_out)
    type_cmd("ironpost explain --policy coding_agent_policy.json --pretty < traversal.json")
    pretty_excerpt = "\r\n".join(
        [
            "  \x1b[1;31mdecision:\x1b[0m       " + exp_obj["decision"]["decision"],
            "  \x1b[1;31mwinning_stage:\x1b[0m  " + exp_obj["winning_stage"],
            "  \x1b[33mdeny_matches:\x1b[0m   " + json.dumps(exp_obj["deny_matches"]),
            "  \x1b[33mshadowed_rules:\x1b[0m " + json.dumps(exp_obj["shadowed_rules"]),
            "  \x1b[36mpath_norm:\x1b[0m      " + exp_obj["normalized"]["path_norm"],
        ]
    )
    emit(pretty_excerpt + "\r\n\r\n", 1.8)

    rew_obj = json.loads(rew_out)
    type_cmd("ironpost check --policy coding_agent_policy.json --log audit.jsonl < write.json")
    emit(
        f'\x1b[1;35mdecision={rew_obj["decision"]}\x1b[0m -> path={rew_obj["rewritten_call"]["path"]}\r\n\r\n',
        1.1,
    )

    allow_obj = json.loads(allow_out)
    type_cmd("ironpost check --policy coding_agent_policy.json --log audit.jsonl < read.json")
    emit(
        f'\x1b[1;32mdecision={allow_obj["decision"]}\x1b[0m rule={allow_obj["source"]["rule"]} digest={allow_obj["call_digest"][:22]}...\r\n\r\n',
        1.0,
    )

    type_cmd("ironpost log --log audit.jsonl")
    emit(f"\x1b[1;32m{log_out}\x1b[0m\r\n", 1.8)

    cast_path = scratch / "demo.cast"
    header = json.dumps({"version": 2, "width": 96, "height": 24, "title": "ironpost v0.4.0"})
    lines = [header, *(json.dumps(ev) for ev in events)]
    cast_path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    return cast_path


def render_demo_gif_and_poster() -> None:
    agg = shutil.which("agg") or "/opt/homebrew/bin/agg"
    ffmpeg = shutil.which("ffmpeg") or "/opt/homebrew/bin/ffmpeg"
    binary = REPO_ROOT / "target" / "release" / "ironpost"
    assert binary.is_file(), f"build release binary first at {binary}"
    with tempfile.TemporaryDirectory(dir=REPO_ROOT) as tmpdir:
        scratch = Path(tmpdir)
        cast_path = build_real_demo_cast(binary, scratch)
        gif_path = DOCS_MEDIA / "demo.gif"
        poster_path = DOCS_MEDIA / "demo-poster.png"
        subprocess.run(
            [
                agg,
                "--theme",
                "monokai",
                "--font-size",
                "16",
                "--cols",
                "96",
                "--rows",
                "24",
                str(cast_path),
                str(gif_path),
            ],
            check=True,
        )
        frames_dir = scratch / "frames"
        frames_dir.mkdir(parents=True, exist_ok=True)
        subprocess.run(
            [
                ffmpeg,
                "-y",
                "-i",
                str(gif_path),
                str(frames_dir / "frame_%04d.png"),
            ],
            check=True,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        all_frames = sorted(frames_dir.glob("frame_*.png"))
        assert all_frames, "ffmpeg extracted zero frames from demo.gif"
        shutil.copyfile(all_frames[-1], poster_path)
        assert gif_path.stat().st_size < 2_500_000, f"demo.gif too large: {gif_path.stat().st_size}"
        png_dimensions(poster_path)


def generated_svgs() -> dict[Path, str]:
    out: dict[Path, str] = {}
    for mode in ("dark", "light"):
        out[DOCS_MEDIA / f"ironpost-lockup-{mode}.svg"] = render_lockup_svg(mode)
        out[DOCS_MEDIA / f"how-it-works-{mode}.svg"] = render_how_it_works_svg(mode)
        out[DOCS_MEDIA / f"referral-envelope-{mode}.svg"] = render_referral_svg(mode)
        out[DOCS_MEDIA / f"safety-stack-{mode}.svg"] = render_safety_stack_media_svg(mode)
    return out


def validate_svg_file(path: Path) -> None:
    text = path.read_text(encoding="utf-8")
    assert "\u2014" not in text and "\u2013" not in text, f"typographic dash in {path}"
    root = ET.fromstring(text)
    assert root.tag in ("{http://www.w3.org/2000/svg}svg", "svg"), f"invalid svg tag in {path}"
    assert "viewBox" in root.attrib, f"missing viewBox in {path}"


def check_all() -> None:
    for path, expected in generated_svgs().items():
        actual = path.read_text(encoding="utf-8")
        assert actual == expected, f"stale generated asset: {path}"
        validate_svg_file(path)

    for rel in ("hero.svg", "architecture.svg", "safety-stack.svg", "social-card.svg"):
        validate_svg_file(DOCS_ASSETS / rel)
    assert f">{VERSION_TAG}</text>" in (DOCS_ASSETS / "hero.svg").read_text(encoding="utf-8")
    assert f">{VERSION_TAG}</text>" in (DOCS_ASSETS / "social-card.svg").read_text(encoding="utf-8")

    sc_dark = DOCS_MEDIA / "social-card-dark.png"
    sc_asset = DOCS_ASSETS / "social-card.png"
    assert png_dimensions(sc_dark) == (1280, 640)
    assert sc_dark.read_bytes() == sc_asset.read_bytes(), "social-card.png out of sync"

    png_dimensions(DOCS_MEDIA / "demo-poster.png")
    demo_gif = DOCS_MEDIA / "demo.gif"
    gif_bytes = demo_gif.read_bytes()
    assert gif_bytes[:6] in (b"GIF87a", b"GIF89a"), "demo.gif missing GIF header"
    assert 10_000 < len(gif_bytes) < 2_500_000, f"unexpected demo.gif size {len(gif_bytes)}"


def main() -> int:
    parser = argparse.ArgumentParser(description="Render and verify ironpost brand visual assets")
    parser.add_argument("--check", action="store_true", help="Verify assets without regenerating binaries")
    args = parser.parse_args()

    DOCS_MEDIA.mkdir(parents=True, exist_ok=True)
    if args.check:
        check_all()
        print("render_assets: all visual assets verified cleanly")
        return 0

    for path, content in generated_svgs().items():
        path.write_text(content, encoding="utf-8")
    update_docs_assets_versions()
    render_social_card_png()
    render_demo_gif_and_poster()
    check_all()
    print("render_assets: generated and verified all SVGs, social-card-dark.png, demo.gif, and demo-poster.png")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
