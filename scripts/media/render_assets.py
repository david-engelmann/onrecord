#!/usr/bin/env python3
"""Deterministic brand SVG, icon/social PNG, and real-output demo GIF generator for onrecord."""

from __future__ import annotations

import argparse
import json
import os
from pathlib import Path
import shutil
import struct
import subprocess
import tempfile
import xml.etree.ElementTree as ET

REPO_ROOT = Path(__file__).resolve().parents[2]
DOCS_MEDIA = REPO_ROOT / "docs" / "media"
DOCS_ASSETS = REPO_ROOT / "docs" / "assets"
VERSION = "0.1.0"
VERSION_TAG = f"v{VERSION}"

THEMES = {
    "dark": {
        "bg0": "#0b0f17",
        "bg1": "#111827",
        "bg2": "#0b1120",
        "surface": "#151f32",
        "surface2": "#131c2e",
        "frame": "#243247",
        "stroke": "#334155",
        "title": "#f8fafc",
        "head": "#e2e8f0",
        "body": "#cbd5e1",
        "muted": "#94a3b8",
        "accent": "#a78bfa",
        "accent2": "#60a5fa",
        "purple_bg": "#1e1538",
        "purple_ink": "#ddd6fe",
        "green_bg": "#0c291a",
        "green_ink": "#86efac",
        "amber_bg": "#2a2009",
        "amber_ink": "#fde68a",
        "red_bg": "#311217",
        "red_ink": "#fca5a5",
        "blue_bg": "#0d2538",
        "blue_ink": "#7dd3fc",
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
        "accent": "#6d28d9",
        "accent2": "#2563eb",
        "purple_bg": "#f5f3ff",
        "purple_ink": "#5b21b6",
        "green_bg": "#f0fdf4",
        "green_ink": "#15803d",
        "amber_bg": "#fffbeb",
        "amber_ink": "#b45309",
        "red_bg": "#fef2f2",
        "red_ink": "#b91c1c",
        "blue_bg": "#eff6ff",
        "blue_ink": "#1d4ed8",
    },
}

FONT_SANS = 'ui-sans-serif, -apple-system, BlinkMacSystemFont, "Segoe UI", Helvetica, Arial, sans-serif'
FONT_MONO = 'ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, "Liberation Mono", monospace'

BENCH_ROWS = [
    ("500 claims", "129.4 KiB", 8.71, 10.24, 10.06, "57,405 claims/s"),
    ("2,000 claims", "520.1 KiB", 32.93, 39.37, 38.88, "60,735 claims/s"),
    ("5,000 claims", "1303.5 KiB", 80.68, 98.75, 98.72, "61,973 claims/s"),
]


def render_icon_svg() -> str:
    return """<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" width="256" height="256" role="img" aria-label="onrecord emblem">
  <defs>
    <linearGradient id="or-icon-bg" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#0b0f17"/>
      <stop offset="100%" stop-color="#111827"/>
    </linearGradient>
    <linearGradient id="or-icon-acc" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#a78bfa"/>
      <stop offset="100%" stop-color="#34d399"/>
    </linearGradient>
  </defs>
  <rect x="8" y="8" width="240" height="240" rx="52" fill="url(#or-icon-bg)" stroke="#1e293b" stroke-width="4"/>
  <rect x="34" y="34" width="188" height="188" rx="36" fill="#17112b" stroke="url(#or-icon-acc)" stroke-width="4"/>
  <line x1="60" y1="186" x2="196" y2="186" stroke="#64748b" stroke-width="8" stroke-linecap="round"/>
  <path d="M 74 148 L 122 114 L 182 82" fill="none" stroke="#e2e8f0" stroke-width="8" stroke-linecap="round" stroke-linejoin="round"/>
  <path d="M 122 114 L 182 138" fill="none" stroke="#94a3b8" stroke-width="6" stroke-dasharray="9 9" stroke-linecap="round"/>
  <circle cx="74" cy="148" r="14" fill="#34d399"/>
  <circle cx="122" cy="114" r="14" fill="#a78bfa"/>
  <circle cx="182" cy="82" r="14" fill="#fbbf24"/>
  <circle cx="182" cy="138" r="12" fill="#60a5fa"/>
</svg>
"""


def render_lockup_svg(mode: str) -> str:
    p = THEMES[mode]
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 960 168" width="960" height="168" role="img" aria-label="onrecord {VERSION_TAG} brand lockup">
  <defs>
    <linearGradient id="or-lk-bg-{mode}" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="{p['bg0']}"/>
      <stop offset="55%" stop-color="{p['bg1']}"/>
      <stop offset="100%" stop-color="{p['bg2']}"/>
    </linearGradient>
    <linearGradient id="or-lk-acc-{mode}" x1="0" y1="0" x2="1" y2="0">
      <stop offset="0%" stop-color="{p['accent']}"/>
      <stop offset="100%" stop-color="{p['accent2']}"/>
    </linearGradient>
    <pattern id="or-lk-grid-{mode}" width="24" height="24" patternUnits="userSpaceOnUse">
      <circle cx="2" cy="2" r="1" fill="{p['muted']}" fill-opacity="0.12"/>
    </pattern>
  </defs>
  <rect x="4" y="4" width="952" height="160" rx="18" fill="url(#or-lk-bg-{mode})" stroke="{p['frame']}" stroke-width="1.5"/>
  <rect x="4" y="4" width="952" height="160" rx="18" fill="url(#or-lk-grid-{mode})"/>
  <path d="M 24 4.75 L 936 4.75" stroke="url(#or-lk-acc-{mode})" stroke-width="2.5" stroke-linecap="round"/>

  <rect x="34" y="34" width="84" height="84" rx="20" fill="{p['purple_bg']}" stroke="{p['accent']}" stroke-width="2"/>
  <line x1="48" y1="100" x2="104" y2="100" stroke="{p['muted']}" stroke-width="3" stroke-linecap="round"/>
  <path d="M 54 84 L 76 68 L 98 54" fill="none" stroke="{p['head']}" stroke-width="3.2" stroke-linecap="round"/>
  <circle cx="54" cy="84" r="5.5" fill="{p['green_ink']}"/>
  <circle cx="76" cy="68" r="5.5" fill="{p['accent']}"/>
  <circle cx="98" cy="54" r="5.5" fill="{p['amber_ink']}"/>

  <text x="142" y="78" font-family='{FONT_SANS}' font-size="44" font-weight="800" fill="{p['title']}" letter-spacing="-1.2">onrecord</text>
  <rect x="344" y="49" width="76" height="26" rx="13" fill="{p['purple_bg']}" stroke="{p['accent']}" stroke-width="1.2"/>
  <text x="382" y="66" text-anchor="middle" font-family='{FONT_MONO}' font-size="13" font-weight="700" fill="{p['purple_ink']}">{VERSION_TAG}</text>

  <text x="142" y="114" font-family='{FONT_SANS}' font-size="17" font-weight="500" fill="{p['muted']}">Append-only claim ledger for cross-session agent memory.</text>

  <rect x="640" y="42" width="286" height="32" rx="10" fill="{p['green_bg']}" stroke="{p['green_ink']}" stroke-width="1"/>
  <text x="783" y="62" text-anchor="middle" font-family='{FONT_MONO}' font-size="12.5" font-weight="700" fill="{p['green_ink']}">61,973 claims/s check | O(N) chains</text>
  <rect x="640" y="88" width="286" height="32" rx="10" fill="{p['purple_bg']}" stroke="{p['accent']}" stroke-width="1"/>
  <text x="783" y="108" text-anchor="middle" font-family='{FONT_MONO}' font-size="12.5" font-weight="700" fill="{p['purple_ink']}">Single-dep Rust (sha2) | Zero server</text>
