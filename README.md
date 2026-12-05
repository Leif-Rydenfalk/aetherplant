# Aetherplant (`music.ce-net.com`)

**Open-Source Distributed `.cell/` DAW, Rust/WASM Modular Synth, AI Mixing Engine, Live MCP Server & Federated Creator Marketplace.**

- **Live Hub:** https://music.ce-net.com
- **Live MCP Endpoint (for Claude, Antigravity, Cursor, Codex & custom AI agents):** `https://music.ce-net.com/mcp`
- **Node Federation Manifest:** `https://music.ce-net.com/.well-known/aetherplant.json`
- **100-Feature Registry:** [`FEATURES-100.md`](./FEATURES-100.md)
- **Open WASM Plugin Protocol:** [`web/ship/OPEN-PLUGIN-PROTOCOL.md`](./web/ship/OPEN-PLUGIN-PROTOCOL.md)
- **Open Federation & MCP Spec:** [`web/ship/FEDERATION-PROTOCOL.md`](./web/ship/FEDERATION-PROTOCOL.md)

---

## 1. Connect Any AI System Over MCP
Drop this into your MCP client config (Claude Desktop, Antigravity, Cursor, Codex, or any Streamable HTTP MCP client):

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

Your AI agent immediately gets **22 live tools** to compose multi-track songs (`save_composition`, `add_track_to_composition`), run spectral AI Mixing (`analyze_mix`, `ai_mix_project`, `ai_mix_command`, `verify_mix_safety`), browse & publish Marketplace items (`list_marketplace`, `submit_for_review`), publish sandboxed WASM plugins (`publish_plugin`), sanitize cross-domain HTML via Rust (`render_safe_html`, `verify_remote_page`), and connect federated peer domains (`register_peer`, `discover_federated`).

---

## 2. Fork & Self-Host on ANY Domain You Own
You do not have to run on `music.ce-net.com`! Fork this repo, host on your own Mac/Linux/VPS behind any HTTPS domain, and federate peer-to-peer:

```bash
git clone https://github.com/Leif-Rydenfalk/aetherplant.git
cd aetherplant/web/ship

# Optional: compile the zero-dependency Pure-Rust Safe HTML Renderer
(cd safe-html-rs && cargo build --release && mkdir -p ../bin && cp target/release/aether-safe-html ../bin/)

# Start your federated .cell/ DAW + MCP node on port 4190
AETHER_PUBLIC_ORIGIN="https://music.yourdomain.com" \
AETHER_NODE_NAME="My Custom Music Studio" \
python3 server.py
```

Then register your domain on `https://music.ce-net.com/federation.html` (or call `POST /ops/register_peer`) — our node verifies `https://music.yourdomain.com/.well-known/aetherplant.json`, enforces strict SSRF & HTTPS safety, and sanitizes all cross-domain HTML with our Pure-Rust Safe HTML Renderer (`aether-safe-html`).

---

## 3. Highlights
- **48 kHz 32-bit Float WebAudio + Rust/WASM Synth Engine:** 104 presets, Orchestra (Stradivarius Violin, 24-Piece Strings, Yamaha C5 Grand, Brass, Choir), Dark Neuro Reese v2, Studio DnB Breakbeats, Auto-Tune & 16-Band Vocoder, 4× oversampled silk tape & `-1.4 dBFS` true-peak limiter.
- **Voice Studio & Direct Drag-and-Drop:** Drag vocal stems or Finder WAV/MP3s directly onto any beat, record live mic → 16-bit WAV, Auto-Tune/Vocoder audition, harmonies & `Pin Vocals to Top`.
- **AI Mixing Console & `.cell/` API:** 0–100 Mix Score, clash detector, 6 genre profiles (`dark_scifi_dnb`, `neurofunk_club`, `cinematic_orchestra`, etc.), and natural-language AI mix commands.
- **Global `Cmd+Z` / `Cmd+Y` & Crash Recovery:** Structural delta compression (~97% RAM savings), bounded 150-step ring buffer, IndexedDB + `.cell/` version checkpoints across all views.

## License
MIT — see [`LICENSE`](./LICENSE).
