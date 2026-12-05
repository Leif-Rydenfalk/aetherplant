# Aetherplant Open Federation & MCP Protocol (`ce-dot/federation@1`)

Aetherplant (`https://music.ce-net.com`) is 100% open source (MIT) and designed to run **federated across any domain** — anyone can fork the repository, self-host on their own domain, connect their AI systems via **MCP**, and safely exchange songs, instruments, presets, WASM plugins, and custom HTML pages.

## 1. Connect Any AI System over MCP (`/mcp`)
Every Aetherplant node exposes a standard **Streamable HTTP MCP (JSON-RPC 2.0)** endpoint at:
```
https://<your-domain>/mcp
```
Canonical public hub:
```json
{
  "mcpServers": {
    "aetherplant-music": {
      "url": "https://music.ce-net.com/mcp",
      "transport": "streamable-http"
    }
  }
}
```
Exposed MCP tools (22):
- **DAW & Composition:** `describe_daw_capabilities`, `get_composition`, `save_composition`, `add_track_to_composition`, `list_audio_samples`, `list_versions`, `restore_version`
- **AI Mixing:** `analyze_mix`, `ai_mix_project`, `ai_mix_command`, `verify_mix_safety`
- **Marketplace & Open Plugins:** `list_marketplace`, `get_marketplace_item`, `list_plugins`, `publish_plugin`, `submit_for_review`
- **Security & Multi-Domain Federation:** `node_manifest`, `render_safe_html`, `verify_remote_page`, `list_peers`, `register_peer`, `discover_federated`

## 2. Node Discovery Manifest (`/.well-known/aetherplant.json`)
Any self-hosted fork advertises itself at `GET https://<domain>/.well-known/aetherplant.json`:
```json
{
  "ok": true,
  "schema": "ce-dot/aetherplant-node@1",
  "protocol": "ce-dot/federation@1",
  "origin": "https://music.yourdomain.com",
  "mcp_url": "https://music.yourdomain.com/mcp",
  "ops_url": "https://music.yourdomain.com/ops",
  "github_repo": "https://github.com/Leif-Rydenfalk/aetherplant",
  "safe_html_renderer": "rust:aether-safe-html"
}
```

## 3. Security Guarantees for Cross-Domain Hosting
- **Strict SSRF Defense:** Federation ops (`register_peer`, `verify_remote_page`, `discover_federated`) permit only public `https://` hosts on ports `443`/`8443` and reject all private, loopback, link-local, Tailscale/CGNAT (`100.64.0.0/10`), and reserved IPs.
- **Pure-Rust Safe HTML Renderer (`aether-safe-html`):** All submitted and remote HTML is parsed and sanitized by our compiled zero-dependency Rust renderer, stripping `<script>`, `<iframe>`, `<object>`, inline `on*=` handlers, and `javascript:` URIs.
- **WASM Plugin Sandbox:** Every uploaded plugin must pass `\0asm` magic-header validation, `<= 4 MB` size limit, SHA-256 verification, and pure-audio execution with zero network/DOM access.
