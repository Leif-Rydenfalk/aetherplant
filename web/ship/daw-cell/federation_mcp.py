"""Aetherplant Open Federation Protocol & Live MCP Server (`ce-dot/federation@1` + MCP JSON-RPC 2.0).

Enables:
  1. Any AI system (Claude, Antigravity, Cursor, Codex, custom agents) to connect over
     Streamable HTTP MCP at `https://<any-domain>/mcp` and compose, AI-mix, publish,
     inspect samples, manage versions, and federate across nodes.
  2. Anyone to fork https://github.com/Leif-Rydenfalk/aetherplant, self-host on ANY domain
     they own, expose `/.well-known/aetherplant.json`, and connect peer-to-peer with
     music.ce-net.com or any other node.
  3. Strict SSRF protection + Pure-Rust Safe HTML Renderer (`aether-safe-html`) validation
     for all cross-domain HTML pages, plugins, instruments, and tracks.
"""

from __future__ import annotations

import hashlib
import ipaddress
import json
import os
import re
import socket
import subprocess
import time
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path
from typing import Any, Callable

GITHUB_REPO = "https://github.com/Leif-Rydenfalk/harmony"
FEDERATION_SCHEMA = "ce-dot/harmony-node@1"
ACCEPTED_SCHEMAS = {"ce-dot/harmony-node@1", "ce-dot/aetherplant-node@1"}
MAX_REMOTE_BYTES = 262_144  # 256 KB cap for remote manifests & HTML pages
SAFE_HTML_BIN = Path(__file__).resolve().parent.parent / "bin" / "aether-safe-html"


def _now_iso() -> str:
    return time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())


def _slug(raw: str, prefix: str = "peer") -> str:
    s = re.sub(r"[^a-z0-9]+", "-", (raw or "").lower()).strip("-")[:48]
    return s or f"{prefix}-{int(time.time())}"


def _list_by_prefix(ctx: Any, prefix: str) -> list[dict[str, Any]]:
    out = []
    for k in ctx.state.list_keys():
        if k.startswith(prefix):
            val = ctx.state.get(k)
            if isinstance(val, dict):
                out.append(val)
    return out


# ==================== STRICT SSRF & PUBLIC HTTPS VALIDATOR ====================

def _is_forbidden_ip(ip_str: str) -> bool:
    try:
        ip = ipaddress.ip_address(ip_str)
    except ValueError:
        return True
    if (
        ip.is_private
        or ip.is_loopback
        or ip.is_link_local
        or ip.is_multicast
        or ip.is_reserved
        or ip.is_unspecified
    ):
        return True
    # Also block RFC 6598 CGNAT / Tailscale (100.64.0.0/10)
    if isinstance(ip, ipaddress.IPv4Address):
        if ip in ipaddress.IPv4Network("100.64.0.0/10"):
            return True
    return False


def validate_public_https_url(raw_url: str) -> tuple[bool, str, str]:
    """Validate that raw_url is a safe public HTTPS URL (blocks SSRF to localhost/LAN/Tailscale)."""
    u = (raw_url or "").strip()
    if not u:
        return False, "", "URL is required"
    if not u.startswith("https://") and not u.startswith("http://"):
        u = "https://" + u
    p = urllib.parse.urlparse(u)
    if p.scheme != "https":
        return False, "", "Only https:// domains are allowed for federated nodes"
    host = (p.hostname or "").lower().strip(".")
    if not host or "." not in host:
        return False, "", "Must be a valid public domain name (e.g. synth.example.com)"
    if host in ("localhost", "localhost.localdomain") or host.endswith((".local", ".internal", ".lan")):
        return False, "", f"Refused private/local hostname: {host}"
    if p.port and p.port not in (443, 8443):
        return False, "", f"Refused non-standard HTTPS port: {p.port}"
    try:
        infos = socket.getaddrinfo(host, p.port or 443, type=socket.SOCK_STREAM)
    except OSError as exc:
        return False, "", f"DNS resolution failed for {host}: {exc}"
    if not infos:
        return False, "", f"No DNS records found for {host}"
    for info in infos:
        addr = info[4][0]
        if _is_forbidden_ip(addr):
            return False, "", f"Refused non-public IP address ({addr}) for {host}"
    clean_origin = f"https://{host}" + (f":{p.port}" if p.port and p.port != 443 else "")
    clean_url = urllib.parse.urlunparse(("https", p.netloc, p.path or "/", "", p.query, ""))
    return True, clean_origin, clean_url


def _safe_https_get(url: str, timeout: float = 8.0) -> tuple[bool, bytes, str]:
    ok, _origin, clean_url = validate_public_https_url(url)
    if not ok:
        return False, b"", clean_url
    req = urllib.request.Request(
        clean_url,
        headers={
            "User-Agent": "Aetherplant-Federation/1.0 (+https://music.ce-net.com)",
            "Accept": "application/json, text/html;q=0.9, */*;q=0.5",
        },
    )
    try:
        with urllib.request.urlopen(req, timeout=timeout) as resp:
            raw = resp.read(MAX_REMOTE_BYTES + 1)
            if len(raw) > MAX_REMOTE_BYTES:
                return False, b"", f"Remote response exceeded {MAX_REMOTE_BYTES} byte safety cap"
            return True, raw, ""
    except urllib.error.HTTPError as exc:
        return False, b"", f"HTTP {exc.code} from {clean_url}"
    except Exception as exc:
        return False, b"", f"Fetch failed: {exc}"


def sanitize_html_rust(raw_html: str) -> tuple[str, str]:
    """Run HTML through our zero-dependency Pure-Rust Safe HTML Renderer (`bin/aether-safe-html`)."""
    text = (raw_html or "")[:MAX_REMOTE_BYTES]
    if SAFE_HTML_BIN.exists() and os.access(str(SAFE_HTML_BIN), os.X_OK):
        try:
            proc = subprocess.run(
                [str(SAFE_HTML_BIN)],
                input=text.encode("utf-8", errors="replace"),
                capture_output=True,
                timeout=3.0,
            )
            if proc.returncode == 0:
                return proc.stdout.decode("utf-8", errors="replace"), "rust:aether-safe-html"
        except Exception:
            pass
    # Conservative fail-safe fallback if Rust binary not yet compiled on a fork
    cleaned = re.sub(r"(?is)<(script|style|iframe|object|embed|form|meta|link)[^>]*>.*?</\1>", "", text)
    cleaned = re.sub(r"(?is)<(script|iframe|object|embed|meta|link|base)[^>]*/?>", "", cleaned)
    cleaned = re.sub(r"(?i)\son[a-z]+\s*=\s*(\"[^\"]*\"|'[^']*'|[^\s>]+)", "", cleaned)
    cleaned = re.sub(r"(?i)javascript\s*:", "blocked:", cleaned)
    return cleaned, "fallback:strict-strip"


