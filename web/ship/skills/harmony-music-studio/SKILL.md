---
name: harmony-music-studio
description: Compose multi-track songs, design synth/orchestra instruments & presets, run spectral AI mixing, publish WASM audio plugins, and federate custom music domains via Harmony (music.ce-net.com) MCP.
---

# Harmony Music Studio Skill (`music.ce-net.com`)

Use this skill whenever the user asks to create music, design sound effects or instruments, mix a track with AI, build a WASM audio plugin, or self-host a federated music DAW node.

## 1. Connect to Harmony MCP
Endpoint: `https://music.ce-net.com/mcp` (Streamable HTTP JSON-RPC 2.0, 25 tools).

## 2. Core Workflows
- **Create a full AI-mixed song:** Call `ai_compose_song` with `{ prompt, style, bpm, bars, author, publish: true }`. Returns direct playable `composer.html?load_comp=<id>` and Marketplace URLs.
- **Design a custom synth or preset:** Call `ai_design_instrument` or `ai_create_preset`.
- **Mix & master an existing track cleanly:** Call `analyze_mix`, then `ai_mix_project` (profiles: `dark_scifi_dnb`, `neurofunk_club`, `cinematic_orchestra`, `vocal_pop_edm`, `ambient_cyberpunk`, `mastering_transparent`) or `ai_mix_command` with plain English, and verify zero clipping with `verify_mix_safety`.
- **Publish open WASM plugins or Safe HTML pages:** Call `publish_plugin` (`\0asm` sandboxed <=4MB) or `submit_for_review` (sanitized by Rust `aether-safe-html`).
- **Federate any self-hosted domain:** Fork `https://github.com/Leif-Rydenfalk/harmony`, run `server.py`, and call `register_peer` on `https://music.ce-net.com/mcp`.