</svg>
"""


def render_hero_svg(mode: str) -> str:
    p = THEMES[mode]
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1200 360" width="1200" height="360" role="img" aria-label="onrecord {VERSION_TAG} overview">
  <defs>
    <linearGradient id="or-hr-bg-{mode}" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="{p['bg0']}"/>
      <stop offset="55%" stop-color="{p['bg1']}"/>
      <stop offset="100%" stop-color="{p['bg2']}"/>
    </linearGradient>
    <linearGradient id="or-hr-acc-{mode}" x1="0" y1="0" x2="1" y2="0">
      <stop offset="0%" stop-color="{p['accent']}"/>
      <stop offset="100%" stop-color="{p['accent2']}"/>
    </linearGradient>
    <pattern id="or-hr-grid-{mode}" width="24" height="24" patternUnits="userSpaceOnUse">
      <circle cx="2" cy="2" r="1" fill="{p['muted']}" fill-opacity="0.12"/>
    </pattern>
  </defs>
  <rect x="4" y="4" width="1192" height="352" rx="18" fill="url(#or-hr-bg-{mode})" stroke="{p['frame']}" stroke-width="1.5"/>
  <rect x="4" y="4" width="1192" height="352" rx="18" fill="url(#or-hr-grid-{mode})"/>
  <path d="M 22 4.75 L 1178 4.75" stroke="url(#or-hr-acc-{mode})" stroke-width="2.5" stroke-linecap="round"/>

  <rect x="46" y="46" width="54" height="54" rx="14" fill="{p['purple_bg']}" stroke="{p['accent']}" stroke-width="1.6"/>
  <line x1="56" y1="88" x2="90" y2="88" stroke="{p['muted']}" stroke-width="2.2" stroke-linecap="round"/>
  <path d="M 60 77 L 73 66 L 86 58" fill="none" stroke="{p['head']}" stroke-width="2.4" stroke-linecap="round"/>
  <circle cx="60" cy="77" r="3.8" fill="{p['green_ink']}"/>
  <circle cx="73" cy="66" r="3.8" fill="{p['accent']}"/>
  <circle cx="86" cy="58" r="3.8" fill="{p['amber_ink']}"/>

  <text x="116" y="84" font-family='{FONT_SANS}' font-size="38" font-weight="800" fill="{p['title']}" letter-spacing="-0.8">onrecord</text>
  <rect x="292" y="58" width="72" height="24" rx="12" fill="{p['purple_bg']}" stroke="{p['accent']}" stroke-width="1"/>
  <text x="328" y="74" text-anchor="middle" font-family='{FONT_MONO}' font-size="12" font-weight="700" fill="{p['purple_ink']}">{VERSION_TAG}</text>

  <text x="46" y="134" font-family='{FONT_SANS}' font-size="20" font-weight="600" fill="{p['head']}">Cross-session memory where nothing is stored as a bare fact</text>
  <text x="46" y="166" font-family='{FONT_SANS}' font-size="14" fill="{p['muted']}">Every entry carries asserter, caller timestamp, evidence, and supersession chain.</text>
  <text x="46" y="188" font-family='{FONT_SANS}' font-size="14" fill="{p['muted']}">Position-bound Canonical Form 1 SHA-256 IDs catch any line edit or reorder.</text>

  <rect x="46" y="224" width="184" height="28" rx="14" fill="{p['purple_bg']}" stroke="{p['accent']}" stroke-width="1"/>
  <text x="138" y="242" text-anchor="middle" font-family='{FONT_MONO}' font-size="12" fill="{p['purple_ink']}">Rust + CLI + MCP</text>
  <rect x="242" y="224" width="176" height="28" rx="14" fill="{p['surface2']}" stroke="{p['stroke']}" stroke-width="1"/>
  <text x="330" y="242" text-anchor="middle" font-family='{FONT_MONO}' font-size="12" fill="{p['body']}">Canonical Form 1</text>
  <rect x="430" y="224" width="168" height="28" rx="14" fill="{p['surface2']}" stroke="{p['stroke']}" stroke-width="1"/>
  <text x="514" y="242" text-anchor="middle" font-family='{FONT_MONO}' font-size="12" fill="{p['body']}">No silent forks</text>

  <rect x="46" y="264" width="184" height="28" rx="14" fill="{p['surface2']}" stroke="{p['stroke']}" stroke-width="1"/>
  <text x="138" y="282" text-anchor="middle" font-family='{FONT_MONO}' font-size="12" fill="{p['body']}">Explicit conflicts</text>
  <rect x="242" y="264" width="176" height="28" rx="14" fill="{p['surface2']}" stroke="{p['stroke']}" stroke-width="1"/>
  <text x="330" y="282" text-anchor="middle" font-family='{FONT_MONO}' font-size="12" fill="{p['body']}">WASM Claim Lab</text>
  <rect x="430" y="264" width="168" height="28" rx="14" fill="{p['surface2']}" stroke="{p['stroke']}" stroke-width="1"/>
  <text x="514" y="282" text-anchor="middle" font-family='{FONT_MONO}' font-size="12" fill="{p['body']}">Single dep (sha2)</text>

  <rect x="618" y="34" width="550" height="292" rx="14" fill="{p['surface']}" stroke="{p['frame']}" stroke-width="1.2"/>

  <rect x="636" y="54" width="514" height="52" rx="9" fill="{p['surface2']}" stroke="{p['stroke']}" stroke-width="1.2"/>
  <text x="652" y="74" font-family='{FONT_MONO}' font-size="11" font-weight="700" fill="{p['muted']}">POS 0  |  agent-ops</text>
  <text x="652" y="93" font-family='{FONT_MONO}' font-size="12" fill="{p['head']}">Staging deploy v2.4.0 failed check</text>
  <text x="1136" y="74" text-anchor="end" font-family='{FONT_MONO}' font-size="12" font-weight="700" fill="{p['muted']}">SUPERSEDED</text>
  <text x="1136" y="93" text-anchor="end" font-family='{FONT_MONO}' font-size="11" fill="{p['muted']}">claim-32f4daa576031420</text>

  <rect x="636" y="118" width="514" height="52" rx="9" fill="{p['purple_bg']}" stroke="{p['accent']}" stroke-width="1.2"/>
  <text x="652" y="138" font-family='{FONT_MONO}' font-size="11" font-weight="700" fill="{p['purple_ink']}">POS 1  |  agent-ops</text>
  <text x="652" y="157" font-family='{FONT_MONO}' font-size="12" fill="{p['head']}">Rollback passed health check</text>
  <text x="1136" y="138" text-anchor="end" font-family='{FONT_MONO}' font-size="12" font-weight="700" fill="{p['purple_ink']}">LIVE HEAD</text>
  <text x="1136" y="157" text-anchor="end" font-family='{FONT_MONO}' font-size="11" fill="{p['purple_ink']}">supersedes pos 0</text>

  <rect x="636" y="182" width="514" height="52" rx="9" fill="{p['amber_bg']}" stroke="{p['amber_ink']}" stroke-width="1.2"/>
  <text x="652" y="202" font-family='{FONT_MONO}' font-size="11" font-weight="700" fill="{p['amber_ink']}">POS 2  |  agent-canary</text>
  <text x="652" y="221" font-family='{FONT_MONO}' font-size="12" fill="{p['head']}">Synthetic probe reports 502 rate</text>
  <text x="1136" y="202" text-anchor="end" font-family='{FONT_MONO}' font-size="12" font-weight="700" fill="{p['amber_ink']}">CONFLICT</text>
  <text x="1136" y="221" text-anchor="end" font-family='{FONT_MONO}' font-size="11" fill="{p['amber_ink']}">subject: deploy (2 heads)</text>

  <rect x="636" y="246" width="514" height="52" rx="9" fill="{p['green_bg']}" stroke="{p['green_ink']}" stroke-width="1.2"/>
  <text x="652" y="266" font-family='{FONT_MONO}' font-size="11" font-weight="700" fill="{p['green_ink']}">AUDIT  |  onrecord check</text>
  <text x="652" y="285" font-family='{FONT_MONO}' font-size="12" fill="{p['head']}">Recompute all SHA-256 digests</text>
  <text x="1136" y="266" text-anchor="end" font-family='{FONT_MONO}' font-size="12" font-weight="700" fill="{p['green_ink']}">SOUND</text>
  <text x="1136" y="285" text-anchor="end" font-family='{FONT_MONO}' font-size="11" fill="{p['green_ink']}">3/3 lines verified</text>
</svg>
"""