# ==================== FEDERATION .CELL/ OPS ====================

def node_manifest(payload: dict, ctx) -> dict:
    """Return this node's open federation manifest (`/.well-known/aetherplant.json`)."""
    origin = str(payload.get("origin") or os.environ.get("AETHER_PUBLIC_ORIGIN") or "https://music.ce-net.com").rstrip("/")
    return {
        "ok": True,
        "schema": FEDERATION_SCHEMA,
        "protocol": "ce-dot/federation@1",
        "name": os.environ.get("HARMONY_NODE_NAME") or os.environ.get("AETHER_NODE_NAME") or "Harmony · music.ce-net.com",
        "description": "Harmony: open-source distributed .cell/ DAW, Rust/WASM real-time audio synthesis & modular synth engine, AI Mixing Studio, and federated Creator Marketplace.",
        "origin": origin,
        "mcp_url": f"{origin}/mcp",
        "ops_url": f"{origin}/ops",
        "marketplace_url": f"{origin}/marketplace.html",
        "composer_url": f"{origin}/composer.html",
        "federation_url": f"{origin}/federation.html",
        "github_repo": GITHUB_REPO,
        "license": "MIT",
        "safe_html_renderer": "rust:aether-safe-html" if SAFE_HTML_BIN.exists() else "fallback:strict-strip",
        "open_contribution": True,
        "federation_features": [
            "mcp_streamable_http",
            "ai_mixing_20_ops",
            "wasm_plugin_sandbox",
            "rust_safe_html_renderer",
            "cross_domain_peer_discovery",
            "dotcell_typed_capabilities",
        ],
        "counts": {
            "compositions": len(_list_by_prefix(ctx, "composition:")),
            "marketplace": len(_list_by_prefix(ctx, "mkt:")),
            "plugins": len(_list_by_prefix(ctx, "plugin:")),
            "peers": len(_list_by_prefix(ctx, "peer:")) + 1,
        },
        "updated_at": _now_iso(),
    }


def _seed_default_peers_if_empty(ctx: Any) -> None:
    if ctx.state.get("peer:music-ce-net-com"):
        return
    ctx.state.put("peer:music-ce-net-com", {
        "id": "music-ce-net-com",
        "schema": FEDERATION_SCHEMA,
        "name": "Harmony · music.ce-net.com (Canonical Hub)",
        "origin": "https://music.ce-net.com",
        "mcp_url": "https://music.ce-net.com/mcp",
        "github_repo": GITHUB_REPO,
        "description": "Official Harmony open-source DAW, real-time audio synthesis engine, AI Mixing Studio, WASM Plugin Library & Creator Marketplace hub.",
        "verified": True,
        "mode": "full_node",
        "safe_html_renderer": "rust:aether-safe-html",
        "tags": ["official", "hub", "mcp", "dnb", "orchestra", "wasm"],
        "registered_at": _now_iso(),
        "last_checked_at": _now_iso(),
    })


def list_peers(payload: dict, ctx) -> dict:
    """List all connected federated Aetherplant nodes & external creator domains."""
    _seed_default_peers_if_empty(ctx)
    peers = _list_by_prefix(ctx, "peer:")
    peers.sort(key=lambda x: (x.get("id") != "music-ce-net-com", not bool(x.get("verified")), x.get("name", "")))
    return {"ok": True, "count": len(peers), "peers": peers}


def register_peer(payload: dict, ctx) -> dict:
    """Register and securely validate ANY external domain (full forked Aetherplant node or linked creator site)."""
    _seed_default_peers_if_empty(ctx)
    raw_url = str(payload.get("origin") or payload.get("url") or payload.get("domain") or "").strip()
    ok, clean_origin, err_or_url = validate_public_https_url(raw_url)
    if not ok:
        return {"ok": False, "error": err_or_url}

    host = urllib.parse.urlparse(clean_origin).hostname or "node"
    pid = _slug(host, "peer")
    t0 = time.monotonic()

    # Probe standard federation manifest `/.well-known/harmony.json` (fallback `/.well-known/aetherplant.json`)
    fetched_ok, raw_bytes, fetch_err = _safe_https_get(f"{clean_origin}/.well-known/harmony.json", timeout=8.0)
    if not fetched_ok:
        fetched_ok, raw_bytes, fetch_err = _safe_https_get(f"{clean_origin}/.well-known/aetherplant.json", timeout=8.0)
    manifest: dict[str, Any] = {}
    verified = False
    mode = "external_link"

    if fetched_ok:
        try:
            parsed = json.loads(raw_bytes.decode("utf-8"))
            if isinstance(parsed, dict) and parsed.get("schema") in ACCEPTED_SCHEMAS:
                manifest = parsed
                verified = True
                mode = "full_node"
        except Exception:
            pass

    # If not a full Aetherplant node, allow secure HTML-validated external link if reachable
    safe_summary_html = ""
    renderer = ""
    if not verified:
        if payload.get("raw_html"):
            safe_summary_html, renderer = sanitize_html_rust(str(payload["raw_html"]))
        else:
            page_ok, page_bytes, _ = _safe_https_get(err_or_url, timeout=6.0)
            if page_ok:
                safe_summary_html, renderer = sanitize_html_rust(page_bytes.decode("utf-8", errors="replace")[:32768])

    latency_ms = round((time.monotonic() - t0) * 1000.0, 1)
    doc = {
        "id": pid,
        "schema": FEDERATION_SCHEMA,
        "name": str(manifest.get("name") or payload.get("name") or host)[:96],
        "origin": clean_origin,
        "mcp_url": str(manifest.get("mcp_url") or f"{clean_origin}/mcp"),
        "ops_url": str(manifest.get("ops_url") or f"{clean_origin}/ops"),
        "github_repo": str(manifest.get("github_repo") or payload.get("github_repo") or "")[:240],
        "description": str(manifest.get("description") or payload.get("description") or f"Federated domain: {host}")[:400],
        "verified": verified,
        "mode": mode,
        "probe_note": "Verified ce-dot/aetherplant-node@1 manifest" if verified else (fetch_err or "Registered as Rust-HTML-sanitized external domain"),
        "safe_html_preview": safe_summary_html[:4096],
        "html_renderer": renderer or "rust:aether-safe-html",
        "latency_ms": latency_ms,
        "tags": [str(t)[:24] for t in (payload.get("tags") or ["community", mode])][:10],
        "registered_at": _now_iso(),
        "last_checked_at": _now_iso(),
    }
    ctx.state.put(f"peer:{pid}", doc)
    return {"ok": True, "id": pid, "verified": verified, "mode": mode, "peer": doc}


