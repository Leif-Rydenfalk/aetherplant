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

GITHUB_REPO = "https://github.com/Leif-Rydenfalk/aetherplant"
FEDERATION_SCHEMA = "ce-dot/aetherplant-node@1"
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
        "name": os.environ.get("AETHER_NODE_NAME", "Aetherplant · music.ce-net.com"),
        "description": "Open-source distributed .cell/ DAW, Rust/WASM modular synth, AI Mixing Engine, and federated Creator Marketplace.",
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
        "name": "music.ce-net.com (Canonical Hub)",
        "origin": "https://music.ce-net.com",
        "mcp_url": "https://music.ce-net.com/mcp",
        "github_repo": GITHUB_REPO,
        "description": "Official ce-net open-source DAW, AI Mixing Studio, WASM Plugin Library & Creator Marketplace hub.",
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

    # Probe standard federation manifest `/.well-known/aetherplant.json`
    manifest_url = f"{clean_origin}/.well-known/aetherplant.json"
    fetched_ok, raw_bytes, fetch_err = _safe_https_get(manifest_url, timeout=8.0)
    manifest: dict[str, Any] = {}
    verified = False
    mode = "external_link"

    if fetched_ok:
        try:
            parsed = json.loads(raw_bytes.decode("utf-8"))
            if isinstance(parsed, dict) and parsed.get("schema") == FEDERATION_SCHEMA:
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
                    "name": "aetherplant-music-mcp",
                    "version": "1.0.0",
                    "websiteUrl": "https://music.ce-net.com",
                    "repository": GITHUB_REPO,
                },
                "instructions": (
                    "Aetherplant Distributed .cell/ DAW & AI Mixing MCP Server. "
                    "Use get_composition / save_composition / add_track_to_composition to write music, "
                    "analyze_mix / ai_mix_project / ai_mix_command / verify_mix_safety to mix tracks cleanly, "
                    "list_marketplace / submit_for_review to publish, and register_peer / discover_federated "
                    "to connect with any external self-hosted domain."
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
}