def render_how_it_works_svg(mode: str) -> str:
    p = THEMES[mode]
    stages = [
        ("1. CLAIM &amp; EVIDENCE", "Asserter + ISO + receipts", "Never invents wall time", p["blue_bg"], p["blue_ink"], p["accent2"]),
        ("2. ADVISORY LOCK", "OS flock / LockFileEx", "Serializes position index", p["purple_bg"], p["purple_ink"], p["accent"]),
        ("3. POSITION HASH", "Canonical Form 1 SHA-256", "claim-&lt;16hex&gt; over pos", p["green_bg"], p["green_ink"], p["green_ink"]),
        ("4. LINEAR CHAIN", "Supersedes or refuses fork", "OR-8b subject inheritance", p["amber_bg"], p["amber_ink"], p["amber_ink"]),
        ("5. FULL AUDIT", "Check every line from 0", "Catches edit / shift / fork", p["red_bg"], p["red_ink"], p["red_ink"]),
    ]
    cards = []
    for idx, (title, sub, metric, bg, ink, border) in enumerate(stages):
        x = 32 + idx * 230
        cards.append(
            f'  <rect x="{x}" y="94" width="210" height="214" rx="14" fill="{p["surface"]}" stroke="{border}" stroke-width="1.4"/>\n'
            f'  <rect x="{x + 14}" y="112" width="182" height="30" rx="8" fill="{bg}"/>\n'
            f'  <text x="{x + 105}" y="131" text-anchor="middle" font-family=\'{FONT_MONO}\' font-size="11.5" font-weight="700" fill="{ink}">{title}</text>\n'
            f'  <text x="{x + 105}" y="178" text-anchor="middle" font-family=\'{FONT_SANS}\' font-size="13.5" font-weight="600" fill="{p["head"]}">{sub}</text>\n'
            f'  <rect x="{x + 18}" y="246" width="174" height="34" rx="17" fill="{p["surface2"]}" stroke="{p["stroke"]}" stroke-width="1"/>\n'
            f'  <text x="{x + 105}" y="267" text-anchor="middle" font-family=\'{FONT_MONO}\' font-size="11.5" font-weight="600" fill="{p["body"]}">{metric}</text>'
        )
        if idx < 4:
            ax1 = x + 212
            ax2 = x + 228
            cards.append(
                f'  <line x1="{ax1}" y1="201" x2="{ax2}" y2="201" stroke="{p["accent"]}" stroke-width="2" stroke-linecap="round"/>'
            )
    body = "\n".join(cards)
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1200 340" width="1200" height="340" role="img" aria-label="onrecord five-stage ledger architecture">
  <defs>
    <linearGradient id="or-hw-bg-{mode}" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="{p['bg0']}"/>
      <stop offset="55%" stop-color="{p['bg1']}"/>
      <stop offset="100%" stop-color="{p['bg2']}"/>
    </linearGradient>
    <pattern id="or-hw-grid-{mode}" width="24" height="24" patternUnits="userSpaceOnUse">
      <circle cx="2" cy="2" r="1" fill="{p['muted']}" fill-opacity="0.12"/>
    </pattern>
  </defs>
  <rect x="4" y="4" width="1192" height="332" rx="18" fill="url(#or-hw-bg-{mode})" stroke="{p['frame']}" stroke-width="1.5"/>
  <rect x="4" y="4" width="1192" height="332" rx="18" fill="url(#or-hw-grid-{mode})"/>
  <text x="34" y="44" font-family='{FONT_SANS}' font-size="22" font-weight="700" fill="{p['title']}">How Onrecord Stores and Audits Claims</text>
  <text x="34" y="68" font-family='{FONT_SANS}' font-size="14" fill="{p['muted']}">Every claim binds content and 0-based JSONL position under Canonical Form 1 with O(N) chain resolution.</text>
{body}
</svg>
"""


def render_supersession_vs_conflict_svg(mode: str) -> str:
    p = THEMES[mode]
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1200 340" width="1200" height="340" role="img" aria-label="Linear supersession versus fork refusal and subject conflict">
  <defs>
    <linearGradient id="or-sc-bg-{mode}" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="{p['bg0']}"/>
      <stop offset="55%" stop-color="{p['bg1']}"/>
      <stop offset="100%" stop-color="{p['bg2']}"/>
    </linearGradient>
    <pattern id="or-sc-grid-{mode}" width="24" height="24" patternUnits="userSpaceOnUse">
      <circle cx="2" cy="2" r="1" fill="{p['muted']}" fill-opacity="0.12"/>
    </pattern>
  </defs>
  <rect x="4" y="4" width="1192" height="332" rx="18" fill="url(#or-sc-bg-{mode})" stroke="{p['frame']}" stroke-width="1.5"/>
  <rect x="4" y="4" width="1192" height="332" rx="18" fill="url(#or-sc-grid-{mode})"/>
  <text x="34" y="44" font-family='{FONT_SANS}' font-size="22" font-weight="700" fill="{p['title']}">Linear Supersession vs. Forks vs. Subject Conflicts</text>
  <text x="34" y="68" font-family='{FONT_SANS}' font-size="14" fill="{p['muted']}">Revisions append linearly without erasing history; parallel disagreement surfaces explicitly with all receipts.</text>

  <rect x="34" y="96" width="356" height="206" rx="14" fill="{p['surface']}" stroke="{p['green_ink']}" stroke-width="1.4"/>
  <rect x="52" y="114" width="320" height="28" rx="8" fill="{p['green_bg']}"/>
  <text x="212" y="132" text-anchor="middle" font-family='{FONT_MONO}' font-size="12" font-weight="700" fill="{p['green_ink']}">1. LINEAR SUPERSESSION (ALLOWED)</text>
  <text x="52" y="170" font-family='{FONT_MONO}' font-size="12.5" fill="{p['body']}">claim-A (v2.4.0 failed)</text>
  <text x="52" y="196" font-family='{FONT_MONO}' font-size="12.5" fill="{p['accent']}">  &lt;--supersedes-- claim-B (rollback)</text>
  <text x="52" y="234" font-family='{FONT_SANS}' font-size="13.5" fill="{p['head']}">Live head answers subject + due.</text>
  <text x="52" y="258" font-family='{FONT_SANS}' font-size="13" fill="{p['muted']}">Prior claim stays preserved in chain[].</text>
  <text x="52" y="282" font-family='{FONT_MONO}' font-size="11.5" fill="{p['green_ink']}">OR-8b: undated/unsubjected inherits chain</text>

  <rect x="422" y="96" width="356" height="206" rx="14" fill="{p['surface']}" stroke="{p['red_ink']}" stroke-width="1.4"/>
  <rect x="440" y="114" width="320" height="28" rx="8" fill="{p['red_bg']}"/>
  <text x="600" y="132" text-anchor="middle" font-family='{FONT_MONO}' font-size="12" font-weight="700" fill="{p['red_ink']}">2. SUPERSESSION FORK (REFUSED)</text>
  <text x="440" y="170" font-family='{FONT_MONO}' font-size="12.5" fill="{p['body']}">claim-A &lt;-- claim-B</text>
  <text x="440" y="196" font-family='{FONT_MONO}' font-size="12.5" fill="{p['red_ink']}">claim-A &lt;-- claim-C  [FORK EXIT 1]</text>
  <text x="440" y="234" font-family='{FONT_SANS}' font-size="13.5" fill="{p['head']}">Add refuses already-superseded target.</text>
  <text x="440" y="258" font-family='{FONT_SANS}' font-size="13" fill="{p['muted']}">Manual file fork caught by onrecord check.</text>
  <text x="440" y="282" font-family='{FONT_MONO}' font-size="11.5" fill="{p['red_ink']}">error, claim A has already been superseded</text>

  <rect x="810" y="96" width="356" height="206" rx="14" fill="{p['surface']}" stroke="{p['amber_ink']}" stroke-width="1.4"/>
  <rect x="828" y="114" width="320" height="28" rx="8" fill="{p['amber_bg']}"/>
  <text x="988" y="132" text-anchor="middle" font-family='{FONT_MONO}' font-size="12" font-weight="700" fill="{p['amber_ink']}">3. SUBJECT CONFLICT (PRESERVED)</text>
  <text x="828" y="170" font-family='{FONT_MONO}' font-size="12.5" fill="{p['body']}">agent-ops:    claim-B (deploy ok)</text>
  <text x="828" y="196" font-family='{FONT_MONO}' font-size="12.5" fill="{p['amber_ink']}">agent-canary: claim-C (502 spike)</text>
  <text x="828" y="234" font-family='{FONT_SANS}' font-size="13.5" fill="{p['head']}">Both heads live on subject "deploy".</text>
  <text x="828" y="258" font-family='{FONT_SANS}' font-size="13" fill="{p['muted']}">Returns "conflict": true + both chains.</text>
  <text x="828" y="282" font-family='{FONT_MONO}' font-size="11.5" fill="{p['amber_ink']}">--fail-on-conflict exits 1 for CI gates</text>
</svg>
"""