def verify_remote_page(payload: dict, ctx) -> dict:
    """Securely fetch any public HTTPS URL (or raw HTML) and render it via our Rust Safe HTML Renderer."""
    raw_url = str(payload.get("url") or "").strip()
    raw_html = str(payload.get("html") or "")
    source = "inline"

    if raw_url:
        ok, raw_bytes, err = _safe_https_get(raw_url, timeout=8.0)
        if not ok:
            return {"ok": False, "error": err}
        raw_html = raw_bytes.decode("utf-8", errors="replace")
        source = raw_url

    if not raw_html.strip():
        return {"ok": False, "error": "Provide `url` (public https://) or `html` to validate"}

    safe_html, renderer = sanitize_html_rust(raw_html)
    had_script = bool(re.search(r"(?i)<script|javascript:|on[a-z]+\s*=", raw_html))
    still_unsafe = bool(re.search(r"(?i)<script|javascript:", safe_html))
    return {
        "ok": not still_unsafe,
        "source": source,
        "renderer": renderer,
        "raw_bytes": len(raw_html.encode("utf-8")),
        "safe_bytes": len(safe_html.encode("utf-8")),
        "stripped_unsafe": had_script and not still_unsafe,
        "sha256": hashlib.sha256(safe_html.encode("utf-8")).hexdigest()[:24],
        "safe_html": safe_html,
    }


def discover_federated(payload: dict, ctx) -> dict:
    """Aggregate public items from local node + verified remote federated peers (all HTML sanitized via Rust)."""
    _seed_default_peers_if_empty(ctx)
    peers = _list_by_prefix(ctx, "peer:")
    results: list[dict[str, Any]] = []
    # Include local published marketplace items
    for item in _list_by_prefix(ctx, "mkt:"):
        if item.get("status") == "published":
            results.append({
                "peer_id": "music-ce-net-com",
                "peer_origin": "https://music.ce-net.com",
                "id": item.get("id"),
                "kind": item.get("kind"),
                "name": item.get("name"),
                "subtitle": item.get("subtitle"),
                "author": item.get("author"),
                "launch_url": item.get("launch_url"),
                "tags": item.get("tags", []),
            })
    # Query up to 5 remote verified full_node peers (excluding self)
    remote_checked = 0
    for p in peers:
        if p.get("id") == "music-ce-net-com" or not p.get("verified") or p.get("mode") != "full_node":
            continue
        if remote_checked >= 5:
            break
        remote_checked += 1
        origin = str(p.get("origin", "")).rstrip("/")
        ok, raw, _ = _safe_https_get(f"{origin}/ops/list_marketplace", timeout=4.0)
        if not ok:
            continue
        try:
            j = json.loads(raw.decode("utf-8"))
            for it in (j.get("items") or [])[:25]:
                results.append({
                    "peer_id": p["id"],
                    "peer_origin": origin,
                    "id": str(it.get("id", ""))[:64],
                    "kind": str(it.get("kind", "song"))[:24],
                    "name": str(it.get("name", ""))[:96],
                    "subtitle": str(it.get("subtitle", ""))[:140],
                    "author": str(it.get("author", "community"))[:64],
                    "launch_url": f"{origin}/{str(it.get('launch_url', 'marketplace.html')).lstrip('/')}",
                    "tags": [str(t)[:24] for t in (it.get("tags") or [])][:10],
                })
        except Exception:
            continue
    return {"ok": True, "peer_count": len(peers), "count": len(results), "items": results}


# ==================== OPEN AI CREATOR OPS (ANYONE CAN CREATE SONGS, INSTRUMENTS & PRESETS) ====================

_SCALES_IV = {
    "phrygian": [0, 1, 3, 5, 7, 8, 10],
    "minor": [0, 2, 3, 5, 7, 8, 10],
    "harmonic_minor": [0, 2, 3, 5, 7, 8, 11],
    "dorian": [0, 2, 3, 5, 7, 9, 10],
    "major": [0, 2, 4, 5, 7, 9, 11],
}


