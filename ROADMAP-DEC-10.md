# Aetherplant / `music.ce-net.com` — Feature Roadmap (Target: Dec 10, 2026)

Requested by Leif on 2026-12-06. All items below are queued for implementation on **Dec 10, 2026**.

---

## 1. Dark Sci-Fi Drum & Bass (DnB) Track Overhaul
- **Direction:** Darker tone, heavy bass-first focus, true **Sci-Fi Drum & Bass** (~172–174 BPM) with a **consistent driving DnB breakbeat** (tight two-step Kick/Snare pattern, crisp ghost snares, rolling 16th hi-hats, clean sub-60 Hz mono sub + dark neuro Reese mid-growl).
- **Arrangement & Mix:** Deep sub/kick separation via surgical sidechain & high-pass carving, dark atmospheric orchestral tension + prominent vocals cutting cleanly through the upper-mids.

## 2. AI-Native Mixing Tools & Automated Mixdown API
- **Goal:** Create dedicated **AI mixing tools** so AI agents can easily mix, balance, EQ, pan, sidechain, and master entire multi-track compositions programmatically and iteratively.
- **Planned capabilities (`.cell/` ops + UI panel + CLI/MCP):**
  - Per-track & bus spectral/loudness analyzer (LUFS, Peak dBFS, Crest Factor, Sub/Low/Mid/High band energy, stereo correlation, frequency-clash detector between bass/kick and instruments).
  - One-command / `.cell/` op `ai_mix_track` & `ai_mix_project` with genre profiles (e.g. `dark_scifi_dnb`, `cinematic_orchestra`, `club_bass`) that adjust per-track gain, high-pass/low-pass filters, EQ notches, stereo stage placement, sidechain depth/release, and bus compression — returning before/after dBFS/LUFS & clash metrics.
  - Headless offline render + spectral verification (`net-verify`) so AI agents can verify zero clipping and target tonal balance objectively.

## 3. Double-Click Instrument Selector in Composer → Edit Instrument / Synth
- **Current behavior:** Double-clicking a track/clip opens the Melody Editor (`melody.html`).
- **New behavior:** Double-clicking the **instrument selector / track header on the left side** of `composer.html` opens that track's **Instrument / Synth / Preset Editor** (`studio.html` or `orchestra.html` with that exact track's instrument, preset, parameters, and effects rack loaded, and one-click save back to the composer track) — keeping clip double-click for editing the melody.

## 4. Direct Voice / Vocal Track Drag-and-Drop & Vocal Visibility in Composer
- **Current state (as of Dec 6):** 3 vocal tracks exist at the bottom of the 13-track Sci-Fi composition (`🎤 Auto-Tune Ethereal Vocal`, `🤖 16-Band Vocoder Harmonic Choir`, `🎙 Pre-Drop Sci-Fi Vocal Sample (Daniel)`), backed by `samples/vocals/*.wav`, which are easy to miss when scrolled up.
- **New behavior:**
  - Built-in **Voice & Sample Drawer / Browser** right inside `composer.html` (showing all vocal takes, choirs, chops, narrator stems, and mic-recorded voice clips with instant audition preview).
  - **Direct drag-and-drop of voice clips** from the Voice Drawer (or desktop WAV/MP3/M4A files, or one-click mic recording) directly onto any beat/track lane in the Composer timeline, with live waveform display, gain/trim handles, Auto-Tune / Vocoder FX send, and clear grouping near the top of the arrangement.

## 5. Global Undo/Redo (`Cmd+Z` / `Cmd+Y` / `Cmd+Shift+Z`) + Crash-Safe Continuous History & Version Recovery
- **Global Undo/Redo across ALL views:** `Cmd+Z` (undo) and `Cmd+Y` / `Cmd+Shift+Z` (redo) working consistently across `composer.html`, `melody.html`, `studio.html`, `orchestra.html`, and `effects.html` (covering note edits, clip moves, track add/delete, instrument/preset changes, automation points, FX rack changes, and mixer moves).
- **Crash & Error Recovery + Continuous Auto-Save Versioning without Memory Explosion:**
  - **Delta / structural-sharing command log** (store compact JSON diffs / patches instead of duplicating full compositions or raw audio buffers; audio samples stay content-addressed by hash/URL in IndexedDB/disk).
  - **Bounded ring-buffer in RAM** (e.g. last 100–200 lightweight deltas in memory) + periodic **checkpoint compaction** into IndexedDB & `.cell/` server snapshots (`version:<project>:<seq>`).
  - **Automatic crash/error recovery:** Continuous debounced save + `window.onerror` / `unhandledrejection` / `beforeunload` emergency snapshot; on reload after any error or browser crash, automatically restore or offer 1-click Version History timeline rollback.