def render_benchmark_chart_svg(mode: str) -> str:
    p = THEMES[mode]
    max_ms = max(r[3] for r in BENCH_ROWS)
    bar_max = 420.0
    rows_svg = []
    for idx, (label, size, chk_ms, subj_ms, due_ms, tput) in enumerate(BENCH_ROWS):
        y = 104 + idx * 62
        w_chk = max(14, int(round(bar_max * (chk_ms / max_ms))))
        rows_svg.append(
            f'  <text x="34" y="{y + 18}" font-family=\'{FONT_MONO}\' font-size="13" font-weight="700" fill="{p["head"]}">{label} ({size})</text>\n'
            f'  <rect x="278" y="{y - 2}" width="{int(bar_max)}" height="28" rx="7" fill="{p["surface2"]}" stroke="{p["stroke"]}" stroke-width="1"/>\n'
            f'  <rect x="278" y="{y - 2}" width="{w_chk}" height="28" rx="7" fill="{p["accent"]}"/>\n'
            f'  <text x="716" y="{y + 18}" font-family=\'{FONT_MONO}\' font-size="12.5" font-weight="700" fill="{p["purple_ink"]}">{chk_ms:.2f} ms check | {subj_ms:.2f} ms subject | {tput}</text>'
        )
    joined = "\n".join(rows_svg)
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1200 300" width="1200" height="300" role="img" aria-label="onrecord hosted benchmark profile">
  <defs>
    <linearGradient id="or-bm-bg-{mode}" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="{p['bg0']}"/>
      <stop offset="55%" stop-color="{p['bg1']}"/>
      <stop offset="100%" stop-color="{p['bg2']}"/>
    </linearGradient>
    <pattern id="or-bm-grid-{mode}" width="24" height="24" patternUnits="userSpaceOnUse">
      <circle cx="2" cy="2" r="1" fill="{p['muted']}" fill-opacity="0.12"/>
    </pattern>
  </defs>
  <rect x="4" y="4" width="1192" height="292" rx="18" fill="url(#or-bm-bg-{mode})" stroke="{p['frame']}" stroke-width="1.5"/>
  <rect x="4" y="4" width="1192" height="292" rx="18" fill="url(#or-bm-grid-{mode})"/>
  <text x="34" y="44" font-family='{FONT_SANS}' font-size="22" font-weight="700" fill="{p['title']}">Ledger Audit &amp; Chain Resolution Latency</text>
  <text x="34" y="68" font-family='{FONT_SANS}' font-size="13.5" fill="{p['muted']}">Hosted ubuntu-latest (Intel Xeon 6975P-C, 4 CPUs, --release) | O(N) indexed resolution | scripts/bench.py</text>
{joined}
</svg>
"""


def render_retrospective_arc_svg(mode: str) -> str:
    p = THEMES[mode]
    nodes = [
        (40, 148, 260, 74, "flighttape", "Canonical 1.0 run tape &amp; digest", False),
        (332, 148, 260, 74, "onrecord", "Append-only claim &amp; receipt store", True),
        (624, 148, 260, 74, "tetlock", "Pre-action confession &amp; grading", False),
        (916, 148, 244, 74, "muda", "Monthly Git rework statement", False),
        (80, 264, 320, 72, "unheard", "Rule obedience scorer", False),
        (440, 264, 320, 72, "bluepencil", "Evidence-backed rules editor", False),
        (800, 264, 320, 72, "retroforge", "Multi-tape setup proposal hunks", False),
        (240, 368, 340, 68, "secondtake", "Matched A/B setup regression watch", False),
        (620, 368, 340, 68, "touchstone", "Keep / kill / rerun experiment registry", False),
    ]
    rects = []
    for x, y, w, h, name, sub, is_here in nodes:
        fill = p["purple_bg"] if is_here else p["surface"]
        stroke = p["accent"] if is_here else p["stroke"]
        sw = "2.2" if is_here else "1.3"
        title_col = p["purple_ink"] if is_here else p["title"]
        badge = ""
        if is_here:
            badge = (
                f'  <rect x="{x + w - 94}" y="{y + 10}" width="80" height="20" rx="10" fill="{p["accent"]}"/>\n'
                f'  <text x="{x + w - 54}" y="{y + 24}" text-anchor="middle" font-family=\'{FONT_MONO}\' font-size="9.5" font-weight="700" fill="{p["bg0"]}">THIS REPO</text>\n'
            )
        rects.append(
            f'  <rect x="{x}" y="{y}" width="{w}" height="{h}" rx="12" fill="{fill}" stroke="{stroke}" stroke-width="{sw}"/>\n'
            f'{badge}'
            f'  <text x="{x + 16}" y="{y + 28}" font-family=\'{FONT_MONO}\' font-size="14" font-weight="700" fill="{title_col}">{name}</text>\n'
            f'  <text x="{x + 16}" y="{y + 52}" font-family=\'{FONT_SANS}\' font-size="12" fill="{p["muted"]}">{sub}</text>'
        )
    cards = "\n".join(rects)
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1200 462" width="1200" height="462" role="img" aria-label="Retrospective Line architecture highlighting onrecord">
  <defs>
    <linearGradient id="or-ra-bg-{mode}" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="{p['bg0']}"/>
      <stop offset="55%" stop-color="{p['bg1']}"/>
      <stop offset="100%" stop-color="{p['bg2']}"/>
    </linearGradient>
    <pattern id="or-ra-grid-{mode}" width="24" height="24" patternUnits="userSpaceOnUse">
      <circle cx="2" cy="2" r="1" fill="{p['muted']}" fill-opacity="0.12"/>
    </pattern>
  </defs>
  <rect x="4" y="4" width="1192" height="454" rx="18" fill="url(#or-ra-bg-{mode})" stroke="{p['frame']}" stroke-width="1.5"/>
  <rect x="4" y="4" width="1192" height="454" rx="18" fill="url(#or-ra-grid-{mode})"/>
  <text x="34" y="42" font-family='{FONT_SANS}' font-size="22" font-weight="700" fill="{p['title']}">Where Onrecord Fits in the Retrospective Line</text>
  <text x="34" y="64" font-family='{FONT_SANS}' font-size="13.5" fill="{p['muted']}">Standalone single-dep Rust crate; zero Cargo coupling upstream, consumed directly by tetlock.</text>

  <rect x="370" y="78" width="460" height="48" rx="11" fill="{p['surface2']}" stroke="{p['stroke']}" stroke-width="1.2"/>
  <text x="600" y="100" text-anchor="middle" font-family='{FONT_MONO}' font-size="13" font-weight="700" fill="{p['head']}">impatient-programming</text>
  <text x="600" y="117" text-anchor="middle" font-family='{FONT_SANS}' font-size="11.5" fill="{p['muted']}">Ten engineering principles &amp; executable document guard</text>
  <line x1="600" y1="126" x2="600" y2="146" stroke="{p['stroke']}" stroke-width="1.5" stroke-dasharray="4 4"/>
  <line x1="592" y1="185" x2="624" y2="185" stroke="{p['accent']}" stroke-width="2"/>
  <line x1="170" y1="222" x2="220" y2="264" stroke="{p['stroke']}" stroke-width="1.5"/>
  <line x1="400" y1="300" x2="440" y2="300" stroke="{p['stroke']}" stroke-width="1.5"/>
  <line x1="600" y1="336" x2="420" y2="368" stroke="{p['stroke']}" stroke-width="1.5"/>
  <line x1="580" y1="402" x2="620" y2="402" stroke="{p['stroke']}" stroke-width="1.5"/>
{cards}
</svg>
"""