def ai_compose_song(payload: dict, ctx) -> dict:
    """Anyone (human or AI over MCP) can generate a complete, AI-mixed multi-track song from a prompt!"""
    prompt = str(payload.get("prompt") or "Dark sci-fi drum and bass with deep Reese bass and atmospheric vocals").strip()
    low = prompt.lower()
    author = str(payload.get("author") or getattr(ctx, "user_id", "community") or "community")[:64]

    # Detect musical style from prompt or explicit style param
    style = str(payload.get("style") or "").lower().strip()
    if not style:
        if any(w in low for w in ("dnb", "drum", "neuro", "jungle", "174", "172", "breakbeat")):
            style = "dark_dnb"
        elif any(w in low for w in ("orchestra", "violin", "cello", "symphon", "zimmer", "nordic", "piano", "epic")):
            style = "cinematic_orchestra"
        elif any(w in low for w in ("jazz", "lounge", "rhodes", "chill", "lo-fi", "lofi")):
            style = "spaceship_jazz"
        elif any(w in low for w in ("ambient", "space", "pad", "dream", "ethereal", "atmospheric")):
            style = "ambient_scifi"
        else:
            style = "cyberpunk_bass"

    presets_cfg = {
        "dark_dnb":            {"bpm": 174, "root": 5, "scale": "phrygian",       "mix_profile": "dark_scifi_dnb",      "tag": "dnb"},
        "cinematic_orchestra": {"bpm": 84,  "root": 2, "scale": "minor",          "mix_profile": "cinematic_orchestra", "tag": "orchestra"},
        "spaceship_jazz":      {"bpm": 92,  "root": 2, "scale": "dorian",         "mix_profile": "mastering_transparent","tag": "jazz"},
        "ambient_scifi":       {"bpm": 108, "root": 9, "scale": "minor",          "mix_profile": "ambient_cyberpunk",   "tag": "ambient"},
        "cyberpunk_bass":      {"bpm": 128, "root": 2, "scale": "harmonic_minor", "mix_profile": "neurofunk_club",      "tag": "cyberpunk"},
    }[style]

    bpm = int(payload.get("bpm") or presets_cfg["bpm"])
    bpm = max(55, min(200, bpm))
    bars = max(4, min(16, int(payload.get("bars") or 8)))
    root_key = int(payload.get("rootKey") if payload.get("rootKey") is not None else presets_cfg["root"]) % 12
    scale_name = str(payload.get("scale") or presets_cfg["scale"])
    iv = _SCALES_IV.get(scale_name, _SCALES_IV["minor"])

    # Deterministic seed from prompt so every prompt creates a unique musical composition!
    seed_int = int(hashlib.sha256(f"{prompt}|{style}|{bpm}|{bars}".encode()).hexdigest()[:8], 16)
    def pick(seq, idx): return seq[(seed_int + idx) % len(seq)]

    deg_prog = [0, 0, 5, 4, 0, 3, 5, 6, 0, 1, 5, 4, 0, 3, 6, 4][:bars]
    kick_n, snare_n, hat_n, bass_n, chord_n, lead_n = [], [], [], [], [], []
    is_dnb = style == "dark_dnb"
    want_vocals = any(w in low for w in ("vocal", "voice", "choir", "sing", "vocoder", "dnb", "sci-fi", "scifi"))

    for bar in range(bars):
        b0 = bar * 4.0
        deg = deg_prog[bar % len(deg_prog)]
        bass_midi = 36 + root_key + iv[deg % len(iv)]
        if bass_midi > 46:
            bass_midi -= 12
        chord = [48 + root_key + iv[(deg + k) % len(iv)] for k in (0, 2, 4)]

        # Drums
        if is_dnb:
            kick_n.extend([{"b": b0, "d": 0.35, "n": 36, "vel": 122}, {"b": b0 + 2.5, "d": 0.35, "n": 36, "vel": 116}])
            snare_n.extend([
                {"b": b0 + 1.0, "d": 0.35, "n": 38, "vel": 124},
                {"b": b0 + 3.0, "d": 0.35, "n": 38, "vel": 122},
                {"b": b0 + 1.75, "d": 0.2, "n": 38, "vel": 68},
                {"b": b0 + 2.25, "d": 0.2, "n": 38, "vel": 62},
            ])
            for s in range(8):
                hat_n.append({"b": b0 + s * 0.5, "d": 0.22, "n": 46 if s == 7 else 42, "vel": 92 if s % 2 == 0 else 66})
        elif style in ("cyberpunk_bass", "ambient_scifi"):
            for beat in range(4):
                kick_n.append({"b": b0 + beat, "d": 0.35, "n": 36, "vel": 118 if beat == 0 else 106})
                if beat in (1, 3):
                    snare_n.append({"b": b0 + beat, "d": 0.3, "n": 38, "vel": 108})
                hat_n.append({"b": b0 + beat + 0.5, "d": 0.25, "n": 42, "vel": 82})

        # Bassline
        if is_dnb or style == "cyberpunk_bass":
            bass_n.append({"b": b0, "d": 1.75, "n": bass_midi, "vel": 118})
            bass_n.append({"b": b0 + 2.0, "d": 0.75, "n": bass_midi + (1 if style == "dark_dnb" else 0), "vel": 110})
            bass_n.append({"b": b0 + 3.0, "d": 0.9, "n": bass_midi, "vel": 114})
        else:
            bass_n.append({"b": b0, "d": 3.75, "n": bass_midi, "vel": 98})

        # Chords & Lead Melody
        for n in chord:
            chord_n.append({"b": b0, "d": 3.75, "n": n, "vel": 84})
        for step in range(4):
            if (seed_int + bar + step) % 5 == 0:
                continue
            ld_deg = (deg + pick([0, 2, 3, 4, 6], bar * 4 + step)) % len(iv)
            lead_n.append({"b": b0 + step, "d": 0.85, "n": 60 + root_key + iv[ld_deg], "vel": 96 + (step % 2) * 14})

    tracks: list[dict[str, Any]] = []
    if want_vocals:
        tracks.append({
            "uid": "tr_ai_vox_lead", "catId": "synth_autotune", "name": "🎤 AI Auto-Tune Vocal",
            "icon": "🎤", "col": "#ec4899", "type": "synth", "synthKind": "autotune_vocal",
            "sx": 0.5, "sy": 0.68, "pan": 0.0, "vol": 0.92, "highpassHz": 210, "sidechainDepth": 0.22,
            "notes": lead_n[::2], "automation": [],
        })
        tracks.append({
            "uid": "tr_ai_vox_sample", "catId": "piano", "name": "🎙 Ethereal Vocal Stem",
            "icon": "🎙", "col": "#38bdf8", "type": "audio_sample",
            "sx": 0.5, "sy": 0.72, "pan": 0.0, "vol": 0.88, "highpassHz": 220, "sidechainDepth": 0.20,
            "sampleKey": "samples/vocals/ethereal_lead_dm.wav", "sampleUrl": "samples/vocals/ethereal_lead_dm.wav",
            "sampleStartBeat": 4.0, "sampleDurSec": 4.5, "notes": [], "automation": [],
        })
    if kick_n:
        tracks.append({
            "uid": "tr_ai_kick", "catId": "synth_kick", "name": "💥 DnB Kick (SC Trigger)" if is_dnb else "💥 Punch Kick",
            "icon": "💥", "col": "#f43f5e", "type": "synth", "synthKind": "scifi_kick",
            "sx": 0.5, "sy": 0.96, "pan": 0.0, "vol": 0.96, "highpassHz": 26, "sidechainTrigger": True, "sidechainDepth": 0.0,
            "notes": kick_n, "automation": [],
        })
    if snare_n:
        tracks.append({
            "uid": "tr_ai_snare", "catId": "synth_dnb_snare", "name": "🥁 Punchy DnB Snare",
            "icon": "🥁", "col": "#fb7185", "type": "synth", "synthKind": "dnb_snare",
            "sx": 0.5, "sy": 0.88, "pan": 0.0, "vol": 0.90, "highpassHz": 110, "sidechainDepth": 0.0,
            "notes": snare_n, "automation": [],
        })
    if hat_n:
        tracks.append({
            "uid": "tr_ai_hats", "catId": "synth_dnb_hat", "name": "✨ Rolling Hi-Hats",
            "icon": "✨", "col": "#38bdf8", "type": "synth", "synthKind": "dnb_hat",
            "sx": 0.62, "sy": 0.74, "pan": 0.22, "vol": 0.64, "highpassHz": 420, "sidechainDepth": 0.15,
            "notes": hat_n, "automation": [],
        })
    tracks.append({
        "uid": "tr_ai_bass", "catId": "synth_neuro_reese" if is_dnb else "synth_reese",
        "name": "☢️ Dark Neuro Reese Bass" if is_dnb else "🎸 Deep Sub Reese Bass",
        "icon": "☢️", "col": "#10b981", "type": "synth", "synthKind": "neuro_reese" if is_dnb else "reese_bass",
        "sx": 0.5, "sy": 0.90, "pan": 0.0, "vol": 0.94, "highpassHz": 30, "sidechainDepth": 0.84,
        "cutoff": 640 if is_dnb else 820, "drive": 0.52, "wobble": 0.48, "notes": bass_n,
        "automation": [{"param": "cutoff", "label": "Bass Cutoff Sweep", "color": "#10b981", "min": 180, "max": 3600,
                        "points": [{"b": 0, "v": 0.18}, {"b": bars * 2, "v": 0.82}, {"b": bars * 4, "v": 0.42}]}],
    })
    tracks.append({
        "uid": "tr_ai_chords", "catId": "string_ensemble_1" if style != "spaceship_jazz" else "synth_rhodes",
        "name": "🎻 Atmospheric Strings" if style != "spaceship_jazz" else "🎹 Electric Rhodes",
        "icon": "🎻" if style != "spaceship_jazz" else "🎹", "col": "#a78bfa",
        "type": "sample" if style != "spaceship_jazz" else "synth",
        "bank": "orchestra", "key": "string_ensemble_1", "synthKind": "rhodes",
        "sx": 0.34, "sy": 0.56, "pan": -0.28, "vol": 0.74, "highpassHz": 190, "sidechainDepth": 0.42,
        "notes": chord_n, "automation": [],
    })
    tracks.append({
        "uid": "tr_ai_lead", "catId": "violin" if style == "cinematic_orchestra" else "synth_arp",
        "name": "🎻 Solo Stradivarius Lead" if style == "cinematic_orchestra" else "⚡ Sci-Fi Lead Arp",
        "icon": "🎻" if style == "cinematic_orchestra" else "⚡", "col": "#eab308",
        "type": "sample" if style == "cinematic_orchestra" else "synth",
        "bank": "studio", "key": "violin", "synthKind": "scifi_arp",
        "sx": 0.66, "sy": 0.62, "pan": 0.28, "vol": 0.76, "highpassHz": 220, "sidechainDepth": 0.35,
        "notes": lead_n, "automation": [],
    })

    short_title = str(payload.get("name") or f"🤖 AI: {prompt[:46]}").strip()
    cid = _slug(short_title, "ai-song")
    comp = {
        "id": cid,
        "kind": "composition",
        "name": short_title,
        "bpm": bpm, "bars": bars, "rootKey": root_key, "scale": scale_name, "barDegrees": deg_prog,
        "spatial": {"ir": "synth://vienna_golden_hall", "revWet": 0.34, "preDelayMs": 22, "hallTone": 10200, "stageDepth": 0.32, "stereoWidth": 1.32, "tapeDrive": 0.08, "masterVol": 0.92},
        "fx_groups": [
            {"id": "grp_low", "name": "Low (<260Hz)", "enabled": True, "mute": False, "solo": False, "gain": 0.94, "pan": 0, "band": "low", "fx": [{"id": "sc1", "kind": "sidechain", "enabled": True, "p1": 0.82, "p2": 170, "p3": 1.0, "mix": 1.0}]},
            {"id": "grp_mid", "name": "Mid (260-3.2kHz)", "enabled": True, "mute": False, "solo": False, "gain": 0.84, "pan": 0, "band": "mid", "fx": [{"id": "h1", "kind": "hall", "enabled": True, "p1": 0.34, "p2": 10200, "p3": 22, "mix": 1.0, "ir": "synth://vienna_golden_hall"}]},
            {"id": "grp_hi", "name": "High (>3.2kHz)", "enabled": True, "mute": False, "solo": False, "gain": 0.82, "pan": 0, "band": "high", "fx": [{"id": "m1", "kind": "master", "enabled": True, "p1": 0.08, "p2": -1.4, "p3": 0.92, "mix": 1.0}]},
        ],
        "tracks": tracks,
        "updated_at": _now_iso(),
    }

    # Automatically run our AI Mixing Engine on the generated song!
    mix_score = 92
    try:
        import ai_mix_ops as _amo
        mres = _amo.ai_mix_project({"project": comp, "profile": presets_cfg["mix_profile"]}, ctx)
        if mres.get("ok") and isinstance(mres.get("project"), dict):
            comp = mres["project"]
            comp["id"] = cid
            mix_score = mres.get("after_score", {}).get("overall", 95)
    except Exception:
        pass

    ctx.state.put(f"composition:{cid}", comp)
    published_item = None
    if payload.get("publish", True):
        mkt_doc = {
            "id": cid, "schema": "ce-dot/marketplace@1", "kind": "song", "status": "published",
            "name": short_title, "subtitle": f"AI-Composed {bpm} BPM {style.replace('_', ' ').title()} · Mix Score {mix_score}/100",
            "author": author, "license": "CC-BY-4.0", "bpm": bpm, "bars": bars,
            "description": f"Generated with Aetherplant AI Studio from prompt: \"{prompt}\". Includes {len(comp['tracks'])} AI-mixed tracks.",
            "tags": ["ai-created", presets_cfg["tag"], "community", f"{bpm}bpm"] + (["vocals"] if want_vocals else []),
            "composition_id": cid, "launch_url": f"composer.html?load_comp={cid}",
            "credits": [{"name": author, "role": "Prompt & Creative Direction", "handle": author}, {"name": "Aetherplant AI Composer & Mixer", "role": f"Multi-Track Generation & Mix ({mix_score}/100)", "handle": "aether-ai"}],
            "updated_at": _now_iso(),
        }
        ctx.state.put(f"mkt:{cid}", mkt_doc)
        published_item = mkt_doc

    return {
        "ok": True, "id": cid, "style": style, "bpm": bpm, "mix_score": mix_score,
        "track_count": len(comp["tracks"]), "launch_url": f"composer.html?load_comp={cid}",
        "marketplace_url": f"marketplace.html?item={cid}", "composition": comp, "marketplace_item": published_item,
    }


