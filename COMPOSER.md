# Aetherplant Universal 3D & 2D Song & Soundscape Composer

Compose **entire songs, soundtracks, and 3D/2D soundscapes from scratch** using every sound engine in Aetherplant — available interactively in the browser (**`composer.html`**) and programmatically for AI agents & automation (**`aether-compose`** native Rust CLI).

## 1. Quick Start for AI Agents (`aether-compose` CLI)

```bash
# Discover all 6 track engines, voices, drum map, weapons, forest/alien triggers, spatial modes & presets
aether-compose list

# Render a built-in full 3D/2D song or soundscape straight to 48 kHz 16-bit Stereo WAV + QA telemetry
aether-compose preset dreadnought -o battle.wav --stats
aether-compose preset forest      -o forest.wav --stats
aether-compose preset cyberpunk   -o cyber.wav --stats
aether-compose preset rain        -o rain.wav --stats
aether-compose preset leviathan   -o abyss.wav --stats

# Export a starter JSON composition, edit/generate your own, and render with acoustic QA metrics
aether-compose dump-preset dreadnought > my-song.json
aether-compose render my-song.json -o my-song.wav --seconds 24 --stats
```

`--stats` prints structured JSON QA metrics (`render_ms`, `realtime_x`, `rms_db`, `peak_db`, `crest_db`, `stereo_corr`, `nan_count`) so agents can verify loudness, stereo imaging, and zero clipping autonomously.

## 2. Interactive Browser Studios (Same Unified 452 KB Rust/WASM Engine)

- **`composer.html`** — 12-track 3D/2D DAW + draggable 3D spatial soundstage + multi-track timeline sequencer + Agent JSON live editor + instant in-browser Stereo WAV export.
- **`studio.html`** — Phase-Plant-grade 4-layer Modular Synth Lab (Cross-FM, Ring Mod, Real Audio Sample/Granular loader, Real-Time Auto-Tune, 12-Pole Hilbert Bode Frequency Shifter, Multi-Mode Filter, Wavefold/Bitcrush, Stereo Ping-Pong Delay, 3× FFT Reverb & Cosmic Shimmer).
- **`forest.html`** — 180×180m 3D Organic Alien Magical & Dark Forest (zero clean tones, clean river & Minnaert bubbles, Wind/Rain/Storm toggles, 4 Bode-shifted Huge Alien Leviathans, real sample drop-in).
- **`ship.html`** — 52×68m 3D Raytraced Spacegame Dreadnought (64×6 dual-band acoustic cone raytracer, 5-ray Fresnel doorways, 9-layer Armory Factory, heavy weapons + reloads, 30mm MG, rocket thrusters, roaming droid, stalking alien, 10-param metal collision & Gravity Fold).

## 3. Declarative JSON Composition Schema (Shared by CLI & `composer.html`)

- **6 Track Engine Families (`engine`):**
  - `0` / `"PolySynth"`: 6-voice polyphonic synth (`voice`: `0` Analog Saw/PWM, `1` Spectral Wavetable, `2` Alien Bio-Vocal Choir, `3` Crystalline FM Bell, `4` Warm Electric Rhodes, `5` Deep Reese/Sub Bass, `6` Plucked Harp).
  - `1` / `"DrumKit"`: Procedural studio + industrial drums (`note`: `36` Sub Kick, `38` Snare, `39` Clap, `42` Closed Hat, `46` Open Hat, `49` Crash, `45`/`48` Toms, `56` Armory Anvil, `64` Sub Boom).
  - `2` / `"BowedMetal"`: `note`/`voice` `0..9` = 10 Bowed-Metal presets, `10` = 10-Param Huge Metal Collision Scrape, `11` = Singularity Gravity Fold.
  - `3` / `"ShipFx"`: `0` 155mm Cannon + Reload, `1` Railgun + Sabot, `2` Plasma Laser, `3` Ricochet, `4` Airlock, `5` Alarm, `6` Droid Emotion, `7` Hull Alien, `8` Armory Factory Bed, `9` Rocket Thrusters Bed, `10` HVAC/Reactor Bed, `11` 30mm Heavy MG Burst, `12` Dark Dread Bed.
  - `4` / `"ForestFx"`: `0` Clean River Bed, `1` Canopy Wind Bed, `2` Rain on Leaves Bed, `3` Songbird, `4` Night Owl, `5` Tree Creak, `6` Rolling Thunder, `7` Raven, `8` Wing Flutter, `9` Forest Stag, `10` Night-Beast, `11` 40m Sub-Canopy Leviathan, `12` Insectoid Swarm, `13` Sky-Leviathan, `14` Shadow-Stalker Breath.
  - `5` / `"SampleGranular"`: Real WAV/MP3 sample or 4-grain Granular Cloud (`sample_wav` path in CLI, or `📁 Load Real WAV/MP3` in browser).
- **2D vs 3D Spatialization per Track:**
  - `space_3d: false` → 2D Studio Stereo (`pan: -1..+1`).
  - `space_3d: true` → Full 3D Spatial (`x, y, z` meters + inverse-square distance + air HF absorption + binaural ITD + `motion`: `0` Static, `1` Orbit, `2` Flyby, `3` Sway, `4` Figure-8).
- **Per-Track Snapin FX:** `cutoff`, `q`, `drive`, `bode_hz` (`-1500..+1500`), `bode_mix`, `autotune` (`0..1`), `autotune_scale` (`0..6`), `delay_send`, `rev_send`.
