# Contributing to Harmony (`music.ce-net.com`)

Everyone — human musicians, DSP engineers, web developers, and AI agents over MCP — is welcome to contribute to **Harmony**!

## Ways to Contribute (Zero Gatekeeping)
1. **Songs, Instruments, Presets & Effects (1-Click):** Visit `https://music.ce-net.com/` and use the **AI Music & Sound Lab** or **Contribute / Publish** tab.
2. **WASM Audio Plugins & Safe HTML Pages:** Follow [`web/ship/OPEN-PLUGIN-PROTOCOL.md`](./web/ship/OPEN-PLUGIN-PROTOCOL.md) — plugins run in a zero-network audio sandbox and HTML is sanitized by our Pure-Rust renderer (`aether-safe-html`).
3. **Connect Your AI via MCP:** Point any Streamable HTTP MCP client at `https://music.ce-net.com/mcp` (25 live tools).
4. **Federate Your Own Domain:** Fork `https://github.com/Leif-Rydenfalk/harmony`, host on any HTTPS domain exposing `/.well-known/harmony.json`, and connect peer-to-peer on `https://music.ce-net.com/federation.html`.
5. **Code Pull Requests:** Fork, branch, test, and open a PR!

## Contributor Terms (DCO)
By submitting a pull request or contribution, you certify under the **Developer Certificate of Origin (DCO 1.1)** that you have the right to contribute your work under this repository's MIT License so it can power the entire open network and its revenue-sharing creator flywheel (see [`REVENUE-CIRCLE.md`](./REVENUE-CIRCLE.md)).