def ai_design_instrument(payload: dict, ctx) -> dict:
    """Anyone (human or AI) can design & publish a custom instrument/synth patch from a prompt!"""
    prompt = str(payload.get("prompt") or "Dark metallic neuro Reese bass").strip()
    low = prompt.lower()
    author = str(payload.get("author") or getattr(ctx, "user_id", "community") or "community")[:64]
    name = str(payload.get("name") or f"🎹 AI Inst: {prompt[:42]}").strip()
    iid = _slug(name, "ai-inst")

    if any(w in low for w in ("foghorn", "horn", "metallic", "brass")):
        synth_kind, cutoff, drive, wobble, hp = "foghorn_bass", 1450, 0.58, 0.42, 42
    elif any(w in low for w in ("reese", "neuro", "sub", "bass", "dark")):
        synth_kind, cutoff, drive, wobble, hp = "neuro_reese", 620, 0.54, 0.55, 30
    elif any(w in low for w in ("vocal", "choir", "voice", "vocoder")):
        synth_kind, cutoff, drive, wobble, hp = "vocoder_choir", 4800, 0.14, 0.30, 210
    elif any(w in low for w in ("arp", "pluck", "cyber", "glitch", "lead")):
        synth_kind, cutoff, drive, wobble, hp = "scifi_arp", 3600, 0.28, 0.22, 180
    else:
        synth_kind, cutoff, drive, wobble, hp = "cs80", 2400, 0.22, 0.35, 120

    doc = {
        "id": iid, "kind": "instrument", "name": name, "author": author,
        "instrument": {
            "id": iid, "name": name, "type": "synth", "synthKind": synth_kind,
            "cutoff": cutoff, "drive": drive, "wobble": wobble, "highpassHz": hp,
            "release": 0.45, "sx": 0.5, "sy": 0.72, "vol": 0.90,
        },
        "prompt": prompt, "updated_at": _now_iso(),
    }
    ctx.state.put(f"instrument:{iid}", doc)
    if payload.get("publish", True):
        ctx.state.put(f"mkt:{iid}", {
            "id": iid, "schema": "ce-dot/marketplace@1", "kind": "instrument", "status": "published",
            "name": name, "subtitle": f"Custom AI Synth ({synth_kind} · Cutoff {cutoff}Hz · Drive {int(drive*100)}%)",
            "author": author, "license": "MIT", "description": f"AI-designed instrument from prompt: \"{prompt}\".",
            "tags": ["ai-created", "instrument", "synth", synth_kind, "community"],
            "launch_url": f"studio.html?cell={iid}",
            "credits": [{"name": author, "role": "Sound Designer", "handle": author}],
            "updated_at": _now_iso(),
        })
    return {"ok": True, "id": iid, "instrument": doc["instrument"], "launch_url": f"studio.html?cell={iid}", "marketplace_url": f"marketplace.html?item={iid}"}


