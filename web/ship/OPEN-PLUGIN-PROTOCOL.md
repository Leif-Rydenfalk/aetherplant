# Aetherplant Open Music & WASM Plugin Protocol (`music.ce-net.com`)

**License:** MIT (100% Open Source — anyone can build, host, fork, and contribute instruments, effects, WASM plugins, and AI composition tools!)

## 1. Open WASM DSP Plugin ABI (`ce-dot/wasm-plugin@1`)
Any language that compiles to `wasm32-unknown-unknown` (**Rust, C, C++, Zig, AssemblyScript**) can compile a safe audio plugin and upload it directly to `music.ce-net.com/library.html`.

### Security Sandbox Rules
- **Pure Numeric DSP Only:** Only pure math imports (`env` / `math`: `sin, cos, tan, tanh, pow, exp, log, sqrt, abs, random`) are granted.
- **Zero Privileges:** No DOM, no network sockets, no filesystem, no WASI syscalls.
- **Verified Binary:** Server & browser both check `\0asm` header, SHA-256 digest, and `<= 4 MB` cap before instantiation.

### Minimal Rust Plugin Example (`cargo build --target wasm32-unknown-unknown --release`)
```rust
#![no_std]

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! { loop {} }

extern "C" { fn sin(x: f32) -> f32; fn exp(x: f32) -> f32; fn tanh(x: f32) -> f32; }

#[no_mangle]
pub extern "C" fn render_sample(t: f32, freq: f32, dur: f32) -> f32 {
    unsafe {
        let env = exp(-t * (3.5 / dur.max(0.1)));
        let fm = sin(6.2831853 * freq * 2.0 * t) * 1.8 * env;
        tanh(sin(6.2831853 * freq * t + fm) * 1.4) * env * 0.65
    }
}
```

## 2. Open `.cell/` Instrument, Melody, Automation & Composition Schema (`ce-dot/daw-asset@1`)
Every asset on `music.ce-net.com` is an open, typed `.cell/` capability exposed over REST (`POST /ops/<op>`), OpenAPI 3.1, and MCP:

| Capability Op | Purpose |
|---|---|
| `POST /ops/list_plugins` | Search & browse all open-source WASM plugins, synths & instruments |
| `POST /ops/publish_plugin` | Safely validate & publish a `.wasm` DSP plugin or `.cell` instrument |
| `POST /ops/get_plugin` | Fetch full plugin manifest, source URL & WASM payload |
| `POST /ops/list_instruments` / `save_instrument` | Browse or publish instruments with stage position (`sx, sy`), HPF & FX Rack |
| `POST /ops/list_melodies` / `save_melody` | Multi-instrument MIDI melodies with `0–127` velocity & per-note `instId` |
| `POST /ops/get_composition` / `save_composition` | Multi-track compositions with Track Groups, Layered MIDI, Audio Samples & Automation |
| `POST /ops/add_track_to_composition` | 1-call op for humans OR AI agents to add a new track into the live composition |

## 3. AI Agent Collaboration
Any AI agent can compose directly into `music.ce-net.com` by calling `/ops/list_plugins`, `/ops/list_instruments`, and `/ops/save_composition` with standard JSON — including automation breakpoint curves (`cutoff`, `wobble`, `drive`, `hpHz`, `vol`, `pan`), kick-triggered sidechain ducking (`sidechainTrigger: true`, `sidechainDepth: 0.85`), and 3-band parallel FX racks (`fx_groups`).
