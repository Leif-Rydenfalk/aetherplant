// Aetherplant DAW — Stream 5: Pro UX, Hardware MIDI & Power Tools (Features 81–100)
// Zero-dependency, self-contained browser & Node-testable module attached to `window.AetherProUX`.
// Covers:
//   81. Double-Click Track Instrument/Synth Inspector & Editor Modal (+ Open in Synth/Orchestra)
//   82. Global Cmd+K / Ctrl+K Spotlight Command Palette (fuzzy search across views, instruments & 100 features)
//   83. Web MIDI API Hardware Controller Engine (Note On/Off 0–127 vel, CC64 Sustain, CC1 Mod, Pitch Bend)
//   84. Right-Click MIDI Learn for Any <input type="range"> Slider (persisted in localStorage)
//   85. Arrangement Loop Brace Region (loopEnabled, loopStartBeat, loopEndBeat + UI Bar)
//   86. Song Structure Section Markers Bar (Intro, Build, Drop 1, Break, Drop 2, Outro)
//   87. Track Customizer (Inline Rename, Color Palette Swatches, Custom Icon Picker)
//   88. Track Freeze / Bounce-in-Place & 1-Click Unfreeze (with _frozenBackup preservation)
//   89. Clipboard Clip/Track Copy, Cut, Paste, Duplicate (Cmd+C/X/V/D + AetherHistory)
//   90. Euclidean Rhythm (Bjorklund) & Dark Sci-Fi Melody Generator
//   91. Dark Sci-Fi Chord Progression Library (DARK_PROGRESSIONS + 1-click apply)
//   92. MIDI Clip Quick-Transform Suite (transpose, invert, reverse, double/half_time, legato, crescendo, humanize)
//   93. Standard .mid (SMF Type 1) Multi-Track Exporter & Round-Trip Binary Importer
//   94. Keyboard Shortcut Cheat-Sheet Overlay (? key)
//   95. Timeline Horizontal & Vertical Zoom Controller (zoomX, zoomY, Cmd+=/Cmd+- persisted in UiState)
//   96. Track Search & Category Filter Pills (All, Vocals, Bass, Drums, Orchestra, Synth)
//   97. Exclusive-Solo Toggle + Mute-All / Unmute-All / Clear-Solo Quick Toolbar
//   98. Interactive 100-Feature Explorer Modal (aggregates all 5 streams with search & 1-click Launch)
//   99. One-Click Publish to Marketplace & Share Snapshot Wizard (/ops/submit_for_review)
//  100. Studio Theme Switcher (obsidian, cyberpunk, vienna_gold, studio_contrast)