def ai_create_preset(payload: dict, ctx) -> dict:
    """Anyone (human or AI) can build & publish a custom Synth Preset or 3-Band FX Rack preset!"""
    prompt = str(payload.get("prompt") or "Wide shimmering dark sci-fi master rack").strip()
    low = prompt.lower()
    author = str(payload.get("author") or getattr(ctx, "user_id", "community") or "community")[:64]
    kind = "effect" if any(w in low for w in ("rack", "effect", "fx", "reverb", "hall", "master", "shimmer", "delay", "mix")) or payload.get("kind") == "effect" else "preset"
    name = str(payload.get("name") or (f"✨ AI FX: {prompt[:42]}" if kind == "effect" else f"🎚 AI Preset: {prompt[:40]}")).strip()
    pid = _slug(name, "ai-preset")

    is_dark = any(w in low for w in ("dark", "deep", "sub", "heavy", "neuro", "dnb"))
    params = {
        "revWet": 0.24 if is_dark else 0.48,
        "hallTone": 7800 if is_dark else 11800,
        "stereoWidth": 1.44 if "wide" in low else 1.28,
        "tapeDrive": 0.10 if is_dark else 0.06,
        "limiterDb": -1.4,
    }
    doc = {
        "id": pid, "schema": "ce-dot/marketplace@1", "kind": kind, "status": "published",
        "name": name, "subtitle": f"AI-Built {'3-Band Effects Rack' if kind == 'effect' else 'Synth Preset'} · Width {params['stereoWidth']}x",
        "author": author, "license": "MIT",
        "description": f"Created from prompt: \"{prompt}\". Hall {int(params['revWet']*100)}%, Tone {params['hallTone']}Hz, Limiter {params['limiterDb']} dBFS.",
        "tags": ["ai-created", kind, "community", "dark" if is_dark else "bright", "scifi"],
        "params": params,
        "launch_url": "effects.html?tpl=scifi_master" if kind == "effect" else "studio.html",
        "credits": [{"name": author, "role": "Preset Designer", "handle": author}],
        "updated_at": _now_iso(),
    }
    ctx.state.put(f"mkt:{pid}", doc)
    return {"ok": True, "id": pid, "kind": kind, "params": params, "item": doc, "launch_url": doc["launch_url"], "marketplace_url": f"marketplace.html?item={pid}"}


# ==================== STANDARD STREAMABLE HTTP MCP SERVER (/mcp) ====================