def render_social_card_svg() -> str:
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1280 640" width="1280" height="640" role="img" aria-label="onrecord {VERSION_TAG} social card">
  <defs>
    <linearGradient id="or-sc-bg" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#0b0f17"/>
      <stop offset="60%" stop-color="#111827"/>
      <stop offset="100%" stop-color="#0b1120"/>
    </linearGradient>
    <linearGradient id="or-sc-acc" x1="0" y1="0" x2="1" y2="0">
      <stop offset="0%" stop-color="#a78bfa"/>
      <stop offset="100%" stop-color="#34d399"/>
    </linearGradient>
    <pattern id="or-sc-grid" width="26" height="26" patternUnits="userSpaceOnUse">
      <circle cx="2" cy="2" r="1" fill="#94a3b8" fill-opacity="0.14"/>
    </pattern>
  </defs>
  <rect width="1280" height="640" fill="url(#or-sc-bg)"/>
  <rect width="1280" height="640" fill="url(#or-sc-grid)"/>
  <rect x="0" y="0" width="1280" height="4" fill="url(#or-sc-acc)"/>

  <text x="56" y="64" font-family='{FONT_MONO}' font-size="17" font-weight="600" fill="#94a3b8">github.com/david-engelmann/onrecord</text>
  <rect x="1136" y="42" width="88" height="32" rx="16" fill="#1e1538" stroke="#a78bfa" stroke-width="1.5"/>
  <text x="1180" y="63" text-anchor="middle" font-family='{FONT_MONO}' font-size="16" font-weight="700" fill="#ddd6fe">{VERSION_TAG}</text>

  <rect x="56" y="136" width="78" height="78" rx="18" fill="#17112b" stroke="#a78bfa" stroke-width="2.5"/>
  <line x1="70" y1="196" x2="120" y2="196" stroke="#64748b" stroke-width="3" stroke-linecap="round"/>
  <path d="M 76 182 L 95 166 L 114 154" fill="none" stroke="#e2e8f0" stroke-width="3.2" stroke-linecap="round"/>
  <circle cx="76" cy="182" r="5" fill="#34d399"/>
  <circle cx="95" cy="166" r="5" fill="#a78bfa"/>
  <circle cx="114" cy="154" r="5" fill="#fbbf24"/>

  <text x="154" y="198" font-family='{FONT_SANS}' font-size="70" font-weight="800" fill="#f8fafc" letter-spacing="-2">onrecord</text>
  <text x="56" y="264" font-family='{FONT_SANS}' font-size="29" font-weight="700" fill="#e2e8f0">Append-only claim ledger for</text>
  <text x="56" y="302" font-family='{FONT_SANS}' font-size="29" font-weight="700" fill="#e2e8f0">cross-session agent memory</text>
  <text x="56" y="350" font-family='{FONT_SANS}' font-size="19" fill="#94a3b8">Position-bound SHA-256 IDs, linear supersession,</text>
  <text x="56" y="378" font-family='{FONT_SANS}' font-size="19" fill="#94a3b8">explicit conflict receipts, local MCP, and WASM Lab.</text>

  <rect x="708" y="148" width="516" height="316" rx="18" fill="#0f172a" stroke="#293548" stroke-width="1.5"/>
  <rect x="728" y="170" width="476" height="58" rx="10" fill="#0c291a" stroke="#22c55e" stroke-width="1.2"/>
  <text x="744" y="204" font-family='{FONT_MONO}' font-size="14" fill="#86efac">onrecord check record.jsonl</text>
  <text x="1188" y="204" text-anchor="end" font-family='{FONT_MONO}' font-size="14" font-weight="800" fill="#86efac">SOUND (0 DEFECTS)</text>

  <rect x="728" y="242" width="476" height="58" rx="10" fill="#1e1538" stroke="#a78bfa" stroke-width="1.2"/>
  <text x="744" y="276" font-family='{FONT_MONO}' font-size="14" fill="#ddd6fe">--supersedes claim-32f4daa5</text>
  <text x="1188" y="276" text-anchor="end" font-family='{FONT_MONO}' font-size="14" font-weight="800" fill="#ddd6fe">CHAIN 2 -&gt; 1</text>

  <rect x="728" y="314" width="476" height="58" rx="10" fill="#2a2009" stroke="#f59e0b" stroke-width="1.2"/>
  <text x="744" y="348" font-family='{FONT_MONO}' font-size="14" fill="#fde68a">onrecord subject deploy</text>
  <text x="1188" y="348" text-anchor="end" font-family='{FONT_MONO}' font-size="14" font-weight="800" fill="#fde68a">CONFLICT (2 HEADS)</text>

  <rect x="728" y="386" width="476" height="58" rx="10" fill="#311217" stroke="#ef4444" stroke-width="1.2"/>
  <text x="744" y="420" font-family='{FONT_MONO}' font-size="14" fill="#fca5a5">tamper line 1 text</text>
  <text x="1188" y="420" text-anchor="end" font-family='{FONT_MONO}' font-size="14" font-weight="800" fill="#fca5a5">LINE 1 MISMATCH</text>

  <rect x="56" y="546" width="234" height="40" rx="20" fill="#1e1538" stroke="#a78bfa" stroke-width="1.2"/>
  <text x="173" y="571" text-anchor="middle" font-family='{FONT_MONO}' font-size="15" font-weight="700" fill="#ddd6fe">cargo install onrecord</text>
  <rect x="306" y="546" width="152" height="40" rx="20" fill="#131c2e" stroke="#334155" stroke-width="1.2"/>
  <text x="382" y="571" text-anchor="middle" font-family='{FONT_MONO}' font-size="15" font-weight="600" fill="#cbd5e1">onrecord mcp</text>
  <rect x="474" y="546" width="166" height="40" rx="20" fill="#131c2e" stroke="#334155" stroke-width="1.2"/>
  <text x="557" y="571" text-anchor="middle" font-family='{FONT_MONO}' font-size="15" font-weight="600" fill="#cbd5e1">WASM Claim Lab</text>
  <rect x="656" y="546" width="184" height="40" rx="20" fill="#131c2e" stroke="#334155" stroke-width="1.2"/>
  <text x="748" y="571" text-anchor="middle" font-family='{FONT_MONO}' font-size="15" font-weight="600" fill="#cbd5e1">Single-Dep Rust</text>
  <rect x="856" y="546" width="144" height="40" rx="20" fill="#131c2e" stroke="#334155" stroke-width="1.2"/>
  <text x="928" y="571" text-anchor="middle" font-family='{FONT_MONO}' font-size="15" font-weight="600" fill="#cbd5e1">Zero Server</text>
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
    background: #0b0f17;
    color: #f8fafc;
    font-family: {FONT_SANS};
  }}
  .canvas {{
    position: relative;
    width: 1280px;
    height: 640px;
    background:
      radial-gradient(circle at 82% 20%, rgba(167, 139, 250, 0.16), transparent 45%),
      radial-gradient(circle at 18% 85%, rgba(52, 211, 153, 0.12), transparent 45%),
      linear-gradient(135deg, #0b0f17 0%, #111827 60%, #0b1120 100%);
    padding: 46px 56px;
    display: flex;
    flex-direction: column;
    justify-content: space-between;
  }}
  .top-accent {{
    position: absolute;
    top: 0;
    left: 0;
    right: 0;
    height: 4px;
    background: linear-gradient(90deg, #a78bfa, #34d399);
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
    font-family: {FONT_MONO};
    font-size: 17px;
    color: #94a3b8;
    font-weight: 600;
  }}
  .ver-badge {{
    padding: 6px 16px;
    border-radius: 999px;
    background: #1e1538;
    border: 1.5px solid #a78bfa;
    color: #ddd6fe;
    font-family: {FONT_MONO};
    font-size: 16px;
    font-weight: 700;
  }}
  .main-grid {{
    position: relative;
    z-index: 1;
    display: grid;
    grid-template-columns: 1.08fr 0.92fr;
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
    font-size: 70px;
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
    padding: 13px 16px;
    display: flex;
    justify-content: space-between;
    align-items: center;
    font-family: {FONT_MONO};
    font-size: 14px;
  }}
  .r-sound {{ background: #0c291a; border: 1px solid #22c55e; color: #86efac; }}
  .r-chain {{ background: #1e1538; border: 1px solid #a78bfa; color: #ddd6fe; }}
  .r-conflict {{ background: #2a2009; border: 1px solid #f59e0b; color: #fde68a; }}
  .r-tamper {{ background: #311217; border: 1px solid #ef4444; color: #fca5a5; }}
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
    font-family: {FONT_MONO};
    font-size: 15px;
    color: #cbd5e1;
    font-weight: 600;
  }}
  .pill.acc {{
    background: #1e1538;
    border-color: #a78bfa;
    color: #ddd6fe;
  }}
</style>
</head>
<body>
  <div class="canvas">
    <div class="top-accent"></div>
    <div class="grid-overlay"></div>
    <div class="top-rule">
      <div class="repo">github.com/david-engelmann/onrecord</div>
      <div class="ver-badge">{VERSION_TAG}</div>
    </div>
    <div class="main-grid">
      <div>
        <div class="brand-row">
          <svg width="78" height="78" viewBox="0 0 84 84">
            <rect x="2" y="2" width="80" height="80" rx="18" fill="#17112b" stroke="#a78bfa" stroke-width="2.5"/>
            <line x1="16" y1="62" x2="68" y2="62" stroke="#64748b" stroke-width="3" stroke-linecap="round"/>
            <path d="M 22 48 L 42 32 L 62 20" fill="none" stroke="#e2e8f0" stroke-width="3.2" stroke-linecap="round"/>
            <circle cx="22" cy="48" r="5" fill="#34d399"/>
            <circle cx="42" cy="32" r="5" fill="#a78bfa"/>
            <circle cx="62" cy="20" r="5" fill="#fbbf24"/>
          </svg>
          <h1>onrecord</h1>
        </div>
        <div class="headline">Append-only claim ledger for cross-session agent memory</div>
        <div class="sub">Position-bound SHA-256 IDs, linear supersession chains, explicit conflict detection, local MCP server, and live WASM Claim Lab.</div>
      </div>
      <div class="panel">
        <div class="row r-sound"><span>onrecord check record.jsonl</span><span class="tag">SOUND (0 DEFECTS)</span></div>
        <div class="row r-chain"><span>--supersedes claim-32f4daa5</span><span class="tag">CHAIN 2 -&gt; 1</span></div>
        <div class="row r-conflict"><span>onrecord subject deploy</span><span class="tag">CONFLICT (2 HEADS)</span></div>
        <div class="row r-tamper"><span>tamper line 1 text</span><span class="tag">LINE 1 MISMATCH</span></div>
      </div>
    </div>
    <div class="footer">
      <div class="pill acc">cargo install onrecord</div>
      <div class="pill">onrecord mcp</div>
      <div class="pill">WASM Claim Lab</div>
      <div class="pill">Single-Dep Rust</div>
      <div class="pill">Zero Server</div>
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


def chrome_screenshot(html: str, width: int, height: int, out_png: Path) -> None:
    chrome = Path("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome")
    if not chrome.exists():
        raise FileNotFoundError("Google Chrome not found for PNG rendering")
    with tempfile.TemporaryDirectory(dir=REPO_ROOT) as tmpdir:
        html_path = Path(tmpdir) / "render.html"
        html_path.write_text(html, encoding="utf-8")
        subprocess.run(
            [
                str(chrome),
                "--headless=new",
                "--disable-gpu",
                "--no-sandbox",
                "--hide-scrollbars",
                f"--window-size={width},{height}",
                f"--screenshot={out_png}",
                f"file://{html_path}",
            ],
            check=True,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
    w, h = png_dimensions(out_png)
    assert (w, h) == (width, height), f"expected {width}x{height}, got {w}x{h}"


def render_png_assets() -> None:
    social_tmp = DOCS_ASSETS / "social-card.png"
    chrome_screenshot(SOCIAL_CARD_HTML, 1280, 640, social_tmp)
    shutil.copyfile(social_tmp, DOCS_MEDIA / "social-card.png")
    shutil.copyfile(social_tmp, DOCS_MEDIA / "social-card-dark.png")

    icon_html = f"""<!DOCTYPE html>
<html><head><meta charset="utf-8"><style>
html, body {{ width: 256px; height: 256px; margin: 0; padding: 0; overflow: hidden; background: transparent; }}
</style></head><body>{render_icon_svg()}</body></html>"""
    chrome_screenshot(icon_html, 256, 256, DOCS_MEDIA / "icon.png")


def build_real_demo_cast(binary: Path, scratch: Path) -> Path:
    """Run real onrecord commands to produce an authentic asciinema v2 cast."""
    rec = scratch / "record.jsonl"

    def run_cli(args: list[str]) -> tuple[int, str]:
        proc = subprocess.run(
            [str(binary), *args],
            text=True,
            capture_output=True,
            cwd=scratch,
        )
        return proc.returncode, (proc.stdout or proc.stderr).rstrip()

    _, ver_out = run_cli(["--version"])
    _, id1 = run_cli([
        "add", str(rec),
        "--text", "Staging deploy v2.4.0 failed health check",
        "--asserter", "agent-ops",
        "--at", "2026-01-10T09:00:00Z",
        "--evidence", "trace:run-101",
        "--subject", "deploy",
    ])
    _, id2 = run_cli([
        "add", str(rec),
        "--text", "Staging deploy v2.4.1 passed after rollback",
        "--asserter", "agent-ops",
        "--at", "2026-01-11T14:30:00Z",
        "--evidence", "trace:run-108",
        "--supersedes", id1,
        "--subject", "deploy",
    ])
    _, id3 = run_cli([
        "add", str(rec),
        "--text", "Canary probe reports elevated 502 rate",
        "--asserter", "agent-canary",
        "--at", "2026-01-11T15:00:00Z",
        "--evidence", "metric:probe-884",
        "--subject", "deploy",
    ])
    subj_rc, subj_out = run_cli(["subject", "--fail-on-conflict", str(rec), "deploy"])
    assert subj_rc == 1
    subj_obj = json.loads(subj_out)
    assert subj_obj["conflict"] is True

    lines = rec.read_text(encoding="utf-8").splitlines()
    lines[0] = lines[0].replace("failed health check", "PASSED health check")
    rec.write_text("\n".join(lines) + "\n", encoding="utf-8")
    chk_rc, chk_out = run_cli(["check", str(rec)])
    assert chk_rc == 1

    events: list[list[object]] = []
    t = 0.0

    def emit(text: str, dt: float = 0.04) -> None:
        nonlocal t
        t = round(t + dt, 3)
        events.append([t, "o", text.replace("\n", "\r\n")])

    def type_cmd(cmd: str) -> None:
        emit("\x1b[1;35m$\x1b[0m ", 0.25)
        for ch in cmd:
            emit(ch, 0.016)
        emit("\r\n", 0.14)

    emit(f"\x1b[2J\x1b[H\x1b[1;35m# {ver_out} | append-only claim ledger demo\x1b[0m\r\n\r\n", 0.0)

    type_cmd('onrecord add record.jsonl --text "Deploy v2.4.0 failed" --asserter agent-ops --subject deploy ...')
    emit(f"\x1b[1;32m{id1}\x1b[0m\r\n\r\n", 0.7)

    type_cmd(f'onrecord add record.jsonl --text "Deploy v2.4.1 passed" --supersedes {id1} ...')
    emit(f"\x1b[1;35m{id2}\x1b[0m\r\n\r\n", 0.7)

    type_cmd('onrecord add record.jsonl --text "Canary 502 spike" --asserter agent-canary --subject deploy ...')
    emit(f"\x1b[1;33m{id3}\x1b[0m\r\n\r\n", 0.7)

    type_cmd("onrecord subject --fail-on-conflict record.jsonl deploy")
    head0 = subj_obj["claims"][0]["claim"]
    head1 = subj_obj["claims"][1]["claim"]
    emit(
        f'\x1b[33m{{"conflict": true, "subject": "deploy", "claims": [\r\n'
        f'  {{"id": "{head0["id"]}", "asserter": "{head0["asserter"]}", "chain_len": {len(subj_obj["claims"][0]["chain"])}}},\r\n'
        f'  {{"id": "{head1["id"]}", "asserter": "{head1["asserter"]}", "chain_len": {len(subj_obj["claims"][1]["chain"])}}}\r\n'
        f']}}\r\nexit 1 (unresolved conflict)\x1b[0m\r\n\r\n',
        1.7,
    )

    type_cmd("sed -i 's/failed/PASSED/' record.jsonl && onrecord check record.jsonl")
    emit(f"\x1b[1;31m{chk_out}\r\nexit 1 (tampered line caught by position-bound SHA-256)\x1b[0m\r\n", 2.0)

    cast_path = scratch / "demo.cast"
    header = json.dumps({"version": 2, "width": 100, "height": 26, "title": "onrecord v0.1.0"})
    lines_out = [header, *(json.dumps(ev) for ev in events)]
    cast_path.write_text("\n".join(lines_out) + "\n", encoding="utf-8")
    return cast_path


def render_demo_gif_and_poster() -> None:
    agg = shutil.which("agg") or "/opt/homebrew/bin/agg"
    ffmpeg = shutil.which("ffmpeg") or "/opt/homebrew/bin/ffmpeg"
    binary = REPO_ROOT / "target" / "release" / "onrecord"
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
                "100",
                "--rows",
                "26",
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
        shutil.copyfile(gif_path, DOCS_MEDIA / "money-shot.gif")
        assert gif_path.stat().st_size < 2_500_000, f"demo.gif too large: {gif_path.stat().st_size}"
        png_dimensions(poster_path)


def generated_svgs() -> dict[Path, str]:
    out: dict[Path, str] = {
        DOCS_MEDIA / "icon.svg": render_icon_svg(),
        DOCS_ASSETS / "hero.svg": render_hero_svg("dark"),
        DOCS_ASSETS / "social-card.svg": render_social_card_svg(),
        DOCS_MEDIA / "social-card.svg": render_social_card_svg(),
        DOCS_MEDIA / "architecture.svg": render_supersession_vs_conflict_svg("dark"),
        DOCS_MEDIA / "benchmark-chart.svg": render_benchmark_chart_svg("dark"),
        DOCS_MEDIA / "retrospective-arc.svg": render_retrospective_arc_svg("dark"),
    }
    for mode in ("dark", "light"):
        out[DOCS_ASSETS / f"hero-{mode}.svg"] = render_hero_svg(mode)
        out[DOCS_MEDIA / f"onrecord-lockup-{mode}.svg"] = render_lockup_svg(mode)
        out[DOCS_MEDIA / f"lockup-{mode}.svg"] = render_lockup_svg(mode)
        out[DOCS_MEDIA / f"how-it-works-{mode}.svg"] = render_how_it_works_svg(mode)
        out[DOCS_MEDIA / f"supersession-vs-conflict-{mode}.svg"] = render_supersession_vs_conflict_svg(mode)
        out[DOCS_MEDIA / f"benchmark-chart-{mode}.svg"] = render_benchmark_chart_svg(mode)
        out[DOCS_MEDIA / f"retrospective-arc-{mode}.svg"] = render_retrospective_arc_svg(mode)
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

    assert png_dimensions(DOCS_ASSETS / "social-card.png") == (1280, 640)
    assert (DOCS_ASSETS / "social-card.png").read_bytes() == (DOCS_MEDIA / "social-card.png").read_bytes()
    assert png_dimensions(DOCS_MEDIA / "icon.png") == (256, 256)
    pw, ph = png_dimensions(DOCS_MEDIA / "demo-poster.png")
    assert pw >= 640 and ph >= 320
    gif_bytes = (DOCS_MEDIA / "demo.gif").read_bytes()
    assert gif_bytes[:6] in (b"GIF87a", b"GIF89a")
    assert 10_000 < len(gif_bytes) < 2_500_000


def main() -> int:
    parser = argparse.ArgumentParser(description="Render and verify onrecord brand visual assets")
    parser.add_argument("--check", action="store_true", help="Verify generated assets without regenerating binaries")
    args = parser.parse_args()

    DOCS_MEDIA.mkdir(parents=True, exist_ok=True)
    DOCS_ASSETS.mkdir(parents=True, exist_ok=True)
    if args.check:
        check_all()
        print("render_assets: all visual assets verified cleanly")
        return 0

    for path, content in generated_svgs().items():
        path.write_text(content, encoding="utf-8")
    render_png_assets()
    render_demo_gif_and_poster()
    check_all()
    print("render_assets: generated and verified all SVGs, PNGs, demo.gif, and demo-poster.png")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