(function (global) {
  'use strict';

  const IS_BROWSER = typeof window !== 'undefined' && typeof document !== 'undefined';

  // ==================== SAFE CORE FALLBACKS & HELPERS ====================
  const FALLBACK_NOTE_NAMES = ['C', 'C#', 'D', 'D#', 'E', 'F', 'F#', 'G', 'G#', 'A', 'A#', 'B'];
  const FALLBACK_SCALES = {
    minor:          { name: 'Natural Minor',  iv: [0, 2, 3, 5, 7, 8, 10] },
    major:          { name: 'Major (Ionian)', iv: [0, 2, 4, 5, 7, 9, 11] },
    dorian:         { name: 'Dorian',         iv: [0, 2, 3, 5, 7, 9, 10] },
    phrygian:       { name: 'Phrygian Dark',  iv: [0, 1, 3, 5, 7, 8, 10] },
    lydian:         { name: 'Lydian Cinema',  iv: [0, 2, 4, 6, 7, 9, 11] },
    harmonic_minor: { name: 'Harmonic Minor', iv: [0, 2, 3, 5, 7, 8, 11] },
    pentatonic:     { name: 'Minor Pent',     iv: [0, 3, 5, 7, 10, 12, 15] },
  };
  const FALLBACK_CATALOG = [
    { id: 'piano', name: 'Yamaha C5 Concert Grand', icon: '🎹', type: 'sample', bank: 'studio', key: 'piano', col: '#e8c468', pan: -0.18, vol: 0.92, sustain: false, release: 1.5, sx: 0.44, sy: 0.64, highpassHz: 0, sidechainDepth: 0 },
    { id: 'violin', name: 'Solo Stradivarius Violin', icon: '🎻', type: 'sample', bank: 'studio', key: 'violin', col: '#f59e0b', pan: -0.52, vol: 0.88, sustain: true, release: 0.95, sx: 0.25, sy: 0.62, highpassHz: 0, sidechainDepth: 0 },
    { id: 'string_ensemble_1', name: 'Symphonic 24-Piece Strings', icon: '🎻', type: 'sample', bank: 'orchestra', key: 'string_ensemble_1', col: '#fbbf24', pan: 0, vol: 0.86, sustain: true, release: 1.45, sx: 0.5, sy: 0.48, highpassHz: 0, sidechainDepth: 0 },
    { id: 'synth_kick', name: 'Sci-Fi Sub-Punch Kick (SC)', icon: '💥', type: 'synth', synthKind: 'scifi_kick', col: '#f43f5e', pan: 0, vol: 1.0, sustain: false, release: 0.34, sx: 0.5, sy: 0.96, highpassHz: 26, sidechainTrigger: true, sidechainDepth: 0 },
    { id: 'synth_reese', name: 'Sci-Fi Neuro Reese Bass', icon: '☢️', type: 'synth', synthKind: 'reese_bass', col: '#10b981', pan: 0, vol: 0.96, sustain: true, release: 0.24, sx: 0.5, sy: 0.9, highpassHz: 32, sidechainDepth: 0.88, cutoff: 760, drive: 0.58, wobble: 0.35 },
    { id: 'synth_arp', name: 'Cyberpunk Sci-Fi Pluck Pulse', icon: '⚡', type: 'synth', synthKind: 'scifi_arp', col: '#06b6d4', pan: 0.26, vol: 0.76, sustain: false, release: 0.32, sx: 0.66, sy: 0.56, highpassHz: 240, sidechainDepth: 0.65, cutoff: 2600 },
    { id: 'vocal_autotune', name: 'Auto-Tuned Ethereal Vocal Choir', icon: '🎤', type: 'synth', synthKind: 'vocal_autotune', col: '#ec4899', pan: -0.06, vol: 0.88, sustain: true, release: 1.35, sx: 0.48, sy: 0.68, highpassHz: 260, sidechainDepth: 0.52, cutoff: 7600 },
    { id: 'vocal_vocoder', name: '16-Band Harmonic Vocoder Choir', icon: '🗣️', type: 'synth', synthKind: 'vocal_vocoder', col: '#d946ef', pan: 0.06, vol: 0.86, sustain: true, release: 1.15, sx: 0.54, sy: 0.54, highpassHz: 250, sidechainDepth: 0.78, cutoff: 6400 },
    { id: 'synth_cs80', name: 'Blade Runner CS-80 Brass/Str', icon: '🎹', type: 'synth', synthKind: 'cs80', col: '#c084fc', pan: 0.22, vol: 0.84, sustain: true, release: 1.7, sx: 0.62, sy: 0.36, highpassHz: 0, sidechainDepth: 0 },
  ];

  function getSuite() { return global.AetherSuite || null; }
  function getNoteNames() { return getSuite()?.NOTE_NAMES || FALLBACK_NOTE_NAMES; }
  function getScales() { return getSuite()?.SCALES || FALLBACK_SCALES; }
  function getCatalog() { return getSuite()?.INSTRUMENT_CATALOG || FALLBACK_CATALOG; }

  function velTo127(v) {
    if (getSuite()?.velTo127) return getSuite().velTo127(v);
    if (v == null || !Number.isFinite(+v)) return 96;
    const x = +v;
    if (x > 0 && x <= 1.0) return Math.max(1, Math.min(127, Math.round(x * 127)));
    return Math.max(0, Math.min(127, Math.round(x)));
  }

  function scaleNote(rootKey, scaleId, octBase, degree) {
    if (getSuite()?.scaleNote) return getSuite().scaleNote(rootKey, scaleId, octBase, degree);
    const scales = getScales();
    const sc = (scales[scaleId] || scales.minor).iv;
    const len = sc.length;
    const wraps = Math.floor(degree / len);
    const idx = ((degree % len) + len) % len;
    return octBase + rootKey + sc[idx] + wraps * 12;
  }

  function midiToName(m) {
    const names = getNoteNames();
    const r = Math.round(m);
    return names[((r % 12) + 12) % 12] + (Math.floor(r / 12) - 1);
  }

  function deepClone(obj) {
    return obj == null ? obj : JSON.parse(JSON.stringify(obj));
  }

  function clamp(v, lo, hi) {
    return Math.max(lo, Math.min(hi, v));
  }

  function lsGet(key, fallback = null) {
    try {
      if (typeof localStorage === 'undefined') return fallback;
      const raw = localStorage.getItem(key);
      return raw != null ? JSON.parse(raw) : fallback;
    } catch (_) {
      return fallback;
    }
  }

  function lsSet(key, value) {
    try {
      if (typeof localStorage === 'undefined') return false;
      localStorage.setItem(key, JSON.stringify(value));
      return true;
    } catch (_) {
      return false;
    }
  }

  function saveUiState(page, data) {
    if (getSuite()?.UiState?.save) {
      getSuite().UiState.save(page, data);
    } else {
      lsSet(`aether_uistate_${page}_v1`, data);
    }
  }

  function loadUiState(page, defaults = {}) {
    if (getSuite()?.UiState?.load) {
      return getSuite().UiState.load(page, defaults);
    }
    const saved = lsGet(`aether_uistate_${page}_v1`, null);
    return saved ? { ...defaults, ...saved } : { ...defaults };
  }

  function esc(str) {
    return String(str == null ? '' : str)
      .replace(/&/g, '&amp;')
      .replace(/</g, '&lt;')
      .replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;')
      .replace(/'/g, '&#39;');
  }

  function isTypingTarget(el) {
    if (!el) return false;
    const tag = (el.tagName || '').toUpperCase();
    return tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT' || !!el.isContentEditable;
  }

  function recordHistory(label, stateSnap) {
    const H = global.AetherHistory;
    if (!H) return;
    try {
      if (typeof H.push === 'function') H.push(label, stateSnap);
      else if (typeof H.snapshot === 'function') H.snapshot(label, stateSnap);
      else if (typeof H.record === 'function') H.record(label, stateSnap);
    } catch (_) {}
  }

  let _toastTimer = null;
  function notify(msg) {
    if (!IS_BROWSER) return;
    let el = document.getElementById('toast') || document.getElementById('aether-proux-toast');
    if (!el) {
      el = document.createElement('div');
      el.id = 'aether-proux-toast';
      el.className = 'apx-toast';
      document.body.appendChild(el);
    }
    el.textContent = msg;
    el.classList.add('show');
    clearTimeout(_toastTimer);
    _toastTimer = setTimeout(() => el.classList.remove('show'), 2400);
  }

  // ==================== SCOPED PRO UX STYLES ====================
  function ensureStyles() {
    if (!IS_BROWSER) return;
    if (document.getElementById('aether-pro-ux-styles')) return;
    const st = document.createElement('style');
    st.id = 'aether-pro-ux-styles';
    st.textContent = `
      .apx-backdrop {
        position: fixed; inset: 0; background: rgba(4, 7, 14, 0.78);
        backdrop-filter: blur(8px); -webkit-backdrop-filter: blur(8px);
        z-index: 9500; display: flex; align-items: center; justify-content: center;
        padding: 16px; animation: apxFade 0.14s ease-out;
      }
      @keyframes apxFade { from { opacity: 0; } to { opacity: 1; } }
      .apx-modal {
        background: var(--card, #131826); color: var(--text, #e8eef9);
        border: 1px solid var(--line-hi, #3b4c73); border-radius: 12px;
        box-shadow: 0 24px 64px rgba(0,0,0,0.65); max-width: 96vw; max-height: 92vh;
        display: flex; flex-direction: column; overflow: hidden;
        font-family: var(--sans, -apple-system, BlinkMacSystemFont, Inter, system-ui, sans-serif);
        font-size: 12px;
      }
      .apx-hdr {
        display: flex; align-items: center; justify-content: space-between; gap: 10px;
        padding: 11px 15px; background: linear-gradient(180deg, rgba(255,255,255,0.04), rgba(0,0,0,0.12));
        border-bottom: 1px solid var(--line, #232d45);
      }
      .apx-hdr h3 {
        margin: 0; font-family: var(--mono, monospace); font-size: 12px;
        letter-spacing: 0.08em; text-transform: uppercase; color: var(--amber, #fbbf24);
        display: flex; align-items: center; gap: 8px;
      }
      .apx-body { padding: 14px 16px; overflow-y: auto; flex: 1; min-height: 0; }
      .apx-ftr {
        display: flex; align-items: center; justify-content: space-between; gap: 8px; flex-wrap: wrap;
        padding: 10px 15px; border-top: 1px solid var(--line, #232d45);
        background: rgba(0,0,0,0.22);
      }
      .apx-btn {
        cursor: pointer; font: inherit; font-weight: 600; color: var(--text, #e8eef9);
        background: #171e30; border: 1px solid var(--line, #232d45);
        padding: 5px 10px; border-radius: 6px; transition: all 0.12s;
        display: inline-flex; align-items: center; gap: 5px; text-decoration: none;
      }
      .apx-btn:hover { border-color: var(--line-hi, #3b4c73); background: #212b44; }
      .apx-btn.primary { background: rgba(52,211,153,0.18); border-color: rgba(52,211,153,0.75); color: #a7f3d0; }
      .apx-btn.cyan { background: rgba(56,189,248,0.16); border-color: rgba(56,189,248,0.75); color: #bae6fd; }
      .apx-btn.amber { background: rgba(251,191,36,0.16); border-color: rgba(251,191,36,0.75); color: #fef08a; }
      .apx-btn.violet { background: rgba(167,139,250,0.16); border-color: rgba(167,139,250,0.75); color: #ddd6fe; }
      .apx-btn.rose { background: rgba(251,113,133,0.18); border-color: rgba(251,113,133,0.8); color: #ffe4e6; }
      .apx-btn.mini { font-family: var(--mono, monospace); font-size: 10px; padding: 3px 7px; }
      .apx-btn.active { background: rgba(234,179,8,0.24); border-color: var(--gold, #eab308); color: #fef08a; }
      .apx-input, .apx-select, .apx-textarea {
        background: var(--bg, #07090f); color: var(--text, #e8eef9);
        border: 1px solid var(--line, #232d45); border-radius: 6px;
        padding: 6px 9px; font-family: var(--mono, monospace); font-size: 11px; outline: none;
      }
      .apx-input:focus, .apx-select:focus, .apx-textarea:focus { border-color: var(--cyan, #38bdf8); }
      .apx-grid-2 { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 10px; }
      .apx-grid-3 { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 8px; }
      .apx-param-row {
        display: grid; grid-template-columns: 92px 1fr 48px; align-items: center; gap: 6px;
        background: rgba(7,10,18,0.55); border: 1px solid rgba(35,45,69,0.75);
        border-radius: 6px; padding: 5px 8px;
      }
      .apx-param-row label { font-size: 10.5px; color: #cbd5e1; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
      .apx-param-row input[type="range"] { width: 100%; accent-color: var(--cyan, #38bdf8); margin: 0; }
      .apx-param-row .apx-val { font-family: var(--mono, monospace); font-size: 10px; color: var(--amber, #fbbf24); text-align: right; }
      .apx-swatches { display: flex; flex-wrap: wrap; gap: 5px; }
      .apx-swatch {
        width: 20px; height: 20px; border-radius: 50%; cursor: pointer;
        border: 2px solid transparent; transition: transform 0.1s;
      }
      .apx-swatch:hover { transform: scale(1.15); }
      .apx-swatch.sel { border-color: #fff; box-shadow: 0 0 8px rgba(255,255,255,0.65); }
      .apx-icons { display: flex; flex-wrap: wrap; gap: 4px; }
      .apx-icon-btn {
        width: 26px; height: 26px; display: inline-flex; align-items: center; justify-content: center;
        border-radius: 5px; background: #0a0e18; border: 1px solid var(--line, #232d45);
        cursor: pointer; font-size: 13px;
      }
      .apx-icon-btn.sel { border-color: var(--amber, #fbbf24); background: rgba(251,191,36,0.2); }
      /* Audition Mini Keyboard */
      .apx-kbd {
        position: relative; display: flex; height: 76px; background: #07090f;
        border: 1px solid var(--line, #232d45); border-radius: 6px; overflow: hidden;
        user-select: none; margin-top: 6px;
      }
      .apx-wk {
        flex: 1; background: linear-gradient(180deg, #e2e8f0, #cbd5e1); border-right: 1px solid #64748b;
        position: relative; cursor: pointer; display: flex; align-items: flex-end; justify-content: center;
        padding-bottom: 4px; color: #334155; font-family: var(--mono, monospace); font-size: 8.5px; font-weight: 700;
      }
      .apx-wk:active, .apx-wk.hit { background: linear-gradient(180deg, #38bdf8, #0284c7); color: #fff; }
      .apx-bk {
        position: absolute; top: 0; width: 4.5%; height: 48px; z-index: 3;
        background: linear-gradient(180deg, #1e293b, #020617); border: 1px solid #475569;
        border-radius: 0 0 4px 4px; cursor: pointer;
      }
      .apx-bk:active, .apx-bk.hit { background: linear-gradient(180deg, #fbbf24, #d97706); }
      /* Spotlight Command Palette */
      .apx-cmd-modal { width: 640px; max-height: 76vh; }
      .apx-cmd-input {
        width: 100%; border: none; border-bottom: 1px solid var(--line, #232d45);
        background: transparent; color: var(--text, #e8eef9); padding: 14px 16px;
        font-size: 14px; font-family: var(--sans, sans-serif); outline: none;
      }
      .apx-cmd-list { overflow-y: auto; max-height: 52vh; padding: 6px; }
      .apx-cmd-item {
        display: flex; align-items: center; justify-content: space-between; gap: 10px;
        padding: 8px 11px; border-radius: 7px; cursor: pointer; border: 1px solid transparent;
      }
      .apx-cmd-item:hover, .apx-cmd-item.sel {
        background: rgba(56,189,248,0.14); border-color: rgba(56,189,248,0.45);
      }
      .apx-cmd-cat {
        font-family: var(--mono, monospace); font-size: 9px; padding: 2px 6px;
        border-radius: 4px; background: rgba(255,255,255,0.06); color: var(--muted, #8b9bb8);
      }
      .apx-kbd-badge {
        font-family: var(--mono, monospace); font-size: 10px; padding: 2px 6px;
        border-radius: 4px; background: #070a12; border: 1px solid var(--line-hi, #3b4c73);
        color: var(--amber, #fbbf24);
      }
      /* MIDI Learn highlight & menu */
      .apx-midi-learning {
        outline: 2px solid #38bdf8 !important; box-shadow: 0 0 14px rgba(56,189,248,0.85) !important;
        animation: apxPulse 0.8s infinite alternate;
      }
      @keyframes apxPulse { from { box-shadow: 0 0 6px #38bdf8; } to { box-shadow: 0 0 16px #fbbf24; } }
      .apx-ctx-menu {
        position: fixed; z-index: 9900; min-width: 210px; background: var(--card, #131826);
        border: 1px solid var(--line-hi, #3b4c73); border-radius: 8px; padding: 6px;
        box-shadow: 0 14px 36px rgba(0,0,0,0.65); font-family: var(--sans, sans-serif); font-size: 11px;
      }
      .apx-ctx-item {
        padding: 6px 9px; border-radius: 5px; cursor: pointer; display: flex;
        align-items: center; justify-content: space-between; gap: 8px; color: var(--text, #e8eef9);
      }
      .apx-ctx-item:hover { background: rgba(56,189,248,0.16); }
      .apx-ctx-sep { height: 1px; background: var(--line, #232d45); margin: 4px 0; }
      /* Bars & Pills */
      .apx-bar {
        display: flex; align-items: center; gap: 5px; flex-wrap: wrap;
        background: var(--panel, #0e121c); border: 1px solid var(--line, #232d45);
        border-radius: 6px; padding: 4px 7px; font-family: var(--mono, monospace); font-size: 10px;
      }
      .apx-pill {
        cursor: pointer; padding: 3px 8px; border-radius: 999px;
        border: 1px solid var(--line, #232d45); background: rgba(15,20,34,0.8);
        color: var(--muted, #8b9bb8); font-family: var(--mono, monospace); font-size: 9.5px;
        transition: all 0.12s;
      }
      .apx-pill:hover { border-color: var(--line-hi, #3b4c73); color: var(--text, #e8eef9); }
      .apx-pill.active { background: rgba(56,189,248,0.2); border-color: var(--cyan, #38bdf8); color: #e0f2fe; font-weight: 700; }
      /* Feature Explorer Grid */
      .apx-feat-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(235px, 1fr)); gap: 8px; }
      .apx-feat-card {
        background: rgba(7,10,18,0.7); border: 1px solid var(--line, #232d45);
        border-radius: 8px; padding: 9px 10px; display: flex; flex-direction: column; gap: 6px;
      }
      .apx-feat-card:hover { border-color: var(--cyan, #38bdf8); }
      .apx-toast {
        position: fixed; bottom: 16px; right: 16px; background: #141a2e;
        border: 1px solid var(--gold, #eab308); color: #fef08a; padding: 8px 14px;
        border-radius: 8px; font-weight: 800; font-size: 11px; opacity: 0;
        pointer-events: none; transition: 0.18s; z-index: 9999; box-shadow: 0 8px 24px rgba(0,0,0,0.5);
      }
      .apx-toast.show { opacity: 1; }
    `;
    document.head.appendChild(st);
  }

  // ==================== FEATURE 87: TRACK CUSTOMIZER DATA ====================
  const TRACK_COLORS = [
    '#f43f5e', '#fb7185', '#f97316', '#f59e0b', '#fbbf24', '#eab308',
    '#10b981', '#34d399', '#06b6d4', '#38bdf8', '#818cf8', '#a78bfa',
    '#c084fc', '#ec4899',
  ];

  const TRACK_ICONS = [
    '🎹', '🎻', '🎺', '🥁', '💥', '☢️', '⚡', '🎤',
    '🗣️', '🎷', '🔥', '🌌', '✨', '🎙', '🎸', '🎛',
    '🎼', '🎵', '🎧', '🔊', '🌊', '🛸', '❄️', '🪩',
  ];

  // ==================== FEATURE 83: WEB MIDI HARDWARE CONTROLLER ENGINE ====================
  class MidiHardwareController {
    constructor() {
      this.access = null;
      this.inputs = new Map();
      this.connectedDevices = [];
      this.sustainDown = false;
      this.sustainedNotes = new Set();
      this.activeNotes = new Set();
      this.modWheel = 0;
      this.pitchBend = 0;
      this.listeners = { noteOn: new Set(), noteOff: new Set(), cc: new Set(), pitchBend: new Set(), deviceChange: new Set() };
      this._badges = new Set();
    }

    on(event, cb) {
      if (this.listeners[event]) this.listeners[event].add(cb);
      return () => this.off(event, cb);
    }

    off(event, cb) {
      if (this.listeners[event]) this.listeners[event].delete(cb);
    }

    _emit(event, payload) {
      const set = this.listeners[event];
      if (!set) return;
      for (const cb of set) {
        try { cb(payload); } catch (_) {}
      }
    }

    async connect() {
      if (!IS_BROWSER || typeof navigator === 'undefined' || typeof navigator.requestMIDIAccess !== 'function') {
        return { ok: false, devices: [], error: 'Web MIDI API unavailable in this environment' };
      }
      try {
        this.access = await navigator.requestMIDIAccess({ sysex: false });
        this._syncInputs();
        this.access.onstatechange = () => this._syncInputs();
        return { ok: true, devices: [...this.connectedDevices] };
      } catch (err) {
        return { ok: false, devices: [], error: String(err && err.message ? err.message : err) };
      }
    }

    _syncInputs() {
      if (!this.access) return;
      this.inputs.clear();
      this.connectedDevices = [];
      for (const input of this.access.inputs.values()) {
        if (input.state === 'connected') {
          const dev = { id: input.id, name: input.name || 'MIDI Device', manufacturer: input.manufacturer || '' };
          this.inputs.set(input.id, input);
          this.connectedDevices.push(dev);
          input.onmidimessage = (ev) => this.handleRawMessage(ev.data, dev.name);
        }
      }
      this._updateBadges();
      this._emit('deviceChange', { devices: [...this.connectedDevices] });
    }

    handleRawMessage(data, deviceName = 'MIDI') {
      if (!data || data.length < 2) return;
      const status = data[0];
      const d1 = data[1] & 0x7f;
      const d2 = data.length > 2 ? (data[2] & 0x7f) : 0;
      const cmd = status & 0xf0;
      const channel = (status & 0x0f) + 1;

      if (cmd === 0x90 && d2 > 0) {
        this.activeNotes.add(d1);
        this.sustainedNotes.delete(d1);
        this._emit('noteOn', { midi: d1, vel: d2, velocity: d2, channel, device: deviceName });
      } else if (cmd === 0x80 || (cmd === 0x90 && d2 === 0)) {
        this.activeNotes.delete(d1);
        if (this.sustainDown) {
          this.sustainedNotes.add(d1);
        } else {
          this._emit('noteOff', { midi: d1, vel: d2, channel, device: deviceName });
        }
      } else if (cmd === 0xb0) {
        // Control Change
        if (d1 === 64) {
          const down = d2 >= 64;
          this.sustainDown = down;
          if (!down && this.sustainedNotes.size > 0) {
            for (const n of this.sustainedNotes) {
              if (!this.activeNotes.has(n)) {
                this._emit('noteOff', { midi: n, vel: 0, channel, device: deviceName, fromSustain: true });
              }
            }
            this.sustainedNotes.clear();
          }
        } else if (d1 === 1) {
          this.modWheel = d2 / 127;
        }
        const ccEvt = { cc: d1, value: d2, norm: d2 / 127, channel, device: deviceName };
        this._emit('cc', ccEvt);
        _dispatchMidiLearnCC(ccEvt);
      } else if (cmd === 0xe0) {
        const val14 = (d2 << 7) | d1; // 0..16383, center 8192
        this.pitchBend = (val14 - 8192) / 8192;
        this._emit('pitchBend', { value: this.pitchBend, raw: val14, channel, device: deviceName });
      }
    }

    _updateBadges() {
      for (const el of this._badges) {
        if (!el || !el.isConnected) { this._badges.delete(el); continue; }
        if (this.connectedDevices.length > 0) {
          el.textContent = `🎹 MIDI: ${this.connectedDevices[0].name.slice(0, 18)}${this.connectedDevices.length > 1 ? ` +${this.connectedDevices.length - 1}` : ''}`;
          el.classList.add('primary');
        } else {
          el.textContent = '🎹 Connect MIDI';
          el.classList.remove('primary');
        }
      }
    }

    mountBadge(containerEl) {
      if (!IS_BROWSER || !containerEl) return null;
      ensureStyles();
      const btn = document.createElement('button');
      btn.type = 'button';
      btn.className = 'apx-btn mini';
      btn.title = 'Connect USB / Bluetooth Hardware MIDI Controller';
      btn.onclick = async () => {
        const res = await this.connect();
        if (res.ok) {
          notify(res.devices.length ? `🎹 Connected MIDI: ${res.devices.map((d) => d.name).join(', ')}` : '🎹 Web MIDI ready — plug in a keyboard!');
        } else {
          notify(`🎹 MIDI: ${res.error}`);
        }
      };
      this._badges.add(btn);
      this._updateBadges();
      containerEl.appendChild(btn);
      return btn;
    }
  }

  const midiController = new MidiHardwareController();

  // ==================== FEATURE 84: MIDI LEARN FOR ANY KNOB / SLIDER ====================
  const MIDI_LEARN_STORAGE_KEY = 'aether_midi_learn_v1';
  let _midiMappings = lsGet(MIDI_LEARN_STORAGE_KEY, {}) || {};
  const _sliderRegistry = new Map(); // targetKey -> { el, label }
  let _activeLearnTarget = null; // { key, el, label }

  function _sliderKey(sliderEl, label) {
    if (sliderEl && sliderEl.id) return `id:${sliderEl.id}`;
    if (sliderEl && sliderEl.dataset && sliderEl.dataset.midiKey) return sliderEl.dataset.midiKey;
    const slug = (label || 'slider').toLowerCase().replace(/[^a-z0-9]+/g, '_');
    const key = `lbl:${slug}`;
    if (sliderEl && sliderEl.dataset) sliderEl.dataset.midiKey = key;
    return key;
  }

  function _saveMidiMappings() {
    lsSet(MIDI_LEARN_STORAGE_KEY, _midiMappings);
  }

  function _findMappingForTarget(targetKey) {
    for (const [ccKey, rec] of Object.entries(_midiMappings)) {
      if (rec && rec.targetKey === targetKey) return { ccKey, ...rec };
    }
    return null;
  }

  function _dispatchMidiLearnCC(ccEvt) {
    const ccKey = `ch${ccEvt.channel || 1}_cc${ccEvt.cc}`;
    const anyChKey = `cc${ccEvt.cc}`;

    if (_activeLearnTarget) {
      const { key, el, label } = _activeLearnTarget;
      // Clear any previous binding for this target
      for (const k of Object.keys(_midiMappings)) {
        if (_midiMappings[k]?.targetKey === key) delete _midiMappings[k];
      }
      _midiMappings[ccKey] = {
        cc: ccEvt.cc,
        channel: ccEvt.channel || 1,
        targetKey: key,
        label: label || key,
      };
      _saveMidiMappings();
      if (el && el.classList) el.classList.remove('apx-midi-learning');
      _activeLearnTarget = null;
      notify(`🎛 MIDI Learned: CC #${ccEvt.cc} (Ch ${ccEvt.channel || 1}) → ${label || key}`);
      return true;
    }

    const mapping = _midiMappings[ccKey] || _midiMappings[anyChKey];
    if (!mapping) return false;

    const reg = _sliderRegistry.get(mapping.targetKey);
    const el = reg?.el || (IS_BROWSER && mapping.targetKey.startsWith('id:') ? document.getElementById(mapping.targetKey.slice(3)) : null);
    if (!el) return false;

    const min = parseFloat(el.min);
    const max = parseFloat(el.max);
    const step = parseFloat(el.step);
    const lo = Number.isFinite(min) ? min : 0;
    const hi = Number.isFinite(max) ? max : 1;
    let val = lo + (clamp(ccEvt.value, 0, 127) / 127) * (hi - lo);
    if (Number.isFinite(step) && step > 0) {
      val = Math.round((val - lo) / step) * step + lo;
    }
    val = clamp(val, lo, hi);
    el.value = String(Math.round(val * 10000) / 10000);
    if (IS_BROWSER) {
      el.dispatchEvent(new Event('input', { bubbles: true }));
      el.dispatchEvent(new Event('change', { bubbles: true }));
    }
    return true;
  }

  function _closeContextMenus() {
    if (!IS_BROWSER) return;
    document.querySelectorAll('.apx-ctx-menu').forEach((n) => n.remove());
  }

  function bindMidiCC(cc, sliderEl, label = '', channel = 1) {
    const key = _sliderKey(sliderEl, label);
    _sliderRegistry.set(key, { el: sliderEl, label: label || key });
    const ccKey = `ch${channel}_cc${cc}`;
    _midiMappings[ccKey] = { cc: Number(cc), channel: Number(channel), targetKey: key, label: label || key };
    _saveMidiMappings();
    return _midiMappings[ccKey];
  }

  function clearMidiMapping(targetKey) {
    let removed = 0;
    for (const k of Object.keys(_midiMappings)) {
      if (_midiMappings[k]?.targetKey === targetKey || k === targetKey) {
        delete _midiMappings[k];
        removed++;
      }
    }
    _saveMidiMappings();
    return removed;
  }

  function getMidiMappings() {
    return deepClone(_midiMappings);
  }

  function simulateMidiCC(cc, value127, channel = 1) {
    return _dispatchMidiLearnCC({ cc: Number(cc), value: clamp(Number(value127), 0, 127), norm: clamp(Number(value127), 0, 127) / 127, channel: Number(channel), device: 'Virtual' });
  }

  function enableMidiLearn(sliderEl, label = '') {
    if (!IS_BROWSER || !sliderEl) return null;
    ensureStyles();
    const key = _sliderKey(sliderEl, label);
    const lbl = label || sliderEl.getAttribute('aria-label') || sliderEl.title || sliderEl.id || 'Parameter';
    _sliderRegistry.set(key, { el: sliderEl, label: lbl });
    if (sliderEl.dataset.apxMidiLearnBound === '1') return key;
    sliderEl.dataset.apxMidiLearnBound = '1';
    if (!sliderEl.title) sliderEl.title = `${lbl} (Right-click for MIDI Learn)`;

    sliderEl.addEventListener('contextmenu', (e) => {
      e.preventDefault();
      e.stopPropagation();
      _closeContextMenus();
      const existing = _findMappingForTarget(key);
      const menu = document.createElement('div');
      menu.className = 'apx-ctx-menu';
      menu.style.left = `${Math.min(window.innerWidth - 230, e.clientX)}px`;
      menu.style.top = `${Math.min(window.innerHeight - 160, e.clientY)}px`;
      menu.innerHTML = `
        <div style="font-family:var(--mono,monospace);font-size:9.5px;color:var(--amber,#fbbf24);padding:3px 8px;font-weight:700">🎛 MIDI LEARN · ${esc(lbl)}</div>
        <div class="apx-ctx-sep"></div>
        <div class="apx-ctx-item" data-act="learn"><span>🔴 Learn Hardware CC Knob</span><span class="apx-kbd-badge">MOVE</span></div>
        <div class="apx-ctx-item" data-act="manual"><span>🔢 Assign CC Number Manually…</span></div>
        ${existing ? `<div class="apx-ctx-item" data-act="clear" style="color:#fda4af"><span>✕ Clear Binding (CC #${existing.cc} Ch${existing.channel})</span></div>` : `<div style="padding:4px 9px;color:var(--muted,#8b9bb8);font-size:10px">Not mapped yet</div>`}
      `;
      menu.querySelector('[data-act="learn"]').onclick = async () => {
        _closeContextMenus();
        if (_activeLearnTarget?.el) _activeLearnTarget.el.classList.remove('apx-midi-learning');
        _activeLearnTarget = { key, el: sliderEl, label: lbl };
        sliderEl.classList.add('apx-midi-learning');
        if (!midiController.access) await midiController.connect().catch(() => {});
        notify(`🎛 Move any MIDI knob to bind → ${lbl} (Esc to cancel)`);
      };
      menu.querySelector('[data-act="manual"]').onclick = () => {
        _closeContextMenus();
        const raw = window.prompt(`Enter MIDI CC number (0–127) for "${lbl}":`, existing ? String(existing.cc) : '74');
        if (raw == null) return;
        const ccNum = parseInt(raw, 10);
        if (Number.isFinite(ccNum) && ccNum >= 0 && ccNum <= 127) {
          bindMidiCC(ccNum, sliderEl, lbl, 1);
          notify(`🎛 Bound CC #${ccNum} → ${lbl}`);
        }
      };
      const clr = menu.querySelector('[data-act="clear"]');
      if (clr) {
        clr.onclick = () => {
          _closeContextMenus();
          clearMidiMapping(key);
          notify(`Cleared MIDI binding for ${lbl}`);
        };
      }
      document.body.appendChild(menu);
      const dismiss = (ev) => {
        if (!menu.contains(ev.target)) { menu.remove(); document.removeEventListener('mousedown', dismiss); }
      };
      setTimeout(() => document.addEventListener('mousedown', dismiss), 0);
    });
    return key;
  }

  function enableMidiLearnAll(rootEl = null) {
    if (!IS_BROWSER) return 0;
    const host = rootEl || document;
    const sliders = host.querySelectorAll('input[type="range"]');
    let count = 0;
    sliders.forEach((sl, idx) => {
      const rowLabel = sl.closest('.row, .apx-param-row')?.querySelector('label')?.textContent?.trim();
      enableMidiLearn(sl, rowLabel || sl.id || `Slider ${idx + 1}`);
      count++;
    });
    return count;
  }

  // ==================== FEATURE 88: TRACK FREEZE / BOUNCE-IN-PLACE ====================
  async function freezeTrack(track, comp = null, engine = null) {
    if (!track) return { ok: false, error: 'Missing track' };
    if (track.frozen) return { ok: true, alreadyFrozen: true, track };

    const bpm = Math.max(40, Number(comp?.bpm) || 124);
    const bars = Math.max(4, Number(comp?.bars) || 16);
    const beatSec = 60 / bpm;
    const notes = Array.isArray(track.notes) ? track.notes : [];

    // Preserve complete original MIDI & synth definition for lossless 1-click Unfreeze
    track._frozenBackup = deepClone({
      type: track.type,
      notes,
      catId: track.catId,
      bank: track.bank,
      key: track.key,
      synthKind: track.synthKind,
      synth_patch: track.synth_patch,
      automation: track.automation || [],
      layeredInstruments: track.layeredInstruments || [],
      sampleKey: track.sampleKey || '',
      sampleUrl: track.sampleUrl || '',
      sampleStartBeat: track.sampleStartBeat || 0,
      sampleDurSec: track.sampleDurSec || 0,
      samplePeaks: track.samplePeaks || null,
      name: track.name,
      icon: track.icon,
    });

    const minBeat = notes.length ? Math.max(0, Math.floor(notes.reduce((m, n) => Math.min(m, +n.b || 0), Infinity))) : 0;
    const maxBeat = notes.length
      ? Math.max(minBeat + 4, Math.ceil(notes.reduce((m, n) => Math.max(m, (+n.b || 0) + (+n.d || 0.5)), 0)))
      : bars * 4;
    const durBeats = Math.max(4, maxBeat - minBeat);
    const durSec = Math.max(1.0, durBeats * beatSec + Math.min(1.8, Number(track.release) || 0.6));
    const sampleKey = `frozen_${track.uid || Date.now().toString(36)}`;
    let peaks = null;

    // Offline Web Audio synthesis bounce when in browser
    const OfflineCtx = IS_BROWSER && (window.OfflineAudioContext || window.webkitOfflineAudioContext);
    if (OfflineCtx && durSec <= 120) {
      try {
        const sr = 24000;
        const frameCount = Math.max(sr, Math.floor(sr * durSec));
        const oac = new OfflineCtx(2, frameCount, sr);
        const master = oac.createGain();
        master.gain.value = clamp(Number(track.vol ?? 0.85) * 0.45, 0.05, 0.9);
        const lp = oac.createBiquadFilter();
        lp.type = 'lowpass';
        lp.frequency.value = clamp(Number(track.cutoff) || 5200, 180, 14000);
        master.connect(lp);
        lp.connect(oac.destination);

        const isBass = /reese|bass|moog|kick|sub/i.test(`${track.catId} ${track.synthKind} ${track.name}`);
        for (const n of notes) {
          const t0 = Math.max(0, ((+n.b || 0) - minBeat) * beatSec);
          const dSec = Math.max(0.06, (+n.d || 0.5) * beatSec);
          const freq = 440 * Math.pow(2, ((+n.n || 60) - 69) / 12);
          const osc = oac.createOscillator();
          osc.type = isBass ? 'sawtooth' : 'triangle';
          osc.frequency.setValueAtTime(freq, t0);
          const env = oac.createGain();
          const gainPeak = (velTo127(n.vel ?? n.v) / 127) * 0.35;
          env.gain.setValueAtTime(0.0001, t0);
          env.gain.linearRampToValueAtTime(gainPeak, t0 + 0.012);
          env.gain.exponentialRampToValueAtTime(0.0001, Math.min(durSec - 0.01, t0 + dSec + 0.25));
          osc.connect(env);
          env.connect(master);
          osc.start(t0);
          osc.stop(Math.min(durSec, t0 + dSec + 0.28));
        }

        const rendered = await oac.startRendering();
        if (engine && engine.bufCache && typeof engine.bufCache.set === 'function') {
          engine.bufCache.set(sampleKey, rendered);
        }
        const ch = rendered.getChannelData(0);
        const bins = 140;
        const step = Math.max(1, Math.floor(ch.length / bins));
        peaks = [];
        for (let i = 0; i < bins; i++) {
          let pk = 0;
          const start = i * step;
          const end = Math.min(ch.length, start + step);
          for (let j = start; j < end; j++) {
            const a = Math.abs(ch[j]);
            if (a > pk) pk = a;
          }
          peaks.push(Math.round(clamp(pk * 1.4, 0.04, 1.0) * 100) / 100);
        }
      } catch (_) {}
    }

    // Deterministic peak fallback (works in headless/Node or if OfflineAudioContext unavailable)
    if (!peaks) {
      const bins = 120;
      peaks = new Array(bins).fill(0.06);
      for (const n of notes) {
        const startRatio = clamp(((+n.b || 0) - minBeat) / durBeats, 0, 0.99);
        const endRatio = clamp((((+n.b || 0) + (+n.d || 0.5)) - minBeat) / durBeats, startRatio + 0.01, 1);
        const i0 = Math.floor(startRatio * bins);
        const i1 = Math.min(bins - 1, Math.ceil(endRatio * bins));
        const amp = clamp(0.2 + (velTo127(n.vel ?? n.v) / 127) * 0.78, 0.15, 0.98);
        for (let i = i0; i <= i1; i++) {
          peaks[i] = Math.max(peaks[i], Math.round(amp * 100) / 100);
        }
      }
    }

    track.frozen = true;
    track.type = 'audio_sample';
    track.sampleKey = sampleKey;
    track.sampleUrl = '';
    track.sampleStartBeat = minBeat;
    track.sampleDurSec = Math.round(durSec * 100) / 100;
    track.samplePeaks = peaks;
    track.notes = [];
    if (!String(track.name || '').startsWith('❄️')) {
      track.name = `❄️ ${track.name} [Frozen]`;
    }

    recordHistory(`Freeze Track: ${track._frozenBackup.name}`, comp);
    return { ok: true, track, sampleKey, durSec: track.sampleDurSec, peaks };
  }

  function unfreezeTrack(track, comp = null) {
    if (!track || !track._frozenBackup) {
      return { ok: false, error: 'Track is not frozen or missing backup' };
    }
    const b = deepClone(track._frozenBackup);
    Object.assign(track, b);
    delete track._frozenBackup;
    track.frozen = false;
    recordHistory(`Unfreeze Track: ${track.name}`, comp);
    return { ok: true, track };
  }

  // ==================== FEATURE 81 & 87: INSTRUMENT EDITOR + TRACK CUSTOMIZER MODAL ====================
  let _auditionEngine = null;
  async function _auditionNote(track, midi, engine) {
    const eng = engine || _auditionEngine;
    if (eng && typeof eng.triggerInstrument === 'function') {
      try {
        await eng.ensureReady();
        eng.triggerInstrument(track, midi, 108, 0.65);
        return;
      } catch (_) {}
    }
    if (getSuite()?.AetherConcertEngine && !_auditionEngine) {
      try {
        _auditionEngine = new (getSuite().AetherConcertEngine)();
        await _auditionEngine.ensureReady();
        _auditionEngine.triggerInstrument(track, midi, 108, 0.65);
        return;
      } catch (_) {}
    }
    // Lightweight WebAudio fallback tone
    if (IS_BROWSER && (window.AudioContext || window.webkitAudioContext)) {
      try {
        const AC = window.AudioContext || window.webkitAudioContext;
        const ac = new AC();
        const osc = ac.createOscillator();
        const flt = ac.createBiquadFilter();
        const g = ac.createGain();
        osc.type = track.type === 'synth' ? 'sawtooth' : 'triangle';
        osc.frequency.value = 440 * Math.pow(2, (midi - 69) / 12);
        flt.type = 'lowpass';
        flt.frequency.value = clamp(Number(track.cutoff) || 3200, 120, 16000);
        flt.Q.value = clamp(Number(track.resonance) || 1.2, 0.5, 16);
        const now = ac.currentTime;
        const atk = clamp(Number(track.attack) || 0.015, 0.002, 1.5);
        const rel = clamp(Number(track.release) || 0.45, 0.05, 2.5);
        g.gain.setValueAtTime(0.0001, now);
        g.gain.linearRampToValueAtTime(0.24, now + atk);
        g.gain.exponentialRampToValueAtTime(0.0001, now + atk + rel);
        osc.connect(flt); flt.connect(g); g.connect(ac.destination);
        osc.start(now); osc.stop(now + atk + rel + 0.05);
        setTimeout(() => ac.close().catch(() => {}), (atk + rel + 0.15) * 1000);
      } catch (_) {}
    }
  }

  function openInstrumentEditor(track, opts = {}) {
    if (!IS_BROWSER || !track) return null;
    ensureStyles();
    const existing = document.getElementById('aether-inst-editor-modal');
    if (existing) existing.remove();

    const catalog = getCatalog();
    const onChange = () => {
      if (typeof opts.onChange === 'function') opts.onChange(track);
    };

    // Ensure defaults exist cleanly on track object
    if (track.cutoff == null) track.cutoff = 4200;
    if (track.resonance == null) track.resonance = 1.2;
    if (track.drive == null) track.drive = 0.25;
    if (track.wobble == null) track.wobble = 0.15;
    if (track.attack == null) track.attack = 0.015;
    if (track.release == null) track.release = 0.85;
    if (track.vibrato == null) track.vibrato = 0.25;
    if (track.divisi == null) track.divisi = 0.4;
    if (track.highpassHz == null) track.highpassHz = 0;
    if (track.sidechainDepth == null) track.sidechainDepth = 0;
    if (track.sx == null) track.sx = 0.5;
    if (track.sy == null) track.sy = 0.65;

    let auditionOctave = 4; // C4..B5

    const backdrop = document.createElement('div');
    backdrop.id = 'aether-inst-editor-modal';
    backdrop.className = 'apx-backdrop';

    const catOptions = catalog.map((c) => (
      `<option value="${esc(c.id)}" ${c.id === track.catId ? 'selected' : ''}>${esc(c.icon)} ${esc(c.name)} [${esc(c.type)}]</option>`
    )).join('');

    const modal = document.createElement('div');
    modal.className = 'apx-modal';
    modal.style.width = '780px';
    modal.innerHTML = `
      <div class="apx-hdr">
        <h3>
          <span id="apxEdDot" style="width:11px;height:11px;border-radius:50%;display:inline-block;background:${esc(track.col || '#fbbf24')}"></span>
          <span id="apxEdTitle">${esc(track.icon || '🎹')} ${esc(track.name || 'Track')}</span>
          <span class="apx-kbd-badge" id="apxEdType">${esc((track.type || 'synth').toUpperCase())}</span>
        </h3>
        <div style="display:flex;gap:6px;align-items:center">
          <button type="button" class="apx-btn mini cyan" id="apxBtnFreeze">${track.frozen ? '🔥 Unfreeze' : '❄️ Freeze Track'}</button>
          <button type="button" class="apx-btn mini" id="apxBtnClose">✕ Esc</button>
        </div>
      </div>

      <div class="apx-body">
        <!-- Instrument Selector + Inline Customizer -->
        <div class="apx-grid-2" style="margin-bottom:12px">
          <div style="background:rgba(7,10,18,0.55);border:1px solid var(--line,#232d45);border-radius:8px;padding:10px">
            <div style="font-family:var(--mono,monospace);font-size:9.5px;color:var(--cyan,#38bdf8);margin-bottom:6px;font-weight:700">🎛 INSTRUMENT / SYNTH SOURCE</div>
            <select id="apxInstSel" class="apx-select" style="width:100%;margin-bottom:8px">${catOptions}</select>
            <div style="display:flex;gap:6px;align-items:center;margin-bottom:6px">
              <label style="font-size:10px;color:var(--muted,#8b9bb8);width:54px">Rename</label>
              <input type="text" id="apxNameInp" class="apx-input" style="flex:1" value="${esc(track.name || '')}" placeholder="Track name..." />
            </div>
            <div style="display:flex;gap:5px;flex-wrap:wrap">
              <button type="button" class="apx-btn mini amber" id="apxNavSynth">🎹 Open Full Synth (studio.html)</button>
              <button type="button" class="apx-btn mini violet" id="apxNavOrch">🎻 Open Full Orchestra (orchestra.html)</button>
            </div>
          </div>

          <div style="background:rgba(7,10,18,0.55);border:1px solid var(--line,#232d45);border-radius:8px;padding:10px">
            <div style="font-family:var(--mono,monospace);font-size:9.5px;color:var(--amber,#fbbf24);margin-bottom:6px;font-weight:700">🎨 TRACK COLOR &amp; ICON CUSTOMIZER</div>
            <div class="apx-swatches" id="apxColorSwatches" style="margin-bottom:8px"></div>
            <div class="apx-icons" id="apxIconPicker"></div>
          </div>
        </div>

        <!-- Synth & Sculpting Parameters -->
        <div style="font-family:var(--mono,monospace);font-size:9.5px;color:var(--emerald,#34d399);margin-bottom:6px;font-weight:700;display:flex;justify-content:space-between">
          <span>🎚 LIVE SYNTH &amp; MIX PARAMETERS</span>
          <span style="color:var(--muted,#8b9bb8);font-weight:400">Right-click any slider for MIDI Learn</span>
        </div>
        <div class="apx-grid-2" id="apxParamGrid" style="margin-bottom:12px"></div>

        <!-- Live Audition Mini Keyboard -->
        <div style="background:rgba(7,10,18,0.55);border:1px solid var(--line,#232d45);border-radius:8px;padding:10px">
          <div style="display:flex;align-items:center;justify-content:space-between;margin-bottom:4px">
            <span style="font-family:var(--mono,monospace);font-size:9.5px;color:var(--cyan,#38bdf8);font-weight:700">🎹 LIVE AUDITION KEYBOARD</span>
            <div style="display:flex;align-items:center;gap:6px">
              <button type="button" class="apx-btn mini" id="apxOctDn">Oct -</button>
              <span id="apxOctLbl" style="font-family:var(--mono,monospace);font-size:10px;color:var(--amber,#fbbf24)">C4–B5</span>
              <button type="button" class="apx-btn mini" id="apxOctUp">Oct +</button>
            </div>
          </div>
          <div class="apx-kbd" id="apxMiniKbd"></div>
        </div>
      </div>

      <div class="apx-ftr">
        <div style="display:flex;gap:6px;flex-wrap:wrap">
          <a class="apx-btn mini" id="apxLinkMelody" href="melody.html?composition=active&track=${encodeURIComponent(track.uid || '')}">🎵 Edit Melody</a>
          <a class="apx-btn mini violet" id="apxLinkFx" href="effects.html?track=${encodeURIComponent(track.uid || '')}">✨ Effects Rack</a>
        </div>
        <div style="display:flex;gap:6px">
          <button type="button" class="apx-btn primary" id="apxBtnDone">✓ Done</button>
        </div>
      </div>
    `;
    backdrop.appendChild(modal);
    document.body.appendChild(backdrop);

    // Parameter Definitions
    const PARAMS = [
      { key: 'cutoff',         label: 'Cutoff Hz',   min: 120,   max: 16000, step: 20,    fmt: (v) => `${Math.round(v)}Hz` },
      { key: 'resonance',      label: 'Resonance Q', min: 0.5,   max: 18,    step: 0.1,   fmt: (v) => `${v.toFixed(1)}Q` },
      { key: 'drive',          label: 'Drive',       min: 0,     max: 1,     step: 0.02,  fmt: (v) => `${Math.round(v * 100)}%` },
      { key: 'wobble',         label: 'Wobble',      min: 0,     max: 1,     step: 0.02,  fmt: (v) => `${Math.round(v * 100)}%` },
      { key: 'attack',         label: 'Attack',      min: 0.002, max: 2.0,   step: 0.005, fmt: (v) => `${Math.round(v * 1000)}ms` },
      { key: 'release',        label: 'Release',     min: 0.05,  max: 4.0,   step: 0.05,  fmt: (v) => `${v.toFixed(2)}s` },
      { key: 'vibrato',        label: 'Vibrato',     min: 0,     max: 1,     step: 0.02,  fmt: (v) => `${Math.round(v * 100)}%` },
      { key: 'divisi',         label: 'Divisi',      min: 0,     max: 1,     step: 0.02,  fmt: (v) => `${Math.round(v * 100)}%` },
      { key: 'highpassHz',     label: 'Highpass',    min: 0,     max: 600,   step: 5,     fmt: (v) => v > 20 ? `${Math.round(v)}Hz` : 'OFF' },
      { key: 'sidechainDepth', label: 'Sidechain',   min: 0,     max: 0.96,  step: 0.02,  fmt: (v) => `${Math.round(v * 100)}%` },
      { key: 'sx',             label: 'Stage X (L↔R)', min: 0.05, max: 0.95, step: 0.01,  fmt: (v) => Math.abs(v - 0.5) < 0.04 ? 'C' : (v < 0.5 ? `L${Math.round((0.5 - v) * 200)}` : `R${Math.round((v - 0.5) * 200)}`) },
      { key: 'sy',             label: 'Stage Y',     min: 0.1,   max: 1.0,   step: 0.02,  fmt: (v) => `${Math.round(v * 100)}%` },
    ];

    const paramGrid = modal.querySelector('#apxParamGrid');
    const sliderEls = {};
    for (const p of PARAMS) {
      const row = document.createElement('div');
      row.className = 'apx-param-row';
      const initVal = clamp(Number(track[p.key] ?? p.min), p.min, p.max);
      row.innerHTML = `
        <label>${esc(p.label)}</label>
        <input type="range" min="${p.min}" max="${p.max}" step="${p.step}" value="${initVal}" data-midi-key="inst_${esc(track.uid || 'tr')}_${esc(p.key)}" />
        <span class="apx-val">${esc(p.fmt(initVal))}</span>
      `;
      const sl = row.querySelector('input');
      const vl = row.querySelector('.apx-val');
      sliderEls[p.key] = { sl, vl, p };
      enableMidiLearn(sl, `${track.name || 'Track'} · ${p.label}`);
      sl.oninput = () => {
        const num = parseFloat(sl.value);
        track[p.key] = num;
        if (p.key === 'sx') track.pan = (num - 0.5) * 1.82;
        vl.textContent = p.fmt(num);
        onChange();
      };
      paramGrid.appendChild(row);
    }

    function syncHeader() {
      modal.querySelector('#apxEdDot').style.background = track.col || '#fbbf24';
      modal.querySelector('#apxEdTitle').textContent = `${track.icon || '🎹'} ${track.name || 'Track'}`;
      modal.querySelector('#apxEdType').textContent = (track.frozen ? '❄️ FROZEN' : (track.type || 'synth').toUpperCase());
      modal.querySelector('#apxBtnFreeze').textContent = track.frozen ? '🔥 Unfreeze' : '❄️ Freeze Track';
    }

    // Color swatches
    const swHost = modal.querySelector('#apxColorSwatches');
    function renderSwatches() {
      swHost.innerHTML = '';
      for (const col of TRACK_COLORS) {
        const d = document.createElement('div');
        d.className = 'apx-swatch' + (track.col === col ? ' sel' : '');
        d.style.background = col;
        d.title = col;
        d.onclick = () => {
          track.col = col;
          renderSwatches();
          syncHeader();
          onChange();
        };
        swHost.appendChild(d);
      }
    }
    renderSwatches();

    // Icon picker
    const icHost = modal.querySelector('#apxIconPicker');
    function renderIcons() {
      icHost.innerHTML = '';
      for (const ic of TRACK_ICONS) {
        const b = document.createElement('button');
        b.type = 'button';
        b.className = 'apx-icon-btn' + (track.icon === ic ? ' sel' : '');
        b.textContent = ic;
        b.onclick = () => {
          track.icon = ic;
          renderIcons();
          syncHeader();
          onChange();
        };
        icHost.appendChild(b);
      }
    }
    renderIcons();

    // Name input
    const nameInp = modal.querySelector('#apxNameInp');
    nameInp.oninput = () => {
      track.name = nameInp.value;
      syncHeader();
      onChange();
    };

    // Instrument selector switch
    const instSel = modal.querySelector('#apxInstSel');
    instSel.onchange = () => {
      const cat = catalog.find((c) => c.id === instSel.value);
      if (!cat) return;
      const prevDefault = catalog.find((c) => c.id === track.catId);
      track.catId = cat.id;
      track.type = cat.type;
      track.bank = cat.bank;
      track.key = cat.key;
      track.synthKind = cat.synthKind;
      track.sustain = cat.sustain;
      if (cat.release != null) track.release = cat.release;
      if (cat.cutoff != null) track.cutoff = cat.cutoff;
      if (cat.drive != null) track.drive = cat.drive;
      if (cat.wobble != null) track.wobble = cat.wobble;
      if (cat.highpassHz != null) track.highpassHz = cat.highpassHz;
      if (cat.sidechainDepth != null) track.sidechainDepth = cat.sidechainDepth;
      track.sidechainTrigger = !!cat.sidechainTrigger;
      if (!prevDefault || track.name === prevDefault.name) {
        track.name = cat.name;
        nameInp.value = cat.name;
      }
      track.icon = cat.icon;
      track.col = cat.col;
      for (const [k, obj] of Object.entries(sliderEls)) {
        const v = clamp(Number(track[k] ?? obj.p.min), obj.p.min, obj.p.max);
        obj.sl.value = String(v);
        obj.vl.textContent = obj.p.fmt(v);
      }
      renderSwatches();
      renderIcons();
      syncHeader();
      onChange();
      notify(`Switched instrument → ${cat.icon} ${cat.name}`);
    };

    // Mini Keyboard (2 Octaves)
    const kbdEl = modal.querySelector('#apxMiniKbd');
    const octLbl = modal.querySelector('#apxOctLbl');
    const WHITE_OFFS = [0, 2, 4, 5, 7, 9, 11];
    const BLACK_MAP = { 0: 1, 1: 3, 3: 6, 4: 8, 5: 10 }; // whiteIdx within octave -> semitone

    function renderMiniKbd() {
      kbdEl.innerHTML = '';
      const baseMidi = (auditionOctave + 1) * 12;
      octLbl.textContent = `C${auditionOctave}–B${auditionOctave + 1}`;
      const totalWhites = 14;
      for (let wi = 0; wi < totalWhites; wi++) {
        const oct = Math.floor(wi / 7);
        const deg = wi % 7;
        const midi = baseMidi + oct * 12 + WHITE_OFFS[deg];
        const wk = document.createElement('div');
        wk.className = 'apx-wk';
        wk.textContent = deg === 0 ? `C${auditionOctave + oct}` : '';
        wk.onmousedown = () => {
          wk.classList.add('hit');
          _auditionNote(track, midi, opts.engine);
          setTimeout(() => wk.classList.remove('hit'), 180);
        };
        kbdEl.appendChild(wk);
      }
      for (let wi = 0; wi < totalWhites; wi++) {
        const oct = Math.floor(wi / 7);
        const deg = wi % 7;
        if (BLACK_MAP[deg] != null) {
          const midi = baseMidi + oct * 12 + BLACK_MAP[deg];
          const bk = document.createElement('div');
          bk.className = 'apx-bk';
          bk.style.left = `${((wi + 0.68) / totalWhites) * 100}%`;
          bk.onmousedown = (e) => {
            e.stopPropagation();
            bk.classList.add('hit');
            _auditionNote(track, midi, opts.engine);
            setTimeout(() => bk.classList.remove('hit'), 180);
          };
          kbdEl.appendChild(bk);
        }
      }
    }
    renderMiniKbd();
    modal.querySelector('#apxOctDn').onclick = () => { auditionOctave = clamp(auditionOctave - 1, 1, 6); renderMiniKbd(); };
    modal.querySelector('#apxOctUp').onclick = () => { auditionOctave = clamp(auditionOctave + 1, 1, 6); renderMiniKbd(); };

    // Navigation to Full Synth / Orchestra with ?edit_track=<uid>
    async function navigateWithTrack(targetPage) {
      if (typeof opts.saveBeforeNav === 'function') {
        try { await opts.saveBeforeNav(); } catch (_) {}
      } else if (opts.composition && getSuite()?.DawClient?.saveProject) {
        try { await getSuite().DawClient.saveProject(opts.composition); } catch (_) {}
      }
      const q = `edit_track=${encodeURIComponent(track.uid || '')}&inst=${encodeURIComponent(track.catId || '')}`;
      window.location.href = `${targetPage}?${q}`;
    }
    modal.querySelector('#apxNavSynth').onclick = () => navigateWithTrack('studio.html');
    modal.querySelector('#apxNavOrch').onclick = () => navigateWithTrack('orchestra.html');

    // Freeze / Unfreeze button
    modal.querySelector('#apxBtnFreeze').onclick = async () => {
      if (track.frozen) {
        unfreezeTrack(track, opts.composition);
        notify(`🔥 Unfrozen track: ${track.name}`);
      } else {
        await freezeTrack(track, opts.composition, opts.engine);
        notify(`❄️ Frozen track in place: ${track.name}`);
      }
      nameInp.value = track.name;
      syncHeader();
      onChange();
    };

    function close() {
      document.removeEventListener('keydown', onEsc);
      backdrop.remove();
      if (typeof opts.onClose === 'function') opts.onClose(track);
    }
    function onEsc(e) {
      if (e.key === 'Escape') { e.preventDefault(); close(); }
    }
    document.addEventListener('keydown', onEsc);
    modal.querySelector('#apxBtnClose').onclick = close;
    modal.querySelector('#apxBtnDone').onclick = close;
    backdrop.addEventListener('mousedown', (e) => { if (e.target === backdrop) close(); });

    return { close, modal, track };
  }

  function openTrackCustomizer(track, opts = {}) {
    return openInstrumentEditor(track, opts);
  }

  function attachInstrumentDblClick(trackRowEl, track, opts = {}) {
    if (!IS_BROWSER || !trackRowEl || !track) return;
    ensureStyles();
    const target = trackRowEl.querySelector('.tr-name, .tr-dot, [data-inst-trigger]') || trackRowEl;
    target.title = 'Double-click to edit Instrument / Synth · Right-click for Track Customizer';

    const handler = (e) => {
      if (e.target && e.target.closest('button, input, select')) return;
      e.preventDefault();
      e.stopPropagation();
      openInstrumentEditor(track, opts);
    };

    // Bind on both icon/name and dot so double-clicking anywhere on the left instrument selector opens the Instrument Editor
    const triggers = trackRowEl.querySelectorAll('.tr-name, .tr-dot, [data-inst-trigger]');
    if (triggers.length) {
      triggers.forEach((el) => el.addEventListener('dblclick', handler));
    } else {
      trackRowEl.addEventListener('dblclick', handler);
    }

    // Right-click context menu for quick Track Customizer, Freeze, Duplicate, Open Synth/Orchestra
    trackRowEl.addEventListener('contextmenu', (e) => {
      if (e.target && e.target.closest('input[type="range"]')) return;
      e.preventDefault();
      e.stopPropagation();
      _closeContextMenus();
      const menu = document.createElement('div');
      menu.className = 'apx-ctx-menu';
      menu.style.left = `${Math.min(window.innerWidth - 230, e.clientX)}px`;
      menu.style.top = `${Math.min(window.innerHeight - 240, e.clientY)}px`;
      menu.innerHTML = `
        <div style="font-family:var(--mono,monospace);font-size:9.5px;color:var(--amber,#fbbf24);padding:3px 8px;font-weight:700">${esc(track.icon || '🎹')} ${esc((track.name || '').slice(0, 22))}</div>
        <div class="apx-ctx-sep"></div>
        <div class="apx-ctx-item" data-act="edit"><span>🎛 Edit Instrument / Synth</span><span class="apx-kbd-badge">2×CLK</span></div>
        <div class="apx-ctx-item" data-act="rename"><span>✏️ Quick Rename…</span></div>
        <div class="apx-ctx-item" data-act="freeze"><span>${track.frozen ? '🔥 Unfreeze Track' : '❄️ Freeze / Bounce-in-Place'}</span></div>
        <div class="apx-ctx-item" data-act="synth"><span>🎹 Open in Full Synth</span></div>
        <div class="apx-ctx-item" data-act="orch"><span>🎻 Open in Full Orchestra</span></div>
        ${typeof opts.onDuplicate === 'function' ? '<div class="apx-ctx-item" data-act="dup"><span>⧉ Duplicate Track</span><span class="apx-kbd-badge">⌘D</span></div>' : ''}
      `;
      menu.querySelector('[data-act="edit"]').onclick = () => { _closeContextMenus(); openInstrumentEditor(track, opts); };
      menu.querySelector('[data-act="rename"]').onclick = () => {
        _closeContextMenus();
        const next = window.prompt('Rename track:', track.name || '');
        if (next != null && next.trim()) {
          track.name = next.trim();
          opts.onChange?.(track);
        }
      };
      menu.querySelector('[data-act="freeze"]').onclick = async () => {
        _closeContextMenus();
        if (track.frozen) unfreezeTrack(track, opts.composition);
        else await freezeTrack(track, opts.composition, opts.engine);
        opts.onChange?.(track);
      };
      menu.querySelector('[data-act="synth"]').onclick = async () => {
        _closeContextMenus();
        if (typeof opts.saveBeforeNav === 'function') await opts.saveBeforeNav().catch(() => {});
        window.location.href = `studio.html?edit_track=${encodeURIComponent(track.uid || '')}&inst=${encodeURIComponent(track.catId || '')}`;
      };
      menu.querySelector('[data-act="orch"]').onclick = async () => {
        _closeContextMenus();
        if (typeof opts.saveBeforeNav === 'function') await opts.saveBeforeNav().catch(() => {});
        window.location.href = `orchestra.html?edit_track=${encodeURIComponent(track.uid || '')}&inst=${encodeURIComponent(track.catId || '')}`;
      };
      const dupEl = menu.querySelector('[data-act="dup"]');
      if (dupEl) dupEl.onclick = () => { _closeContextMenus(); opts.onDuplicate(track); };
      document.body.appendChild(menu);
      const dismiss = (ev) => { if (!menu.contains(ev.target)) { menu.remove(); document.removeEventListener('mousedown', dismiss); } };
      setTimeout(() => document.addEventListener('mousedown', dismiss), 0);
    });
  }

  // ==================== FEATURE 85: ARRANGEMENT LOOP BRACE REGION ====================
  const _loopSaved = loadUiState('loop_brace', { loopEnabled: false, loopStartBeat: 0, loopEndBeat: 16 });
  const _loopListeners = new Set();

  const loopController = {
    loopEnabled: !!_loopSaved.loopEnabled,
    loopStartBeat: Number(_loopSaved.loopStartBeat) || 0,
    loopEndBeat: Math.max(4, Number(_loopSaved.loopEndBeat) || 16),

    getState() {
      return {
        loopEnabled: this.loopEnabled,
        loopStartBeat: this.loopStartBeat,
        loopEndBeat: this.loopEndBeat,
      };
    },

    setLoop(startBeat, endBeat, enabled = true) {
      const s = Math.max(0, Number(startBeat) || 0);
      const e = Math.max(s + 1, Number(endBeat) || (s + 16));
      this.loopStartBeat = s;
      this.loopEndBeat = e;
      this.loopEnabled = !!enabled;
      saveUiState('loop_brace', this.getState());
      for (const cb of _loopListeners) { try { cb(this.getState()); } catch (_) {} }
      return this.getState();
    },

    toggleLoop(force) {
      this.loopEnabled = force != null ? !!force : !this.loopEnabled;
      saveUiState('loop_brace', this.getState());
      for (const cb of _loopListeners) { try { cb(this.getState()); } catch (_) {} }
      return this.getState();
    },

    clampBeat(beat, totalBeats = 64) {
      if (this.loopEnabled && beat >= this.loopEndBeat) {
        return this.loopStartBeat;
      }
      if (beat >= totalBeats) return 0;
      return beat;
    },

    onChange(cb) {
      _loopListeners.add(cb);
      return () => _loopListeners.delete(cb);
    },

    drawLoopOverlay(ctx, geom) {
      if (!ctx || !geom || !this.loopEnabled) return;
      const leftGutter = geom.leftGutter ?? 128;
      const pxPerBeat = geom.pxPerBeat ?? 16;
      const rulerH = geom.rulerH ?? 30;
      const x0 = leftGutter + this.loopStartBeat * pxPerBeat;
      const x1 = leftGutter + this.loopEndBeat * pxPerBeat;
      ctx.save();
      ctx.fillStyle = 'rgba(56, 189, 248, 0.16)';
      ctx.fillRect(x0, 0, Math.max(4, x1 - x0), rulerH);
      ctx.fillStyle = '#38bdf8';
      ctx.fillRect(x0, 0, Math.max(4, x1 - x0), 4);
      ctx.strokeStyle = 'rgba(56, 189, 248, 0.55)';
      ctx.lineWidth = 1.5;
      ctx.setLineDash([4, 3]);
      ctx.beginPath();
      ctx.moveTo(x0, rulerH); ctx.lineTo(x0, geom.H || 400);
      ctx.moveTo(x1, rulerH); ctx.lineTo(x1, geom.H || 400);
      ctx.stroke();
      ctx.restore();
    },

    mountLoopBar(containerEl, opts = {}) {
      if (!IS_BROWSER || !containerEl) return null;
      ensureStyles();
      const totalBars = Math.max(4, Number(opts.totalBars) || 16);
      const bar = document.createElement('div');
      bar.className = 'apx-bar';

      const render = () => {
        const sBar = Math.floor(this.loopStartBeat / 4) + 1;
        const eBar = Math.max(sBar, Math.ceil(this.loopEndBeat / 4));
        bar.innerHTML = `
          <button type="button" class="apx-btn mini ${this.loopEnabled ? 'cyan active' : ''}" data-act="toggle">🔁 LOOP: ${this.loopEnabled ? 'ON' : 'OFF'}</button>
          <span style="color:var(--muted,#8b9bb8)">Bars</span>
          <input type="number" class="apx-input" data-f="start" min="1" max="${totalBars}" value="${sBar}" style="width:48px;padding:2px 5px" />
          <span>→</span>
          <input type="number" class="apx-input" data-f="end" min="1" max="${totalBars}" value="${eBar}" style="width:48px;padding:2px 5px" />
          <button type="button" class="apx-btn mini" data-preset="0,16">1–4</button>
          <button type="button" class="apx-btn mini" data-preset="16,32">5–8</button>
          <button type="button" class="apx-btn mini" data-preset="32,64">9–16 Drop</button>
        `;
        bar.querySelector('[data-act="toggle"]').onclick = () => {
          this.toggleLoop();
          opts.onChange?.(this.getState());
        };
        const sInp = bar.querySelector('[data-f="start"]');
        const eInp = bar.querySelector('[data-f="end"]');
        const applyInputs = () => {
          const sb = Math.max(1, parseInt(sInp.value, 10) || 1);
          const eb = Math.max(sb, parseInt(eInp.value, 10) || sb);
          this.setLoop((sb - 1) * 4, eb * 4, true);
          opts.onChange?.(this.getState());
        };
        sInp.onchange = applyInputs;
        eInp.onchange = applyInputs;
        bar.querySelectorAll('[data-preset]').forEach((b) => {
          b.onclick = () => {
            const [a, c] = b.dataset.preset.split(',').map(Number);
            this.setLoop(a, Math.min(totalBars * 4, c), true);
            opts.onChange?.(this.getState());
          };
        });
      };
      render();
      const unsub = this.onChange(render);
      containerEl.appendChild(bar);
      return { el: bar, destroy: () => { unsub(); bar.remove(); } };
    },
  };

  // ==================== FEATURE 86: SONG STRUCTURE SECTION MARKERS BAR ====================
  const DEFAULT_SECTIONS = [
    { id: 'intro',  name: 'Intro',  startBeat: 0,  endBeat: 16, col: '#38bdf8' },
    { id: 'build',  name: 'Build',  startBeat: 16, endBeat: 32, col: '#fbbf24' },
    { id: 'drop1',  name: 'Drop 1', startBeat: 32, endBeat: 48, col: '#10b981' },
    { id: 'break',  name: 'Break',  startBeat: 48, endBeat: 56, col: '#a78bfa' },
    { id: 'drop2',  name: 'Drop 2', startBeat: 56, endBeat: 64, col: '#f43f5e' },
    { id: 'outro',  name: 'Outro',  startBeat: 64, endBeat: 80, col: '#94a3b8' },
  ];

  function getSectionsForBars(totalBars = 16, customSections = null) {
    if (Array.isArray(customSections) && customSections.length) return deepClone(customSections);
    const totalBeats = Math.max(16, Number(totalBars) * 4);
    if (totalBeats === 64) {
      return DEFAULT_SECTIONS.slice(0, 5).map((s) => ({ ...s }));
    }
    if (totalBeats < 64) {
      const q = totalBeats / 4;
      return [
        { id: 'intro', name: 'Intro', startBeat: 0, endBeat: q, col: '#38bdf8' },
        { id: 'build', name: 'Build', startBeat: q, endBeat: q * 2, col: '#fbbf24' },
        { id: 'drop1', name: 'Drop 1', startBeat: q * 2, endBeat: q * 3, col: '#10b981' },
        { id: 'outro', name: 'Outro', startBeat: q * 3, endBeat: totalBeats, col: '#94a3b8' },
      ];
    }
    return DEFAULT_SECTIONS.map((s) => ({ ...s, endBeat: Math.min(totalBeats, s.endBeat) }))
      .filter((s) => s.startBeat < totalBeats);
  }

  function mountSectionMarkersBar(containerEl, opts = {}) {
    if (!IS_BROWSER || !containerEl) return null;
    ensureStyles();
    let sections = getSectionsForBars(opts.totalBars || 16, opts.sections);
    let activeId = '';
    const bar = document.createElement('div');
    bar.className = 'apx-bar';

    const render = () => {
      bar.innerHTML = '<span style="color:var(--amber,#fbbf24);font-weight:700;margin-right:3px">🚩 SECTIONS:</span>';
      for (const sec of sections) {
        const b = document.createElement('button');
        b.type = 'button';
        b.className = 'apx-btn mini' + (sec.id === activeId ? ' active' : '');
        b.style.borderColor = sec.col;
        const b1 = Math.floor(sec.startBeat / 4) + 1;
        const b2 = Math.max(b1, Math.ceil(sec.endBeat / 4));
        b.textContent = `${sec.name} (${b1}–${b2})`;
        b.title = `Jump to ${sec.name} (Bar ${b1}) & loop Bars ${b1}–${b2}`;
        b.onclick = () => {
          activeId = sec.id;
          loopController.setLoop(sec.startBeat, sec.endBeat, true);
          opts.onJump?.(sec.startBeat, sec.endBeat, sec);
          render();
          notify(`🚩 Jumped & looped ${sec.name} (Bars ${b1}–${b2})`);
        };
        bar.appendChild(b);
      }
      const addBtn = document.createElement('button');
      addBtn.type = 'button';
      addBtn.className = 'apx-btn mini';
      addBtn.textContent = '+ Marker';
      addBtn.onclick = () => {
        const name = window.prompt('Section marker name:', 'Bridge');
        if (!name) return;
        const startBar = parseInt(window.prompt('Start bar (1-based):', '9') || '1', 10);
        const lenBars = parseInt(window.prompt('Length in bars:', '4') || '4', 10);
        const sb = Math.max(0, (startBar - 1) * 4);
        const eb = sb + Math.max(1, lenBars) * 4;
        sections.push({ id: `sec_${Date.now().toString(36)}`, name: name.trim(), startBeat: sb, endBeat: eb, col: '#c084fc' });
        sections.sort((a, b) => a.startBeat - b.startBeat);
        render();
      };
      bar.appendChild(addBtn);
    };
    render();
    containerEl.appendChild(bar);
    return {
      el: bar,
      setBars: (nBars) => { sections = getSectionsForBars(nBars); render(); },
      getSections: () => deepClone(sections),
      destroy: () => bar.remove(),
    };
  }

  // ==================== FEATURE 89: CLIPBOARD COPY, CUT, PASTE, DUPLICATE ====================
  const clipboard = {
    _buf: null, // { kind: 'track'|'notes', data, copiedAt }

    get() { return deepClone(this._buf); },

    copyTrack(track) {
      if (!track) return null;
      this._buf = { kind: 'track', data: deepClone(track), copiedAt: Date.now() };
      notify(`📋 Copied track: ${track.name}`);
      return this.get();
    },

    cutTrack(track, comp) {
      if (!track || !comp || !Array.isArray(comp.tracks)) return null;
      this.copyTrack(track);
      const idx = comp.tracks.findIndex((t) => t.uid === track.uid);
      if (idx >= 0) comp.tracks.splice(idx, 1);
      recordHistory(`Cut Track: ${track.name}`, comp);
      notify(`✂️ Cut track: ${track.name}`);
      return this.get();
    },

    pasteTrack(comp, opts = {}) {
      if (!this._buf || this._buf.kind !== 'track' || !comp || !Array.isArray(comp.tracks)) return null;
      const cloned = deepClone(this._buf.data);
      cloned.uid = `tr_${Date.now().toString(36)}_${Math.floor(Math.random() * 9999)}`;
      cloned.name = opts.name || `${cloned.name.replace(/\s*\(Copy\)$/i, '')} (Copy)`;
      const insertIdx = opts.afterUid
        ? comp.tracks.findIndex((t) => t.uid === opts.afterUid) + 1
        : comp.tracks.length;
      comp.tracks.splice(insertIdx > 0 ? insertIdx : comp.tracks.length, 0, cloned);
      recordHistory(`Paste Track: ${cloned.name}`, comp);
      notify(`📌 Pasted track: ${cloned.name}`);
      return cloned;
    },

    duplicateTrack(track, comp, opts = {}) {
      if (!track || !comp || !Array.isArray(comp.tracks)) return null;
      const cloned = deepClone(track);
      cloned.uid = `tr_${Date.now().toString(36)}_${Math.floor(Math.random() * 9999)}`;
      cloned.name = `${track.name.replace(/\s*\(Copy\)$/i, '')} (Copy)`;
      const idx = comp.tracks.findIndex((t) => t.uid === track.uid);
      comp.tracks.splice(idx >= 0 ? idx + 1 : comp.tracks.length, 0, cloned);
      recordHistory(`Duplicate Track: ${track.name}`, comp);
      notify(`⧉ Duplicated track: ${track.name}`);
      return cloned;
    },

    copyNotes(notes) {
      if (!Array.isArray(notes)) return null;
      this._buf = { kind: 'notes', data: deepClone(notes), copiedAt: Date.now() };
      notify(`📋 Copied ${notes.length} MIDI notes`);
      return this.get();
    },

    pasteNotes(targetTrack, atBeat = 0, comp = null) {
      if (!this._buf || this._buf.kind !== 'notes' || !targetTrack) return [];
      const src = deepClone(this._buf.data);
      if (!src.length) return [];
      const minB = src.reduce((m, n) => Math.min(m, +n.b || 0), Infinity);
      const offset = Math.max(0, Number(atBeat) || 0) - minB;
      const pasted = src.map((n) => ({
        ...n,
        b: Math.round(((+n.b || 0) + offset) * 1000) / 1000,
      }));
      targetTrack.notes = (targetTrack.notes || []).concat(pasted).sort((a, b) => a.b - b.b);
      recordHistory(`Paste ${pasted.length} Notes`, comp);
      notify(`📌 Pasted ${pasted.length} notes at Beat ${atBeat}`);
      return pasted;
    },

    attachShortcuts(getContext) {
      if (!IS_BROWSER || typeof getContext !== 'function') return () => {};
      const onKey = (e) => {
        if (isTypingTarget(e.target)) return;
        const mod = e.metaKey || e.ctrlKey;
        if (!mod) return;
        const k = (e.key || '').toLowerCase();
        if (!['c', 'x', 'v', 'd'].includes(k)) return;
        const ctx = getContext();
        if (!ctx || !ctx.comp) return;
        e.preventDefault();
        if (k === 'c' && ctx.selectedTrack) {
          this.copyTrack(ctx.selectedTrack);
        } else if (k === 'x' && ctx.selectedTrack) {
          this.cutTrack(ctx.selectedTrack, ctx.comp);
          ctx.onChange?.();
        } else if (k === 'v') {
          const added = this.pasteTrack(ctx.comp, { afterUid: ctx.selectedTrack?.uid });
          if (added) ctx.onChange?.(added);
        } else if (k === 'd' && ctx.selectedTrack) {
          const dup = this.duplicateTrack(ctx.selectedTrack, ctx.comp);
          if (dup) ctx.onChange?.(dup);
        }
      };
      window.addEventListener('keydown', onKey);
      return () => window.removeEventListener('keydown', onKey);
    },
  };

  // ==================== FEATURE 90: EUCLIDEAN RHYTHM & DARK SCI-FI MELODY GENERATOR ====================
  function computeEuclideanBits(steps = 16, pulses = 5, rotation = 0) {
    const n = Math.max(1, Math.min(256, Math.round(Number(steps) || 16)));
    const k = clamp(Math.round(Number(pulses) || 0), 0, n);
    if (k === 0) return new Array(n).fill(0);
    if (k === n) return new Array(n).fill(1);

    // Classic Bjorklund's algorithm
    let pattern = [];
    let counts = [];
    let remainders = [];
    let divisor = n - k;
    remainders.push(k);
    let level = 0;

    while (true) {
      counts.push(Math.floor(divisor / remainders[level]));
      remainders.push(divisor % remainders[level]);
      divisor = remainders[level];
      level++;
      if (remainders[level] <= 1) break;
    }
    counts.push(divisor);

    const build = (lvl) => {
      if (lvl === -1) {
        pattern.push(0);
      } else if (lvl === -2) {
        pattern.push(1);
      } else {
        for (let i = 0; i < counts[lvl]; i++) build(lvl - 1);
        if (remainders[lvl] !== 0) build(lvl - 2);
      }
    };
    build(level);

    // Rotate so first pulse starts at index 0 before user rotation
    const firstOne = pattern.indexOf(1);
    if (firstOne > 0) {
      pattern = pattern.slice(firstOne).concat(pattern.slice(0, firstOne));
    }

    const rot = (((Math.round(Number(rotation) || 0)) % n) + n) % n;
    if (rot !== 0) {
      pattern = pattern.slice(n - rot).concat(pattern.slice(0, n - rot));
    }
    return pattern;
  }

  function generateEuclideanPattern(steps = 16, pulses = 5, rotation = 0, midi = 36, vel = 112, opts = {}) {
    const bits = computeEuclideanBits(steps, pulses, rotation);
    const stepBeats = Number(opts.stepBeats) > 0 ? Number(opts.stepBeats) : 0.25;
    const dur = Number(opts.dur) > 0 ? Number(opts.dur) : Math.max(0.08, Math.round(stepBeats * 0.85 * 1000) / 1000);
    const cycles = Math.max(1, Math.round(Number(opts.cycles) || 1));
    const baseVel = clamp(velTo127(vel), 1, 127);
    const noteNum = clamp(Math.round(Number(midi) || 36), 0, 127);
    const accent = opts.accentDownbeat !== false;
    const notes = [];

    for (let c = 0; c < cycles; c++) {
      for (let i = 0; i < bits.length; i++) {
        if (bits[i]) {
          const b = Math.round((c * bits.length + i) * stepBeats * 1000) / 1000;
          const v = accent && (i === 0 || i % 4 === 0) ? Math.min(127, baseVel + 10) : Math.max(1, baseVel - (i % 2 === 1 ? 10 : 0));
          notes.push({ b, d: dur, n: noteNum, vel: v });
        }
      }
    }
    return notes;
  }

  function _makePrng(seed) {
    let s = (Number(seed) >>> 0) || 0x51f1a37d;
    return () => {
      s = (Math.imul(s, 1664525) + 1013904223) >>> 0;
      return s / 4294967296;
    };
  }

  function generateSciFiMelody(rootKey = 2, scale = 'phrygian', bars = 4, style = 'neuro_lead', opts = {}) {
    const rk = ((Math.round(Number(rootKey) || 0) % 12) + 12) % 12;
    const scaleId = getScales()[scale] ? scale : 'phrygian';
    const nBars = Math.max(1, Math.min(32, Math.round(Number(bars) || 4)));
    const rng = _makePrng(opts.seed != null ? opts.seed : (rk * 9973 + nBars * 313 + style.length * 131));
    const notes = [];

    const STYLE_CFG = {
      neuro_lead:          { octBase: 60, degPool: [0, 1, 2, 4, 5, 6, 7], rhythm: [0, 0.75, 1.5, 2.5, 3.25], baseVel: 104 },
      cyberpunk_arp:       { octBase: 60, degPool: [0, 2, 4, 6, 7, 9],    rhythm: [0, 0.5, 1, 1.5, 2, 2.5, 3, 3.5], baseVel: 92 },
      hans_zimmer_ostinato:{ octBase: 48, degPool: [0, 4, 5, 2, 6, 7],    rhythm: [0, 0.5, 1, 1.5, 2, 2.5, 3, 3.5], baseVel: 96 },
      dark_reese_bass:     { octBase: 24, degPool: [0, 0, 1, 3, 4, 5],    rhythm: [0, 2.5, 3.5], baseVel: 120 },
      ethereal_vocal:      { octBase: 60, degPool: [0, 2, 4, 5, 7],       rhythm: [0, 2.0, 3.0], baseVel: 94 },
      abyssal_pad:         { octBase: 48, degPool: [0, 2, 4, 6],          rhythm: [0], baseVel: 78 },
    };
    const cfg = STYLE_CFG[style] || STYLE_CFG.neuro_lead;

    // Generate a 2-bar signature motif then evolve it cleanly across bars
    const motif = cfg.rhythm.map((pos, idx) => ({
      pos,
      deg: cfg.degPool[Math.floor(rng() * cfg.degPool.length)],
      velOff: idx === 0 ? 12 : Math.round((rng() - 0.5) * 22),
    }));

    for (let bar = 0; bar < nBars; bar++) {
      const b0 = bar * 4;
      const isCadence = (bar === nBars - 1) || (bar % 4 === 3);
      for (let i = 0; i < motif.length; i++) {
        const m = motif[i];
        const nextPos = i < motif.length - 1 ? motif[i + 1].pos : 4.0;
        const maxDur = Math.max(0.15, nextPos - m.pos);
        const dur = style === 'cyberpunk_arp'
          ? Math.min(0.32, maxDur * 0.72)
          : style === 'abyssal_pad'
            ? 3.85
            : Math.round(maxDur * (0.78 + rng() * 0.18) * 100) / 100;

        let deg = m.deg;
        if (bar % 2 === 1 && rng() > 0.55) {
          deg = cfg.degPool[(cfg.degPool.indexOf(deg) + 1) % cfg.degPool.length];
        }
        if (isCadence && i === motif.length - 1) deg = 0; // Resolve home on final beat

        const midi = clamp(scaleNote(rk, scaleId, cfg.octBase, deg), 18, 108);
        const vel = clamp(cfg.baseVel + m.velOff + (bar >= nBars / 2 ? 6 : 0), 28, 127);

        if (style === 'abyssal_pad') {
          [0, 2, 4].forEach((chordOff) => {
            notes.push({
              b: b0,
              d: dur,
              n: clamp(scaleNote(rk, scaleId, cfg.octBase, deg + chordOff), 24, 96),
              vel,
            });
          });
        } else {
          notes.push({ b: Math.round((b0 + m.pos) * 1000) / 1000, d: Math.max(0.1, dur), n: midi, vel });
        }
      }
    }

    notes.sort((a, b) => a.b - b.b || a.n - b.n);
    return notes;
  }

  // ==================== FEATURE 91: DARK SCI-FI CHORD PROGRESSION LIBRARY ====================
  const DARK_PROGRESSIONS = [
    {
      id: 'dark_phrygian_neuro',
      name: 'Dark Phrygian Neuro',
      icon: '☢️',
      rootKey: 2, // D
      scale: 'phrygian',
      bpm: 172,
      voicing: 'power',
      degrees: [0, 1, 0, 6, 0, 1, 3, 1],
      roman: ['i', 'bII', 'i', 'bvii', 'i', 'bII', 'iv', 'bII'],
      description: 'Sinister half-step bII tension built for Neurofunk Reese bass & industrial sci-fi drops.',
    },
    {
      id: 'cyberpunk_dorian',
      name: 'Cyberpunk Dorian',
      icon: '⚡',
      rootKey: 2, // D
      scale: 'dorian',
      bpm: 124,
      voicing: '9th',
      degrees: [0, 3, 5, 4, 0, 3, 6, 4],
      roman: ['i9', 'IV7', 'vi', 'v7', 'i9', 'IV7', 'VII', 'v7'],
      description: 'Neon rain-slicked Blade Runner noir with lifted Dorian IV major sheen.',
    },
    {
      id: 'hans_zimmer_requiem',
      name: 'Hans Zimmer Requiem',
      icon: '🎻',
      rootKey: 2, // D
      scale: 'minor',
      bpm: 76,
      voicing: 'maj7_open',
      degrees: [0, 5, 2, 6, 0, 5, 3, 4],
      roman: ['i', 'VI', 'III', 'VII', 'i', 'VI', 'iv', 'v'],
      description: 'Monumental cinematic trailer harmony (Dm → Bb → F → C → Gm → A) for massive strings & brass.',
    },
    {
      id: 'abyssal_harmonic_minor',
      name: 'Abyssal Harmonic Minor',
      icon: '🌌',
      rootKey: 9, // A
      scale: 'harmonic_minor',
      bpm: 118,
      voicing: '7th',
      degrees: [0, 5, 3, 4, 0, 6, 3, 4],
      roman: ['i', 'VI', 'iv', 'V7', 'i', 'vii°7', 'iv', 'V7'],
      description: 'Gothic raised-7th gravitational pull for dark choir & sub-orbital bass.',
    },
    {
      id: 'liquid_soul',
      name: 'Liquid Soul',
      icon: '🌊',
      rootKey: 5, // F
      scale: 'minor',
      bpm: 174,
      voicing: '9th',
      degrees: [5, 6, 0, 2, 3, 4, 5, 6],
      roman: ['VI9', 'VII9', 'i9', 'III7', 'iv9', 'v7', 'VI9', 'VII9'],
      description: 'Lush rolling Liquid DnB extended 9th chords with uplifting melancholic momentum.',
    },
  ];

  function applyProgressionToComp(progId, comp, opts = {}) {
    const prog = typeof progId === 'string'
      ? DARK_PROGRESSIONS.find((p) => p.id === progId)
      : progId;
    if (!prog || !comp) return null;
    const bars = Math.max(4, Number(comp.bars) || 8);
    if (!opts.keepKey) comp.rootKey = prog.rootKey;
    comp.scale = prog.scale;
    if (opts.applyBpm && prog.bpm) comp.bpm = prog.bpm;
    const degs = [];
    for (let i = 0; i < bars; i++) {
      degs.push(prog.degrees[i % prog.degrees.length]);
    }
    comp.barDegrees = degs;
    recordHistory(`Apply Progression: ${prog.name}`, comp);
    return { prog, barDegrees: degs, scale: comp.scale, rootKey: comp.rootKey };
  }

  function generateProgressionNotes(progId, bars = 8, opts = {}) {
    const prog = typeof progId === 'string'
      ? DARK_PROGRESSIONS.find((p) => p.id === progId) || DARK_PROGRESSIONS[0]
      : progId;
    const rootKey = opts.rootKey != null ? opts.rootKey : prog.rootKey;
    const octBase = opts.octBase != null ? opts.octBase : 48;
    const voicing = opts.voicing || prog.voicing || '7th';
    const vel = velTo127(opts.vel ?? 86);
    const out = [];
    for (let bar = 0; bar < bars; bar++) {
      const deg = prog.degrees[bar % prog.degrees.length];
      let chNotes;
      if (getSuite()?.buildScaleChord) {
        chNotes = getSuite().buildScaleChord(rootKey, prog.scale, octBase, deg, voicing).notes;
      } else {
        chNotes = [0, 2, 4, 6].map((o) => scaleNote(rootKey, prog.scale, octBase, deg + o));
      }
      for (const n of chNotes) {
        out.push({ b: bar * 4, d: 3.85, n: clamp(n, 24, 96), vel });
      }
    }
    return out;
  }

  // ==================== FEATURE 92: MIDI CLIP QUICK-TRANSFORM SUITE ====================
  function transformNotes(notes, op, opts = {}) {
    if (!Array.isArray(notes)) return [];
    const cloned = notes.map((n) => ({
      ...n,
      b: Math.max(0, Number(n.b) || 0),
      d: Math.max(0.06, Number(n.d) || 0.5),
      n: clamp(Math.round(Number(n.n) || 60), 0, 127),
      vel: clamp(velTo127(n.vel != null ? n.vel : n.v), 1, 127),
    }));
    if (!cloned.length) return [];

    const round3 = (x) => Math.round(x * 1000) / 1000;

    switch (op) {
      case 'transpose': {
        const semi = Math.round(Number(opts.semitones ?? opts.amount ?? 12));
        return cloned.map((x) => ({ ...x, n: clamp(x.n + semi, 0, 127) }));
      }

      case 'invert': {
        const avg = cloned.reduce((s, x) => s + x.n, 0) / cloned.length;
        const axis = opts.axis != null ? Number(opts.axis) : Math.round(avg);
        return cloned.map((x) => ({ ...x, n: clamp(Math.round(axis * 2 - x.n), 0, 127) }));
      }

      case 'reverse': {
        const minB = cloned.reduce((m, x) => Math.min(m, x.b), Infinity);
        const maxEnd = cloned.reduce((m, x) => Math.max(m, x.b + x.d), 0);
        return cloned
          .map((x) => ({ ...x, b: Math.max(0, round3(minB + (maxEnd - (x.b + x.d)))) }))
          .sort((a, b) => a.b - b.b || a.n - b.n);
      }

      case 'double_time': {
        const origin = opts.preserveOrigin
          ? cloned.reduce((m, x) => Math.min(m, x.b), Infinity)
          : 0;
        return cloned.map((x) => ({
          ...x,
          b: round3(origin + (x.b - origin) * 0.5),
          d: Math.max(0.06, round3(x.d * 0.5)),
        }));
      }

      case 'half_time': {
        const origin = opts.preserveOrigin
          ? cloned.reduce((m, x) => Math.min(m, x.b), Infinity)
          : 0;
        return cloned.map((x) => ({
          ...x,
          b: round3(origin + (x.b - origin) * 2.0),
          d: round3(x.d * 2.0),
        }));
      }

      case 'legato': {
        const gap = Math.max(0, Number(opts.gap ?? 0.02));
        const sorted = cloned.slice().sort((a, b) => a.b - b.b || a.n - b.n);
        const distinctBeats = Array.from(new Set(sorted.map((x) => x.b))).sort((a, b) => a - b);
        const nextBeatMap = new Map();
        for (let i = 0; i < distinctBeats.length - 1; i++) {
          nextBeatMap.set(distinctBeats[i], distinctBeats[i + 1]);
        }
        return sorted.map((x) => {
          const nb = nextBeatMap.get(x.b);
          if (nb == null) return x;
          const span = Math.max(0.08, nb - x.b - gap);
          return { ...x, d: round3(span) };
        });
      }

      case 'vel_crescendo': {
        const startVel = clamp(velTo127(opts.startVel ?? 42), 1, 127);
        const endVel = clamp(velTo127(opts.endVel ?? 124), 1, 127);
        const minB = cloned.reduce((m, x) => Math.min(m, x.b), Infinity);
        const maxB = cloned.reduce((m, x) => Math.max(m, x.b), 0);
        const span = Math.max(0.0001, maxB - minB);
        return cloned.map((x, idx) => {
          const t = maxB === minB
            ? (cloned.length > 1 ? idx / (cloned.length - 1) : 1)
            : (x.b - minB) / span;
          const v = Math.round(startVel + (endVel - startVel) * t);
          return { ...x, vel: clamp(v, 1, 127) };
        });
      }

      case 'vel_humanize': {
        const amount = Math.max(1, Number(opts.amount ?? 14));
        const timingJitter = Math.max(0, Number(opts.timingJitter ?? 0));
        const rng = opts.seed != null ? _makePrng(opts.seed) : Math.random;
        return cloned.map((x) => {
          const dv = Math.round((rng() * 2 - 1) * amount);
          const db = timingJitter > 0 ? (rng() * 2 - 1) * timingJitter : 0;
          return {
            ...x,
            b: Math.max(0, round3(x.b + db)),
            vel: clamp(x.vel + dv, 1, 127),
          };
        });
      }

      default:
        return cloned;
    }
  }

  // ==================== FEATURE 93: STANDARD .MID (SMF TYPE 1) EXPORTER & IMPORTER ====================
  function _writeVLQ(value) {
    let v = Math.max(0, Math.round(value)) >>> 0;
    const bytes = [v & 0x7f];
    v >>>= 7;
    while (v > 0) {
      bytes.unshift((v & 0x7f) | 0x80);
      v >>>= 7;
    }
    return bytes;
  }

  function _u32be(v) {
    return [(v >>> 24) & 0xff, (v >>> 16) & 0xff, (v >>> 8) & 0xff, v & 0xff];
  }

  function _u16be(v) {
    return [(v >>> 8) & 0xff, v & 0xff];
  }

  function _asciiBytes(str) {
    const out = [];
    const s = String(str || '');
    for (let i = 0; i < s.length; i++) {
      const c = s.charCodeAt(i);
      out.push(c < 128 ? c : 0x3f);
    }
    return out;
  }

  function exportProjectToMidiBytes(comp) {
    const isArr = Array.isArray(comp);
    const tracks = isArr ? comp : (Array.isArray(comp?.tracks) ? comp.tracks : []);
    const bpm = Math.max(20, Math.min(300, Number((!isArr && comp?.bpm) || 120)));
    const projName = (!isArr && comp?.name) || 'Aetherplant Composition';
    const tpq = 480;

    const mtrkChunks = [];

    // Track 0: Conductor / Tempo / Time Signature Meta Track
    const usPerBeat = Math.round(60000000 / bpm);
    const projNameBytes = _asciiBytes(projName);
    const t0 = [
      // Track Name meta event (0xFF 0x03)
      0x00, 0xff, 0x03, ..._writeVLQ(projNameBytes.length), ...projNameBytes,
      // Time Signature 4/4 (0xFF 0x58 0x04 0x04 0x02 0x18 0x08)
      0x00, 0xff, 0x58, 0x04, 0x04, 0x02, 0x18, 0x08,
      // Set Tempo (0xFF 0x51 0x03 tt tt tt)
      0x00, 0xff, 0x51, 0x03, (usPerBeat >>> 16) & 0xff, (usPerBeat >>> 8) & 0xff, usPerBeat & 0xff,
      // End of Track (0xFF 0x2F 0x00)
      0x00, 0xff, 0x2f, 0x00,
    ];
    mtrkChunks.push([0x4d, 0x54, 0x72, 0x6b, ..._u32be(t0.length), ...t0]);

    // Channel pool skipping GM Drum Channel 9 for melodic tracks
    const melodicChannels = [0, 1, 2, 3, 4, 5, 6, 7, 8, 10, 11, 12, 13, 14, 15];
    let chCursor = 0;

    for (let ti = 0; ti < tracks.length; ti++) {
      const tr = tracks[ti];
      const notes = Array.isArray(tr?.notes) ? tr.notes : [];
      if (!notes.length && tr?.type === 'audio_sample') continue;

      const isDrum = /kick|drum|perc|timpani|hat|snare/i.test(`${tr.catId || ''} ${tr.name || ''}`);
      const ch = isDrum ? 9 : melodicChannels[chCursor++ % melodicChannels.length];
      const evs = [];

      for (const n of notes) {
        const startTick = Math.max(0, Math.round((Number(n.b) || 0) * tpq));
        const durTicks = Math.max(12, Math.round((Number(n.d) || 0.5) * tpq));
        const endTick = startTick + durTicks;
        const pitch = clamp(Math.round(Number(n.n) || 60), 0, 127);
        const vel = clamp(velTo127(n.vel != null ? n.vel : n.v), 1, 127);
        evs.push({ tick: startTick, order: 1, bytes: [0x90 | ch, pitch, vel] });
        evs.push({ tick: endTick,   order: 0, bytes: [0x80 | ch, pitch, 0x00] });
      }

      // Sort strictly by tick; Note Off (order=0) before Note On (order=1) at same tick
      evs.sort((a, b) => a.tick - b.tick || a.order - b.order);

      const tBytes = [];
      const trNameBytes = _asciiBytes(tr?.name || `Track ${ti + 1}`);
      tBytes.push(0x00, 0xff, 0x03, ..._writeVLQ(trNameBytes.length), ...trNameBytes);

      let lastTick = 0;
      for (const ev of evs) {
        const delta = Math.max(0, ev.tick - lastTick);
        tBytes.push(..._writeVLQ(delta), ...ev.bytes);
        lastTick = ev.tick;
      }
      tBytes.push(0x00, 0xff, 0x2f, 0x00);
      mtrkChunks.push([0x4d, 0x54, 0x72, 0x6b, ..._u32be(tBytes.length), ...tBytes]);
    }

    // MThd Header: 'MThd', length=6, format=1, nTracks, tpq=480
    const hdr = [
      0x4d, 0x54, 0x68, 0x64,
      ..._u32be(6),
      ..._u16be(1),
      ..._u16be(mtrkChunks.length),
      ..._u16be(tpq),
    ];

    const totalLen = hdr.length + mtrkChunks.reduce((s, c) => s + c.length, 0);
    const out = new Uint8Array(totalLen);
    out.set(hdr, 0);
    let off = hdr.length;
    for (const chunk of mtrkChunks) {
      out.set(chunk, off);
      off += chunk.length;
    }
    return out;
  }

  function downloadProjectMidi(comp, filename = 'aetherplant-project.mid') {
    if (!IS_BROWSER) return null;
    const bytes = exportProjectToMidiBytes(comp);
    const blob = new Blob([bytes], { type: 'audio/midi' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = filename || 'aetherplant-project.mid';
    document.body.appendChild(a);
    a.click();
    a.remove();
    setTimeout(() => URL.revokeObjectURL(url), 4000);
    notify(`⬇ Exported Standard MIDI (.mid): ${a.download}`);
    return bytes;
  }

  function parseMidiBytes(input) {
    let u8;
    if (input instanceof Uint8Array) u8 = input;
    else if (input instanceof ArrayBuffer) u8 = new Uint8Array(input);
    else if (ArrayBuffer.isView(input)) u8 = new Uint8Array(input.buffer, input.byteOffset, input.byteLength);
    else throw new Error('parseMidiBytes expects Uint8Array or ArrayBuffer');

    if (u8.byteLength < 14) throw new Error('MIDI buffer too short');
    const dv = new DataView(u8.buffer, u8.byteOffset, u8.byteLength);
    const readStr = (off, len) => {
      let s = '';
      for (let i = 0; i < len && off + i < u8.byteLength; i++) s += String.fromCharCode(u8[off + i]);
      return s;
    };

    if (readStr(0, 4) !== 'MThd') throw new Error('Invalid MIDI file: missing MThd header');
    const hdrLen = dv.getUint32(4);
    const format = dv.getUint16(8);
    const nTracks = dv.getUint16(10);
    const division = dv.getUint16(12);
    const tpq = (division & 0x8000) ? 480 : Math.max(1, division);

    let off = 8 + hdrLen;
    let bpm = 120;
    const parsedTracks = [];

    for (let t = 0; t < nTracks && off + 8 <= u8.byteLength; t++) {
      const chunkId = readStr(off, 4);
      const chunkLen = dv.getUint32(off + 4);
      off += 8;
      const end = Math.min(u8.byteLength, off + chunkLen);
      if (chunkId !== 'MTrk') { off = end; continue; }

      let p = off;
      let tick = 0;
      let runningStatus = 0;
      let trackName = '';
      let firstChannel = 0;
      let sawChannel = false;
      const openNotes = new Map(); // `${ch}_${note}` -> Array<{ startTick, vel }>
      const notes = [];

      const readVLQ = () => {
        let val = 0;
        while (p < end) {
          const b = u8[p++];
          val = (val << 7) | (b & 0x7f);
          if ((b & 0x80) === 0) break;
        }
        return val;
      };

      while (p < end) {
        tick += readVLQ();
        if (p >= end) break;
        let status = u8[p];
        if (status & 0x80) {
          p++;
          if (status < 0xf0) runningStatus = status;
        } else {
          status = runningStatus;
        }

        if (status === 0xff) {
          if (p >= end) break;
          const metaType = u8[p++];
          const metaLen = readVLQ();
          if (metaType === 0x51 && metaLen === 3 && p + 3 <= end) {
            const us = (u8[p] << 16) | (u8[p + 1] << 8) | u8[p + 2];
            if (us > 0) bpm = Math.round(60000000 / us);
          } else if (metaType === 0x03 && metaLen > 0 && p + metaLen <= end) {
            trackName = readStr(p, metaLen);
          }
          p = Math.min(end, p + metaLen);
        } else if (status === 0xf0 || status === 0xf7) {
          const sysLen = readVLQ();
          p = Math.min(end, p + sysLen);
        } else {
          const cmd = status & 0xf0;
          const ch = status & 0x0f;
          if (!sawChannel) { firstChannel = ch; sawChannel = true; }
          if (cmd === 0x90 || cmd === 0x80) {
            if (p + 2 > end) break;
            const pitch = u8[p++] & 0x7f;
            const vel = u8[p++] & 0x7f;
            const key = `${ch}_${pitch}`;
            if (cmd === 0x90 && vel > 0) {
              if (!openNotes.has(key)) openNotes.set(key, []);
              openNotes.get(key).push({ startTick: tick, vel });
            } else {
              const stack = openNotes.get(key);
              if (stack && stack.length) {
                const on = stack.shift();
                const b = Math.round((on.startTick / tpq) * 10000) / 10000;
                const d = Math.max(0.05, Math.round(((tick - on.startTick) / tpq) * 10000) / 10000);
                notes.push({ b, d, n: pitch, vel: on.vel });
              }
            }
          } else if (cmd === 0xc0 || cmd === 0xd0) {
            p = Math.min(end, p + 1);
          } else if (cmd === 0xa0 || cmd === 0xb0 || cmd === 0xe0) {
            p = Math.min(end, p + 2);
          } else {
            break;
          }
        }
      }

      if (notes.length > 0) {
        notes.sort((a, b) => a.b - b.b || a.n - b.n);
        parsedTracks.push({
          name: trackName || `MIDI Track ${parsedTracks.length + 1}`,
          channel: firstChannel,
          notes,
        });
      }
      off = end;
    }

    return { format, tpq, bpm, tracks: parsedTracks };
  }

  // ==================== FEATURE 94: KEYBOARD SHORTCUT CHEAT-SHEET OVERLAY ====================
  const SHORTCUT_SECTIONS = [
    {
      title: 'Transport & Playback',
      items: [
        { keys: 'Space', desc: 'Play / Stop & reset to orange Start Line' },
        { keys: 'Esc', desc: 'Panic — Stop ALL active notes & close modals' },
        { keys: 'Click Ruler', desc: 'Move Ableton orange Start Line' },
      ],
    },
    {
      title: 'Power Tools & Navigation',
      items: [
        { keys: '⌘K / Ctrl+K', desc: 'Open Global Spotlight Command Palette' },
        { keys: '?', desc: 'Toggle Keyboard Shortcut Cheat-Sheet' },
        { keys: '⌘= / ⌘-', desc: 'Timeline Horizontal Zoom In / Out' },
        { keys: '⌘⇧= / ⌘⇧-', desc: 'Timeline Vertical Zoom In / Out' },
        { keys: '⌘0', desc: 'Reset Timeline Zoom to 100%' },
      ],
    },
    {
      title: 'Track & Clip Editing',
      items: [
        { keys: '2×Click Track', desc: 'Open Track Instrument & Synth Inspector Modal' },
        { keys: '2×Click Clip', desc: 'Open Piano Roll Melody Editor (Shift = ALL tracks)' },
        { keys: 'Right-Click Slider', desc: 'Hardware MIDI Learn for any knob or slider' },
        { keys: '⌘C / ⌘X / ⌘V', desc: 'Copy / Cut / Paste selected track or clip' },
        { keys: '⌘D', desc: 'Duplicate selected track (with AetherHistory)' },
        { keys: '⌘Z / ⌘⇧Z', desc: 'Undo / Redo (AetherHistory)' },
      ],
    },
    {
      title: 'Ableton Computer MIDI Keyboard',
      items: [
        { keys: 'A S D F G H J K L', desc: 'Play white keys (W E T Y U O P = sharps)' },
        { keys: 'Z / X', desc: 'Shift MIDI Keyboard Octave Down / Up' },
        { keys: 'C V B N M', desc: 'Play 1-Finger Scale Chords (i9, VI, III, iv9, Vsus4)' },
      ],
    },
  ];

  function openShortcutOverlay() {
    if (!IS_BROWSER) return null;
    ensureStyles();
    const existing = document.getElementById('aether-shortcuts-modal');
    if (existing) { existing.remove(); return null; }

    const backdrop = document.createElement('div');
    backdrop.id = 'aether-shortcuts-modal';
    backdrop.className = 'apx-backdrop';
    const modal = document.createElement('div');
    modal.className = 'apx-modal';
    modal.style.width = '720px';
    modal.innerHTML = `
      <div class="apx-hdr">
        <h3>⌨️ AETHERPLANT KEYBOARD SHORTCUTS</h3>
        <button type="button" class="apx-btn mini" id="apxScClose">✕ Esc</button>
      </div>
      <div class="apx-body apx-grid-2">
        ${SHORTCUT_SECTIONS.map((sec) => `
          <div style="background:rgba(7,10,18,0.58);border:1px solid var(--line,#232d45);border-radius:8px;padding:10px">
            <div style="font-family:var(--mono,monospace);font-size:10px;color:var(--cyan,#38bdf8);margin-bottom:8px;font-weight:700">${esc(sec.title)}</div>
            ${sec.items.map((it) => `
              <div style="display:flex;justify-content:space-between;align-items:center;gap:8px;padding:4px 0;border-bottom:1px solid rgba(35,45,69,0.45)">
                <span style="color:var(--text,#e8eef9);font-size:11px">${esc(it.desc)}</span>
                <span class="apx-kbd-badge" style="white-space:nowrap">${esc(it.keys)}</span>
              </div>
            `).join('')}
          </div>
        `).join('')}
      </div>
      <div class="apx-ftr">
        <span style="color:var(--muted,#8b9bb8);font-family:var(--mono,monospace);font-size:10px">Press ? anytime to toggle · Press ⌘K for Spotlight Command Palette</span>
        <button type="button" class="apx-btn primary" id="apxScOk">Got it</button>
      </div>
    `;
    backdrop.appendChild(modal);
    document.body.appendChild(backdrop);

    const close = () => { document.removeEventListener('keydown', onEsc); backdrop.remove(); };
    const onEsc = (e) => { if (e.key === 'Escape') { e.preventDefault(); close(); } };
    document.addEventListener('keydown', onEsc);
    modal.querySelector('#apxScClose').onclick = close;
    modal.querySelector('#apxScOk').onclick = close;
    backdrop.addEventListener('mousedown', (e) => { if (e.target === backdrop) close(); });
    return { close };
  }

  // ==================== FEATURE 95: TIMELINE HORIZONTAL & VERTICAL ZOOM CONTROLLER ====================
  const _zoomSaved = loadUiState('composer_zoom', { zoomX: 1.0, zoomY: 1.0 });
  const _zoomListeners = new Set();

  const zoomController = {
    zoomX: clamp(Number(_zoomSaved.zoomX) || 1.0, 0.5, 4.0),
    zoomY: clamp(Number(_zoomSaved.zoomY) || 1.0, 0.6, 2.5),

    getState() { return { zoomX: this.zoomX, zoomY: this.zoomY }; },

    setZoom(zoomX, zoomY) {
      if (zoomX != null) this.zoomX = Math.round(clamp(Number(zoomX) || 1, 0.5, 4.0) * 100) / 100;
      if (zoomY != null) this.zoomY = Math.round(clamp(Number(zoomY) || 1, 0.6, 2.5) * 100) / 100;
      saveUiState('composer_zoom', this.getState());
      for (const cb of _zoomListeners) { try { cb(this.getState()); } catch (_) {} }
      return this.getState();
    },

    zoomInX() { return this.setZoom(this.zoomX * 1.2, null); },
    zoomOutX() { return this.setZoom(this.zoomX / 1.2, null); },
    zoomInY() { return this.setZoom(null, this.zoomY * 1.15); },
    zoomOutY() { return this.setZoom(null, this.zoomY / 1.15); },
    reset() { return this.setZoom(1.0, 1.0); },

    onChange(cb) {
      _zoomListeners.add(cb);
      return () => _zoomListeners.delete(cb);
    },

    mountZoomControls(containerEl, opts = {}) {
      if (!IS_BROWSER || !containerEl) return null;
      ensureStyles();
      const box = document.createElement('div');
      box.className = 'apx-bar';
      const render = () => {
        box.innerHTML = `
          <span style="color:var(--muted,#8b9bb8)">ZOOM</span>
          <button type="button" class="apx-btn mini" data-z="xo" title="Zoom Out Horizontal (⌘-)">X−</button>
          <span style="min-width:34px;text-align:center;color:var(--cyan,#38bdf8)">${Math.round(this.zoomX * 100)}%</span>
          <button type="button" class="apx-btn mini" data-z="xi" title="Zoom In Horizontal (⌘=)">X+</button>
          <button type="button" class="apx-btn mini" data-z="yo" title="Zoom Out Vertical (⌘⇧-)">Y−</button>
          <span style="min-width:34px;text-align:center;color:var(--amber,#fbbf24)">${Math.round(this.zoomY * 100)}%</span>
          <button type="button" class="apx-btn mini" data-z="yi" title="Zoom In Vertical (⌘⇧=)">Y+</button>
          <button type="button" class="apx-btn mini" data-z="rst" title="Reset Zoom (⌘0)">1:1</button>
        `;
        box.querySelector('[data-z="xo"]').onclick = () => { this.zoomOutX(); opts.onChange?.(this.getState()); };
        box.querySelector('[data-z="xi"]').onclick = () => { this.zoomInX(); opts.onChange?.(this.getState()); };
        box.querySelector('[data-z="yo"]').onclick = () => { this.zoomOutY(); opts.onChange?.(this.getState()); };
        box.querySelector('[data-z="yi"]').onclick = () => { this.zoomInY(); opts.onChange?.(this.getState()); };
        box.querySelector('[data-z="rst"]').onclick = () => { this.reset(); opts.onChange?.(this.getState()); };
      };
      render();
      const unsub = this.onChange(render);
      containerEl.appendChild(box);
      return { el: box, destroy: () => { unsub(); box.remove(); } };
    },
  };

  // ==================== FEATURE 96: TRACK SEARCH & CATEGORY FILTER PILLS ====================
  const TRACK_CATEGORIES = ['All', 'Vocals', 'Bass', 'Drums', 'Orchestra', 'Synth'];

  function classifyTrackCategory(track) {
    if (!track) return 'Synth';
    const hay = `${track.catId || ''} ${track.synthKind || ''} ${track.bank || ''} ${track.type || ''} ${track.name || ''}`.toLowerCase();
    if (/vocal|vocoder|choir|autotune|narrator|voice|sing|🎙|🎤|🗣️/.test(hay) || track.type === 'audio_sample') return 'Vocals';
    if (/reese|bass|moog|sub|contrabass|808/.test(hay)) return 'Bass';
    if (/kick|drum|snare|hat|perc|timpani|breakbeat|dnb/.test(hay)) return 'Drums';
    if (/violin|viola|cello|string|horn|harp|piano|pizzicato|orchestra|brass|flute/.test(hay)) return 'Orchestra';
    return 'Synth';
  }

  function filterTracks(tracks, query = '', category = 'All') {
    const q = String(query || '').trim().toLowerCase();
    const cat = category || 'All';
    return (tracks || []).filter((tr) => {
      if (cat !== 'All' && classifyTrackCategory(tr) !== cat) return false;
      if (!q) return true;
      const hay = `${tr.name || ''} ${tr.catId || ''} ${tr.type || ''} ${tr.synthKind || ''}`.toLowerCase();
      return hay.includes(q);
    });
  }

  function mountTrackFilterBar(containerEl, opts = {}) {
    if (!IS_BROWSER || !containerEl) return null;
    ensureStyles();
    let query = '';
    let category = 'All';

    const wrap = document.createElement('div');
    wrap.style.cssText = 'display:flex;flex-direction:column;gap:5px;margin-bottom:6px';
    wrap.innerHTML = `
      <input type="search" class="apx-input" placeholder="🔍 Filter tracks by name or instrument…" style="width:100%;padding:4px 8px;font-size:10.5px" />
      <div class="apx-pills" style="display:flex;gap:3px;flex-wrap:wrap"></div>
    `;
    const inp = wrap.querySelector('input');
    const pillsEl = wrap.querySelector('.apx-pills');

    const emit = () => {
      const tracks = typeof opts.getTracks === 'function' ? opts.getTracks() : (opts.tracks || []);
      const matches = filterTracks(tracks, query, category);
      opts.onFilter?.({ query, category, matches });
    };

    const renderPills = () => {
      pillsEl.innerHTML = '';
      for (const cat of TRACK_CATEGORIES) {
        const p = document.createElement('button');
        p.type = 'button';
        p.className = 'apx-pill' + (cat === category ? ' active' : '');
        p.textContent = cat;
        p.onclick = () => { category = cat; renderPills(); emit(); };
        pillsEl.appendChild(p);
      }
    };
    inp.oninput = () => { query = inp.value; emit(); };
    renderPills();
    containerEl.appendChild(wrap);
    return { el: wrap, getFilter: () => ({ query, category }), destroy: () => wrap.remove() };
  }

  // ==================== FEATURE 97: EXCLUSIVE-SOLO + MUTE-ALL / UNMUTE-ALL / CLEAR-SOLO ====================
  function toggleTrackSolo(tracks, uid, exclusive = true) {
    if (!Array.isArray(tracks)) return false;
    const target = tracks.find((t) => t.uid === uid);
    if (!target) return false;
    const nextState = !target.solo;
    if (exclusive && nextState) {
      tracks.forEach((t) => { t.solo = (t.uid === uid); });
    } else {
      target.solo = nextState;
    }
    return target.solo;
  }

  function muteAllTracks(tracks) {
    if (!Array.isArray(tracks)) return;
    tracks.forEach((t) => { t.mute = true; });
  }

  function unmuteAllTracks(tracks) {
    if (!Array.isArray(tracks)) return;
    tracks.forEach((t) => { t.mute = false; });
  }

  function clearAllSolos(tracks) {
    if (!Array.isArray(tracks)) return;
    tracks.forEach((t) => { t.solo = false; });
  }

  function mountMixerQuickToolbar(containerEl, opts = {}) {
    if (!IS_BROWSER || !containerEl) return null;
    ensureStyles();
    let exclusiveSolo = opts.exclusiveSolo !== false;
    const bar = document.createElement('div');
    bar.className = 'apx-bar';

    const getTracks = () => (typeof opts.getTracks === 'function' ? opts.getTracks() : (opts.tracks || []));
    const render = () => {
      bar.innerHTML = `
        <button type="button" class="apx-btn mini ${exclusiveSolo ? 'amber active' : ''}" data-act="excl" title="Exclusive Solo: soloing a track un-solos others">★ Excl Solo: ${exclusiveSolo ? 'ON' : 'OFF'}</button>
        <button type="button" class="apx-btn mini rose" data-act="mall">🔇 Mute All</button>
        <button type="button" class="apx-btn mini primary" data-act="uall">🔊 Unmute All</button>
        <button type="button" class="apx-btn mini cyan" data-act="csolo">✕ Clear Solo</button>
      `;
      bar.querySelector('[data-act="excl"]').onclick = () => {
        exclusiveSolo = !exclusiveSolo;
        render();
        opts.onExclusiveChange?.(exclusiveSolo);
      };
      bar.querySelector('[data-act="mall"]').onclick = () => { muteAllTracks(getTracks()); opts.onChange?.(); notify('🔇 Muted all tracks'); };
      bar.querySelector('[data-act="uall"]').onclick = () => { unmuteAllTracks(getTracks()); opts.onChange?.(); notify('🔊 Unmuted all tracks'); };
      bar.querySelector('[data-act="csolo"]').onclick = () => { clearAllSolos(getTracks()); opts.onChange?.(); notify('Cleared all track solos'); };
    };
    render();
    containerEl.appendChild(bar);
    return { el: bar, isExclusiveSolo: () => exclusiveSolo, destroy: () => bar.remove() };
  }

  // ==================== FEATURE 100: STUDIO THEME SWITCHER ====================
  const THEME_STORAGE_KEY = 'aether_studio_theme_v1';
  const THEMES = {
    obsidian: {
      id: 'obsidian',
      name: 'Obsidian Studio',
      icon: '🌑',
      vars: {
        '--bg': '#07090f', '--panel': '#0e121c', '--card': '#131826',
        '--line': '#232d45', '--line-hi': '#3b4c73', '--text': '#e8eef9',
        '--muted': '#8b9bb8', '--cyan': '#38bdf8', '--amber': '#fbbf24',
        '--gold': '#eab308', '--emerald': '#34d399', '--violet': '#a78bfa', '--rose': '#fb7185',
      },
    },
    cyberpunk: {
      id: 'cyberpunk',
      name: 'Cyberpunk Neuro',
      icon: '⚡',
      vars: {
        '--bg': '#070514', '--panel': '#120b24', '--card': '#181030',
        '--line': '#35225c', '--line-hi': '#6d28d9', '--text': '#f5f3ff',
        '--muted': '#a78bfa', '--cyan': '#00f5d4', '--amber': '#fcee09',
        '--gold': '#facc15', '--emerald': '#00ff9f', '--violet': '#d946ef', '--rose': '#ff2a85',
      },
    },
    vienna_gold: {
      id: 'vienna_gold',
      name: 'Vienna Golden Hall',
      icon: '🎻',
      vars: {
        '--bg': '#110d09', '--panel': '#1b140e', '--card': '#231a12',
        '--line': '#443322', '--line-hi': '#785a3a', '--text': '#fef3c7',
        '--muted': '#c4a47c', '--cyan': '#fcd34d', '--amber': '#f59e0b',
        '--gold': '#eab308', '--emerald': '#84cc16', '--violet': '#e879f9', '--rose': '#f87171',
      },
    },
    studio_contrast: {
      id: 'studio_contrast',
      name: 'Studio High-Contrast',
      icon: '🎚',
      vars: {
        '--bg': '#000000', '--panel': '#0b0e14', '--card': '#101520',
        '--line': '#334155', '--line-hi': '#64748b', '--text': '#ffffff',
        '--muted': '#cbd5e1', '--cyan': '#38bdf8', '--amber': '#fde047',
        '--gold': '#facc15', '--emerald': '#4ade80', '--violet': '#c084fc', '--rose': '#fb7185',
      },
    },
  };

  let _currentTheme = lsGet(THEME_STORAGE_KEY, 'obsidian') || 'obsidian';
  if (!THEMES[_currentTheme]) _currentTheme = 'obsidian';

  function setTheme(themeId) {
    const theme = THEMES[themeId] || THEMES.obsidian;
    _currentTheme = theme.id;
    lsSet(THEME_STORAGE_KEY, theme.id);
    if (IS_BROWSER) {
      document.documentElement.dataset.aetherTheme = theme.id;
      let el = document.getElementById('aether-theme-vars');
      if (!el) {
        el = document.createElement('style');
        el.id = 'aether-theme-vars';
        document.head.appendChild(el);
      }
      const cssVars = Object.entries(theme.vars).map(([k, v]) => `${k}: ${v} !important;`).join(' ');
      el.textContent = `:root { ${cssVars} }`;
    }
    return theme;
  }

  function getTheme() { return _currentTheme; }

  function mountThemeSwitcher(containerEl, opts = {}) {
    if (!IS_BROWSER || !containerEl) return null;
    ensureStyles();
    const sel = document.createElement('select');
    sel.className = 'apx-select';
    sel.title = 'Switch Studio Theme';
    sel.innerHTML = Object.values(THEMES).map((t) => (
      `<option value="${esc(t.id)}" ${t.id === _currentTheme ? 'selected' : ''}>${esc(t.icon)} ${esc(t.name)}</option>`
    )).join('');
    sel.onchange = () => {
      const th = setTheme(sel.value);
      notify(`🎨 Theme: ${th.icon} ${th.name}`);
      opts.onChange?.(th);
    };
    containerEl.appendChild(sel);
    return sel;
  }

  // ==================== FEATURE 99: ONE-CLICK PUBLISH TO MARKETPLACE & SHARE SNAPSHOT WIZARD ====================
  function extractPublishMetadata(comp) {
    const c = comp || {};
    const tracks = Array.isArray(c.tracks) ? c.tracks : [];
    const bpm = Number(c.bpm) || 124;
    const bars = Number(c.bars) || 16;
    const noteNames = getNoteNames();
    const scales = getScales();
    const keyName = `${noteNames[((Number(c.rootKey) || 0) % 12 + 12) % 12]} ${(scales[c.scale] || scales.minor).name}`;

    const instruments = [];
    const vocalCredits = [];
    let autoCount = 0;
    let totalNotes = 0;
    let hpfCount = 0;
    let scCount = 0;

    for (const tr of tracks) {
      totalNotes += (tr.notes || []).length;
      autoCount += (tr.automation || []).length;
      if ((tr.highpassHz || 0) >= 80) hpfCount++;
      if ((tr.sidechainDepth || 0) >= 0.2) scCount++;
      instruments.push({
        name: tr.name || tr.catId || 'Track',
        catId: tr.catId || '',
        type: tr.type || 'sample',
        category: classifyTrackCategory(tr),
      });
      if (classifyTrackCategory(tr) === 'Vocals') {
        vocalCredits.push({
          name: tr.name || 'Vocal Track',
          role: tr.type === 'audio_sample' ? 'Vocal Sample' : 'Vocal Synth / Vocoder',
          handle: tr.sampleKey || tr.synthKind || 'aether-vocal',
        });
      }
    }

    // Compute Mix Score (prefer AetherAiMixer if loaded, else crisp studio heuristic)
    let mixScore = 72;
    if (global.AetherAiMixer && typeof global.AetherAiMixer.analyzeMix === 'function') {
      try {
        const rep = global.AetherAiMixer.analyzeMix(c);
        if (rep && Number.isFinite(rep.score)) mixScore = Math.round(rep.score);
      } catch (_) {}
    } else {
      const hasBass = tracks.some((t) => classifyTrackCategory(t) === 'Bass');
      const hasDrums = tracks.some((t) => classifyTrackCategory(t) === 'Drums');
      mixScore = clamp(
        62 + Math.min(12, tracks.length * 2) + (hpfCount >= 2 ? 8 : 0) + (scCount >= 1 ? 8 : 0) + (autoCount >= 1 ? 5 : 0) + (hasBass && hasDrums ? 5 : 0),
        40,
        99
      );
    }

    const categories = Array.from(new Set(instruments.map((i) => i.category.toLowerCase())));
    const tags = ['song', ...categories.slice(0, 6), `${bpm}bpm`];

    return {
      title: c.name || 'Untitled Aetherplant Track',
      subtitle: `${bars}-Bar ${keyName} · ${bpm} BPM · ${tracks.length} Tracks · Mix Score ${mixScore}/100`,
      bpm,
      bars,
      keyName,
      trackCount: tracks.length,
      totalNotes,
      autoCount,
      mixScore,
      instruments,
      vocalCredits,
      tags,
    };
  }

  function openPublishWizard(comp, opts = {}) {
    if (!IS_BROWSER) return null;
    ensureStyles();
    const existing = document.getElementById('aether-publish-modal');
    if (existing) existing.remove();

    const meta = extractPublishMetadata(comp);
    const backdrop = document.createElement('div');
    backdrop.id = 'aether-publish-modal';
    backdrop.className = 'apx-backdrop';
    const modal = document.createElement('div');
    modal.className = 'apx-modal';
    modal.style.width = '680px';
    modal.innerHTML = `
      <div class="apx-hdr">
        <h3>🚀 PUBLISH TO MARKETPLACE &amp; SHARE SNAPSHOT</h3>
        <button type="button" class="apx-btn mini" id="apxPubClose">✕ Esc</button>
      </div>
      <div class="apx-body">
        <div style="display:grid;grid-template-columns:1fr 140px;gap:10px;margin-bottom:12px;background:rgba(7,10,18,0.6);border:1px solid var(--line,#232d45);border-radius:8px;padding:10px">
          <div>
            <div style="font-family:var(--mono,monospace);font-size:10px;color:var(--cyan,#38bdf8);font-weight:700;margin-bottom:4px">AUTO-EXTRACTED PROJECT SNAPSHOT</div>
            <div style="font-size:11px;color:var(--text,#e8eef9);line-height:1.5">
              <b>${meta.trackCount}</b> Tracks · <b>${meta.totalNotes}</b> Notes · <b>${meta.bars}</b> Bars · <b>${meta.bpm}</b> BPM · <b>${esc(meta.keyName)}</b><br>
              Automation Lanes: <b>${meta.autoCount}</b> · Vocal Credits: <b>${meta.vocalCredits.length}</b>
            </div>
          </div>
          <div style="display:flex;flex-direction:column;align-items:center;justify-content:center;background:rgba(16,185,129,0.14);border:1px solid rgba(52,211,153,0.6);border-radius:8px;padding:6px">
            <span style="font-family:var(--mono,monospace);font-size:9px;color:#a7f3d0">MIX SCORE</span>
            <span style="font-family:var(--mono,monospace);font-size:24px;font-weight:800;color:#34d399">${meta.mixScore}</span>
            <span style="font-family:var(--mono,monospace);font-size:8.5px;color:#6ee7b7">/ 100 READY</span>
          </div>
        </div>

        <div style="display:flex;flex-direction:column;gap:8px;margin-bottom:10px">
          <div class="apx-grid-2">
            <div>
              <label style="display:block;font-size:10px;color:var(--muted,#8b9bb8);margin-bottom:3px">Track Title</label>
              <input id="apxPubTitle" class="apx-input" style="width:100%" value="${esc(meta.title)}" />
            </div>
            <div>
              <label style="display:block;font-size:10px;color:var(--muted,#8b9bb8);margin-bottom:3px">Author / Artist</label>
              <input id="apxPubAuthor" class="apx-input" style="width:100%" value="${esc(opts.author || 'Leif Rydenfalk')}" />
            </div>
          </div>
          <div>
            <label style="display:block;font-size:10px;color:var(--muted,#8b9bb8);margin-bottom:3px">Subtitle</label>
            <input id="apxPubSub" class="apx-input" style="width:100%" value="${esc(meta.subtitle)}" />
          </div>
          <div class="apx-grid-2">
            <div>
              <label style="display:block;font-size:10px;color:var(--muted,#8b9bb8);margin-bottom:3px">Tags (comma-separated)</label>
              <input id="apxPubTags" class="apx-input" style="width:100%" value="${esc(meta.tags.join(', '))}" />
            </div>
            <div>
              <label style="display:block;font-size:10px;color:var(--muted,#8b9bb8);margin-bottom:3px">License</label>
              <select id="apxPubLic" class="apx-select" style="width:100%">
                <option value="MIT">MIT (Open Remix)</option>
                <option value="CC-BY-4.0">CC-BY-4.0 (Attribution)</option>
                <option value="CC0-1.0">CC0-1.0 (Public Domain)</option>
              </select>
            </div>
          </div>
          <div>
            <label style="display:block;font-size:10px;color:var(--muted,#8b9bb8);margin-bottom:3px">Description &amp; Instrumentation Notes</label>
            <textarea id="apxPubDesc" class="apx-textarea" rows="3" style="width:100%">${esc(`Built in Aetherplant DAW (${meta.bpm} BPM, ${meta.keyName}, Mix Score ${meta.mixScore}/100). Instruments: ${meta.instruments.slice(0, 8).map((i) => i.name).join(', ')}.`)}</textarea>
          </div>
          <label style="display:flex;align-items:center;gap:6px;cursor:pointer;font-size:11px">
            <input type="checkbox" id="apxPubImmediate" checked />
            <span>Publish immediately to live Marketplace feed (uncheck to submit to review queue)</span>
          </label>
        </div>

        <div id="apxPubStatus" style="display:none;padding:9px 11px;border-radius:7px;font-family:var(--mono,monospace);font-size:10.5px"></div>
      </div>
      <div class="apx-ftr">
        <span style="font-family:var(--mono,monospace);font-size:9.5px;color:var(--muted,#8b9bb8)">Endpoint: POST /ops/submit_for_review</span>
        <div style="display:flex;gap:6px">
          <button type="button" class="apx-btn" id="apxPubCancel">Cancel</button>
          <button type="button" class="apx-btn primary" id="apxPubGo">🚀 Publish to Marketplace</button>
        </div>
      </div>
    `;
    backdrop.appendChild(modal);
    document.body.appendChild(backdrop);

    const statusEl = modal.querySelector('#apxPubStatus');
    const goBtn = modal.querySelector('#apxPubGo');

    goBtn.onclick = async () => {
      goBtn.disabled = true;
      goBtn.textContent = '⏳ Publishing…';
      const title = modal.querySelector('#apxPubTitle').value.trim() || meta.title;
      const author = modal.querySelector('#apxPubAuthor').value.trim() || 'Leif Rydenfalk';
      const subtitle = modal.querySelector('#apxPubSub').value.trim() || meta.subtitle;
      const description = modal.querySelector('#apxPubDesc').value.trim();
      const license = modal.querySelector('#apxPubLic').value;
      const tags = modal.querySelector('#apxPubTags').value.split(',').map((s) => s.trim()).filter(Boolean);
      const publishImmediately = !!modal.querySelector('#apxPubImmediate').checked;

      let compId = '';
      if (comp && getSuite()?.CellClient?.save) {
        try {
          const saved = await getSuite().CellClient.save({ ...comp, kind: 'composition', name: title });
          if (saved?.id) compId = saved.id;
        } catch (_) {}
      }

      const credits = [
        { name: author, role: 'Producer / Composer', handle: author.toLowerCase().replace(/[^a-z0-9]+/g, '') || 'creator' },
        ...meta.vocalCredits,
      ];

      const rawHtml = `<h2>${esc(title)}</h2><p>${esc(description)}</p><h3>Tracks (${meta.trackCount})</h3><ul>${meta.instruments.map((i) => `<li><b>${esc(i.name)}</b> (${esc(i.category)})</li>`).join('')}</ul><p>Mix Score: <b>${meta.mixScore}/100</b> · ${meta.bpm} BPM · ${esc(meta.keyName)}</p>`;

      const payload = {
        kind: 'song',
        name: title,
        subtitle,
        author,
        license,
        description,
        tags,
        credits,
        raw_html: rawHtml,
        composition_id: compId,
        launch_url: compId ? `composer.html?load_comp=${encodeURIComponent(compId)}` : 'composer.html',
        publish_immediately: publishImmediately,
      };

      try {
        let res;
        if (getSuite()?.CellClient?.invoke) {
          res = await getSuite().CellClient.invoke('submit_for_review', payload);
        } else {
          const r = await fetch('/ops/submit_for_review', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify(payload),
          });
          res = await r.json();
        }

        if (res && res.ok) {
          const shareUrl = `${window.location.origin}/marketplace.html?item=${encodeURIComponent(res.id)}`;
          statusEl.style.display = 'block';
          statusEl.style.background = 'rgba(16,185,129,0.16)';
          statusEl.style.border = '1px solid rgba(52,211,153,0.7)';
          statusEl.style.color = '#a7f3d0';
          statusEl.innerHTML = `
            ✅ Published (${esc(res.status)}) · ID: <b>${esc(res.id)}</b><br>
            <div style="display:flex;gap:6px;margin-top:6px;flex-wrap:wrap">
              <a class="apx-btn mini amber" href="marketplace.html?item=${encodeURIComponent(res.id)}">🏪 Open Marketplace Page</a>
              <button type="button" class="apx-btn mini cyan" id="apxCopyShare">📋 Copy Share URL</button>
            </div>
          `;
          statusEl.querySelector('#apxCopyShare').onclick = () => {
            navigator.clipboard?.writeText(shareUrl).catch(() => {});
            notify('📋 Share URL copied to clipboard!');
          };
          goBtn.textContent = '✓ Published!';
          notify(`🚀 Published "${title}" to Marketplace!`);
          opts.onPublished?.(res);
        } else {
          throw new Error(res?.error || 'Publish failed');
        }
      } catch (err) {
        statusEl.style.display = 'block';
        statusEl.style.background = 'rgba(244,63,94,0.16)';
        statusEl.style.border = '1px solid rgba(251,113,133,0.75)';
        statusEl.style.color = '#fecdd3';
        statusEl.textContent = `❌ ${err.message || err}`;
        goBtn.disabled = false;
        goBtn.textContent = '🚀 Retry Publish';
      }
    };

    const close = () => { document.removeEventListener('keydown', onEsc); backdrop.remove(); };
    const onEsc = (e) => { if (e.key === 'Escape') { e.preventDefault(); close(); } };
    document.addEventListener('keydown', onEsc);
    modal.querySelector('#apxPubClose').onclick = close;
    modal.querySelector('#apxPubCancel').onclick = close;
    backdrop.addEventListener('mousedown', (e) => { if (e.target === backdrop) close(); });
    return { close };
  }

  // ==================== FEATURES MANIFEST (81–100) ====================
  const FEATURES = [
    { id: 81, name: 'Double-Click Track Instrument & Synth Inspector Modal', category: 'Pro UX, MIDI & Power Tools', ready: true },
    { id: 82, name: 'Global Cmd+K / Ctrl+K Spotlight Command Palette', category: 'Pro UX, MIDI & Power Tools', ready: true },
    { id: 83, name: 'Web MIDI API Hardware Controller Engine (Vel, Sustain, Mod, Pitch)', category: 'Pro UX, MIDI & Power Tools', ready: true },
    { id: 84, name: 'Right-Click Hardware MIDI Learn for Any Knob / Slider', category: 'Pro UX, MIDI & Power Tools', ready: true },
    { id: 85, name: 'Arrangement Loop Brace Region & Quick Loop Bar', category: 'Pro UX, MIDI & Power Tools', ready: true },
    { id: 86, name: 'Song Structure Section Markers Bar (Intro / Build / Drops / Outro)', category: 'Pro UX, MIDI & Power Tools', ready: true },
    { id: 87, name: 'Track Customizer (Inline Rename, Color Swatches & Icon Picker)', category: 'Pro UX, MIDI & Power Tools', ready: true },
    { id: 88, name: 'Track Freeze / Bounce-in-Place & 1-Click Lossless Unfreeze', category: 'Pro UX, MIDI & Power Tools', ready: true },
    { id: 89, name: 'Clipboard Copy, Cut, Paste & Duplicate (Cmd+C/X/V/D + History)', category: 'Pro UX, MIDI & Power Tools', ready: true },
    { id: 90, name: 'Euclidean Rhythm (Bjorklund) & Dark Sci-Fi Melody Generator', category: 'Pro UX, MIDI & Power Tools', ready: true },
    { id: 91, name: 'Dark Sci-Fi Chord Progression Library (5 Signature Progressions)', category: 'Pro UX, MIDI & Power Tools', ready: true },
    { id: 92, name: 'MIDI Clip Quick-Transform Suite (8 Non-Destructive Operations)', category: 'Pro UX, MIDI & Power Tools', ready: true },
    { id: 93, name: 'Standard .mid (SMF Type 1) Multi-Track Exporter & Binary Importer', category: 'Pro UX, MIDI & Power Tools', ready: true },
    { id: 94, name: 'Keyboard Shortcut Cheat-Sheet Overlay (? Key)', category: 'Pro UX, MIDI & Power Tools', ready: true },
    { id: 95, name: 'Timeline Horizontal & Vertical Zoom Controller (Cmd+= / Cmd+-)', category: 'Pro UX, MIDI & Power Tools', ready: true },
    { id: 96, name: 'Track Search & Category Filter Pills (All/Vocals/Bass/Drums/Orch/Synth)', category: 'Pro UX, MIDI & Power Tools', ready: true },
    { id: 97, name: 'Exclusive-Solo Toggle & Mute-All / Unmute-All / Clear-Solo Toolbar', category: 'Pro UX, MIDI & Power Tools', ready: true },
    { id: 98, name: 'Interactive 100-Feature Explorer Showcase Modal', category: 'Pro UX, MIDI & Power Tools', ready: true },
    { id: 99, name: 'One-Click Publish to Marketplace & Share Snapshot Wizard', category: 'Pro UX, MIDI & Power Tools', ready: true },
    { id: 100, name: 'Studio Theme Switcher (Obsidian / Cyberpunk / Vienna Gold / Contrast)', category: 'Pro UX, MIDI & Power Tools', ready: true },
  ];

  // ==================== FEATURE 98: INTERACTIVE 100-FEATURE EXPLORER MODAL ====================
  function getAllFeatures() {
    const sources = [
      global.AetherHistory?.FEATURES,
      global.AetherDnB?.FEATURES,
      global.AetherAiMixer?.FEATURES,
      global.AetherVoiceDock?.FEATURES,
      FEATURES,
    ];
    const byId = new Map();
    for (const list of sources) {
      if (!Array.isArray(list)) continue;
      for (const f of list) {
        if (f && f.id != null) byId.set(Number(f.id), { ready: true, ...f, id: Number(f.id) });
      }
    }
    return Array.from(byId.values()).sort((a, b) => a.id - b.id);
  }

  function _launchFeature(feat, opts = {}) {
    const id = Number(feat.id);
    if (id === 82) { openCommandPalette(); return; }
    if (id === 83) { midiController.connect().then((r) => notify(r.ok ? `🎹 MIDI ready (${r.devices.length} devices)` : `🎹 ${r.error}`)); return; }
    if (id === 84) { const n = enableMidiLearnAll(); notify(`🎛 Right-click any of ${n} sliders on screen to MIDI Learn!`); return; }
    if (id === 85) { loopController.toggleLoop(); notify(`🔁 Loop Brace ${loopController.loopEnabled ? 'ON' : 'OFF'}`); return; }
    if (id === 94) { openShortcutOverlay(); return; }
    if (id === 99) { openPublishWizard(opts.composition || { name: 'Aetherplant Live Track', bpm: 124, bars: 16, tracks: [] }); return; }
    if (id === 100) {
      const order = Object.keys(THEMES);
      const next = order[(order.indexOf(_currentTheme) + 1) % order.length];
      const th = setTheme(next);
      notify(`🎨 Theme switched → ${th.icon} ${th.name}`);
      return;
    }
    if (id >= 1 && id <= 20 && global.AetherHistory?.openHistoryDrawer) { global.AetherHistory.openHistoryDrawer(); return; }
    if (id >= 21 && id <= 40 && global.AetherDnB?.openDnBStudio) { global.AetherDnB.openDnBStudio(); return; }
    if (id >= 41 && id <= 60 && global.AetherAiMixer?.openAiMixerModal) { global.AetherAiMixer.openAiMixerModal(); return; }
    if (id >= 61 && id <= 80 && global.AetherVoiceDock?.open) { global.AetherVoiceDock.open(); return; }
    if (typeof opts.onLaunchFeature === 'function') { opts.onLaunchFeature(feat); return; }
    notify(`✨ #${feat.id} ${feat.name} — Ready & Active!`);
  }

  function openFeatureExplorer(opts = {}) {
    if (!IS_BROWSER) return null;
    ensureStyles();
    const existing = document.getElementById('aether-feature-explorer');
    if (existing) { existing.remove(); return null; }

    const all = getAllFeatures();
    const categories = ['All', ...Array.from(new Set(all.map((f) => f.category || 'Core')))];
    let query = '';
    let activeCat = 'All';

    const backdrop = document.createElement('div');
    backdrop.id = 'aether-feature-explorer';
    backdrop.className = 'apx-backdrop';
    const modal = document.createElement('div');
    modal.className = 'apx-modal';
    modal.style.width = '980px';
    modal.style.height = '86vh';
    modal.innerHTML = `
      <div class="apx-hdr">
        <h3>
          🚀 AETHERPLANT 100-FEATURE EXPLORER
          <span class="apx-kbd-badge" style="color:#6ee7b7;border-color:rgba(52,211,153,0.6)">${all.filter((f) => f.ready).length} / ${Math.max(100, all.length)} READY</span>
        </h3>
        <button type="button" class="apx-btn mini" id="apxFeClose">✕ Esc</button>
      </div>
      <div style="padding:10px 16px;border-bottom:1px solid var(--line,#232d45);display:flex;flex-direction:column;gap:8px;background:rgba(0,0,0,0.18)">
        <input id="apxFeSearch" type="search" class="apx-input" placeholder="🔍 Search all 100 DAW features by name, ID, or category…" style="width:100%" />
        <div id="apxFeCats" style="display:flex;gap:5px;flex-wrap:wrap"></div>
      </div>
      <div class="apx-body">
        <div class="apx-feat-grid" id="apxFeGrid"></div>
      </div>
      <div class="apx-ftr">
        <span id="apxFeCount" style="font-family:var(--mono,monospace);font-size:10px;color:var(--muted,#8b9bb8)"></span>
        <div style="display:flex;gap:6px">
          <button type="button" class="apx-btn mini cyan" id="apxFeCmd">⌘K Command Palette</button>
          <button type="button" class="apx-btn primary" id="apxFeDone">Close</button>
        </div>
      </div>
    `;
    backdrop.appendChild(modal);
    document.body.appendChild(backdrop);

    const searchInp = modal.querySelector('#apxFeSearch');
    const catsEl = modal.querySelector('#apxFeCats');
    const gridEl = modal.querySelector('#apxFeGrid');
    const cntEl = modal.querySelector('#apxFeCount');

    const renderCats = () => {
      catsEl.innerHTML = '';
      for (const cat of categories) {
        const b = document.createElement('button');
        b.type = 'button';
        b.className = 'apx-pill' + (cat === activeCat ? ' active' : '');
        b.textContent = cat;
        b.onclick = () => { activeCat = cat; renderCats(); renderGrid(); };
        catsEl.appendChild(b);
      }
    };

    const renderGrid = () => {
      const q = query.trim().toLowerCase();
      const filtered = all.filter((f) => {
        if (activeCat !== 'All' && (f.category || 'Core') !== activeCat) return false;
        if (!q) return true;
        return `${f.id} ${f.name} ${f.category || ''}`.toLowerCase().includes(q);
      });
      cntEl.textContent = `Showing ${filtered.length} of ${all.length} loaded features`;
      gridEl.innerHTML = '';
      for (const f of filtered) {
        const card = document.createElement('div');
        card.className = 'apx-feat-card';
        card.innerHTML = `
          <div style="display:flex;align-items:center;justify-content:space-between;gap:6px">
            <span class="apx-kbd-badge">#${String(f.id).padStart(2, '0')}</span>
            <span style="font-family:var(--mono,monospace);font-size:8.5px;color:${f.ready ? '#34d399' : '#fbbf24'}">${f.ready ? '● READY' : '○ BETA'}</span>
          </div>
          <div style="font-weight:700;color:var(--text,#e8eef9);font-size:11.5px;line-height:1.35">${esc(f.name)}</div>
          <div style="display:flex;align-items:center;justify-content:space-between;gap:6px;margin-top:auto;padding-top:4px">
            <span style="font-family:var(--mono,monospace);font-size:8.5px;color:var(--muted,#8b9bb8);overflow:hidden;text-overflow:ellipsis;white-space:nowrap">${esc(f.category || 'DAW')}</span>
            <button type="button" class="apx-btn mini cyan">▶ Launch</button>
          </div>
        `;
        card.querySelector('button').onclick = () => {
          close();
          _launchFeature(f, opts);
        };
        gridEl.appendChild(card);
      }
    };

    searchInp.oninput = () => { query = searchInp.value; renderGrid(); };
    renderCats();
    renderGrid();
    setTimeout(() => searchInp.focus(), 10);

    const close = () => { document.removeEventListener('keydown', onEsc); backdrop.remove(); };
    const onEsc = (e) => { if (e.key === 'Escape') { e.preventDefault(); close(); } };
    document.addEventListener('keydown', onEsc);
    modal.querySelector('#apxFeClose').onclick = close;
    modal.querySelector('#apxFeDone').onclick = close;
    modal.querySelector('#apxFeCmd').onclick = () => { close(); openCommandPalette(); };
    backdrop.addEventListener('mousedown', (e) => { if (e.target === backdrop) close(); });
    return { close };
  }

  // ==================== FEATURE 82: GLOBAL CMD+K / CTRL+K SPOTLIGHT COMMAND PALETTE ====================
  const _registeredCommands = new Map();

  function registerCommand(cmd) {
    if (!cmd || !cmd.id) return false;
    _registeredCommands.set(cmd.id, {
      id: cmd.id,
      title: cmd.title || cmd.id,
      subtitle: cmd.subtitle || '',
      category: cmd.category || 'Action',
      icon: cmd.icon || '⚡',
      keywords: cmd.keywords || '',
      shortcut: cmd.shortcut || '',
      action: typeof cmd.action === 'function' ? cmd.action : () => {},
    });
    return true;
  }

  function fuzzyScore(query, target) {
    const q = String(query || '').trim().toLowerCase();
    if (!q) return 1;
    const t = String(target || '').toLowerCase();
    if (t === q) return 1000;
    if (t.startsWith(q)) return 600;
    const idx = t.indexOf(q);
    if (idx >= 0) return 350 - Math.min(200, idx);
    // Word-start subsequence scoring
    let qi = 0;
    let score = 0;
    let streak = 0;
    for (let ti = 0; ti < t.length && qi < q.length; ti++) {
      if (t[ti] === q[qi]) {
        qi++;
        streak++;
        score += 12 + streak * 4 + (ti === 0 || t[ti - 1] === ' ' || t[ti - 1] === '_' ? 15 : 0);
      } else {
        streak = 0;
      }
    }
    return qi === q.length ? score : 0;
  }

  function _buildBuiltInCommands() {
    const list = [
      // Views
      { id: 'view:composer', title: 'Open Composer (Arrangement DAW)', subtitle: 'composer.html', category: 'View', icon: '🎼', action: () => { window.location.href = 'composer.html'; } },
      { id: 'view:studio', title: 'Open Full Synth Lab (Phase-Plant)', subtitle: 'studio.html', category: 'View', icon: '🎛', action: () => { window.location.href = 'studio.html'; } },
      { id: 'view:orchestra', title: 'Open Orchestra Hall', subtitle: 'orchestra.html', category: 'View', icon: '🎻', action: () => { window.location.href = 'orchestra.html'; } },
      { id: 'view:melody', title: 'Open Melody Piano Roll Studio', subtitle: 'melody.html', category: 'View', icon: '🎵', action: () => { window.location.href = 'melody.html'; } },
      { id: 'view:effects', title: 'Open Ableton Parallel Effects Rack', subtitle: 'effects.html', category: 'View', icon: '✨', action: () => { window.location.href = 'effects.html'; } },
      { id: 'view:marketplace', title: 'Open Music Marketplace', subtitle: 'marketplace.html', category: 'View', icon: '🏪', action: () => { window.location.href = 'marketplace.html'; } },
      { id: 'view:library', title: 'Open Community Library', subtitle: 'library.html', category: 'View', icon: '🌐', action: () => { window.location.href = 'library.html'; } },
      // Power Tools
      { id: 'ux:explorer', title: '100-Feature Explorer Showcase', subtitle: 'Search & launch all 100 Aetherplant DAW features', category: 'Power Tool', icon: '🚀', action: () => openFeatureExplorer() },
      { id: 'ux:shortcuts', title: 'Keyboard Shortcut Cheat-Sheet', subtitle: 'View all global & studio keybindings', category: 'Power Tool', icon: '⌨️', shortcut: '?', action: () => openShortcutOverlay() },
      { id: 'ux:midi_connect', title: 'Connect Hardware MIDI Keyboard', subtitle: 'Web MIDI API (Note/Vel/CC64/Mod/Pitch)', category: 'MIDI', icon: '🎹', action: () => midiController.connect().then((r) => notify(r.ok ? `🎹 MIDI Connected (${r.devices.length} devices)` : `🎹 ${r.error}`)) },
      { id: 'ux:midi_learn_all', title: 'Enable MIDI Learn on All Sliders', subtitle: 'Right-click any range slider to bind CC knob', category: 'MIDI', icon: '🎛', action: () => { const n = enableMidiLearnAll(); notify(`🎛 MIDI Learn enabled on ${n} sliders (right-click any!)`); } },
      { id: 'ux:loop_toggle', title: 'Toggle Arrangement Loop Brace', subtitle: `Bars ${Math.floor(loopController.loopStartBeat / 4) + 1}–${Math.ceil(loopController.loopEndBeat / 4)}`, category: 'Transport', icon: '🔁', action: () => { loopController.toggleLoop(); notify(`🔁 Loop Brace ${loopController.loopEnabled ? 'ON' : 'OFF'}`); } },
      { id: 'ux:publish', title: 'Publish Track to Marketplace Wizard', subtitle: 'Extract mix score, credits & submit snapshot', category: 'Share', icon: '🚀', action: () => openPublishWizard({ name: 'Aetherplant Live Session', bpm: 124, bars: 16, tracks: [] }) },
    ];

    // Themes
    for (const th of Object.values(THEMES)) {
      list.push({
        id: `theme:${th.id}`,
        title: `Theme: ${th.name}`,
        subtitle: `Switch studio color palette (${th.id})`,
        category: 'Theme',
        icon: th.icon,
        action: () => { setTheme(th.id); notify(`🎨 Theme: ${th.icon} ${th.name}`); },
      });
    }

    // Instruments
    for (const inst of getCatalog()) {
      list.push({
        id: `inst:${inst.id}`,
        title: `Audition Instrument: ${inst.name}`,
        subtitle: `${inst.type} · ${inst.id}`,
        category: 'Instrument',
        icon: inst.icon || '🎹',
        action: () => { _auditionNote(inst, 60, null); notify(`🎹 Auditioned ${inst.name}`); },
      });
    }

    // Dark Progressions
    for (const pr of DARK_PROGRESSIONS) {
      list.push({
        id: `prog:${pr.id}`,
        title: `Progression: ${pr.name}`,
        subtitle: `${pr.roman.join(' – ')} (${pr.scale}, ${pr.bpm} BPM)`,
        category: 'Harmony',
        icon: pr.icon,
        action: () => notify(`🎼 ${pr.name}: ${pr.roman.join(' → ')}`),
      });
    }

    // AI Mixer presets if loaded
    if (global.AetherAiMixer?.PRESETS) {
      const presets = Array.isArray(global.AetherAiMixer.PRESETS)
        ? global.AetherAiMixer.PRESETS
        : Object.values(global.AetherAiMixer.PRESETS);
      for (const p of presets) {
        if (!p || !p.name) continue;
        list.push({
          id: `aimix:${p.id || p.name}`,
          title: `AI Mix Preset: ${p.name}`,
          subtitle: p.description || 'AI Auto-Mix & Mastering Preset',
          category: 'AI Mix',
          icon: '🎚',
          action: () => {
            if (typeof global.AetherAiMixer.applyPreset === 'function') global.AetherAiMixer.applyPreset(p.id || p.name);
            notify(`🎚 AI Mix Preset: ${p.name}`);
          },
        });
      }
    }

    // Vocal samples
    for (const vs of (getSuite()?.VOCAL_SAMPLES || [])) {
      list.push({
        id: `vocal:${vs.id}`,
        title: `Vocal: ${vs.name}`,
        subtitle: `${vs.durSec}s · ${vs.url}`,
        category: 'Vocals',
        icon: '🎤',
        action: () => notify(`🎤 Vocal Asset: ${vs.name}`),
      });
    }

    // All 100 Features
    for (const f of getAllFeatures()) {
      list.push({
        id: `feat:${f.id}`,
        title: `#${f.id} ${f.name}`,
        subtitle: f.category || '100-Feature DAW',
        category: 'Feature',
        icon: '✨',
        action: () => _launchFeature(f),
      });
    }

    // User-registered commands override or append
    const map = new Map();
    for (const item of list) map.set(item.id, item);
    for (const [id, item] of _registeredCommands.entries()) map.set(id, item);
    return Array.from(map.values());
  }

  function openCommandPalette(initialQuery = '') {
    if (!IS_BROWSER) return null;
    ensureStyles();
    const existing = document.getElementById('aether-cmd-palette');
    if (existing) { existing.remove(); return null; }

    const allCmds = _buildBuiltInCommands();
    let selIdx = 0;
    let filtered = allCmds.slice(0, 40);

    const backdrop = document.createElement('div');
    backdrop.id = 'aether-cmd-palette';
    backdrop.className = 'apx-backdrop';
    backdrop.style.alignItems = 'flex-start';
    backdrop.style.paddingTop = '10vh';

    const modal = document.createElement('div');
    modal.className = 'apx-modal apx-cmd-modal';
    modal.innerHTML = `
      <input type="text" class="apx-cmd-input" id="apxCmdInp" placeholder="⌘K  Type a command, instrument, theme, vocal, AI mix preset, or feature #1–100…" value="${esc(initialQuery)}" />
      <div class="apx-cmd-list" id="apxCmdList"></div>
      <div class="apx-ftr" style="padding:7px 14px;font-family:var(--mono,monospace);font-size:9.5px;color:var(--muted,#8b9bb8)">
        <span>↑↓ Navigate · Enter Launch · Esc Close</span>
        <span id="apxCmdMeta">${allCmds.length} indexed commands</span>
      </div>
    `;
    backdrop.appendChild(modal);
    document.body.appendChild(backdrop);

    const inp = modal.querySelector('#apxCmdInp');
    const listEl = modal.querySelector('#apxCmdList');
    const metaEl = modal.querySelector('#apxCmdMeta');

    function render() {
      const q = inp.value;
      if (!q.trim()) {
        filtered = allCmds.slice(0, 40);
      } else {
        filtered = allCmds
          .map((c) => ({ c, s: Math.max(fuzzyScore(q, c.title), fuzzyScore(q, `${c.category} ${c.subtitle} ${c.keywords || ''}`) * 0.85) }))
          .filter((x) => x.s > 0)
          .sort((a, b) => b.s - a.s)
          .slice(0, 40)
          .map((x) => x.c);
      }
      if (selIdx >= filtered.length) selIdx = Math.max(0, filtered.length - 1);
      metaEl.textContent = `${filtered.length} match${filtered.length === 1 ? '' : 'es'} · ${allCmds.length} total`;
      listEl.innerHTML = '';
      if (!filtered.length) {
        listEl.innerHTML = '<div style="padding:20px;text-align:center;color:var(--muted,#8b9bb8)">No matching commands found</div>';
        return;
      }
      filtered.forEach((cmd, idx) => {
        const row = document.createElement('div');
        row.className = 'apx-cmd-item' + (idx === selIdx ? ' sel' : '');
        row.innerHTML = `
          <div style="display:flex;align-items:center;gap:9px;min-width:0;flex:1">
            <span style="font-size:15px">${esc(cmd.icon)}</span>
            <div style="min-width:0">
              <div style="font-weight:700;color:var(--text,#e8eef9);white-space:nowrap;overflow:hidden;text-overflow:ellipsis">${esc(cmd.title)}</div>
              ${cmd.subtitle ? `<div style="font-size:10px;color:var(--muted,#8b9bb8);white-space:nowrap;overflow:hidden;text-overflow:ellipsis">${esc(cmd.subtitle)}</div>` : ''}
            </div>
          </div>
          <div style="display:flex;align-items:center;gap:5px;flex-shrink:0">
            ${cmd.shortcut ? `<span class="apx-kbd-badge">${esc(cmd.shortcut)}</span>` : ''}
            <span class="apx-cmd-cat">${esc(cmd.category)}</span>
          </div>
        `;
        row.onmouseenter = () => { selIdx = idx; updateSelection(); };
        row.onclick = () => execute(cmd);
        listEl.appendChild(row);
      });
    }

    function updateSelection() {
      const items = listEl.querySelectorAll('.apx-cmd-item');
      items.forEach((el, i) => el.classList.toggle('sel', i === selIdx));
      if (items[selIdx]) items[selIdx].scrollIntoView({ block: 'nearest' });
    }

    function execute(cmd) {
      close();
      try { cmd.action(); } catch (err) { notify(`Error: ${err.message || err}`); }
    }

    function close() {
      backdrop.remove();
    }

    inp.oninput = () => { selIdx = 0; render(); };
    inp.onkeydown = (e) => {
      if (e.key === 'ArrowDown') { e.preventDefault(); selIdx = (selIdx + 1) % Math.max(1, filtered.length); updateSelection(); }
      else if (e.key === 'ArrowUp') { e.preventDefault(); selIdx = (selIdx - 1 + Math.max(1, filtered.length)) % Math.max(1, filtered.length); updateSelection(); }
      else if (e.key === 'Enter' && filtered[selIdx]) { e.preventDefault(); execute(filtered[selIdx]); }
      else if (e.key === 'Escape') { e.preventDefault(); close(); }
    };

    backdrop.addEventListener('mousedown', (e) => { if (e.target === backdrop) close(); });
    render();
    setTimeout(() => inp.focus(), 10);
    return { close };
  }

  // ==================== GLOBAL KEYBOARD LISTENERS & AUTO-INIT ====================
  function _installGlobalListeners() {
    if (!IS_BROWSER || global.__AETHER_PRO_UX_KEYS_BOUND__) return;
    global.__AETHER_PRO_UX_KEYS_BOUND__ = true;

    // Auto-apply saved studio theme
    setTheme(_currentTheme);

    window.addEventListener('keydown', (e) => {
      const mod = e.metaKey || e.ctrlKey;
      const k = (e.key || '').toLowerCase();

      // Cancel active MIDI Learn on Escape
      if (e.key === 'Escape' && _activeLearnTarget) {
        if (_activeLearnTarget.el?.classList) _activeLearnTarget.el.classList.remove('apx-midi-learning');
        _activeLearnTarget = null;
        notify('MIDI Learn cancelled');
        return;
      }

      // Feature 82: Cmd+K / Ctrl+K Spotlight Command Palette
      if (mod && k === 'k') {
        e.preventDefault();
        openCommandPalette();
        return;
      }

      if (isTypingTarget(e.target)) return;

      // Feature 94: '?' Keyboard Shortcut Cheat-Sheet Overlay
      if (e.key === '?' || (e.shiftKey && e.code === 'Slash')) {
        e.preventDefault();
        openShortcutOverlay();
        return;
      }

      // Feature 95: Cmd+= / Cmd+- / Cmd+0 Timeline Zoom
      if (mod && (e.key === '=' || e.key === '+')) {
        e.preventDefault();
        if (e.shiftKey) zoomController.zoomInY(); else zoomController.zoomInX();
        notify(`🔍 Zoom: X ${Math.round(zoomController.zoomX * 100)}% · Y ${Math.round(zoomController.zoomY * 100)}%`);
      } else if (mod && (e.key === '-' || e.key === '_')) {
        e.preventDefault();
        if (e.shiftKey) zoomController.zoomOutY(); else zoomController.zoomOutX();
        notify(`🔍 Zoom: X ${Math.round(zoomController.zoomX * 100)}% · Y ${Math.round(zoomController.zoomY * 100)}%`);
      } else if (mod && e.key === '0') {
        e.preventDefault();
        zoomController.reset();
        notify('🔍 Zoom reset to 100%');
      }
    });
  }

  if (IS_BROWSER) {
    if (document.readyState === 'loading') {
      document.addEventListener('DOMContentLoaded', _installGlobalListeners, { once: true });
    } else {
      _installGlobalListeners();
    }
  }

  // ==================== PUBLIC API (`window.AetherProUX`) ====================
  const AetherProUX = {
    VERSION: '1.0.0',
    FEATURES,
    TRACK_COLORS,
    TRACK_ICONS,
    TRACK_CATEGORIES,
    DEFAULT_SECTIONS,
    DARK_PROGRESSIONS,
    SHORTCUT_SECTIONS,
    THEMES,

    // Feature 81 & 87
    openInstrumentEditor,
    openTrackCustomizer,
    attachInstrumentDblClick,

    // Feature 82
    registerCommand,
    openCommandPalette,
    fuzzyScore,

    // Feature 83
    MidiHardwareController,
    midi: midiController,

    // Feature 84
    enableMidiLearn,
    enableMidiLearnAll,
    bindMidiCC,
    clearMidiMapping,
    getMidiMappings,
    simulateMidiCC,

    // Feature 85
    loop: loopController,
    get loopEnabled() { return loopController.loopEnabled; },
    set loopEnabled(v) { loopController.toggleLoop(!!v); },
    get loopStartBeat() { return loopController.loopStartBeat; },
    set loopStartBeat(v) { loopController.setLoop(v, loopController.loopEndBeat, loopController.loopEnabled); },
    get loopEndBeat() { return loopController.loopEndBeat; },
    set loopEndBeat(v) { loopController.setLoop(loopController.loopStartBeat, v, loopController.loopEnabled); },

    // Feature 86
    getSectionsForBars,
    mountSectionMarkersBar,

    // Feature 88
    freezeTrack,
    unfreezeTrack,

    // Feature 89
    clipboard,

    // Feature 90
    computeEuclideanBits,
    generateEuclideanPattern,
    generateSciFiMelody,

    // Feature 91
    applyProgressionToComp,
    generateProgressionNotes,

    // Feature 92
    transformNotes,

    // Feature 93
    exportProjectToMidiBytes,
    downloadProjectMidi,
    parseMidiBytes,

    // Feature 94
    openShortcutOverlay,

    // Feature 95
    zoom: zoomController,
    get zoomX() { return zoomController.zoomX; },
    set zoomX(v) { zoomController.setZoom(v, null); },
    get zoomY() { return zoomController.zoomY; },
    set zoomY(v) { zoomController.setZoom(null, v); },

    // Feature 96
    classifyTrackCategory,
    filterTracks,
    mountTrackFilterBar,

    // Feature 97
    toggleTrackSolo,
    muteAllTracks,
    unmuteAllTracks,
    clearAllSolos,
    mountMixerQuickToolbar,

    // Feature 98
    getAllFeatures,
    openFeatureExplorer,

    // Feature 99
    extractPublishMetadata,
    openPublishWizard,

    // Feature 100
    setTheme,
    getTheme,
    mountThemeSwitcher,

    // Utilities
    notify,
    midiToName,
  };

  global.AetherProUX = AetherProUX;
  if (typeof module !== 'undefined' && module.exports) {
    module.exports = AetherProUX;
  }
})(typeof window !== 'undefined' ? window : globalThis);