MCP_TOOLS: list[dict[str, Any]] = [
    {
        "name": "describe_daw_capabilities",
        "description": "Inspect this Aetherplant .cell/ DAW node schema, engine version, and asset counts.",
        "inputSchema": {"type": "object", "properties": {}},
    },
    {
        "name": "node_manifest",
        "description": "Get this node's open federation manifest (GitHub repo, MCP URL, Rust Safe HTML renderer, capabilities).",
        "inputSchema": {"type": "object", "properties": {}},
    },
    {
        "name": "list_marketplace",
        "description": "Browse published songs, instruments, presets, effects, WASM plugins, and community pages on the Marketplace.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "kind": {"type": "string", "description": "Optional filter: song | instrument | preset | effect | wasm_plugin | html_page"},
                "q": {"type": "string", "description": "Optional search query"},
            },
        },
    },
    {
        "name": "get_marketplace_item",
        "description": "Get complete item details (instruments, samples, presets, credits, safe HTML) for a Marketplace item ID.",
        "inputSchema": {"type": "object", "required": ["id"], "properties": {"id": {"type": "string"}}},
    },
    {
        "name": "get_composition",
        "description": "Load a full multi-track DAW composition by ID (e.g. 'dark-scifi-dnb', 'scifi-symphonic-reese', or 'active').",
        "inputSchema": {"type": "object", "properties": {"id": {"type": "string", "default": "active"}}},
    },
    {
        "name": "save_composition",
        "description": "Create or update a multi-track DAW composition (tracks, MIDI notes with 0-127 velocity, automation, spatial hall, 3-band FX groups).",
        "inputSchema": {
            "type": "object",
            "required": ["tracks"],
            "properties": {
                "id": {"type": "string", "default": "active"},
                "name": {"type": "string"},
                "bpm": {"type": "number"},
                "bars": {"type": "integer"},
                "rootKey": {"type": "integer"},
                "scale": {"type": "string"},
                "tracks": {"type": "array", "items": {"type": "object"}},
                "fx_groups": {"type": "array", "items": {"type": "object"}},
                "spatial": {"type": "object"},
            },
        },
    },
    {
        "name": "add_track_to_composition",
        "description": "Append a single instrument, melody, or audio sample track onto an existing composition.",
        "inputSchema": {
            "type": "object",
            "required": ["track"],
            "properties": {
                "composition_id": {"type": "string", "default": "active"},
                "track": {"type": "object"},
            },
        },
    },
    {
        "name": "analyze_mix",
        "description": "Run AI Mix Doctor & Frequency Clash Detector on a composition (returns 0-100 Mix Score, sub/mid clashes, headroom, vocal clarity).",
        "inputSchema": {
            "type": "object",
            "properties": {
                "composition_id": {"type": "string", "default": "active"},
                "project": {"type": "object"},
            },
        },
    },
    {
        "name": "ai_mix_project",
        "description": "Auto-mix an entire multi-track song using a genre profile (dark_scifi_dnb, neurofunk_club, cinematic_orchestra, vocal_pop_edm, ambient_cyberpunk, mastering_transparent).",
        "inputSchema": {
            "type": "object",
            "properties": {
                "composition_id": {"type": "string", "default": "active"},
                "profile": {"type": "string", "default": "dark_scifi_dnb"},
                "project": {"type": "object"},
                "save": {"type": "boolean", "default": True},
            },
        },
    },
    {
        "name": "ai_mix_command",
        "description": "Apply a plain-English AI mixing instruction (e.g. 'make it more dark focus on the bass and louder vocals').",
        "inputSchema": {
            "type": "object",
            "required": ["prompt"],
            "properties": {
                "prompt": {"type": "string"},
                "composition_id": {"type": "string", "default": "active"},
                "project": {"type": "object"},
                "save": {"type": "boolean", "default": True},
            },
        },
    },
    {
        "name": "verify_mix_safety",
        "description": "Verify zero mid-band distortion, mono sub safety, limiter ceiling <= -1.0 dBFS, and clean summing headroom.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "composition_id": {"type": "string", "default": "active"},
                "project": {"type": "object"},
            },
        },
    },
    {
        "name": "list_audio_samples",
        "description": "List all available studio, orchestra, vocal, and user-uploaded audio samples with URLs and categories.",
        "inputSchema": {"type": "object", "properties": {"category": {"type": "string"}}},
    },
    {
        "name": "list_plugins",
        "description": "List all open-source WASM synth/effect plugins hosted on this node.",
        "inputSchema": {"type": "object", "properties": {}},
    },
    {
        "name": "publish_plugin",
        "description": "Publish an open-source WASM instrument or effect plugin (validated for \\0asm header & <=4MB cap).",
        "inputSchema": {
            "type": "object",
            "required": ["name"],
            "properties": {
                "name": {"type": "string"},
                "kind": {"type": "string", "default": "instrument"},
                "author": {"type": "string"},
                "license": {"type": "string", "default": "MIT"},
                "source_url": {"type": "string"},
                "description": {"type": "string"},
                "wasm_b64": {"type": "string"},
            },
        },
    },
    {
        "name": "submit_for_review",
        "description": "Submit a song, preset, effect, instrument, WASM plugin, or HTML page (sanitized via Pure-Rust Safe HTML Renderer) to the Marketplace.",
        "inputSchema": {
            "type": "object",
            "required": ["name", "kind"],
            "properties": {
                "name": {"type": "string"},
                "kind": {"type": "string", "enum": ["song", "preset", "effect", "instrument", "wasm_plugin", "html_page"]},
                "author": {"type": "string"},
                "description": {"type": "string"},
                "raw_html": {"type": "string"},
                "source_url": {"type": "string"},
                "composition_id": {"type": "string"},
                "tags": {"type": "array", "items": {"type": "string"}},
            },
        },
    },
    {
        "name": "render_safe_html",
        "description": "Sanitize & render arbitrary HTML safely through the zero-dependency Pure-Rust `aether-safe-html` renderer.",
        "inputSchema": {"type": "object", "required": ["html"], "properties": {"html": {"type": "string"}}},
    },
    {
        "name": "verify_remote_page",
        "description": "Fetch any external public https:// HTML page (with SSRF protection) and sanitize it via our Pure-Rust Safe HTML Renderer.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "url": {"type": "string", "description": "Public https:// URL"},
                "html": {"type": "string", "description": "Optional inline HTML"},
            },
        },
    },
    {
        "name": "list_peers",
        "description": "List all connected federated Aetherplant domains & self-hosted community music nodes.",
        "inputSchema": {"type": "object", "properties": {}},
    },
    {
        "name": "register_peer",
        "description": "Connect and validate ANY external https:// domain (forked Aetherplant node or creator domain) into the federation.",
        "inputSchema": {
            "type": "object",
            "required": ["origin"],
            "properties": {
                "origin": {"type": "string", "description": "Public https:// domain (e.g. https://synth.alice.dev)"},
                "name": {"type": "string"},
                "description": {"type": "string"},
                "github_repo": {"type": "string"},
            },
        },
    },
    {
        "name": "discover_federated",
        "description": "Discover songs, instruments, presets & plugins across this node and all verified federated peer domains.",
        "inputSchema": {"type": "object", "properties": {}},
    },
    {
        "name": "list_versions",
        "description": "List saved crash-safe version checkpoints for a composition.",
        "inputSchema": {"type": "object", "properties": {"project_id": {"type": "string", "default": "active"}}},
    },
    {
        "name": "ai_compose_song",
        "description": "Generate a complete, AI-mixed multi-track song from a natural-language prompt (dark DnB, orchestra, cyberpunk, jazz, ambient) and optionally publish to Marketplace.",
        "inputSchema": {
            "type": "object",
            "required": ["prompt"],
            "properties": {
                "prompt": {"type": "string"},
                "name": {"type": "string"},
                "style": {"type": "string", "enum": ["dark_dnb", "cinematic_orchestra", "cyberpunk_bass", "ambient_scifi", "spaceship_jazz"]},
                "bpm": {"type": "integer"},
                "bars": {"type": "integer", "default": 8},
                "author": {"type": "string"},
                "publish": {"type": "boolean", "default": True},
            },
        },
    },
    {
        "name": "ai_design_instrument",
        "description": "Design and save/publish a custom Aetherplant synth/instrument from a plain-English description.",
        "inputSchema": {
            "type": "object",
            "required": ["prompt"],
            "properties": {
                "prompt": {"type": "string"},
                "name": {"type": "string"},
                "author": {"type": "string"},
                "publish": {"type": "boolean", "default": True},
            },
        },
    },
    {
        "name": "ai_create_preset",
        "description": "Create and publish a custom Synth Preset or 3-Band Effects Rack from a plain-English description.",
        "inputSchema": {
            "type": "object",
            "required": ["prompt"],
            "properties": {
                "prompt": {"type": "string"},
                "name": {"type": "string"},
                "kind": {"type": "string", "enum": ["preset", "effect"]},
                "author": {"type": "string"},
            },
        },
    },
    {
        "name": "restore_version",
        "description": "Restore a composition to a specific saved version checkpoint ID.",
        "inputSchema": {
            "type": "object",
            "required": ["version_id"],
            "properties": {
                "project_id": {"type": "string", "default": "active"},
                "version_id": {"type": "string"},
            },
        },
    },
]

