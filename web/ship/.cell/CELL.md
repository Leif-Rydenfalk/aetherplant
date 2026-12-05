# `aetherplant.daw` (`.cell/`)

Universal human + AI handbook for understanding, calling, deploying, and reproducing this capability.

## Usage
```bash
ce-dot serve /home/asdfghj/dev/aetherplant/web/ship --daemon
TOK=$(ce-dot token mint --tenant org_demo --user alice)
ce-dot call aetherplant.daw ping '{}' --token "$TOK"
ce-dot call aetherplant.daw ping '{}' --token "$TOK" --via wire
```

## Identity & Capabilities
- **ID:** `cell:aetherplant.daw@0.1.0`
- **Runtime:** `node` (`aether-presets.js`)
- **Multi-Tenant Auth:** `ce-dot-v1, ce-cap-v1, auth.oidc-bridge` (default-deny, `auth.oidc-bridge`, per-tenant state isolation)
- **Protocols / APIs:** `ce-wire, http/rest, mcp, ui://`
- **Schemas:** `ce-wire, mcp, openapi, ui-props`
- **Reproduction Mode:** `native` (fallback chain: git+docker -> ce-net SHA-256 snapshot -> remote bind)
- **Distributed Mesh Primitives:** `mesh.auth@1, mesh.pubsub@1, mesh.replicate@1, mesh.discover@1, mesh.route@1, mesh.consensus@1, mesh.mitosis@1`
- **Frontend UI Surface:** `ui://aetherplant.daw` (`sandboxed-iframe`, framework: `static-html`, cross-device `ui.state` sync enabled)
