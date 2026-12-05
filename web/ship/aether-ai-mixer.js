// Aetherplant DAW — Stream 3 AI Mixing Console, Diagnostics, Mastering & .cell/ Studio API (Features 41–60)
// Self-contained browser module attached to `window.AetherAiMixer`.
// Works both connected to `.cell/` backend (`/ops/<op>`) AND offline with full local JS DSP/mix parity.

(function (global) {
  'use strict';

  const ENGINE_VERSION = 'aetherplant-v83-ai-mix';
  const MIX_AUDIT_SCHEMA = 'ce-dot/mix-audit@1';

  const FEATURES = [
    { id: 41, name: 'AI Mix Doctor / Frequency Clash Detector', category: 'AI Mixing & .cell API', ready: true },
    { id: 42, name: 'One-Click AI Auto-Mix Engine', category: 'AI Mixing & .cell API', ready: true },
    { id: 43, name: '6 Genre-Aware AI Mixing Profiles', category: 'AI Mixing & .cell API', ready: true },
    { id: 44, name: 'AI Per-Track Auto-Mix Op', category: 'AI Mixing & .cell API', ready: true },
    { id: 45, name: 'AI Mix Score & Diagnostic Report (0–100)', category: 'AI Mixing & .cell API', ready: true },
    { id: 46, name: 'AI Sidechain Routing Assistant', category: 'AI Mixing & .cell API', ready: true },
    { id: 47, name: 'AI Gain-Staging Auto-Normalizer', category: 'AI Mixing & .cell API', ready: true },
    { id: 48, name: 'AI Panning & Stage Depth Orchestrator', category: 'AI Mixing & .cell API', ready: true },
    { id: 49, name: 'AI Vocal Pocket Carver', category: 'AI Mixing & .cell API', ready: true },
    { id: 50, name: 'AI Mastering Preset Recommender & Applicator', category: 'AI Mixing & .cell API', ready: true },
    { id: 51, name: 'AI Natural-Language Mix Command Parser', category: 'AI Mixing & .cell API', ready: true },
    { id: 52, name: 'Interactive AI Mixing Console Drawer', category: 'AI Mixing & .cell API', ready: true },
    { id: 53, name: 'Before/After AI Mix Diff Preview & 1-Click Undo', category: 'AI Mixing & .cell API', ready: true },
    { id: 54, name: 'AI Track Role Classifier', category: 'AI Mixing & .cell API', ready: true },
    { id: 55, name: '.cell/ Project Version History Ops (Bounded 25)', category: 'AI Mixing & .cell API', ready: true },
    { id: 56, name: '.cell/ Dynamic Audio & Vocal Sample Library Scanner', category: 'AI Mixing & .cell API', ready: true },
    { id: 57, name: '.cell/ User Voice/Audio Upload Op (<=12 MB)', category: 'AI Mixing & .cell API', ready: true },
    { id: 58, name: 'AI Stem Loudness Target Planner', category: 'AI Mixing & .cell API', ready: true },
    { id: 59, name: 'Agent-Friendly Mix Audit JSON Export', category: 'AI Mixing & .cell API', ready: true },
    { id: 60, name: 'Automated Mix Regression Guard', category: 'AI Mixing & .cell API', ready: true },
  ];

  const ROLE_TO_BUS = {
    sub: 'bus_bass', reese: 'bus_bass',
    kick: 'bus_drums', snare: 'bus_drums', hats: 'bus_drums',
    vocal: 'bus_vocal', vocoder: 'bus_vocal',
    strings: 'bus_orch', piano: 'bus_orch',
    arp: 'bus_synth', pad: 'bus_synth', fx: 'bus_synth',
  };

  const BUS_METADATA = {
    bus_bass:  { name: '☢️ Bass & Sub Bus',      col: '#10b981' },
    bus_drums: { name: '💥 Drums & Kick Bus',    col: '#f43f5e' },
    bus_vocal: { name: '🎤 Vocal & Vocoder Bus', col: '#ec4899' },
    bus_orch:  { name: '🎻 Orchestra & Keys Bus',col: '#f59e0b' },
    bus_synth: { name: '🎹 Sci-Fi Synth & FX',   col: '#c084fc' },
  };

  // ==================== FEATURE 43: 6 GENRE-AWARE AI MIXING PROFILES ====================
  const MIX_PROFILES = {
    dark_scifi_dnb: {
      id: 'dark_scifi_dnb',
      name: 'Dark Sci-Fi DnB',
      icon: '☢️',
      description: 'Tight mono sub & neuro reese punch, crisp vocal pocket, dark wide orchestra, -1.4 dBFS true-peak master.',
      target_headroom_db: -6.0,
      master_lufs_target: -8.5,
      limiter_ceiling_db: -1.4,
      tape_drive: 0.08,
      stereo_width: 1.38,
      stage_depth: 0.34,
      hall_ir: 'synth://vienna_golden_hall',
      hall_wet: 0.34,
      hall_tone: 9800,
      hall_pre_ms: 24,
      shimmer_mix: 0.24,
      sc_release_ms: 170,
      low_sc_depth: 0.84,
      mid_eq: [-1.2, 0.4, 1.4],
      bus_targets: {
        bus_bass:  { lufs: -11.0, peak_db: -3.5, vol: 0.98, hpHz: 28,  scDepth: 0.00, width: 0.90 },
        bus_drums: { lufs: -10.5, peak_db: -3.0, vol: 1.00, hpHz: 26,  scDepth: 0.00, width: 1.05 },
        bus_vocal: { lufs: -12.0, peak_db: -4.0, vol: 0.98, hpHz: 200, scDepth: 0.22, width: 1.15 },
        bus_orch:  { lufs: -15.5, peak_db: -7.0, vol: 0.86, hpHz: 180, scDepth: 0.48, width: 1.38 },
        bus_synth: { lufs: -14.5, peak_db: -6.5, vol: 0.84, hpHz: 220, scDepth: 0.68, width: 1.42 },
      },
      roles: {
        sub:     { vol: 0.92, hpHz: 28,  lpHz: 140,   sc: 0.72, sx: 0.50, sy: 0.92 },
        kick:    { vol: 0.98, hpHz: 26,  lpHz: 16000, sc: 0.00, sx: 0.50, sy: 0.96 },
        snare:   { vol: 0.92, hpHz: 130, lpHz: 16000, sc: 0.00, sx: 0.50, sy: 0.90 },
        hats:    { vol: 0.64, hpHz: 420, lpHz: 18000, sc: 0.14, sx: 0.64, sy: 0.78 },
        reese:   { vol: 0.92, hpHz: 32,  lpHz: 9500,  sc: 0.84, sx: 0.50, sy: 0.88 },
        vocal:   { vol: 0.95, hpHz: 210, lpHz: 15000, sc: 0.20, sx: 0.50, sy: 0.82 },
        vocoder: { vol: 0.78, hpHz: 240, lpHz: 11500, sc: 0.68, sx: 0.58, sy: 0.56 },
        strings: { vol: 0.72, hpHz: 210, lpHz: 12000, sc: 0.56, sx: 0.28, sy: 0.46 },
        piano:   { vol: 0.76, hpHz: 170, lpHz: 13000, sc: 0.36, sx: 0.40, sy: 0.62 },
        arp:     { vol: 0.68, hpHz: 240, lpHz: 12500, sc: 0.66, sx: 0.68, sy: 0.58 },
        pad:     { vol: 0.62, hpHz: 250, lpHz: 9500,  sc: 0.74, sx: 0.66, sy: 0.32 },
        fx:      { vol: 0.60, hpHz: 260, lpHz: 14000, sc: 0.42, sx: 0.22, sy: 0.36 },
      },
    },
    cinematic_orchestra: {
      id: 'cinematic_orchestra',
      name: 'Cinematic Orchestra',
      icon: '🎻',
      description: 'Wide concert hall acoustics, natural orchestral dynamics, gentle sidechain, -1.5 dBFS ceiling.',
      target_headroom_db: -7.0,
      master_lufs_target: -14.0,
      limiter_ceiling_db: -1.5,
      tape_drive: 0.06,
      stereo_width: 1.44,
      stage_depth: 0.44,
      hall_ir: 'synth://vienna_golden_hall',
      hall_wet: 0.48,
      hall_tone: 11600,
      hall_pre_ms: 28,
      shimmer_mix: 0.16,
      sc_release_ms: 240,
      low_sc_depth: 0.24,
      mid_eq: [-0.5, 0.6, 1.2],
      bus_targets: {
        bus_bass:  { lufs: -17.5, peak_db: -7.5, vol: 0.88, hpHz: 28,  scDepth: 0.00, width: 0.95 },
        bus_drums: { lufs: -16.5, peak_db: -6.0, vol: 0.90, hpHz: 32,  scDepth: 0.00, width: 1.10 },
        bus_vocal: { lufs: -15.5, peak_db: -5.5, vol: 0.96, hpHz: 185, scDepth: 0.15, width: 1.15 },
        bus_orch:  { lufs: -15.0, peak_db: -5.0, vol: 0.96, hpHz: 115, scDepth: 0.14, width: 1.46 },
        bus_synth: { lufs: -18.5, peak_db: -8.5, vol: 0.82, hpHz: 180, scDepth: 0.20, width: 1.40 },
      },
      roles: {
        sub:     { vol: 0.84, hpHz: 28,  lpHz: 160,   sc: 0.18, sx: 0.50, sy: 0.72 },
        kick:    { vol: 0.88, hpHz: 30,  lpHz: 14000, sc: 0.00, sx: 0.50, sy: 0.76 },
        snare:   { vol: 0.84, hpHz: 140, lpHz: 15000, sc: 0.00, sx: 0.50, sy: 0.74 },
        hats:    { vol: 0.58, hpHz: 450, lpHz: 17000, sc: 0.05, sx: 0.62, sy: 0.64 },
        reese:   { vol: 0.80, hpHz: 36,  lpHz: 7800,  sc: 0.24, sx: 0.50, sy: 0.70 },
        vocal:   { vol: 0.95, hpHz: 190, lpHz: 15500, sc: 0.15, sx: 0.50, sy: 0.80 },
        vocoder: { vol: 0.74, hpHz: 220, lpHz: 11000, sc: 0.22, sx: 0.56, sy: 0.54 },
        strings: { vol: 0.86, hpHz: 125, lpHz: 14500, sc: 0.14, sx: 0.26, sy: 0.52 },
        piano:   { vol: 0.88, hpHz: 100, lpHz: 15000, sc: 0.10, sx: 0.42, sy: 0.66 },
        arp:     { vol: 0.72, hpHz: 190, lpHz: 13500, sc: 0.18, sx: 0.68, sy: 0.56 },
        pad:     { vol: 0.70, hpHz: 190, lpHz: 11500, sc: 0.22, sx: 0.64, sy: 0.34 },
        fx:      { vol: 0.64, hpHz: 220, lpHz: 15000, sc: 0.12, sx: 0.20, sy: 0.36 },
      },
    },
    neurofunk_club: {
      id: 'neurofunk_club',
      name: 'Neurofunk Club',
      icon: '⚡',
      description: 'Maximum club bass & kick translation, tight dry mid-range, deep pumping sidechain, mono low-end.',
      target_headroom_db: -5.5,
      master_lufs_target: -7.5,
      limiter_ceiling_db: -1.2,
      tape_drive: 0.10,
      stereo_width: 1.28,
      stage_depth: 0.24,
      hall_ir: 'samples/ir/berlin_tunnel_ir.wav',
      hall_wet: 0.22,
      hall_tone: 9200,
      hall_pre_ms: 18,
      shimmer_mix: 0.18,
      sc_release_ms: 145,
      low_sc_depth: 0.90,
      mid_eq: [-1.5, 0.2, 1.6],
      bus_targets: {
        bus_bass:  { lufs: -9.5,  peak_db: -2.8, vol: 1.00, hpHz: 30,  scDepth: 0.00, width: 0.85 },
        bus_drums: { lufs: -9.2,  peak_db: -2.5, vol: 1.00, hpHz: 28,  scDepth: 0.00, width: 1.00 },
        bus_vocal: { lufs: -12.0, peak_db: -4.0, vol: 0.95, hpHz: 225, scDepth: 0.26, width: 1.12 },
        bus_orch:  { lufs: -16.5, peak_db: -8.0, vol: 0.80, hpHz: 230, scDepth: 0.68, width: 1.30 },
        bus_synth: { lufs: -14.0, peak_db: -6.0, vol: 0.84, hpHz: 240, scDepth: 0.78, width: 1.32 },
      },
      roles: {
        sub:     { vol: 0.95, hpHz: 30,  lpHz: 130,   sc: 0.82, sx: 0.50, sy: 0.94 },
        kick:    { vol: 1.00, hpHz: 28,  lpHz: 16000, sc: 0.00, sx: 0.50, sy: 0.98 },
        snare:   { vol: 0.96, hpHz: 150, lpHz: 17000, sc: 0.00, sx: 0.50, sy: 0.94 },
        hats:    { vol: 0.68, hpHz: 500, lpHz: 18000, sc: 0.18, sx: 0.64, sy: 0.82 },
        reese:   { vol: 0.95, hpHz: 34,  lpHz: 10500, sc: 0.90, sx: 0.50, sy: 0.90 },
        vocal:   { vol: 0.93, hpHz: 225, lpHz: 14500, sc: 0.25, sx: 0.50, sy: 0.84 },
        vocoder: { vol: 0.76, hpHz: 260, lpHz: 11000, sc: 0.78, sx: 0.58, sy: 0.58 },
        strings: { vol: 0.66, hpHz: 240, lpHz: 11500, sc: 0.70, sx: 0.28, sy: 0.44 },
        piano:   { vol: 0.70, hpHz: 210, lpHz: 12000, sc: 0.52, sx: 0.38, sy: 0.58 },
        arp:     { vol: 0.70, hpHz: 260, lpHz: 13000, sc: 0.76, sx: 0.68, sy: 0.62 },
        pad:     { vol: 0.56, hpHz: 280, lpHz: 9000,  sc: 0.84, sx: 0.68, sy: 0.30 },
        fx:      { vol: 0.62, hpHz: 300, lpHz: 15000, sc: 0.55, sx: 0.20, sy: 0.40 },
      },
    },
    vocal_pop_edm: {
      id: 'vocal_pop_edm',
      name: 'Vocal Pop / EDM',
      icon: '🎤',
      description: 'Radio-ready lead vocal front & center, carved wide mid instruments, glossy air & clean festival sub.',
      target_headroom_db: -6.0,
      master_lufs_target: -9.0,
      limiter_ceiling_db: -1.4,
      tape_drive: 0.07,
      stereo_width: 1.42,
      stage_depth: 0.30,
      hall_ir: 'synth://abbey_studio_one',
      hall_wet: 0.32,
      hall_tone: 12200,
      hall_pre_ms: 26,
      shimmer_mix: 0.28,
      sc_release_ms: 165,
      low_sc_depth: 0.72,
      mid_eq: [-1.0, 0.8, 2.0],
      bus_targets: {
        bus_bass:  { lufs: -12.0, peak_db: -4.0, vol: 0.94, hpHz: 28,  scDepth: 0.00, width: 0.92 },
        bus_drums: { lufs: -11.0, peak_db: -3.5, vol: 0.96, hpHz: 26,  scDepth: 0.00, width: 1.08 },
        bus_vocal: { lufs: -10.0, peak_db: -3.0, vol: 1.00, hpHz: 195, scDepth: 0.16, width: 1.18 },
        bus_orch:  { lufs: -16.0, peak_db: -7.5, vol: 0.82, hpHz: 190, scDepth: 0.42, width: 1.42 },
        bus_synth: { lufs: -14.5, peak_db: -6.5, vol: 0.84, hpHz: 210, scDepth: 0.62, width: 1.46 },
      },
      roles: {
        sub:     { vol: 0.88, hpHz: 28,  lpHz: 145,   sc: 0.68, sx: 0.50, sy: 0.88 },
        kick:    { vol: 0.94, hpHz: 26,  lpHz: 16000, sc: 0.00, sx: 0.50, sy: 0.94 },
        snare:   { vol: 0.90, hpHz: 140, lpHz: 16500, sc: 0.00, sx: 0.50, sy: 0.88 },
        hats:    { vol: 0.62, hpHz: 460, lpHz: 18000, sc: 0.12, sx: 0.64, sy: 0.76 },
        reese:   { vol: 0.84, hpHz: 34,  lpHz: 8500,  sc: 0.72, sx: 0.50, sy: 0.84 },
        vocal:   { vol: 0.98, hpHz: 195, lpHz: 16000, sc: 0.16, sx: 0.50, sy: 0.88 },
        vocoder: { vol: 0.76, hpHz: 230, lpHz: 12500, sc: 0.52, sx: 0.62, sy: 0.56 },
        strings: { vol: 0.70, hpHz: 210, lpHz: 13000, sc: 0.44, sx: 0.24, sy: 0.44 },
        piano:   { vol: 0.74, hpHz: 180, lpHz: 13500, sc: 0.34, sx: 0.36, sy: 0.58 },
        arp:     { vol: 0.68, hpHz: 240, lpHz: 14000, sc: 0.58, sx: 0.72, sy: 0.56 },
        pad:     { vol: 0.62, hpHz: 240, lpHz: 11000, sc: 0.66, sx: 0.74, sy: 0.30 },
        fx:      { vol: 0.58, hpHz: 260, lpHz: 15000, sc: 0.36, sx: 0.18, sy: 0.36 },
      },
    },
    ambient_cyberpunk: {
      id: 'ambient_cyberpunk',
      name: 'Ambient Cyberpunk',
      icon: '🌌',
      description: 'Blade Runner cosmic space cathedral, lush silky CS-80 pads, deep warm low-end & spacious width.',
      target_headroom_db: -6.5,
      master_lufs_target: -12.5,
      limiter_ceiling_db: -1.5,
      tape_drive: 0.09,
      stereo_width: 1.50,
      stage_depth: 0.48,
      hall_ir: 'samples/ir/cosmic-ping-long.mp3',
      hall_wet: 0.52,
      hall_tone: 8800,
      hall_pre_ms: 34,
      shimmer_mix: 0.34,
      sc_release_ms: 230,
      low_sc_depth: 0.38,
      mid_eq: [-0.6, 0.2, 0.8],
      bus_targets: {
        bus_bass:  { lufs: -14.5, peak_db: -5.5, vol: 0.92, hpHz: 26,  scDepth: 0.00, width: 0.95 },
        bus_drums: { lufs: -15.5, peak_db: -6.0, vol: 0.86, hpHz: 30,  scDepth: 0.00, width: 1.08 },
        bus_vocal: { lufs: -14.0, peak_db: -5.0, vol: 0.95, hpHz: 195, scDepth: 0.18, width: 1.24 },
        bus_orch:  { lufs: -15.5, peak_db: -6.5, vol: 0.90, hpHz: 145, scDepth: 0.26, width: 1.48 },
        bus_synth: { lufs: -14.0, peak_db: -5.5, vol: 0.92, hpHz: 165, scDepth: 0.34, width: 1.54 },
      },
      roles: {
        sub:     { vol: 0.88, hpHz: 26,  lpHz: 150,   sc: 0.32, sx: 0.50, sy: 0.82 },
        kick:    { vol: 0.86, hpHz: 28,  lpHz: 13000, sc: 0.00, sx: 0.50, sy: 0.84 },
        snare:   { vol: 0.80, hpHz: 140, lpHz: 13500, sc: 0.00, sx: 0.50, sy: 0.78 },
        hats:    { vol: 0.54, hpHz: 420, lpHz: 16000, sc: 0.10, sx: 0.66, sy: 0.66 },
        reese:   { vol: 0.86, hpHz: 30,  lpHz: 7200,  sc: 0.38, sx: 0.50, sy: 0.78 },
        vocal:   { vol: 0.94, hpHz: 200, lpHz: 14500, sc: 0.18, sx: 0.50, sy: 0.78 },
        vocoder: { vol: 0.82, hpHz: 210, lpHz: 11000, sc: 0.34, sx: 0.60, sy: 0.48 },
        strings: { vol: 0.80, hpHz: 150, lpHz: 12000, sc: 0.24, sx: 0.24, sy: 0.42 },
        piano:   { vol: 0.82, hpHz: 120, lpHz: 12500, sc: 0.18, sx: 0.38, sy: 0.58 },
        arp:     { vol: 0.74, hpHz: 200, lpHz: 11500, sc: 0.32, sx: 0.70, sy: 0.50 },
        pad:     { vol: 0.78, hpHz: 170, lpHz: 9800,  sc: 0.36, sx: 0.72, sy: 0.26 },
        fx:      { vol: 0.70, hpHz: 200, lpHz: 14000, sc: 0.22, sx: 0.18, sy: 0.28 },
      },
    },
    mastering_transparent: {
      id: 'mastering_transparent',
      name: 'Mastering Transparent',
      icon: '🎚',
      description: 'Ultra-clean reference calibration: zero coloration, minimal tape (0.04), neutral EQ, -1.4 dBFS peak.',
      target_headroom_db: -6.0,
      master_lufs_target: -11.0,
      limiter_ceiling_db: -1.4,
      tape_drive: 0.04,
      stereo_width: 1.15,
      stage_depth: 0.26,
      hall_ir: 'synth://abbey_studio_one',
      hall_wet: 0.20,
      hall_tone: 13000,
      hall_pre_ms: 20,
      shimmer_mix: 0.08,
      sc_release_ms: 180,
      low_sc_depth: 0.42,
      mid_eq: [0.0, 0.0, 0.4],
      bus_targets: {
        bus_bass:  { lufs: -14.0, peak_db: -5.5, vol: 0.92, hpHz: 26,  scDepth: 0.00, width: 0.95 },
        bus_drums: { lufs: -13.5, peak_db: -5.0, vol: 0.94, hpHz: 26,  scDepth: 0.00, width: 1.02 },
        bus_vocal: { lufs: -13.0, peak_db: -4.8, vol: 0.96, hpHz: 180, scDepth: 0.15, width: 1.08 },
        bus_orch:  { lufs: -16.0, peak_db: -7.0, vol: 0.88, hpHz: 140, scDepth: 0.24, width: 1.18 },
        bus_synth: { lufs: -16.0, peak_db: -7.0, vol: 0.86, hpHz: 170, scDepth: 0.32, width: 1.20 },
      },
      roles: {
        sub:     { vol: 0.88, hpHz: 26,  lpHz: 145,   sc: 0.40, sx: 0.50, sy: 0.86 },
        kick:    { vol: 0.92, hpHz: 26,  lpHz: 16000, sc: 0.00, sx: 0.50, sy: 0.90 },
        snare:   { vol: 0.88, hpHz: 130, lpHz: 16000, sc: 0.00, sx: 0.50, sy: 0.86 },
        hats:    { vol: 0.60, hpHz: 400, lpHz: 18000, sc: 0.08, sx: 0.60, sy: 0.74 },
        reese:   { vol: 0.86, hpHz: 32,  lpHz: 9500,  sc: 0.45, sx: 0.50, sy: 0.84 },
        vocal:   { vol: 0.94, hpHz: 185, lpHz: 16000, sc: 0.15, sx: 0.50, sy: 0.82 },
        vocoder: { vol: 0.78, hpHz: 210, lpHz: 12500, sc: 0.35, sx: 0.56, sy: 0.56 },
        strings: { vol: 0.78, hpHz: 160, lpHz: 14500, sc: 0.24, sx: 0.32, sy: 0.52 },
        piano:   { vol: 0.80, hpHz: 130, lpHz: 15000, sc: 0.18, sx: 0.42, sy: 0.64 },
        arp:     { vol: 0.72, hpHz: 200, lpHz: 14000, sc: 0.32, sx: 0.64, sy: 0.58 },
        pad:     { vol: 0.68, hpHz: 200, lpHz: 12000, sc: 0.38, sx: 0.62, sy: 0.38 },
        fx:      { vol: 0.62, hpHz: 220, lpHz: 15000, sc: 0.22, sx: 0.26, sy: 0.42 },
      },
    },
  };

  // ==================== CORE UTILITIES ====================
  const clamp = (x, lo, hi) => Math.max(lo, Math.min(hi, Number.isFinite(+x) ? +x : lo));
  const round3 = (x) => Math.round((+x || 0) * 1000) / 1000;
  const deepClone = (obj) => JSON.parse(JSON.stringify(obj || {}));
  const linToDb = (lin, floorDb = -60) => (lin <= 1e-6 ? floorDb : Math.max(floorDb, 20 * Math.log10(lin)));
  const dbToLin = (db) => Math.pow(10, db / 20);
  const escHtml = (s) => String(s == null ? '' : s)
    .replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;').replace(/'/g, '&#39;');

  const getHp = (tr) => Math.max(0, +(tr.highpassHz ?? tr.hpHz ?? 0) || 0);
  const setHp = (tr, hz) => {
    const v = Math.round(clamp(hz, 0, 2000));
    tr.highpassHz = v;
    if ('hpHz' in tr) tr.hpHz = v;
  };
  const getSc = (tr) => clamp(+(tr.sidechainDepth ?? tr.sc ?? 0) || 0, 0, 0.98);
  const setSc = (tr, d) => {
    const v = round3(clamp(d, 0, 0.96));
    tr.sidechainDepth = v;
    if ('sc' in tr) tr.sc = v;
  };
  const getVol = (tr) => clamp(tr.vol != null ? +tr.vol : 0.85, 0, 1.5);
  const getSx = (tr) => (tr.sx != null ? clamp(+tr.sx, 0, 1) : (tr.pan != null ? clamp(0.5 + +tr.pan * 0.5, 0, 1) : 0.5));
  const getSy = (tr) => clamp(tr.sy != null ? +tr.sy : 0.6, 0, 1);
  const setStage = (tr, sx, sy) => {
    const sxC = round3(clamp(sx, 0.08, 0.92));
    tr.sx = sxC;
    tr.pan = round3(clamp((sxC - 0.5) * 2, -0.95, 0.95));
    if (sy != null) tr.sy = round3(clamp(sy, 0.15, 0.98));
  };

  function avgMidi(tr) {
    if (!Array.isArray(tr.notes) || !tr.notes.length) return null;
    let sum = 0, cnt = 0;
    for (const n of tr.notes) {
      if (n && n.n != null && Number.isFinite(+n.n)) { sum += +n.n; cnt++; }
    }
    return cnt ? sum / cnt : null;
  }

  function trackSnap(tr) {
    const sx = getSx(tr);
    return {
      uid: String(tr.uid || tr.id || ''),
      name: String(tr.name || 'Track'),
      vol: round3(getVol(tr)),
      hpHz: Math.round(getHp(tr)),
      lpHz: Math.round(+(tr.lowpassHz ?? tr.lpHz ?? 16000) || 16000),
      sc: round3(getSc(tr)),
      sx: round3(sx),
      sy: round3(getSy(tr)),
      pan: round3(tr.pan != null ? +tr.pan : (sx - 0.5) * 2),
      groupId: String(tr.groupId || ''),
      sidechainTrigger: !!tr.sidechainTrigger,
    };
  }

  function computeTrackDiffs(beforeSnaps, afterTracks) {
    const diffs = [];
    for (let i = 0; i < afterTracks.length; i++) {
      const b = beforeSnaps[i] || {};
      const a = trackSnap(afterTracks[i]);
      const changes = {};
      for (const k of ['vol', 'hpHz', 'lpHz', 'sc', 'sx', 'sy', 'pan', 'groupId', 'sidechainTrigger']) {
        if (b[k] !== a[k]) changes[k] = { before: b[k], after: a[k] };
      }
      if (Object.keys(changes).length) {
        diffs.push({
          uid: a.uid || `track_${i}`,
          name: a.name,
          role: classifyTrackRole(afterTracks[i]),
          before: b,
          after: a,
          changes,
        });
      }
    }
    return diffs;
  }

  // ==================== FEATURE 54: AI TRACK ROLE CLASSIFIER ====================
  function classifyTrackRole(tr) {
    if (!tr || typeof tr !== 'object') return 'fx';
    const synthKind = String(tr.synthKind || '').toLowerCase();
    const catId = String(tr.catId || tr.id || '').toLowerCase();
    const type = String(tr.type || '').toLowerCase();
    const name = String(tr.name || '').toLowerCase();
    const key = String(tr.key || '').toLowerCase();
    const sampleUrl = String(tr.sampleUrl || tr.sampleKey || '').toLowerCase();
    const combined = `${synthKind} ${catId} ${key} ${name} ${sampleUrl}`;

    if (['scifi_kick', 'kick', 'drum_kick'].includes(synthKind) || ['synth_kick', 'kick'].includes(catId)) return 'kick';
    if (['reese_bass', 'reese', 'neuro_bass'].includes(synthKind) || ['synth_reese', 'reese'].includes(catId)) return 'reese';
    if (['moog_sub', 'sub_bass', 'sub', '808_sub'].includes(synthKind) || ['synth_moog', 'contrabass', 'sub'].includes(catId)) return 'sub';
    if (['vocal_vocoder', 'vocoder'].includes(synthKind) || ['vocal_vocoder', 'vocoder'].includes(catId)) return 'vocoder';
    if (['vocal_autotune', 'vocal', 'choir'].includes(synthKind) || ['vocal_autotune', 'vocal'].includes(catId)) return 'vocal';
    if (['scifi_arp', 'arp', 'pluck', 'crystal_bell'].includes(synthKind) || ['synth_arp', 'synth_bell', 'orchestral_harp'].includes(catId)) return 'arp';
    if (['shimmer_pad', 'cs80', 'pad'].includes(synthKind) || ['synth_pad', 'synth_cs80'].includes(catId)) return 'pad';
    if ((['rhodes', 'piano'].includes(synthKind) || ['piano', 'synth_rhodes'].includes(catId)) && type !== 'audio_sample') return 'piano';
    if (['violin', 'string_ensemble_1', 'viola', 'cello', 'pizzicato_strings', 'french_horn'].includes(catId)) return 'strings';
    if (catId === 'timpani') return 'kick';

    if (type === 'audio_sample' || sampleUrl) {
      if (/vocal|voice|narrator|choir|sing|speech|moira|karen|daniel|samples\/vocals/.test(combined)) return 'vocal';
      if (/kick|\bbd\b|808/.test(combined)) return 'kick';
      if (/snare|clap|rim/.test(combined)) return 'snare';
      if (/hat|hihat|cymbal|ride|shaker|perc/.test(combined)) return 'hats';
      return 'fx';
    }

    const kwRules = [
      ['vocoder', /vocoder|talkbox|robot vox/],
      ['vocal',   /vocal|voice|vox|choir|singer|narrator|acapella|autotune|auto-tune/],
      ['reese',   /reese|neuro|growl|wobble bass|acid bass/],
      ['kick',    /kick|sub-punch|timpani|bassdrum|bass drum/],
      ['snare',   /snare|clap|rimshot/],
      ['hats',    /hi-hat|hihat|\bhat\b|cymbal|ride|shaker|crash|tambourine/],
      ['sub',     /\bsub\b|808|contrabass|double bass|moog|\bbass\b/],
      ['piano',   /piano|grand|rhodes|keys|clav|epiano|wurlitzer|organ/],
      ['strings', /string|violin|viola|cello|stradivarius|orchestra|horn|brass|symphon|flute|oboe/],
      ['arp',     /\barp\b|pluck|harp|bell|kalimba|marimba|lead/],
      ['pad',     /\bpad\b|cs-80|cs80|atmosphere|atmos|drone|shimmer|ambient/],
      ['fx',      /\bfx\b|riser|sweep|impact|noise|foley|sfx|transition/],
    ];
    for (const [role, rx] of kwRules) {
      if (rx.test(combined)) return role;
    }

    const am = avgMidi(tr);
    if (am != null) {
      if (am < 43) return 'sub';
      if (am < 54) return type === 'synth' ? 'reese' : 'strings';
      if (am < 72) return tr.sustain ? 'pad' : 'piano';
      return 'arp';
    }
    return tr.sustain ? 'pad' : 'fx';
  }

  function guessProfile(proj) {
    const tracks = Array.isArray(proj?.tracks) ? proj.tracks : [];
    const roles = tracks.map(classifyTrackRole);
    const bpm = +(proj?.bpm || 120);
    const hasReese = roles.includes('reese');
    const hasKick = roles.includes('kick');
    const hasVocal = roles.includes('vocal');
    const hasOrch = roles.some((r) => r === 'strings' || r === 'piano');
    const hasPad = roles.includes('pad');
    if (hasReese && bpm >= 155 && !hasOrch) return 'neurofunk_club';
    if (hasReese && (hasKick || hasOrch)) return 'dark_scifi_dnb';
    if (hasOrch && !hasKick && !hasReese) return 'cinematic_orchestra';
    if (hasVocal && hasKick && !hasReese) return 'vocal_pop_edm';
    if (hasPad && bpm <= 105 && !hasKick) return 'ambient_cyberpunk';
    if (hasReese) return 'dark_scifi_dnb';
    return 'mastering_transparent';
  }

  function estimateHeadroom(proj) {
    const tracks = (proj?.tracks || []).filter((t) => t && !t.mute);
    const groupsById = {};
    for (const g of (proj?.groups || [])) { if (g && g.id) groupsById[g.id] = g; }
    let masterVol = clamp(+(proj?.spatial?.masterVol ?? 0.92), 0.1, 1.5);
    for (const fg of (proj?.fx_groups || [])) {
      if (fg && fg.enabled !== false && !fg.mute) {
        for (const fx of (fg.fx || [])) {
          if (fx && fx.kind === 'master' && fx.enabled !== false && fx.p3 != null) {
            masterVol = clamp(+fx.p3, 0.1, 1.5);
          }
        }
      }
    }
    const effVols = [];
    for (const tr of tracks) {
      const grp = groupsById[tr.groupId];
      if (grp && grp.mute) continue;
      const gVol = grp && grp.vol != null ? +grp.vol : 1.0;
      const hasContent = (Array.isArray(tr.notes) && tr.notes.length > 0) || tr.type === 'audio_sample' || !!(tr.sampleUrl || tr.sampleKey);
      effVols.push(getVol(tr) * gVol * (hasContent ? 1.0 : 0.45));
    }
    if (!effVols.length) {
      return { active_tracks: 0, rms_sum: 0, peak_est: 0, headroom_db: -24.0, master_vol: round3(masterVol), clipping_risk: false };
    }
    const rmsSum = Math.sqrt(effVols.reduce((s, v) => s + v * v, 0)) * 0.22;
    const linSum = effVols.reduce((s, v) => s + v, 0) * 0.048;
    const peakEst = (rmsSum * 0.72 + linSum * 0.28) * masterVol;
    const headroomDb = Math.round(linToDb(peakEst, -36) * 100) / 100;
    return {
      active_tracks: effVols.length,
      rms_sum: round3(rmsSum),
      peak_est: round3(peakEst),
      headroom_db: headroomDb,
      master_vol: round3(masterVol),
      clipping_risk: headroomDb > -2.0,
    };
  }

  // ==================== FEATURE 41 & 45: MIX DOCTOR & SCORE ====================
  function analyzeMix(proj) {
    const tracks = Array.isArray(proj?.tracks) ? proj.tracks : [];
    const groupsById = {};
    for (const g of (proj?.groups || [])) { if (g && g.id) groupsById[g.id] = g; }
    const fxGroups = Array.isArray(proj?.fx_groups) ? proj.fx_groups : [];
    const spatial = proj?.spatial || {};

    const classified = tracks.map((tr, idx) => {
      const role = classifyTrackRole(tr);
      const grp = groupsById[tr.groupId];
      const effHp = Math.max(getHp(tr), grp ? +(grp.hpHz || 0) : 0);
      const effSc = Math.max(getSc(tr), grp ? +(grp.scDepth || 0) : 0);
      const sx = getSx(tr);
      return {
        index: idx,
        uid: String(tr.uid || `track_${idx}`),
        name: String(tr.name || `Track ${idx + 1}`),
        muted: !!tr.mute,
        role,
        recommended_bus: ROLE_TO_BUS[role] || 'bus_synth',
        current_bus: String(tr.groupId || ''),
        vol: round3(getVol(tr)),
        hpHz: Math.round(getHp(tr)),
        effective_hpHz: Math.round(effHp),
        sc: round3(getSc(tr)),
        effective_sc: round3(effSc),
        sx: round3(sx),
        sy: round3(getSy(tr)),
        pan: round3(tr.pan != null ? +tr.pan : (sx - 0.5) * 2),
        avg_midi: avgMidi(tr),
        sidechainTrigger: !!tr.sidechainTrigger,
      };
    });

    const active = classified.filter((c) => !c.muted);
    const hrInfo = estimateHeadroom(proj);
    const issues = [];
    const bassRoles = new Set(['sub', 'kick', 'reese']);

    const unfilteredNonBass = [];
    const subOffCenter = [];
    let subEnergyCount = 0;
    for (const c of active) {
      if (bassRoles.has(c.role)) {
        subEnergyCount++;
        if (Math.abs(c.sx - 0.5) > 0.06 || Math.abs(c.pan) > 0.12) subOffCenter.push(c);
      } else if (c.effective_hpHz < 110 && c.vol > 0.25) {
        subEnergyCount++;
        unfilteredNonBass.push(c);
      }
    }

    if (unfilteredNonBass.length) {
      issues.push({
        id: 'sub_clash_unfiltered',
        severity: unfilteredNonBass.length >= 3 ? 'critical' : 'warning',
        category: 'bass_clarity',
        title: `${unfilteredNonBass.length} non-bass track(s) leak <120 Hz energy without HPF`,
        detail: 'Add >=120 Hz high-pass filtering on melodic & orchestral tracks to clear sub mud.',
        affected_tracks: unfilteredNonBass.map((c) => c.uid),
        affected_names: unfilteredNonBass.map((c) => c.name),
        auto_fix_action: 'ai_mix_project',
      });
    }

    const kicks = active.filter((c) => c.role === 'kick');
    const basses = active.filter((c) => c.role === 'sub' || c.role === 'reese');
    const unSidechainedBass = basses.filter((b) => b.effective_sc < 0.20);
    if (kicks.length && unSidechainedBass.length) {
      issues.push({
        id: 'bass_kick_no_sidechain',
        severity: 'warning',
        category: 'bass_clarity',
        title: 'Kick & Bass/Reese overlap without sidechain ducking',
        detail: 'Wire kick-triggered sidechain onto Sub/Reese for clean transient punch.',
        affected_tracks: unSidechainedBass.map((b) => b.uid),
        affected_names: unSidechainedBass.map((b) => b.name),
        auto_fix_action: 'auto_wire_sidechain',
      });
    }

    if (subOffCenter.length) {
      issues.push({
        id: 'sub_not_mono',
        severity: 'critical',
        category: 'stereo_balance',
        title: 'Low-end track(s) panned off-center (sub mono hazard)',
        detail: 'Center Kick, Sub & Reese at sx=0.50 (pan=0) for club & mono translation.',
        affected_tracks: subOffCenter.map((c) => c.uid),
        affected_names: subOffCenter.map((c) => c.name),
        auto_fix_action: 'auto_stage_pan',
      });
    }

    const midRoles = new Set(['strings', 'piano', 'pad', 'arp', 'vocoder', 'vocal']);
    const midTracks = active.filter((c) => midRoles.has(c.role) && c.vol >= 0.45);
    const centerMidCrowd = midTracks.filter((c) => c.role !== 'vocal' && Math.abs(c.sx - 0.5) < 0.10 && c.vol > 0.72);
    const loudMids = midTracks.filter((c) => c.role !== 'vocal' && c.vol > 0.80);
    if (centerMidCrowd.length >= 2 || loudMids.length >= 4) {
      const aff = centerMidCrowd.length >= 2 ? centerMidCrowd : loudMids;
      issues.push({
        id: 'mid_range_masking',
        severity: 'warning',
        category: 'vocal_presence',
        title: `Mid-range masking (250 Hz–3 kHz) across ${aff.length} competing tracks`,
        detail: 'Spread mid-band instruments symmetrically and pull back -1.5 dB for vocal air.',
        affected_tracks: aff.map((c) => c.uid),
        affected_names: aff.map((c) => c.name),
        auto_fix_action: 'carve_vocal_pocket',
      });
    }

    const vocals = active.filter((c) => c.role === 'vocal');
    let vocalIssuesCount = 0;
    for (const v of vocals) {
      if (v.vol < 0.88) {
        vocalIssuesCount++;
        issues.push({
          id: `vocal_low_${v.uid}`, severity: 'warning', category: 'vocal_presence',
          title: `Vocal '${v.name}' is quiet (${v.vol.toFixed(2)} < 0.92)`,
          detail: 'Elevate lead vocal >=0.92 and carve competing mids -1.5 dB.',
          affected_tracks: [v.uid], affected_names: [v.name], auto_fix_action: 'carve_vocal_pocket',
        });
      }
      if (v.effective_hpHz < 160) {
        vocalIssuesCount++;
        issues.push({
          id: `vocal_mud_${v.uid}`, severity: 'warning', category: 'vocal_presence',
          title: `Vocal '${v.name}' lacks 180–240 Hz HPF (${v.effective_hpHz} Hz)`,
          detail: 'Add 180–240 Hz high-pass cut to remove chest mud & plosives.',
          affected_tracks: [v.uid], affected_names: [v.name], auto_fix_action: 'carve_vocal_pocket',
        });
      }
      if (v.effective_sc > 0.36) {
        vocalIssuesCount++;
        issues.push({
          id: `vocal_over_ducked_${v.uid}`, severity: 'warning', category: 'vocal_presence',
          title: `Vocal '${v.name}' over-ducked (${Math.round(v.effective_sc * 100)}% SC)`,
          detail: 'Keep lead vocal sidechain gentle (15–28%) so lyrics stay clear.',
          affected_tracks: [v.uid], affected_names: [v.name], auto_fix_action: 'carve_vocal_pocket',
        });
      }
    }

    const totalW = active.reduce((s, c) => s + c.vol, 0) || 1;
    const weightedPan = active.reduce((s, c) => s + c.vol * c.pan, 0) / totalW;
    const nonBassPans = active.filter((c) => !bassRoles.has(c.role) && c.role !== 'vocal').map((c) => c.pan);
    const panSpread = nonBassPans.length
      ? Math.sqrt(nonBassPans.reduce((s, p) => s + Math.pow(p - weightedPan, 2), 0) / nonBassPans.length)
      : 0.35;

    if (Math.abs(weightedPan) > 0.16) {
      issues.push({
        id: 'stereo_lopsided', severity: 'warning', category: 'stereo_balance',
        title: `Stereo image leans ${weightedPan > 0 ? 'Right' : 'Left'} (${weightedPan >= 0 ? '+' : ''}${weightedPan.toFixed(2)})`,
        detail: 'Re-orchestrate L/R panning symmetrically around center.',
        affected_tracks: [], affected_names: ['Stereo Stage'], auto_fix_action: 'auto_stage_pan',
      });
    }
    if (nonBassPans.length >= 3 && panSpread < 0.16) {
      issues.push({
        id: 'stereo_too_narrow', severity: 'info', category: 'stereo_balance',
        title: 'Stereo field is overly narrow — instruments stacked near center',
        detail: 'Spread orchestra, hats, arps & pads symmetrically across the stage.',
        affected_tracks: [], affected_names: ['Stereo Stage'], auto_fix_action: 'auto_stage_pan',
      });
    }

    const hrDb = hrInfo.headroom_db;
    if (hrDb > -2.5) {
      issues.push({
        id: 'headroom_clipping', severity: 'critical', category: 'headroom',
        title: `Summing bus too hot (${hrDb.toFixed(1)} dBFS est., target -6.0 dBFS)`,
        detail: 'Auto gain-stage tracks to -6 dBFS headroom to prevent clipping.',
        affected_tracks: active.filter((c) => c.vol > 0.82).map((c) => c.uid),
        affected_names: active.filter((c) => c.vol > 0.82).map((c) => c.name),
        auto_fix_action: 'auto_gain_stage',
      });
    } else if (hrDb > -4.2) {
      issues.push({
        id: 'headroom_tight', severity: 'warning', category: 'headroom',
        title: `Tight summing headroom (${hrDb.toFixed(1)} dBFS est., optimal -6.0 dBFS)`,
        detail: 'Normalize track & bus gain staging to -6 dBFS for clean master dynamics.',
        affected_tracks: [], affected_names: ['Master Bus'], auto_fix_action: 'auto_gain_stage',
      });
    }

    let midDistFound = false;
    let tapeDriveVal = +(spatial.tapeDrive ?? 0.08);
    let limiterDbVal = null;
    let hallWetVal = +(spatial.revWet ?? 0.35);

    for (const fg of fxGroups) {
      if (!fg || fg.enabled === false || fg.mute) continue;
      const band = String(fg.band || '').toLowerCase();
      for (const fx of (fg.fx || [])) {
        if (!fx || fx.enabled === false) continue;
        const kind = String(fx.kind || '').toLowerCase();
        if (kind === 'dist' && (band === 'mid' || band === 'full' || band === '')) midDistFound = true;
        if (kind === 'master') {
          tapeDriveVal = Math.max(tapeDriveVal, +(fx.p1 ?? 0.08));
          limiterDbVal = +(fx.p2 ?? -1.4);
        }
        if (kind === 'hall') hallWetVal = Math.max(hallWetVal, +(fx.p1 ?? hallWetVal));
      }
    }

    if (midDistFound) {
      issues.push({
        id: 'mid_band_harsh_dist', severity: 'critical', category: 'dynamics',
        title: 'Harsh distortion enabled on Mid-Band master bus',
        detail: 'Strip mid-band `dist` and apply clean 3-band EQ + <=0.10 silk tape.',
        affected_tracks: [], affected_names: ['Mid Band FX Group'], auto_fix_action: 'ai_master_chain',
      });
    }
    if (tapeDriveVal > 0.14) {
      issues.push({
        id: 'excessive_tape_drive', severity: 'warning', category: 'dynamics',
        title: `Master tape drive too hot (${tapeDriveVal.toFixed(2)} > 0.10)`,
        detail: 'Keep silk tape saturation <= 0.10 for pristine clarity.',
        affected_tracks: [], affected_names: ['Master Chain'], auto_fix_action: 'ai_master_chain',
      });
    }
    if (limiterDbVal == null || limiterDbVal > -1.0) {
      issues.push({
        id: 'limiter_ceiling_unsafe', severity: limiterDbVal == null ? 'warning' : 'critical', category: 'dynamics',
        title: 'Master true-peak limiter missing or above -1.0 dBFS',
        detail: 'Apply clean -1.4 dBFS true-peak brickwall limiter ceiling.',
        affected_tracks: [], affected_names: ['Master Limiter'], auto_fix_action: 'ai_master_chain',
      });
    }
    if (hallWetVal > 0.58) {
      issues.push({
        id: 'reverb_wash', severity: 'info', category: 'dynamics',
        title: `Concert Hall reverb wet is high (${Math.round(hallWetVal * 100)}%)`,
        detail: 'Trim hall wet into 22–48% range for cleaner transient punch.',
        affected_tracks: [], affected_names: ['Concert Hall IR'], auto_fix_action: 'ai_master_chain',
      });
    }

    // Score calculation (0-100)
    let headroomScore = (-8.5 <= hrDb && hrDb <= -4.5)
      ? 100 - Math.abs(hrDb + 6.0) * 3.0
      : (hrDb > -4.5 ? 88 - (hrDb + 4.5) * 18.0 : 92 - Math.max(0, -8.5 - hrDb) * 3.5);
    headroomScore = Math.round(clamp(headroomScore, 10, 100));

    let bassScore = 100 - unfilteredNonBass.length * 11 - subOffCenter.length * 20 - (kicks.length && unSidechainedBass.length ? 16 : 0);
    bassScore = Math.round(clamp(bassScore, 10, 100));

    let vocalScore = 96 - vocalIssuesCount * 15
      - (centerMidCrowd.length >= 2 ? (centerMidCrowd.length - 1) * 10 : 0)
      - (loudMids.length >= 4 ? (loudMids.length - 3) * 6 : 0);
    vocalScore = Math.round(clamp(vocalScore, 10, 100));

    let stereoScore = 100 - Math.min(45, Math.abs(weightedPan) * 130) - subOffCenter.length * 22
      - (nonBassPans.length >= 3 && panSpread < 0.16 ? 16 : 0);
    stereoScore = Math.round(clamp(stereoScore, 10, 100));

    let dynScore = 100
      - (midDistFound ? 32 : 0)
      - (tapeDriveVal > 0.14 ? Math.min(24, (tapeDriveVal - 0.10) * 90) : 0)
      - (limiterDbVal == null ? 14 : (limiterDbVal > -1.0 ? 22 : 0))
      - (hallWetVal > 0.58 ? 10 : 0)
      - (hrDb > -2.0 ? 18 : 0);
    dynScore = Math.round(clamp(dynScore, 10, 100));

    const overall = Math.round(headroomScore * 0.24 + bassScore * 0.24 + vocalScore * 0.18 + stereoScore * 0.16 + dynScore * 0.18);
    const grade = overall >= 92 ? 'S' : overall >= 84 ? 'A' : overall >= 74 ? 'B' : overall >= 60 ? 'C' : 'D';

    return {
      ok: true,
      composition_id: proj?.id || 'active',
      profile_guess: guessProfile(proj),
      scores: { overall, grade, headroom: headroomScore, bass_clarity: bassScore, vocal_presence: vocalScore, stereo_balance: stereoScore, dynamics: dynScore },
      metrics: {
        ...hrInfo,
        total_tracks: tracks.length,
        sub_energy_count: subEnergyCount,
        unfiltered_non_bass_count: unfilteredNonBass.length,
        mid_track_count: midTracks.length,
        vocal_count: vocals.length,
        stereo_center_of_gravity: round3(weightedPan),
        stereo_spread: round3(panSpread),
        mid_band_dist_detected: midDistFound,
        tape_drive: round3(tapeDriveVal),
        limiter_ceiling_db: limiterDbVal,
        hall_wet: round3(hallWetVal),
      },
      tracks_classified: classified,
      issues,
      issue_count: issues.length,
      recommendations: issues.length ? issues.map((i) => `[${i.severity.toUpperCase()}] ${i.title} -> ${i.detail}`) : ['Mix is clean, balanced, and mastering-safe!'],
      summary: `Mix Score ${overall}/100 (${grade}) · Headroom ${hrDb >= 0 ? '+' : ''}${hrDb.toFixed(1)} dBFS · ${issues.length} diagnostic item(s).`,
    };
  }

  // ==================== FEATURES 46–50 & 42, 44, 51, 58–60 (LOCAL JS ENGINE) ====================
  function ensureGroups(proj, prof) {
    const existing = {};
    for (const g of (proj.groups || [])) { if (g && g.id) existing[g.id] = g; }
    const out = [];
    for (const [bid, meta] of Object.entries(BUS_METADATA)) {
      const tgt = prof.bus_targets[bid];
      const prev = existing[bid] || {};
      out.push({
        ...prev,
        id: bid,
        name: prev.name || meta.name,
        col: prev.col || meta.col,
        vol: round3(tgt.vol),
        hpHz: tgt.hpHz,
        scDepth: round3(tgt.scDepth),
        mute: !!prev.mute,
        solo: !!prev.solo,
      });
    }
    for (const [bid, g] of Object.entries(existing)) {
      if (!BUS_METADATA[bid]) out.push(g);
    }
    proj.groups = out;
  }

  function autoWireSidechain(project, profileId) {
    const proj = deepClone(project);
    const prof = MIX_PROFILES[profileId] || MIX_PROFILES[guessProfile(proj)] || MIX_PROFILES.dark_scifi_dnb;
    const tracks = proj.tracks || [];
    const before = tracks.map(trackSnap);
    const triggers = [];
    const routing = [];
    for (const tr of tracks) {
      if (classifyTrackRole(tr) === 'kick') {
        tr.sidechainTrigger = true;
        setSc(tr, 0);
        triggers.push({ uid: tr.uid, name: tr.name, role: 'kick' });
      } else {
        tr.sidechainTrigger = false;
      }
    }
    const hasTrig = triggers.length > 0;
    const scale = hasTrig ? 1.0 : 0.45;
    for (const tr of tracks) {
      const role = classifyTrackRole(tr);
      if (role === 'kick') continue;
      let sc = (prof.roles[role] || prof.roles.fx).sc * scale;
      if (role === 'vocal') sc = hasTrig ? clamp(sc, 0.15, 0.28) : 0.10;
      setSc(tr, sc);
      if (sc > 0.02) routing.push({ uid: tr.uid, name: tr.name, role, sidechainDepth: round3(sc) });
    }
    for (const g of (proj.groups || [])) {
      if (g && prof.bus_targets[g.id]) g.scDepth = round3(prof.bus_targets[g.id].scDepth * scale);
    }
    for (const fg of (proj.fx_groups || [])) {
      if (fg && fg.band === 'low') {
        for (const fx of (fg.fx || [])) {
          if (fx && fx.kind === 'sidechain') {
            fx.enabled = true;
            fx.p1 = round3(prof.low_sc_depth * scale);
            fx.p2 = prof.sc_release_ms;
          }
        }
      }
    }
    return { ok: true, profile: prof.id, triggers, routing, diff: computeTrackDiffs(before, tracks), project: proj, summary: `Wired ${triggers.length} trigger(s) -> ${routing.length} ducked tracks.` };
  }

  function autoGainStage(project, targetDb = -6.0) {
    const proj = deepClone(project);
    const tgt = clamp(+targetDb || -6.0, -12.0, -3.0);
    const tracks = proj.tracks || [];
    const before = tracks.map(trackSnap);
    const beforeHr = estimateHeadroom(proj);
    for (const g of (proj.groups || [])) { if (g && g.vol != null) g.vol = round3(clamp(+g.vol, 0.55, 1.0)); }
    let scaleTotal = 1.0;
    for (let iter = 0; iter < 5; iter++) {
      const cur = estimateHeadroom(proj);
      if (!cur.active_tracks) break;
      const diffDb = tgt - cur.headroom_db;
      if (Math.abs(diffDb) < 0.25) break;
      const factor = clamp(dbToLin(diffDb), 0.55, 1.45);
      scaleTotal *= factor;
      for (const tr of tracks) {
        if (tr.mute) continue;
        const role = classifyTrackRole(tr);
        const lo = role === 'vocal' ? 0.90 : ((role === 'kick' || role === 'sub' || role === 'reese') ? 0.72 : 0.32);
        tr.vol = round3(clamp(getVol(tr) * factor, lo, 1.0));
      }
    }
    let afterHr = estimateHeadroom(proj);
    if (afterHr.active_tracks > 0 && Math.abs(afterHr.headroom_db - tgt) > 0.6) {
      proj.spatial = proj.spatial || {};
      const curMv = +(proj.spatial.masterVol ?? 0.92);
      const newMv = round3(clamp(curMv * dbToLin(tgt - afterHr.headroom_db), 0.72, 0.95));
      proj.spatial.masterVol = newMv;
      for (const fg of (proj.fx_groups || [])) {
        for (const fx of (fg?.fx || [])) { if (fx && fx.kind === 'master') fx.p3 = newMv; }
      }
      afterHr = estimateHeadroom(proj);
    }
    return {
      ok: true, active_tracks: afterHr.active_tracks, target_headroom_db: tgt,
      before_headroom_db: beforeHr.headroom_db, after_headroom_db: afterHr.headroom_db,
      scale_factor: round3(scaleTotal), diff: computeTrackDiffs(before, tracks), project: proj,
      summary: `Gain-staged ${afterHr.active_tracks} tracks: ${beforeHr.headroom_db.toFixed(1)} -> ${afterHr.headroom_db.toFixed(1)} dBFS.`,
    };
  }

  function autoStagePan(project, profileId) {
    const proj = deepClone(project);
    const prof = MIX_PROFILES[profileId] || MIX_PROFILES[guessProfile(proj)] || MIX_PROFILES.dark_scifi_dnb;
    const tracks = proj.tracks || [];
    const before = tracks.map(trackSnap);
    const centerRoles = new Set(['kick', 'sub', 'reese', 'snare']);
    const groups = { strings: [], piano: [], arp: [], pad: [], hats: [], vocoder: [], fx: [], backing_vocal: [] };
    let vocalSeen = 0;

    for (const tr of tracks) {
      const role = classifyTrackRole(tr);
      const cfg = prof.roles[role] || prof.roles.fx;
      if (centerRoles.has(role)) {
        setStage(tr, 0.50, cfg.sy);
      } else if (role === 'vocal') {
        if (vocalSeen === 0) setStage(tr, 0.50, Math.max(0.78, cfg.sy));
        else groups.backing_vocal.push(tr);
        vocalSeen++;
      } else {
        (groups[role] || groups.fx).push(tr);
      }
    }

    const patterns = {
      strings:       [[-0.24, 0.54], [0.22, 0.52], [-0.16, 0.36], [0.16, 0.38], [-0.34, 0.44], [0.34, 0.44]],
      piano:         [[-0.14, 0.64], [0.14, 0.62], [-0.26, 0.58], [0.26, 0.58]],
      arp:           [[0.20, 0.58], [-0.20, 0.56], [0.30, 0.52], [-0.30, 0.52]],
      pad:           [[0.22, 0.32], [-0.22, 0.30], [0.32, 0.26], [-0.32, 0.26]],
      hats:          [[0.16, 0.78], [-0.16, 0.76], [0.24, 0.74]],
      vocoder:       [[0.12, 0.54], [-0.12, 0.54], [0.22, 0.48]],
      backing_vocal: [[-0.14, 0.68], [0.14, 0.68], [-0.24, 0.62], [0.24, 0.62]],
      fx:            [[-0.30, 0.36], [0.30, 0.36], [-0.22, 0.28], [0.22, 0.28]],
    };

    let skew = 0;
    for (const [cat, items] of Object.entries(groups)) {
      const pat = patterns[cat] || [[-0.20, 0.50], [0.20, 0.50]];
      items.forEach((tr, i) => {
        let [dx, sy] = pat[i % pat.length];
        if (items.length === 1 && skew !== 0 && ((skew > 0 && dx > 0) || (skew < 0 && dx < 0))) dx = -dx;
        setStage(tr, 0.50 + dx, sy);
        skew += dx * getVol(tr);
      });
    }
    return { ok: true, profile: prof.id, diff: computeTrackDiffs(before, tracks), project: proj, summary: `Orchestrated balanced stereo stage for ${tracks.length} tracks.` };
  }

  function carveVocalPocket(project, profileId, force = false) {
    const proj = deepClone(project);
    const prof = MIX_PROFILES[profileId] || MIX_PROFILES[guessProfile(proj)] || MIX_PROFILES.dark_scifi_dnb;
    const tracks = proj.tracks || [];
    const before = tracks.map(trackSnap);
    const midComp = new Set(['strings', 'piano', 'pad', 'arp', 'vocoder']);
    const carveGain = dbToLin(-1.5);
    const vocals = [];
    const carved = [];
    let vIdx = 0;

    for (const tr of tracks) {
      if (classifyTrackRole(tr) === 'vocal') {
        tr.vol = round3(clamp(Math.max(getVol(tr), 0.94), 0.92, 1.0));
        const curHp = getHp(tr);
        setHp(tr, (curHp >= 180 && curHp <= 240) ? curHp : 210);
        const curSc = getSc(tr);
        setSc(tr, (curSc >= 0.15 && curSc <= 0.28) ? curSc : 0.20);
        tr.groupId = 'bus_vocal';
        if (vIdx === 0) setStage(tr, 0.50, Math.max(0.80, getSy(tr)));
        else setStage(tr, vIdx % 2 === 1 ? 0.40 : 0.60, 0.68);
        vIdx++;
        vocals.push({ uid: tr.uid, name: tr.name, vol: tr.vol });
      }
    }
    if (vocals.length || force) {
      let toggle = -1;
      for (const tr of tracks) {
        const role = classifyTrackRole(tr);
        if (midComp.has(role) && !tr.mute) {
          tr.vol = round3(clamp(getVol(tr) * carveGain, 0.35, 0.84));
          const minHp = role === 'piano' ? 160 : 180;
          if (getHp(tr) < minHp) setHp(tr, minHp);
          const sx = getSx(tr);
          if (Math.abs(sx - 0.50) < 0.14) {
            const dir = sx < 0.50 ? -1 : (sx > 0.50 ? 1 : toggle);
            toggle *= -1;
            setStage(tr, 0.50 + dir * 0.18, Math.min(0.62, getSy(tr)));
          }
          carved.push({ uid: tr.uid, name: tr.name, role });
        }
      }
    }
    for (const g of (proj.groups || [])) {
      if (g && g.id === 'bus_vocal') {
        g.vol = round3(Math.max(+(g.vol ?? 0.96), 0.96));
        g.hpHz = Math.round(clamp(+(g.hpHz ?? 200), 180, 240));
        g.scDepth = round3(clamp(+(g.scDepth ?? 0.20), 0.15, 0.28));
      }
    }
    return { ok: true, profile: prof.id, vocal_tracks: vocals, carved_tracks: carved, diff: computeTrackDiffs(before, tracks), project: proj, summary: `Carved vocal pocket: ${vocals.length} vocal(s) forward, ${carved.length} mid track(s) -1.5 dB.` };
  }

  function aiMasterChain(project, profileId) {
    const proj = deepClone(project);
    const recommended = guessProfile(proj);
    const prof = MIX_PROFILES[profileId] || MIX_PROFILES[recommended] || MIX_PROFILES.dark_scifi_dnb;
    const tape = round3(clamp(prof.tape_drive, 0, 0.10));
    const ceil = Math.round(clamp(prof.limiter_ceiling_db, -3.0, -1.0) * 100) / 100;
    const [eqLo, eqMid, eqHi] = prof.mid_eq;
    proj.fx_groups = [
      {
        id: 'grp_sub_low', name: `Low Band (<250Hz) — Tight Mono Sub & Sidechain (${prof.name})`,
        enabled: true, mute: false, solo: false, gain: 0.92, pan: 0, band: 'low',
        fx: [
          { id: 'fx_sc_low', kind: 'sidechain', enabled: true, p1: round3(prof.low_sc_depth), p2: prof.sc_release_ms, p3: 1.0, mix: 1.0 },
          { id: 'fx_cmp_low', kind: 'comp', enabled: true, p1: -14, p2: 3.2, p3: 1.02, mix: 1.0 },
        ],
      },
      {
        id: 'grp_mid_clean', name: 'Mid Band (250–3.2kHz) — Pristine Clarity Hall & EQ (Zero Harsh Dist)',
        enabled: true, mute: false, solo: false, gain: 0.86, pan: 0, band: 'mid',
        fx: [
          { id: 'fx_hall_mid', kind: 'hall', enabled: true, p1: round3(prof.hall_wet), p2: prof.hall_tone, p3: prof.hall_pre_ms, mix: 1.0, ir: prof.hall_ir },
          { id: 'fx_eq_mid', kind: 'eq3', enabled: true, p1: eqLo, p2: eqMid, p3: eqHi, mix: 1.0 },
        ],
      },
      {
        id: 'grp_high_air', name: `High Air (>3.2kHz) — Silk Tape (${tape.toFixed(2)}) & ${ceil.toFixed(1)} dBFS Limiter`,
        enabled: true, mute: false, solo: false, gain: 0.84, pan: 0, band: 'high',
        fx: [
          { id: 'fx_spat_hi', kind: 'spatial', enabled: true, p1: round3(prof.stereo_width), p2: round3(prof.stage_depth), p3: 0.28, mix: 1.0 },
          { id: 'fx_shim_hi', kind: 'shimmer', enabled: prof.shimmer_mix > 0.02, p1: 5800, p2: 0.45, p3: 0, mix: round3(prof.shimmer_mix) },
          { id: 'fx_mast_hi', kind: 'master', enabled: true, p1: tape, p2: ceil, p3: 0.90, mix: 1.0 },
        ],
      },
    ];
    proj.spatial = {
      ...(proj.spatial || {}),
      ir: prof.hall_ir, revWet: round3(prof.hall_wet), preDelayMs: prof.hall_pre_ms,
      hallTone: prof.hall_tone, stageDepth: round3(prof.stage_depth),
      stereoWidth: round3(prof.stereo_width), tapeDrive: tape, masterVol: 0.90,
    };
    return { ok: true, profile: prof.id, recommended_profile: recommended, fx_groups: proj.fx_groups, spatial: proj.spatial, project: proj, summary: `Applied clean 3-band '${prof.name}' master chain (zero mid dist, tape ${tape.toFixed(2)}, limiter ${ceil.toFixed(1)} dBFS).` };
  }

  function aiMixTrack(track, roleOverride, profileId = 'dark_scifi_dnb') {
    const tr = deepClone(track);
    const prof = MIX_PROFILES[profileId] || MIX_PROFILES.dark_scifi_dnb;
    const before = trackSnap(tr);
    const role = (roleOverride && prof.roles[roleOverride]) ? roleOverride : classifyTrackRole(tr);
    const cfg = prof.roles[role] || prof.roles.fx;
    tr.vol = round3(cfg.vol);
    setHp(tr, cfg.hpHz);
    tr.lowpassHz = cfg.lpHz;
    setSc(tr, cfg.sc);
    tr.sidechainTrigger = role === 'kick';
    setStage(tr, cfg.sx, cfg.sy);
    tr.groupId = ROLE_TO_BUS[role] || 'bus_synth';
    const after = trackSnap(tr);
    return { ok: true, role, profile: prof.id, track: tr, before, after, diff: computeTrackDiffs([before], [tr])[0]?.changes || {} };
  }

  function aiMixProject(project, profileId = 'dark_scifi_dnb') {
    let proj = deepClone(project);
    const prof = MIX_PROFILES[profileId] || MIX_PROFILES[guessProfile(proj)] || MIX_PROFILES.dark_scifi_dnb;
    const beforeReport = analyzeMix(proj);
    const beforeSnaps = (proj.tracks || []).map(trackSnap);

    ensureGroups(proj, prof);
    for (const tr of (proj.tracks || [])) {
      const role = classifyTrackRole(tr);
      const cfg = prof.roles[role] || prof.roles.fx;
      tr.vol = round3(cfg.vol);
      setHp(tr, cfg.hpHz);
      tr.lowpassHz = cfg.lpHz;
      tr.groupId = ROLE_TO_BUS[role] || 'bus_synth';
    }
    proj = autoStagePan(proj, prof.id).project;
    proj = autoWireSidechain(proj, prof.id).project;
    proj = carveVocalPocket(proj, prof.id).project;
    proj = aiMasterChain(proj, prof.id).project;
    proj = autoGainStage(proj, prof.target_headroom_db).project;

    const afterReport = analyzeMix(proj);
    const safety = verifyMixSafety(proj);
    const diff = computeTrackDiffs(beforeSnaps, proj.tracks || []);
    const delta = afterReport.scores.overall - beforeReport.scores.overall;
    return {
      ok: true, profile: prof.id,
      profile_meta: { id: prof.id, name: prof.name, icon: prof.icon, description: prof.description },
      project: proj, diff, tracks_changed: diff.length,
      before_score: beforeReport.scores, after_score: afterReport.scores, score_delta: delta,
      before_issues: beforeReport.issue_count, after_issues: afterReport.issue_count,
      safety,
      summary: `AI Auto-Mix (${prof.name}): ${beforeReport.scores.overall} -> ${afterReport.scores.overall}/100 (${delta >= 0 ? '+' : ''}${delta}), ${diff.length} tracks refined.`,
    };
  }

  function aiMixCommand(project, rawCmd) {
    let proj = deepClone(project);
    const cmd = String(rawCmd || '').trim().toLowerCase();
    if (!cmd) return { ok: false, error: 'Empty command' };
    const beforeReport = analyzeMix(proj);
    const beforeSnaps = (proj.tracks || []).map(trackSnap);
    const matched = [];
    const actions = [];

    const ensureFx = () => {
      if (!Array.isArray(proj.fx_groups) || !proj.fx_groups.length) {
        const m = aiMasterChain(proj);
        proj.fx_groups = m.fx_groups;
        proj.spatial = m.spatial;
      }
      return proj.fx_groups;
    };

    const aliases = {
      dark_scifi_dnb: /dark sci-?fi|scifi dnb|dark_scifi_dnb/,
      cinematic_orchestra: /cinematic|orchestral mix|film score|cinematic_orchestra/,
      neurofunk_club: /neurofunk|club mix|club bass|neurofunk_club/,
      vocal_pop_edm: /vocal pop|pop edm|radio mix|vocal_pop_edm/,
      ambient_cyberpunk: /ambient|cyberpunk|blade runner|ambient_cyberpunk/,
      mastering_transparent: /transparent|reference master|mastering_transparent/,
    };
    for (const [pid, rx] of Object.entries(aliases)) {
      if (rx.test(cmd)) {
        matched.push(`apply_profile:${pid}`);
        proj = aiMixProject(proj, pid).project;
        actions.push(`Applied '${MIX_PROFILES[pid].name}' AI profile`);
        break;
      }
    }
    if (!matched.length && /auto ?mix|fix everything|mix this|full mix/.test(cmd)) {
      matched.push('auto_mix');
      proj = aiMixProject(proj, guessProfile(proj)).project;
      actions.push('Executed full One-Click AI Auto-Mix');
    }
    if (/dark|bass focus|focus on the bass|heavier bass|more bass|more sub|more reese/.test(cmd)) {
      matched.push('dark_bass_focus');
      for (const tr of (proj.tracks || [])) {
        const role = classifyTrackRole(tr);
        if (role === 'sub' || role === 'reese') {
          tr.vol = round3(clamp(getVol(tr) * 1.12, 0.78, 1.0));
          setStage(tr, 0.50, Math.max(0.88, getSy(tr)));
          if (tr.cutoff != null) tr.cutoff = Math.round(clamp(tr.cutoff * 0.88, 280, 3200));
        } else if (role === 'pad' || role === 'strings' || role === 'arp') {
          tr.vol = round3(clamp(getVol(tr) * 0.88, 0.36, 0.82));
          setHp(tr, Math.max(getHp(tr), 220));
          tr.lowpassHz = Math.min(+(tr.lowpassHz || 14000), 9800);
        }
      }
      for (const fg of ensureFx()) {
        if (fg.band === 'low') fg.gain = round3(clamp((fg.gain ?? 0.92) + 0.05, 0.75, 1.0));
        if (fg.band === 'high') fg.gain = round3(clamp((fg.gain ?? 0.84) - 0.06, 0.65, 0.95));
        if (fg.band === 'mid') (fg.fx || []).forEach((fx) => { if (fx.kind === 'hall') fx.p2 = Math.min(+(fx.p2 || 10000), 8600); });
      }
      proj.spatial = { ...(proj.spatial || {}), hallTone: Math.min(+(proj.spatial?.hallTone || 10000), 8600) };
      actions.push('Boosted mono Sub/Reese focus (+12%), high-passed mids >=220Hz & darkened high air');
    }
    if (/vocal|voice|vox|singing|lyrics|choir/.test(cmd)) {
      if (/quieter|less vocal|lower vocal|softer vocal/.test(cmd)) {
        matched.push('softer_vocals');
        for (const tr of (proj.tracks || [])) {
          if (classifyTrackRole(tr) === 'vocal' || classifyTrackRole(tr) === 'vocoder') tr.vol = round3(clamp(getVol(tr) * 0.85, 0.45, 0.95));
        }
        actions.push('Pulled vocals back by -1.4 dB');
      } else {
        matched.push('louder_vocals');
        proj = carveVocalPocket(proj, null, true).project;
        for (const tr of (proj.tracks || [])) {
          if (classifyTrackRole(tr) === 'vocal') tr.vol = round3(clamp(Math.max(getVol(tr) * 1.06, 0.95), 0.92, 1.0));
        }
        actions.push('Carved vocal pocket (>=0.95 vol, HP 180-240Hz, low SC) & ducked competing mids -1.5 dB');
      }
    }
    if (/kick|dnb|punch|tighter drum/.test(cmd)) {
      matched.push('tighter_dnb_kick');
      for (const tr of (proj.tracks || [])) {
        const role = classifyTrackRole(tr);
        if (role === 'kick') {
          tr.vol = round3(clamp(Math.max(getVol(tr) * 1.08, 0.96), 0.88, 1.0));
          tr.release = round3(Math.min(+(tr.release || 0.34), 0.24));
          setHp(tr, 28); tr.sidechainTrigger = true; setSc(tr, 0); setStage(tr, 0.50, 0.96);
        } else if (role === 'sub' || role === 'reese') {
          setSc(tr, Math.max(getSc(tr), 0.86));
        }
      }
      for (const fg of ensureFx()) {
        if (fg.band === 'low') (fg.fx || []).forEach((fx) => { if (fx.kind === 'sidechain') { fx.p1 = round3(Math.max(+(fx.p1 || 0.82), 0.86)); fx.p2 = 145; } });
      }
      actions.push('Tightened DnB kick (0.24s rel, HP 28Hz) & snapped low-band sidechain release to 145ms');
    }
    if (/wider|wide|stereo|spacious|bigger stage/.test(cmd)) {
      matched.push('wider_stereo');
      const orchOnly = /orchestra|string/.test(cmd);
      let flip = 1;
      for (const tr of (proj.tracks || [])) {
        const role = classifyTrackRole(tr);
        if (['kick', 'sub', 'reese', 'snare', 'vocal'].includes(role)) continue;
        if (orchOnly && !['strings', 'piano', 'pad'].includes(role)) continue;
        let dx = getSx(tr) - 0.50;
        if (Math.abs(dx) < 0.08) { dx = 0.24 * flip; flip *= -1; }
        else dx = clamp(dx * 1.38, -0.40, 0.40);
        setStage(tr, 0.50 + dx, getSy(tr));
      }
      for (const fg of ensureFx()) {
        if (fg.band === 'high') (fg.fx || []).forEach((fx) => { if (fx.kind === 'spatial') fx.p1 = round3(clamp(+(fx.p1 || 1.35) + 0.16, 1.15, 1.62)); });
      }
      proj.spatial = { ...(proj.spatial || {}), stereoWidth: round3(clamp(+(proj.spatial?.stereoWidth || 1.35) + 0.16, 1.15, 1.62)) };
      actions.push('Widened stereo stage placement & high-air width while locking low-end mono');
    }
    if (/less reverb|drier|\bdry\b|less hall|less wet/.test(cmd)) {
      matched.push('less_reverb');
      for (const fg of ensureFx()) {
        (fg.fx || []).forEach((fx) => {
          if (fx.kind === 'hall') fx.p1 = round3(clamp(+(fx.p1 || 0.36) * 0.58, 0.08, 0.30));
          if (fx.kind === 'shimmer') fx.mix = round3(clamp(+(fx.mix || 0.24) * 0.50, 0, 0.16));
        });
      }
      proj.spatial = { ...(proj.spatial || {}), revWet: round3(clamp(+(proj.spatial?.revWet || 0.36) * 0.58, 0.08, 0.30)) };
      actions.push('Reduced Concert Hall wet by ~42% & trimmed shimmer');
    } else if (/more reverb|bigger hall|lush|cathedral|more space/.test(cmd)) {
      matched.push('more_reverb');
      for (const fg of ensureFx()) {
        (fg.fx || []).forEach((fx) => {
          if (fx.kind === 'hall') fx.p1 = round3(clamp(+(fx.p1 || 0.34) + 0.14, 0.25, 0.54));
          if (fx.kind === 'shimmer') { fx.enabled = true; fx.mix = round3(clamp(+(fx.mix || 0.20) + 0.10, 0.12, 0.38)); }
        });
      }
      proj.spatial = { ...(proj.spatial || {}), revWet: round3(clamp(+(proj.spatial?.revWet || 0.34) + 0.14, 0.25, 0.54)) };
      actions.push('Increased Concert Hall reverb & shimmer tail (capped <=54%)');
    }
    if (/fix distortion|distortion|harsh|clip|clean|\bmud\b|crackl/.test(cmd)) {
      matched.push('fix_distortion');
      let removed = 0;
      for (const fg of ensureFx()) {
        if (fg.band === 'mid' || fg.band === 'full' || !fg.band) {
          const prevLen = (fg.fx || []).length;
          fg.fx = (fg.fx || []).filter((fx) => fx && fx.kind !== 'dist');
          removed += prevLen - fg.fx.length;
        }
        (fg.fx || []).forEach((fx) => {
          if (fx.kind === 'master') { fx.p1 = round3(Math.min(+(fx.p1 ?? 0.08), 0.08)); fx.p2 = Math.min(+(fx.p2 ?? -1.4), -1.4); }
        });
      }
      proj.spatial = { ...(proj.spatial || {}), tapeDrive: round3(Math.min(+(proj.spatial?.tapeDrive ?? 0.08), 0.08)) };
      for (const tr of (proj.tracks || [])) {
        const role = classifyTrackRole(tr);
        if (!['sub', 'kick', 'reese'].includes(role) && getHp(tr) < 130) setHp(tr, role === 'piano' ? 140 : 180);
      }
      proj = autoGainStage(proj, -6.0).project;
      actions.push(`Removed ${removed} mid-band dist module(s), clamped tape <=0.08, limiter -1.4 dBFS, gain-staged to -6 dBFS`);
    }
    if (/sidechain|pump|duck/.test(cmd)) {
      if (/less sidechain|less pump|gentle sidechain|no sidechain/.test(cmd)) {
        matched.push('less_sidechain');
        for (const tr of (proj.tracks || [])) setSc(tr, getSc(tr) * 0.55);
        actions.push('Reduced sidechain ducking by 45%');
      } else {
        matched.push('more_sidechain_pump');
        for (const tr of (proj.tracks || [])) {
          const role = classifyTrackRole(tr);
          if (role === 'kick') { tr.sidechainTrigger = true; setSc(tr, 0); }
          else if (role === 'vocal') setSc(tr, clamp(getSc(tr) + 0.05, 0.18, 0.28));
          else if (['reese', 'sub', 'pad', 'strings', 'arp', 'vocoder'].includes(role)) setSc(tr, clamp(Math.max(getSc(tr) + 0.16, 0.68), 0.50, 0.92));
        }
        for (const fg of ensureFx()) {
          if (fg.band === 'low') (fg.fx || []).forEach((fx) => { if (fx.kind === 'sidechain') { fx.enabled = true; fx.p1 = round3(clamp(+(fx.p1 || 0.80) + 0.10, 0.75, 0.94)); } });
        }
        actions.push('Boosted sidechain pump across Reese, Pads, Strings & Synths while protecting Vocals');
      }
    }
    if (/bright|more air|crisp|sparkle|presence/.test(cmd)) {
      matched.push('brighter_air');
      for (const fg of ensureFx()) {
        if (fg.band === 'mid') (fg.fx || []).forEach((fx) => { if (fx.kind === 'eq3') fx.p3 = round3(clamp(+(fx.p3 || 1.5) + 1.2, -2, 4.5)); });
        if (fg.band === 'high') fg.gain = round3(clamp(+(fg.gain || 0.84) + 0.06, 0.70, 0.98));
      }
      proj.spatial = { ...(proj.spatial || {}), hallTone: Math.round(clamp(+(proj.spatial?.hallTone || 10500) + 1800, 6000, 14500)) };
      actions.push('Added +1.2 dB air shelf & brighter hall tone');
    }
    if (/mono bass|center bass|tighter low|clean low/.test(cmd)) {
      matched.push('mono_bass');
      for (const tr of (proj.tracks || [])) {
        const role = classifyTrackRole(tr);
        if (['sub', 'kick', 'reese'].includes(role)) setStage(tr, 0.50, getSy(tr));
        else if (getHp(tr) < 160) setHp(tr, 180);
      }
      actions.push('Locked Sub/Kick/Reese dead-center mono & high-passed non-bass >=180Hz');
    }
    if (!matched.length) {
      matched.push('smart_balance_fallback');
      const r = aiMixProject(proj, guessProfile(proj));
      proj = r.project;
      actions.push(`Applied smart AI Auto-Mix (${r.profile}) for '${rawCmd}'`);
    }

    const afterReport = analyzeMix(proj);
    const diff = computeTrackDiffs(beforeSnaps, proj.tracks || []);
    return {
      ok: true, command: rawCmd, matched_intents: matched, actions_taken: actions,
      diff, before_score: beforeReport.scores, after_score: afterReport.scores,
      score_delta: afterReport.scores.overall - beforeReport.scores.overall,
      project: proj,
      summary: `Executed '${rawCmd}': score ${beforeReport.scores.overall} -> ${afterReport.scores.overall}/100.`,
    };
  }

  function computeStemTargets(project, profileId) {
    const prof = MIX_PROFILES[profileId] || MIX_PROFILES[guessProfile(project)] || MIX_PROFILES.dark_scifi_dnb;
    const tracks = (project?.tracks || []).filter((t) => t && !t.mute);
    const groupsById = {};
    for (const g of (project?.groups || [])) { if (g && g.id) groupsById[g.id] = g; }
    const busTracks = { bus_bass: [], bus_drums: [], bus_vocal: [], bus_orch: [], bus_synth: [] };
    for (const tr of tracks) {
      const role = classifyTrackRole(tr);
      const bid = busTracks[tr.groupId] ? tr.groupId : (ROLE_TO_BUS[role] || 'bus_synth');
      busTracks[bid].push({ uid: tr.uid, name: tr.name, role, vol: round3(getVol(tr)) });
    }
    const stems = {};
    for (const [bid, meta] of Object.entries(BUS_METADATA)) {
      const tgt = prof.bus_targets[bid];
      const curG = groupsById[bid];
      const curVol = curG && curG.vol != null ? round3(+curG.vol) : 1.0;
      const mapped = busTracks[bid];
      const rms = mapped.length ? Math.sqrt(mapped.reduce((s, t) => s + t.vol * t.vol, 0)) * curVol : 0;
      const estLufs = mapped.length ? Math.round((-16 + linToDb(rms, -30)) * 10) / 10 : null;
      stems[bid] = {
        bus_id: bid, name: meta.name, color: meta.col,
        target_lufs: tgt.lufs, target_peak_db: tgt.peak_db, target_vol: tgt.vol,
        target_hpHz: tgt.hpHz, target_scDepth: tgt.scDepth, target_width: tgt.width,
        current_bus_vol: curVol, estimated_lufs: estLufs,
        recommended_trim_db: estLufs != null ? Math.round((tgt.lufs - estLufs) * 10) / 10 : 0,
        track_count: mapped.length, tracks: mapped,
      };
    }
    return {
      ok: true, composition_id: project?.id || 'active', profile: prof.id,
      master_target: {
        integrated_lufs: prof.master_lufs_target, true_peak_db: prof.limiter_ceiling_db,
        headroom_target_db: prof.target_headroom_db,
        crest_target_db: Math.round(Math.abs(prof.master_lufs_target - prof.limiter_ceiling_db) * 10) / 10,
      },
      stems,
    };
  }

  function verifyMixSafety(project) {
    const diag = analyzeMix(project);
    const m = diag.metrics;
    const active = diag.tracks_classified.filter((t) => !t.muted);
    const c1 = !m.mid_band_dist_detected;
    const c2 = m.limiter_ceiling_db != null && m.limiter_ceiling_db <= -1.0 && m.limiter_ceiling_db >= -6.0 && m.tape_drive <= 0.14;
    const offSub = active.filter((t) => ['sub', 'kick', 'reese'].includes(t.role) && (Math.abs(t.sx - 0.5) > 0.06 || Math.abs(t.pan) > 0.12));
    const c3 = offSub.length === 0;
    const c4 = m.active_tracks === 0 || (m.headroom_db >= -16.0 && m.headroom_db <= -2.5);
    const c5 = m.unfiltered_non_bass_count <= 1;
    const checks = [
      { id: 'no_mid_band_distortion', name: 'Zero Mid-Band Distortion', passed: c1, severity: 'critical', detail: c1 ? 'Clean mid-band chain.' : 'Enabled mid-band dist detected!' },
      { id: 'valid_limiter_ceiling', name: 'Limiter <= -1.0 dBFS & Silk Tape', passed: c2, severity: 'critical', detail: `Limiter ${m.limiter_ceiling_db ?? 'missing'} dBFS, tape ${m.tape_drive}.` },
      { id: 'sub_mono_safety', name: 'Sub / Kick / Reese Mono Safety', passed: c3, severity: 'critical', detail: c3 ? 'Low end centered.' : `Off-center: ${offSub.map((t) => t.name).join(', ')}` },
      { id: 'balanced_headroom', name: 'Balanced Summing Headroom', passed: c4, severity: 'critical', detail: `${m.headroom_db.toFixed(1)} dBFS (${m.active_tracks} active tracks).` },
      { id: 'sub_hpf_hygiene', name: 'Non-Bass Sub HPF Hygiene', passed: c5, severity: 'warning', detail: `${m.unfiltered_non_bass_count} unfiltered non-bass track(s).` },
    ];
    const failures = checks.filter((c) => !c.passed && c.severity === 'critical');
    const warnings = checks.filter((c) => !c.passed && c.severity !== 'critical');
    return {
      ok: true, passed: failures.length === 0, score: diag.scores.overall,
      checks, failures, warnings,
      summary: `Mix Safety Guard: ${failures.length === 0 ? 'PASS' : 'FAIL'} (${checks.length - failures.length - warnings.length}/${checks.length} clean).`,
    };
  }

  function exportMixReportJson(project, profileId) {
    const pid = profileId || guessProfile(project);
    const diag = analyzeMix(project);
    const stems = computeStemTargets(project, pid);
    const safety = verifyMixSafety(project);
    const report = {
      schema: MIX_AUDIT_SCHEMA,
      engine_version: ENGINE_VERSION,
      generated_at: new Date().toISOString(),
      composition: { id: project?.id || 'active', name: project?.name || 'Untitled', bpm: project?.bpm || 120, bars: project?.bars || 8 },
      profile_evaluated: pid,
      scores: diag.scores,
      metrics: diag.metrics,
      safety: { passed: safety.passed, failure_count: safety.failures.length, warning_count: safety.warnings.length, checks: safety.checks },
      issues: diag.issues,
      recommendations: diag.recommendations,
      stem_targets: stems.stems,
      master_target: stems.master_target,
      tracks: diag.tracks_classified,
    };
    return { ok: true, schema: MIX_AUDIT_SCHEMA, report, json_text: JSON.stringify(report, null, 2) };
  }

  // ==================== .CELL/ RPC BRIDGE (FEATURES 55–57 + REMOTE OPS) ====================
  async function callCellOp(opName, payload = {}) {
    if (typeof fetch !== 'function') return { ok: false, offline: true, error: 'fetch unavailable' };
    try {
      const resp = await fetch(`/ops/${encodeURIComponent(opName)}`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(payload),
      });
      if (!resp.ok) return { ok: false, status: resp.status, error: `HTTP ${resp.status}` };
      return await resp.json();
    } catch (err) {
      return { ok: false, offline: true, error: String(err && err.message ? err.message : err) };
    }
  }

  const saveVersion = (project, label) => callCellOp('save_version', { composition_id: project?.id || 'active', project, label });
  const listVersions = (compositionId = 'active') => callCellOp('list_versions', { composition_id: compositionId });
  const restoreVersion = (compositionId = 'active', versionId = '') => callCellOp('restore_version', { composition_id: compositionId, version_id: versionId });
  const pruneVersions = (compositionId = 'active', keep = 25) => callCellOp('prune_versions', { composition_id: compositionId, keep });
  const listAudioSamples = (opts = {}) => callCellOp('list_audio_samples', opts);

  async function uploadAudioSample(fileOrPayload) {
    if (typeof File !== 'undefined' && fileOrPayload instanceof File) {
      const buf = await fileOrPayload.arrayBuffer();
      const bytes = new Uint8Array(buf);
      let bin = '';
      for (let i = 0; i < bytes.length; i += 0x8000) {
        bin += String.fromCharCode.apply(null, bytes.subarray(i, i + 0x8000));
      }
      return callCellOp('upload_audio_sample', {
        filename: fileOrPayload.name,
        name: fileOrPayload.name.replace(/\.[^.]+$/, ''),
        mime_type: fileOrPayload.type || '',
        data_b64: btoa(bin),
      });
    }
    return callCellOp('upload_audio_sample', fileOrPayload || {});
  }

  // ==================== FEATURE 52 & 53: INTERACTIVE AI MIXING CONSOLE DRAWER ====================
  const STYLE_ID = 'aether-ai-mixer-styles';
  const MODAL_ID = 'aether-ai-mixer-overlay';

  function injectStyles() {
    if (typeof document === 'undefined' || document.getElementById(STYLE_ID)) return;
    const style = document.createElement('style');
    style.id = STYLE_ID;
    style.textContent = `
      #${MODAL_ID} {
        position: fixed; inset: 0; z-index: 99990;
        background: rgba(5, 8, 15, 0.72); backdrop-filter: blur(8px);
        display: flex; justify-content: flex-end; font-family: Inter, -apple-system, BlinkMacSystemFont, sans-serif;
        color: #e2e8f0;
      }
      .aam-drawer {
        width: min(860px, 96vw); height: 100vh; background: linear-gradient(180deg, #0b101b 0%, #090d16 100%);
        border-left: 1px solid rgba(56, 189, 248, 0.28); box-shadow: -18px 0 60px rgba(0, 0, 0, 0.65);
        display: flex; flex-direction: column; overflow: hidden;
      }
      .aam-header {
        display: flex; align-items: center; justify-content: space-between; gap: 12px;
        padding: 16px 20px; border-bottom: 1px solid rgba(148, 163, 184, 0.16);
        background: rgba(15, 23, 42, 0.85);
      }
      .aam-title { font-size: 16px; font-weight: 700; letter-spacing: 0.2px; display: flex; align-items: center; gap: 8px; }
      .aam-badge { font-size: 11px; padding: 2px 8px; border-radius: 999px; font-weight: 600; background: rgba(16, 185, 129, 0.16); color: #34d399; border: 1px solid rgba(16, 185, 129, 0.35); }
      .aam-badge.fail { background: rgba(244, 63, 94, 0.18); color: #fb7185; border-color: rgba(244, 63, 94, 0.4); }
      .aam-tabs { display: flex; gap: 6px; padding: 10px 20px 0; border-bottom: 1px solid rgba(148, 163, 184, 0.14); background: rgba(10, 15, 26, 0.8); }
      .aam-tab {
        padding: 8px 13px; border: none; background: transparent; color: #94a3b8; font-size: 12px; font-weight: 600;
        cursor: pointer; border-bottom: 2px solid transparent; transition: all 0.15s;
      }
      .aam-tab.active { color: #38bdf8; border-bottom-color: #38bdf8; }
      .aam-body { flex: 1; overflow-y: auto; padding: 18px 20px 28px; display: flex; flex-direction: column; gap: 16px; }
      .aam-card {
        background: rgba(17, 24, 39, 0.72); border: 1px solid rgba(148, 163, 184, 0.16);
        border-radius: 12px; padding: 14px 16px;
      }
      .aam-card h3 { margin: 0 0 10px; font-size: 12px; text-transform: uppercase; letter-spacing: 0.8px; color: #94a3b8; display: flex; justify-content: space-between; align-items: center; }
      .aam-score-row { display: grid; grid-template-columns: 124px 1fr; gap: 16px; align-items: center; }
      .aam-gauge-wrap { position: relative; width: 116px; height: 116px; display: flex; align-items: center; justify-content: center; }
      .aam-gauge-text { position: absolute; text-align: center; }
      .aam-gauge-num { font-size: 28px; font-weight: 800; line-height: 1; }
      .aam-gauge-grade { font-size: 11px; color: #94a3b8; margin-top: 3px; }
      .aam-bars { display: flex; flex-direction: column; gap: 7px; }
      .aam-bar-row { display: grid; grid-template-columns: 112px 1fr 34px; gap: 10px; align-items: center; font-size: 12px; }
      .aam-bar-track { height: 7px; border-radius: 99px; background: rgba(148, 163, 184, 0.16); overflow: hidden; }
      .aam-bar-fill { height: 100%; border-radius: 99px; transition: width 0.25s ease; }
      .aam-profiles { display: grid; grid-template-columns: repeat(auto-fill, minmax(170px, 1fr)); gap: 8px; }
      .aam-btn {
        background: rgba(30, 41, 59, 0.85); color: #e2e8f0; border: 1px solid rgba(148, 163, 184, 0.22);
        border-radius: 8px; padding: 8px 11px; font-size: 12px; font-weight: 600; cursor: pointer;
        transition: all 0.15s; text-align: left; display: inline-flex; align-items: center; gap: 6px;
      }
      .aam-btn:hover { border-color: #38bdf8; background: rgba(56, 189, 248, 0.14); color: #fff; }
      .aam-btn.primary { background: linear-gradient(135deg, #059669, #0ea5e9); border-color: transparent; color: #fff; justify-content: center; }
      .aam-btn.primary:hover { filter: brightness(1.1); }
      .aam-btn.warn { background: rgba(245, 158, 11, 0.14); border-color: rgba(245, 158, 11, 0.38); color: #fcd34d; }
      .aam-btn.sm { padding: 4px 9px; font-size: 11px; }
      .aam-prompt-bar { display: flex; gap: 8px; }
      .aam-input {
        flex: 1; background: #070b13; border: 1px solid rgba(56, 189, 248, 0.3); border-radius: 8px;
        color: #f8fafc; padding: 9px 12px; font-size: 13px; outline: none;
      }
      .aam-input:focus { border-color: #38bdf8; box-shadow: 0 0 0 2px rgba(56, 189, 248, 0.18); }
      .aam-chips { display: flex; flex-wrap: wrap; gap: 6px; margin-top: 8px; }
      .aam-chip {
        font-size: 11px; padding: 4px 9px; border-radius: 999px; border: 1px solid rgba(148, 163, 184, 0.22);
        background: rgba(15, 23, 42, 0.9); color: #cbd5e1; cursor: pointer;
      }
      .aam-chip:hover { border-color: #c084fc; color: #f0abfc; }
      .aam-issue {
        display: flex; justify-content: space-between; align-items: center; gap: 10px;
        padding: 9px 11px; border-radius: 8px; margin-bottom: 6px;
        background: rgba(15, 23, 42, 0.85); border-left: 3px solid #f59e0b;
      }
      .aam-issue.critical { border-left-color: #f43f5e; background: rgba(244, 63, 94, 0.08); }
      .aam-issue.info { border-left-color: #38bdf8; }
      .aam-table { width: 100%; border-collapse: collapse; font-size: 11.5px; }
      .aam-table th, .aam-table td { padding: 6px 8px; border-bottom: 1px solid rgba(148, 163, 184, 0.12); text-align: left; }
      .aam-table th { color: #94a3b8; font-weight: 600; font-size: 11px; }
      .aam-delta-up { color: #34d399; font-weight: 600; }
      .aam-delta-dn { color: #fbbf24; font-weight: 600; }
      .aam-status { font-size: 12px; color: #38bdf8; padding: 6px 10px; border-radius: 7px; background: rgba(56, 189, 248, 0.1); border: 1px solid rgba(56, 189, 248, 0.22); }
      .aam-pre { background: #050810; border: 1px solid rgba(148, 163, 184, 0.18); border-radius: 8px; padding: 10px; font-size: 11px; max-height: 320px; overflow: auto; color: #a5f3fc; white-space: pre-wrap; }
    `;
    document.head.appendChild(style);
  }

  function openMixerConsole({ getProject, applyProject, engine = null, history = null } = {}) {
    if (typeof document === 'undefined') return null;
    injectStyles();
    const existing = document.getElementById(MODAL_ID);
    if (existing) existing.remove();

    const hist = history || global.AetherHistory || null;
    const undoStack = [];
    let activeTab = 'mix';
    let lastDiff = [];
    let lastStatus = 'Ready — run a 1-click genre mix, auto-fix an issue, or type a natural-language mix command.';
    let cachedVersions = null;
    let cachedSamples = null;

    const readProj = () => {
      const p = typeof getProject === 'function' ? getProject() : null;
      return p ? deepClone(p) : { id: 'active', name: 'Live Project', bpm: 124, tracks: [], groups: [], fx_groups: [], spatial: {} };
    };

    const commitMutation = (label, nextProj, diffList, statusMsg) => {
      const prevProj = readProj();
      undoStack.push({ label, snapshot: prevProj });
      if (undoStack.length > 25) undoStack.shift();

      if (hist && typeof hist.beginBatch === 'function') {
        try { hist.beginBatch(`AI Mix: ${label}`); } catch (_) {}
      }
      if (typeof applyProject === 'function') {
        applyProject(nextProj);
      }
      if (engine && nextProj.fx_groups && 'fxGroups' in engine) {
        engine.fxGroups = nextProj.fx_groups;
      }
      if (hist && typeof hist.commitBatch === 'function') {
        try { hist.commitBatch(); } catch (_) {}
      }
      lastDiff = Array.isArray(diffList) ? diffList : [];
      lastStatus = statusMsg || `Applied: ${label}`;
      render();
    };

    const doUndo = () => {
      if (!undoStack.length) {
        if (hist && typeof hist.undo === 'function') {
          hist.undo();
          lastStatus = 'Undid last AI mix batch via AetherHistory.';
          render();
        }
        return;
      }
      const prev = undoStack.pop();
      if (hist && typeof hist.beginBatch === 'function') {
        try { hist.beginBatch(`Undo AI Mix: ${prev.label}`); } catch (_) {}
      }
      if (typeof applyProject === 'function') applyProject(prev.snapshot);
      if (hist && typeof hist.commitBatch === 'function') {
        try { hist.commitBatch(); } catch (_) {}
      }
      lastDiff = [];
      lastStatus = `Reverted '${prev.label}' (1-Click Undo).`;
      render();
    };

    const overlay = document.createElement('div');
    overlay.id = MODAL_ID;
    overlay.addEventListener('click', (e) => { if (e.target === overlay) close(); });

    const onKey = (e) => { if (e.key === 'Escape') close(); };
    document.addEventListener('keydown', onKey);

    function close() {
      document.removeEventListener('keydown', onKey);
      overlay.remove();
    }

    const scoreColor = (v) => (v >= 85 ? '#10b981' : v >= 70 ? '#38bdf8' : v >= 55 ? '#f59e0b' : '#f43f5e');

    function renderGauge(overall, grade) {
      const r = 46;
      const circ = 2 * Math.PI * r;
      const dash = (clamp(overall, 0, 100) / 100) * circ;
      const col = scoreColor(overall);
      return `
        <div class="aam-gauge-wrap">
          <svg width="116" height="116" viewBox="0 0 116 116">
            <circle cx="58" cy="58" r="${r}" fill="none" stroke="rgba(148,163,184,0.16)" stroke-width="9" />
            <circle cx="58" cy="58" r="${r}" fill="none" stroke="${col}" stroke-width="9"
              stroke-dasharray="${dash.toFixed(1)} ${circ.toFixed(1)}" stroke-linecap="round"
              transform="rotate(-90 58 58)" />
          </svg>
          <div class="aam-gauge-text">
            <div class="aam-gauge-num" style="color:${col}">${overall}</div>
            <div class="aam-gauge-grade">Grade ${escHtml(grade)}</div>
          </div>
        </div>
      `;
    }

    function fmtChange(k, b, a) {
      if (b === a) return `<span style="color:#64748b">${escHtml(a)}</span>`;
      const cls = (+a > +b) ? 'aam-delta-up' : 'aam-delta-dn';
      if (k === 'sc') return `${Math.round((b || 0) * 100)}% → <span class="${cls}">${Math.round((a || 0) * 100)}%</span>`;
      if (k === 'hpHz') return `${b || 0}Hz → <span class="${cls}">${a || 0}Hz</span>`;
      return `${escHtml(b)} → <span class="${cls}">${escHtml(a)}</span>`;
    }

    function render() {
      const proj = readProj();
      const diag = analyzeMix(proj);
      const safety = verifyMixSafety(proj);
      const stems = computeStemTargets(proj, diag.profile_guess);
      const s = diag.scores;

      const subBars = [
        ['Headroom', s.headroom],
        ['Bass Clarity', s.bass_clarity],
        ['Vocal Presence', s.vocal_presence],
        ['Stereo Balance', s.stereo_balance],
        ['Dynamics', s.dynamics],
      ].map(([lbl, val]) => `
        <div class="aam-bar-row">
          <span>${lbl}</span>
          <div class="aam-bar-track"><div class="aam-bar-fill" style="width:${val}%;background:${scoreColor(val)}"></div></div>
          <span style="text-align:right;font-weight:600;color:${scoreColor(val)}">${val}</span>
        </div>
      `).join('');

      let bodyHtml = '';

      if (activeTab === 'mix') {
        const profileBtns = Object.values(MIX_PROFILES).map((p) => `
          <button class="aam-btn" data-act="profile" data-id="${p.id}" title="${escHtml(p.description)}">
            <span>${p.icon}</span><span>${escHtml(p.name)}</span>
          </button>
        `).join('');

        const issuesHtml = diag.issues.length ? diag.issues.map((iss) => `
          <div class="aam-issue ${escHtml(iss.severity)}">
            <div>
              <div style="font-size:12.5px;font-weight:600">${escHtml(iss.title)}</div>
              <div style="font-size:11px;color:#94a3b8;margin-top:2px">${escHtml(iss.detail)}</div>
            </div>
            <button class="aam-btn warn sm" data-act="fix" data-op="${escHtml(iss.auto_fix_action)}">⚡ Auto-Fix</button>
          </div>
        `).join('') : `<div style="font-size:12px;color:#34d399">✅ Zero frequency clashes or mastering hazards detected!</div>`;

        const diffHtml = lastDiff.length ? `
          <div class="aam-card">
            <h3>
              <span>Before → After AI Mix Diff (${lastDiff.length} tracks)</span>
              <button class="aam-btn warn sm" data-act="undo">↩ 1-Click Undo (${undoStack.length})</button>
            </h3>
            <table class="aam-table">
              <thead><tr><th>Track</th><th>Role</th><th>Vol</th><th>HPF</th><th>Sidechain</th><th>Stage sx</th></tr></thead>
              <tbody>
                ${lastDiff.map((d) => `
                  <tr>
                    <td>${escHtml(d.name)}</td>
                    <td><span class="aam-badge">${escHtml(d.role)}</span></td>
                    <td>${fmtChange('vol', d.before.vol, d.after.vol)}</td>
                    <td>${fmtChange('hpHz', d.before.hpHz, d.after.hpHz)}</td>
                    <td>${fmtChange('sc', d.before.sc, d.after.sc)}</td>
                    <td>${fmtChange('sx', d.before.sx, d.after.sx)}</td>
                  </tr>
                `).join('')}
              </tbody>
            </table>
          </div>
        ` : '';

        bodyHtml = `
          <div class="aam-status">${escHtml(lastStatus)}</div>

          <div class="aam-card">
            <h3>
              <span>AI Mix Doctor & Live Score</span>
              <span style="font-weight:500;color:#cbd5e1">Headroom: ${diag.metrics.headroom_db >= 0 ? '+' : ''}${diag.metrics.headroom_db.toFixed(1)} dBFS · ${diag.metrics.active_tracks} active tracks</span>
            </h3>
            <div class="aam-score-row">
              ${renderGauge(s.overall, s.grade)}
              <div class="aam-bars">${subBars}</div>
            </div>
          </div>

          <div class="aam-card">
            <h3><span>Natural-Language AI Mix Command</span><span style="color:#c084fc">Feature 51</span></h3>
            <div class="aam-prompt-bar">
              <input id="aam-cmd-input" class="aam-input" type="text" placeholder="e.g. more dark focus on the bass, louder vocals, less reverb..." />
              <button class="aam-btn primary" data-act="run_cmd">✨ Apply</button>
            </div>
            <div class="aam-chips">
              ${['more dark focus on the bass', 'louder vocals', 'tighter dnb kick', 'wider orchestra', 'less reverb', 'fix distortion', 'more sidechain pump'].map((c) => `
                <button class="aam-chip" data-act="chip" data-cmd="${escHtml(c)}">${escHtml(c)}</button>
              `).join('')}
            </div>
          </div>

          <div class="aam-card">
            <h3><span>6 Genre-Aware One-Click AI Mix Profiles</span><span style="color:#38bdf8">Auto-Guess: ${escHtml(diag.profile_guess)}</span></h3>
            <div class="aam-profiles">${profileBtns}</div>
            <div style="display:flex;flex-wrap:wrap;gap:6px;margin-top:10px">
              <button class="aam-btn sm" data-act="tool" data-op="auto_gain_stage">🎚 Gain Stage -6dB</button>
              <button class="aam-btn sm" data-act="tool" data-op="carve_vocal_pocket">🎤 Carve Vocal Pocket</button>
              <button class="aam-btn sm" data-act="tool" data-op="auto_wire_sidechain">💥 Auto Sidechain</button>
              <button class="aam-btn sm" data-act="tool" data-op="auto_stage_pan">🌐 Stage Pan</button>
              <button class="aam-btn sm" data-act="tool" data-op="ai_master_chain">✨ Clean Master Chain</button>
            </div>
          </div>

          <div class="aam-card">
            <h3><span>Frequency Clashes & Mix Diagnostics (${diag.issues.length})</span></h3>
            ${issuesHtml}
          </div>

          ${diffHtml}
        `;
      } else if (activeTab === 'stems') {
        const rows = Object.values(stems.stems).map((st) => `
          <tr>
            <td style="color:${st.color};font-weight:600">${escHtml(st.name)}</td>
            <td>${st.target_lufs} LUFS</td>
            <td>${st.target_peak_db} dBFS</td>
            <td>${st.target_hpHz} Hz</td>
            <td>${Math.round(st.target_scDepth * 100)}%</td>
            <td>${st.estimated_lufs != null ? st.estimated_lufs + ' LUFS' : '—'}</td>
            <td>${st.track_count}</td>
          </tr>
        `).join('');
        bodyHtml = `
          <div class="aam-card">
            <h3><span>AI Stem Loudness Target Planner (${escHtml(stems.profile)})</span><span>Master: ${stems.master_target.integrated_lufs} LUFS · Peak ${stems.master_target.true_peak_db} dBFS</span></h3>
            <table class="aam-table">
              <thead><tr><th>Bus</th><th>Target LUFS</th><th>Peak Cap</th><th>HPF</th><th>SC</th><th>Est. Now</th><th>Tracks</th></tr></thead>
              <tbody>${rows}</tbody>
            </table>
          </div>
          <div class="aam-card">
            <h3><span>Automated Mix Regression Guard (Feature 60)</span><span class="aam-badge ${safety.passed ? '' : 'fail'}">${safety.passed ? 'PASS' : 'FAIL'}</span></h3>
            ${safety.checks.map((c) => `
              <div class="aam-issue ${c.passed ? 'info' : 'critical'}">
                <div><strong>${c.passed ? '✅' : '❌'} ${escHtml(c.name)}</strong><div style="font-size:11px;color:#94a3b8">${escHtml(c.detail)}</div></div>
              </div>
            `).join('')}
          </div>
        `;
      } else if (activeTab === 'versions') {
        const vRows = cachedVersions && cachedVersions.length
          ? cachedVersions.map((v) => `
              <tr>
                <td>${escHtml(v.label || v.version_id)}</td>
                <td>${escHtml(v.created_at || '')}</td>
                <td>${v.mix_score != null ? v.mix_score + '/100' : '—'}</td>
                <td>${v.track_count || 0}</td>
                <td><button class="aam-btn sm" data-act="restore_ver" data-vid="${escHtml(v.version_id)}">Restore</button></td>
              </tr>
            `).join('')
          : `<tr><td colspan="5" style="color:#94a3b8">No saved .cell/ versions loaded yet. Click "Save Snapshot" or "Refresh".</td></tr>`;
        bodyHtml = `
          <div class="aam-status">${escHtml(lastStatus)}</div>
          <div class="aam-card">
            <h3><span>.cell/ Project Version History (Max 25 Bounded)</span></h3>
            <div style="display:flex;gap:8px;margin-bottom:10px">
              <input id="aam-ver-label" class="aam-input" type="text" placeholder="Snapshot label (e.g. Pre-Drop Clean Mix)" />
              <button class="aam-btn primary" data-act="save_ver">💾 Save Snapshot</button>
              <button class="aam-btn" data-act="load_vers">🔄 Refresh</button>
            </div>
            <table class="aam-table">
              <thead><tr><th>Label</th><th>Saved</th><th>Score</th><th>Tracks</th><th>Action</th></tr></thead>
              <tbody>${vRows}</tbody>
            </table>
          </div>
        `;
      } else if (activeTab === 'audit') {
        const audit = exportMixReportJson(proj, diag.profile_guess);
        const sampHtml = cachedSamples && cachedSamples.length
          ? `<div style="max-height:160px;overflow:auto;font-size:11.5px">${cachedSamples.slice(0, 30).map((sm) => `<div>🎵 <strong>${escHtml(sm.name)}</strong> <span style="color:#64748b">[${escHtml(sm.category)} · ${sm.duration_est}s · ${escHtml(sm.url)}]</span></div>`).join('')}</div>`
          : `<div style="font-size:11.5px;color:#94a3b8">Click "Scan Sample Library" to query .cell/list_audio_samples.</div>`;
        bodyHtml = `
          <div class="aam-status">${escHtml(lastStatus)}</div>
          <div class="aam-card">
            <h3><span>.cell/ Audio Sample Library & Voice Upload (Features 56–57)</span></h3>
            <div style="display:flex;gap:8px;align-items:center;margin-bottom:8px;flex-wrap:wrap">
              <button class="aam-btn sm" data-act="scan_samples">🔍 Scan Sample Library</button>
              <label class="aam-btn sm" style="cursor:pointer">📤 Upload Voice/WAV/MP3 <input id="aam-upload-file" type="file" accept="audio/*" style="display:none" /></label>
            </div>
            ${sampHtml}
          </div>
          <div class="aam-card">
            <h3>
              <span>Agent-Friendly Mix Audit JSON (Feature 59)</span>
              <button class="aam-btn sm" data-act="copy_json">📋 Copy JSON</button>
            </h3>
            <pre class="aam-pre">${escHtml(audit.json_text)}</pre>
          </div>
        `;
      }

      overlay.innerHTML = `
        <div class="aam-drawer" role="dialog" aria-label="Aetherplant AI Mixing Console">
          <div class="aam-header">
            <div class="aam-title">
              <span>🎛 Aetherplant AI Mixing Console</span>
              <span class="aam-badge ${safety.passed ? '' : 'fail'}">Safety ${safety.passed ? 'PASS' : 'WARN'}</span>
            </div>
            <div style="display:flex;gap:8px;align-items:center">
              ${undoStack.length ? `<button class="aam-btn warn sm" data-act="undo">↩ Undo (${undoStack.length})</button>` : ''}
              <button class="aam-btn sm" data-act="close">✕ Close</button>
            </div>
          </div>
          <div class="aam-tabs">
            <button class="aam-tab ${activeTab === 'mix' ? 'active' : ''}" data-tab="mix">AI Mix Doctor</button>
            <button class="aam-tab ${activeTab === 'stems' ? 'active' : ''}" data-tab="stems">Stems & Safety</button>
            <button class="aam-tab ${activeTab === 'versions' ? 'active' : ''}" data-tab="versions">.cell/ Versions</button>
            <button class="aam-tab ${activeTab === 'audit' ? 'active' : ''}" data-tab="audit">Samples & Audit JSON</button>
          </div>
          <div class="aam-body">${bodyHtml}</div>
        </div>
      `;

      // Bind handlers
      overlay.querySelectorAll('[data-tab]').forEach((btn) => {
        btn.addEventListener('click', () => {
          activeTab = btn.getAttribute('data-tab');
          render();
        });
      });

      overlay.querySelectorAll('[data-act]').forEach((btn) => {
        btn.addEventListener('click', async () => {
          const act = btn.getAttribute('data-act');
          const curProj = readProj();
          if (act === 'close') return close();
          if (act === 'undo') return doUndo();

          if (act === 'profile') {
            const pid = btn.getAttribute('data-id');
            const res = aiMixProject(curProj, pid);
            commitMutation(`Profile ${res.profile_meta.name}`, res.project, res.diff, res.summary);
          } else if (act === 'fix' || act === 'tool') {
            const op = btn.getAttribute('data-op');
            let res;
            if (op === 'auto_gain_stage') res = autoGainStage(curProj, -6.0);
            else if (op === 'carve_vocal_pocket') res = carveVocalPocket(curProj, null, true);
            else if (op === 'auto_wire_sidechain') res = autoWireSidechain(curProj);
            else if (op === 'auto_stage_pan') res = autoStagePan(curProj);
            else if (op === 'ai_master_chain') res = aiMasterChain(curProj);
            else res = aiMixProject(curProj, guessProfile(curProj));
            commitMutation(op, res.project, res.diff || [], res.summary);
          } else if (act === 'run_cmd') {
            const inp = overlay.querySelector('#aam-cmd-input');
            const txt = inp ? inp.value.trim() : '';
            if (!txt) return;
            const res = aiMixCommand(curProj, txt);
            if (res.ok) commitMutation(txt, res.project, res.diff, res.summary);
          } else if (act === 'chip') {
            const txt = btn.getAttribute('data-cmd');
            const res = aiMixCommand(curProj, txt);
            if (res.ok) commitMutation(txt, res.project, res.diff, res.summary);
          } else if (act === 'save_ver') {
            const lbl = overlay.querySelector('#aam-ver-label')?.value?.trim() || `AI Mix Snapshot (${new Date().toLocaleTimeString()})`;
            const r = await saveVersion(curProj, lbl);
            lastStatus = r.ok ? `Saved version '${lbl}' (${r.kept}/${r.max_versions} kept).` : `Save version failed: ${r.error}`;
            const lr = await listVersions(curProj.id || 'active');
            if (lr.ok) cachedVersions = lr.versions;
            render();
          } else if (act === 'load_vers') {
            const lr = await listVersions(curProj.id || 'active');
            if (lr.ok) { cachedVersions = lr.versions; lastStatus = `Loaded ${lr.count} .cell/ version snapshot(s).`; }
            else lastStatus = `List versions failed: ${lr.error}`;
            render();
          } else if (act === 'restore_ver') {
            const vid = btn.getAttribute('data-vid');
            const r = await restoreVersion(curProj.id || 'active', vid);
            if (r.ok && r.project) commitMutation(`Restore ${vid}`, r.project, [], `Restored snapshot '${r.label || vid}'.`);
            else { lastStatus = `Restore failed: ${r.error}`; render(); }
          } else if (act === 'scan_samples') {
            const r = await listAudioSamples({});
            if (r.ok) { cachedSamples = r.samples; lastStatus = `Scanned ${r.count} audio samples across ${Object.keys(r.categories || {}).join(', ')}.`; }
            else lastStatus = `Sample scan failed: ${r.error}`;
            render();
          } else if (act === 'copy_json') {
            const audit = exportMixReportJson(curProj, diag.profile_guess);
            if (navigator.clipboard && navigator.clipboard.writeText) {
              await navigator.clipboard.writeText(audit.json_text);
              lastStatus = 'Copied Mix Audit JSON to clipboard!';
              render();
            }
          }
        });
      });

      const cmdInp = overlay.querySelector('#aam-cmd-input');
      if (cmdInp) {
        cmdInp.addEventListener('keydown', (e) => {
          if (e.key === 'Enter') {
            const txt = cmdInp.value.trim();
            if (!txt) return;
            const res = aiMixCommand(readProj(), txt);
            if (res.ok) commitMutation(txt, res.project, res.diff, res.summary);
          }
        });
      }

      const upInp = overlay.querySelector('#aam-upload-file');
      if (upInp) {
        upInp.addEventListener('change', async () => {
          const f = upInp.files && upInp.files[0];
          if (!f) return;
          lastStatus = `Uploading '${f.name}'...`;
          render();
          const r = await uploadAudioSample(f);
          lastStatus = r.ok ? `Uploaded '${r.name}' -> ${r.url} (${r.duration_est}s)` : `Upload failed: ${r.error}`;
          const sr = await listAudioSamples({});
          if (sr.ok) cachedSamples = sr.samples;
          render();
        });
      }
    }

    document.body.appendChild(overlay);
    render();
    return { close, refresh: render, undo: doUndo };
  }

  // ==================== PUBLIC API EXPORT (`window.AetherAiMixer`) ====================
  global.AetherAiMixer = {
    ENGINE_VERSION,
    MIX_AUDIT_SCHEMA,
    FEATURES,
    MIX_PROFILES,
    ROLE_TO_BUS,
    BUS_METADATA,
    // Core AI Mixing & Analysis Ops (41–51, 54, 58–60)
    classifyTrackRole,
    analyzeMix,
    aiMixProject,
    aiMixTrack,
    autoWireSidechain,
    autoGainStage,
    autoStagePan,
    carveVocalPocket,
    aiMasterChain,
    aiMixCommand,
    computeStemTargets,
    exportMixReportJson,
    verifyMixSafety,
    // .cell/ RPC Studio Ops (55–57)
    callCellOp,
    saveVersion,
    listVersions,
    restoreVersion,
    pruneVersions,
    listAudioSamples,
    uploadAudioSample,
    // Interactive UI Console Drawer (52–53)
    openMixerConsole,
  };
})(typeof window !== 'undefined' ? window : globalThis);