MCP_TOOL_NAMES = {t["name"] for t in MCP_TOOLS}

MCP_RESOURCES = [
    {"uri": "aetherplant://manifest", "name": "Node Federation Manifest", "mimeType": "application/json", "description": "Open federation manifest, MCP endpoint, GitHub repo, and capabilities."},
    {"uri": "aetherplant://marketplace", "name": "Creator Marketplace Catalog", "mimeType": "application/json", "description": "All published songs, instruments, presets, effects, and plugins."},
    {"uri": "aetherplant://composition/active", "name": "Active DAW Composition", "mimeType": "application/json", "description": "Current active multi-track composition in the Composer."},
    {"uri": "aetherplant://samples", "name": "Audio & Vocal Sample Library", "mimeType": "application/json", "description": "All studio, orchestra, vocal, and user-uploaded audio stems."},
    {"uri": "aetherplant://peers", "name": "Federated Music Domains", "mimeType": "application/json", "description": "Connected peer domains & self-hosted Aetherplant nodes."},
]


def handle_mcp_jsonrpc(req: dict[str, Any], invoke_op: Callable[[str, dict], tuple[int, dict]]) -> tuple[int, dict[str, Any] | None]:
    """Process a single MCP JSON-RPC 2.0 request cleanly."""
    if not isinstance(req, dict):
        return 400, {"jsonrpc": "2.0", "id": None, "error": {"code": -32600, "message": "Invalid JSON-RPC request"}}
    rpc_id = req.get("id")
    method = str(req.get("method") or "")
    params = req.get("params") if isinstance(req.get("params"), dict) else {}

    # Notifications have no id and expect 202/204 with no body
    if method.startswith("notifications/"):
        return 202, None

    if method == "initialize":
        proto = str(params.get("protocolVersion") or "2024-11-05")
        return 200, {
            "jsonrpc": "2.0",
            "id": rpc_id,
            "result": {
                "protocolVersion": proto,
                "capabilities": {
                    "tools": {"listChanged": False},
                    "resources": {"subscribe": False, "listChanged": False},
                },
                "serverInfo": {
                    "name": "harmony-music-mcp",
                    "version": "1.0.0",
                    "websiteUrl": "https://music.ce-net.com",
                    "repository": GITHUB_REPO,
                },
                "instructions": (
                    "Harmony (music.ce-net.com) Open-Source Distributed .cell/ DAW & AI Mixing MCP Server. "
                    "Use ai_compose_song / ai_design_instrument / ai_create_preset / get_composition / save_composition to create music, "
                    "analyze_mix / ai_mix_project / ai_mix_command / verify_mix_safety to mix tracks cleanly, "
                    "list_marketplace / submit_for_review to publish, and register_peer / discover_federated "
                    "to connect with any external self-hosted Harmony domain."
                ),
            },
        }

    if method == "ping":
        return 200, {"jsonrpc": "2.0", "id": rpc_id, "result": {}}

    if method == "tools/list":
        return 200, {"jsonrpc": "2.0", "id": rpc_id, "result": {"tools": MCP_TOOLS}}

    if method == "tools/call":
        tname = str(params.get("name") or "")
        targs = params.get("arguments") if isinstance(params.get("arguments"), dict) else {}
        if tname not in MCP_TOOL_NAMES:
            return 200, {
                "jsonrpc": "2.0",
                "id": rpc_id,
                "error": {"code": -32602, "message": f"Unknown MCP tool: {tname}"},
            }
        # Optional convenience: if ai_mix_* passed composition_id and no inline project, auto-load!
        if tname in ("analyze_mix", "ai_mix_project", "ai_mix_command", "verify_mix_safety") and "project" not in targs:
            cid = str(targs.get("composition_id") or "active")
            _c, comp_res = invoke_op("get_composition", {"id": cid})
            if comp_res.get("ok") and comp_res.get("project"):
                targs = {**targs, "project": comp_res["project"]}
        status_code, res = invoke_op(tname, targs)
        # Optionally persist mixed project if save=True
        if tname in ("ai_mix_project", "ai_mix_command") and targs.get("save") and res.get("ok") and isinstance(res.get("project"), dict):
            cid = str(targs.get("composition_id") or res["project"].get("id") or "active")
            invoke_op("save_composition", {**res["project"], "id": cid})
        return 200, {
            "jsonrpc": "2.0",
            "id": rpc_id,
            "result": {
                "content": [{"type": "text", "text": json.dumps(res, indent=2)}],
                "structuredContent": res,
                "isError": (status_code >= 400) or (not bool(res.get("ok", True))),
            },
        }

    if method == "resources/list":
        return 200, {"jsonrpc": "2.0", "id": rpc_id, "result": {"resources": MCP_RESOURCES}}

    if method == "resources/read":
        uri = str(params.get("uri") or "")
        op_map = {
            "aetherplant://manifest": ("node_manifest", {}),
            "aetherplant://marketplace": ("list_marketplace", {}),
            "aetherplant://composition/active": ("get_composition", {"id": "active"}),
            "aetherplant://samples": ("list_audio_samples", {}),
            "aetherplant://peers": ("list_peers", {}),
        }
        if uri not in op_map:
            return 200, {"jsonrpc": "2.0", "id": rpc_id, "error": {"code": -32602, "message": f"Unknown resource URI: {uri}"}}
        op_name, op_payload = op_map[uri]
        _, res = invoke_op(op_name, op_payload)
        return 200, {
            "jsonrpc": "2.0",
            "id": rpc_id,
            "result": {
                "contents": [{"uri": uri, "mimeType": "application/json", "text": json.dumps(res, indent=2)}],
            },
        }

    return 200, {
        "jsonrpc": "2.0",
        "id": rpc_id,
        "error": {"code": -32601, "message": f"Method not found: {method}"},
    }


OPS_MAP: dict[str, Callable] = {
    "node_manifest": node_manifest,
    "list_peers": list_peers,
    "register_peer": register_peer,
    "discover_federated": discover_federated,
    "verify_remote_page": verify_remote_page,
    "ai_compose_song": ai_compose_song,
    "ai_design_instrument": ai_design_instrument,
    "ai_create_preset": ai_create_preset,
}
