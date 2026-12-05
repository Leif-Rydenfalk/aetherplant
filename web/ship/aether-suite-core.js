// Aetherplant ce-net Creative Suite Core (v82)
// Shared across Orchestra Hall, Ableton Score Composer, and Phase-Plant Synth Lab:
//   1. Exact Ableton Live Computer MIDI Keyboard (Z/X octave, A-L + W-P notes, C V B N M scale chords, Esc Stop All)
//   2. Ultra-Realistic Multi-Mic Concert Hall + 6 Stereo IRs + Built-In Synths + Live Ableton Effects Rack
//   3. Bulletproof STOP ALL NOTES voice tracker (zero stuck notes ever!)
//   4. ce-net .cell Profile Persistence + Standard .MID Import & Export!

(function (global) {
  'use strict';

  const NOTE_NAMES = ['C', 'C#', 'D', 'D#', 'E', 'F', 'F#', 'G', 'G#', 'A', 'A#', 'B'];
  const SCALES = {
    minor:          { name: 'Natural Minor',  iv: [0, 2, 3, 5, 7, 8, 10] },
    major:          { name: 'Major (Ionian)', iv: [0, 2, 4, 5, 7, 9, 11] },
    dorian:         { name: 'Dorian',         iv: [0, 2, 3, 5, 7, 9, 10] },
    phrygian:       { name: 'Phrygian Dark',  iv: [0, 1, 3, 5, 7, 8, 10] },
    lydian:         { name: 'Lydian Cinema',  iv: [0, 2, 4, 6, 7, 9, 11] },
    harmonic_minor: { name: 'Harmonic Minor', iv: [0, 2, 3, 5, 7, 8, 11] },
    pentatonic:     { name: 'Minor Pent',     iv: [0, 3, 5, 7, 10, 12, 15] },
  };

  // Exact Ableton Live Computer MIDI Keyboard note layout!
  const ABLETON_NOTE_KEYS = {
    a: 0, w: 1, s: 2, e: 3, d: 4, f: 5, t: 6, g: 7, y: 8, h: 9, u: 10, j: 11,
    k: 12, o: 13, l: 14, p: 15, ';': 16,
  };
  const CHORD_KEYS = ['c', 'v', 'b', 'n', 'm'];

  const DEFAULT_CVBNM = [
    { key: 'c', deg: 0, voicing: '9th' },       // i9 / Imaj9
    { key: 'v', deg: 5, voicing: 'maj7_open' }, // VI / vi
    { key: 'b', deg: 2, voicing: '7th' },       // III / iii
    { key: 'n', deg: 3, voicing: '9th' },       // iv9 / IVmaj9
    { key: 'm', deg: 4, voicing: 'sus4' },      // v / Vsus4
  ];

  const ROMAN = ['I', 'II', 'III', 'IV', 'V', 'VI', 'VII'];

  function loadCvbnmConfig() {
    try {
      const raw = localStorage.getItem('aether_cvbnm_v1');
      if (raw) {
        const parsed = JSON.parse(raw);
        if (Array.isArray(parsed) && parsed.length === 5) return parsed;
      }
    } catch (_) {}
    return DEFAULT_CVBNM.map((x) => ({ ...x }));
  }

  function saveCvbnmConfig(cfg) {
    try { localStorage.setItem('aether_cvbnm_v1', JSON.stringify(cfg)); } catch (_) {}
  }

  function scaleNote(rootKey, scaleId, octBase, degree) {
    const sc = (SCALES[scaleId] || SCALES.minor).iv;
    const len = sc.length;
    const wraps = Math.floor(degree / len);
    const idx = ((degree % len) + len) % len;
    return octBase + rootKey + sc[idx] + wraps * 12;
  }

  function buildScaleChord(rootKey, scaleId, octBase, deg, voicing = '7th') {
    const n0 = scaleNote(rootKey, scaleId, octBase, deg);
    const n2 = scaleNote(rootKey, scaleId, octBase, deg + 2);
    const n4 = scaleNote(rootKey, scaleId, octBase, deg + 4);
    const n6 = scaleNote(rootKey, scaleId, octBase, deg + 6);
    const n8 = scaleNote(rootKey, scaleId, octBase, deg + 8);
    const n3 = scaleNote(rootKey, scaleId, octBase, deg + 3);
    const thirdSemi = n2 - n0;
    const rootName = NOTE_NAMES[((n0 % 12) + 12) % 12];
    const qual = thirdSemi === 3 ? 'm' : thirdSemi === 4 ? '' : '';

    if (voicing === 'triad') return { notes: [n0, n2, n4], label: `${rootName}${qual}`, roman: ROMAN[deg % 7] };
    if (voicing === 'power') return { notes: [n0 - 12, n0, n4, n0 + 12], label: `${rootName}5`, roman: ROMAN[deg % 7] };
    if (voicing === 'oct5')  return { notes: [n0 - 12, n0, n4, n0 + 12], label: `${rootName}8+5`, roman: ROMAN[deg % 7] };
    if (voicing === 'sus4')  return { notes: [n0, n3, n4, n6], label: `${rootName}7sus4`, roman: ROMAN[deg % 7] };
    if (voicing === 'add9')  return { notes: [n0, n2, n4, n8], label: `${rootName}${qual}add9`, roman: ROMAN[deg % 7] };
    if (voicing === '9th')   return { notes: [n0 - 12, n0, n2, n4, n6, n8], label: `${rootName}${qual}9`, roman: ROMAN[deg % 7] };
    if (voicing === 'maj7_open') return { notes: [n0 - 12, n4 - 12, n0, n2, n6], label: `${rootName}${qual}7`, roman: ROMAN[deg % 7] };
    return { notes: [n0, n2, n4, n6], label: `${rootName}${qual}7`, roman: ROMAN[deg % 7] };
  }

  // Dynamic One-Finger Scale Chord Engine: press ANY single MIDI note -> plays the exact diatonic chord in (rootKey, scaleId)!
  function buildDynamicChordForMidi(midi, rootKey, scaleId, voicing = '7th') {
    const sc = (SCALES[scaleId] || SCALES.minor).iv;
    const rel = ((Math.round(midi) - rootKey) % 12 + 12) % 12;
    let bestDeg = 0, bestDist = 99;
    for (let i = 0; i < Math.min(7, sc.length); i++) {
      const sMod = ((sc[i] % 12) + 12) % 12;
      const dist = Math.min(Math.abs(sMod - rel), 12 - Math.abs(sMod - rel));
      if (dist < bestDist) { bestDist = dist; bestDeg = i; }
    }
    const baseOct = Math.floor((Math.round(midi) - rootKey) / 12) * 12;
    const ch = buildScaleChord(rootKey, scaleId, baseOct, bestDeg, voicing);
    // Keep chord centered cleanly around the played octave
    const shift = Math.round((midi - ch.notes[ch.notes.length > 4 ? 1 : 0]) / 12) * 12;
    return {
      notes: ch.notes.map((n) => Math.max(24, Math.min(104, n + shift))),
      label: ch.label,
      roman: ch.roman,
      deg: bestDeg,
    };
  }

  function midiToName(m) {
    return NOTE_NAMES[((Math.round(m) % 12) + 12) % 12] + (Math.floor(Math.round(m) / 12) - 1);
  }

  // Proper MIDI Velocity (0..127) helpers — cleanly accepts integer 0..127 OR float 0..1!
  function velTo127(v) {
    if (v == null || !Number.isFinite(+v)) return 96;
    const x = +v;
    if (x <= 1.0 && x > 0) return Math.max(1, Math.min(127, Math.round(x * 127)));
    return Math.max(0, Math.min(127, Math.round(x)));
  }
  function velToNorm(v) {
    return velTo127(v) / 127;
  }

  // ---------------- INSTRUMENT CATALOG (REAL STUDIO SAMPLES + SYNTHS!) ----------------
  const INSTRUMENT_CATALOG = [
    { id: 'piano',             name: 'Yamaha C5 Concert Grand',      icon: '🎹', type: 'sample', bank: 'studio',    key: 'piano',             col: '#e8c468', pan: -0.18, vol: 0.92, sustain: false, release: 1.5,  sx: 0.44, sy: 0.64 },
    { id: 'violin',            name: 'Solo Stradivarius Violin',     icon: '🎻', type: 'sample', bank: 'studio',    key: 'violin',            col: '#f59e0b', pan: -0.52, vol: 0.88, sustain: true,  release: 0.95, sx: 0.25, sy: 0.62 },
    { id: 'string_ensemble_1', name: 'Symphonic 24-Piece Strings',   icon: '🎻', type: 'sample', bank: 'orchestra', key: 'string_ensemble_1', col: '#fbbf24', pan:  0.00, vol: 0.86, sustain: true,  release: 1.45, sx: 0.50, sy: 0.48 },
    { id: 'viola',             name: 'Orchestral Viola Section',     icon: '🎻', type: 'sample', bank: 'orchestra', key: 'viola',             col: '#fb923c', pan: -0.22, vol: 0.82, sustain: true,  release: 1.05, sx: 0.37, sy: 0.50 },
    { id: 'cello',             name: 'Solo Studio Cello',            icon: '🎻', type: 'sample', bank: 'studio',    key: 'cello',             col: '#ef4444', pan:  0.38, vol: 0.88, sustain: true,  release: 1.15, sx: 0.69, sy: 0.58 },
    { id: 'contrabass',        name: 'Studio Contrabass Section',    icon: '🎻', type: 'sample', bank: 'studio',    key: 'contrabass',        col: '#dc2626', pan:  0.60, vol: 0.92, sustain: true,  release: 1.25, sx: 0.82, sy: 0.50 },
    { id: 'pizzicato_strings', name: 'Pizzicato Strings',            icon: '🎻', type: 'sample', bank: 'orchestra', key: 'pizzicato_strings', col: '#f472b6', pan: -0.34, vol: 0.84, sustain: false, release: 0.55, sx: 0.31, sy: 0.72 },
    { id: 'french_horn',       name: 'Orchestral French Horn',       icon: '🎺', type: 'sample', bank: 'studio',    key: 'french-horn',       col: '#38bdf8', pan: -0.28, vol: 0.84, sustain: true,  release: 1.15, sx: 0.34, sy: 0.30 },
    { id: 'orchestral_harp',   name: 'Concert Orchestral Harp',      icon: '🎵', type: 'sample', bank: 'studio',    key: 'harp',              col: '#a78bfa', pan: -0.68, vol: 0.80, sustain: false, release: 2.2,  sx: 0.14, sy: 0.44 },
    { id: 'timpani',           name: 'Symphonic Timpani',            icon: '🥁', type: 'sample', bank: 'orchestra', key: 'timpani',           col: '#34d399', pan:  0.04, vol: 0.94, sustain: false, release: 1.6,  sx: 0.52, sy: 0.18 },
    // Built-in Synths right inside the Orchestra & Composer!
    { id: 'synth_rhodes',      name: 'Spaceship Lounge Jazz Rhodes', icon: '🎷', type: 'synth',  synthKind: 'rhodes',      col: '#38bdf8', pan: -0.10, vol: 0.90, sustain: false, release: 1.4,  sx: 0.48, sy: 0.74 },
    { id: 'synth_cs80',        name: 'Blade Runner CS-80 Brass/Str', icon: '🎹', type: 'synth',  synthKind: 'cs80',        col: '#c084fc', pan:  0.22, vol: 0.84, sustain: true,  release: 1.7,  sx: 0.62, sy: 0.36 },
    { id: 'synth_moog',        name: 'Moog Cinema Sub Bass Synth',   icon: '🔥', type: 'synth',  synthKind: 'moog_sub',    col: '#f43f5e', pan:  0.00, vol: 0.90, sustain: true,  release: 0.55, sx: 0.50, sy: 0.28 },
    { id: 'synth_pad',         name: 'Celestial Shimmer Choir Pad',  icon: '🌌', type: 'synth',  synthKind: 'shimmer_pad', col: '#818cf8', pan:  0.14, vol: 0.80, sustain: true,  release: 2.2,  sx: 0.64, sy: 0.24 },
    { id: 'synth_bell',        name: 'Crystalline FM Glass Bell',    icon: '✨', type: 'synth',  synthKind: 'crystal_bell',col: '#67e8f9', pan: -0.42, vol: 0.78, sustain: false, release: 1.9,  sx: 0.24, sy: 0.36 },
    { id: 'synth_lead',        name: 'Gliding Analog Mono Lead',     icon: '⚡', type: 'synth',  synthKind: 'analog_lead', col: '#facc15', pan:  0.08, vol: 0.82, sustain: true,  release: 0.45, sx: 0.56, sy: 0.68 },
  ];

  const HALL_IRS = [
    { value: 'samples/ir/berlin_tunnel_ir.wav', name: '🏛 Berlin Cathedral Tunnel (Real WAV IR)' },
    { value: 'synth://vienna_golden_hall',      name: '🎻 Vienna Musikverein Golden Hall (2.9s Stereo)' },
    { value: 'samples/ir/matrix-reverb3.mp3',   name: '🎼 Matrix Symphony Concert Hall (Real IR)' },
    { value: 'synth://abbey_studio_one',        name: '🎬 Abbey Road Studio One Scoring Stage (2.0s)' },
    { value: 'samples/ir/cosmic-ping-long.mp3', name: '🌌 Cosmic 13-Second Space Cathedral (Real IR)' },
    { value: 'samples/ir/spatialized2.mp3',     name: '🏠 Spatialized Orchestra Chamber (Real IR)' },
  ];

  const FX_CATALOG = [
    { kind: 'dist',    name: '🔥 Distortion / Tube', l1: 'Drive', r1: [0, 1, 0.02],       d1: 0.35, l2: 'Tone',  r2: [600, 14000, 100], d2: 6800, l3: 'Mix', r3: [0, 1, 0.02], d3: 0.55 },
    { kind: 'eq3',     name: '🎛 3-Band EQ Eight',   l1: 'Low dB',r1: [-12, 12, 0.5],     d1: 2.0,  l2: 'Mid dB',r2: [-12, 12, 0.5],    d2: 0.5,  l3: 'Hi dB',r3: [-12, 12, 0.5], d3: 2.5 },
    { kind: 'chorus',  name: '🌊 Stereo Chorus',     l1: 'Rate',  r1: [0.1, 5, 0.05],     d1: 0.65, l2: 'Depth', r2: [0, 1, 0.02],      d2: 0.48, l3: 'Mix', r3: [0, 1, 0.02], d3: 0.42 },
    { kind: 'delay',   name: '🔁 Ping-Pong Delay',   l1: 'ms',    r1: [40, 950, 10],      d1: 340,  l2: 'Fb',    r2: [0, 0.82, 0.02],   d2: 0.42, l3: 'Mix', r3: [0, 1, 0.02], d3: 0.30 },
    { kind: 'filter',  name: '🌀 Resonant Filter',   l1: 'Cutoff',r1: [120, 16000, 40],   d1: 4200, l2: 'Res Q', r2: [0.5, 14, 0.2],    d2: 2.2,  l3: 'Mode',r3: [0, 2, 1],    d3: 0 },
    { kind: 'comp',    name: '💥 Glue Compressor',   l1: 'Thresh',r1: [-36, -2, 1],       d1: -14,  l2: 'Ratio', r2: [1.5, 16, 0.5],    d2: 4.5,  l3: 'Gain',r3: [0.6, 2.2, 0.05], d3: 1.15 },
    { kind: 'lofi',    name: '📻 Vinyl / Tape Grit', l1: 'Grit',  r1: [0, 1, 0.02],       d1: 0.40, l2: 'Warmth',r2: [900, 9000, 100],  d2: 3400, l3: 'Mix', r3: [0, 1, 0.02], d3: 0.45 },
    { kind: 'shimmer', name: '✨ Hall Sparkle',      l1: 'Air Hz',r1: [1800, 12000, 100], d1: 4800, l2: 'Decay', r2: [0, 0.82, 0.02],   d2: 0.55, l3: 'Mix', r3: [0, 1, 0.02], d3: 0.38 },
  ];

  // ---------------- ULTRA-REALISTIC CONCERT HALL + SYNTH + ABLETON FX RACK AUDIO ENGINE ----------------
  class AetherConcertEngine {
    constructor() {
      this.ac = null;
      this.manifests = {};
      this.bufCache = new Map();
      this.loopCache = new Map();
      this.irCache = new Map();
      this.activeVoices = new Set(); // GUARANTEES Stop-All kills every single oscillator & buffer!
      this.legatoVoice = null;
      this.legatoStack = [];
      this.spatial = {
        ir: 'samples/ir/berlin_tunnel_ir.wav',
        revWet: 0.54,
        preDelayMs: 26,
        hallTone: 10800,
        hallHp: 140,
        earlyLevel: 0.34,
        stageDepth: 0.38,
        stereoWidth: 1.32,
        tapeDrive: 0.16,
        masterVol: 0.94,
        glideMs: 140,
        divisi: 0.55,
        vibrato: 0.34,
        humanizeMs: 8,
      };
      this.fxRack = [
        { id: 'fx-eq',   kind: 'eq3',  enabled: true, p1: 1.5, p2: 0.5, p3: 2.2, mix: 1.0 },
        { id: 'fx-dist', kind: 'dist', enabled: false, p1: 0.32, p2: 6800, p3: 0, mix: 0.42 },
      ];
      this.fxGroups = []; // Parallel Ableton Split & Merge Chains: [{ id, name, enabled, mute, solo, gain, pan, band, fx: [...] }]
      this.fxNodes = [];
    }

    _makeCurve(amount) {
      const n = 1024, c = new Float32Array(n), k = 1 + amount * 14;
      for (let i = 0; i < n; i++) { const x = (i * 2) / n - 1; c[i] = Math.tanh(x * k) / Math.tanh(k); }
      return c;
    }

    _synthStereoIr(kind) {
      const sr = this.ac.sampleRate;
      const isVienna = kind === 'synth://vienna_golden_hall';
      const dur = isVienna ? 2.9 : 2.0;
      const len = Math.floor(sr * dur);
      const buf = this.ac.createBuffer(2, len, sr);
      const l = buf.getChannelData(0), r = buf.getChannelData(1);
      // Early stage reflections (decca tree wooden reflections!)
      const erTaps = isVienna
        ? [[0.011, 0.55, 0.35], [0.019, 0.32, 0.58], [0.028, 0.42, 0.40], [0.041, 0.28, 0.36], [0.057, 0.22, 0.25]]
        : [[0.008, 0.52, 0.42], [0.015, 0.36, 0.48], [0.024, 0.30, 0.28], [0.036, 0.22, 0.24]];
      for (const [sec, gl, gr] of erTaps) {
        const idx = Math.min(len - 1, Math.floor(sec * sr));
        l[idx] += gl; r[idx] += gr;
      }
      // Diffuse warm exponential wooden tail with natural HF air decay!
      let lpL = 0, lpR = 0, seed = isVienna ? 133791 : 884213;
      const rand = () => { seed = (seed * 1664525 + 1013904223) >>> 0; return (seed / 4294967295) * 2 - 1; };
      const tau = isVienna ? 0.58 : 0.38;
      for (let i = 0; i < len; i++) {
        const t = i / sr;
        const env = Math.pow(Math.min(1, t / 0.035), 1.4) * Math.exp(-t / tau);
        const damp = Math.max(0.06, 0.52 * Math.exp(-t * (isVienna ? 0.65 : 0.95)));
        lpL += damp * (rand() - lpL);
        lpR += damp * (rand() - lpR);
        l[i] += lpL * env * 0.45;
        r[i] += lpR * env * 0.45;
      }
      return buf;
    }

    async ensureReady() {
      if (!this.ac) {
        this.ac = new (global.AudioContext || global.webkitAudioContext)({ latencyHint: 'interactive' });
        const ac = this.ac;

        this.stageIn = ac.createGain(); this.stageIn.gain.value = 1.0;
        this.dryGain = ac.createGain(); this.dryGain.gain.value = 1.0 - this.spatial.stageDepth * 0.45;

        // Early Reflections Multi-Tap Wooden Stage Bus!
        this.earlySend = ac.createGain(); this.earlySend.gain.value = this.spatial.earlyLevel;
        this.erD1 = ac.createDelay(0.12); this.erD1.delayTime.value = 0.014;
        this.erD2 = ac.createDelay(0.12); this.erD2.delayTime.value = 0.023;
        this.erD3 = ac.createDelay(0.12); this.erD3.delayTime.value = 0.037;
        this.erLp = ac.createBiquadFilter(); this.erLp.type = 'lowpass'; this.erLp.frequency.value = 5400;
        const erMerge = ac.createChannelMerger(2);
        this.earlySend.connect(this.erLp);
        this.erLp.connect(this.erD1); this.erLp.connect(this.erD2); this.erLp.connect(this.erD3);
        this.erD1.connect(erMerge, 0, 0); this.erD2.connect(erMerge, 0, 1);
        this.erD3.connect(erMerge, 0, 0); this.erD3.connect(erMerge, 0, 1);

        // Real Recorded Stereo Convolution Concert Hall Bus!
        this.revSend = ac.createGain(); this.revSend.gain.value = this.spatial.revWet;
        this.hallHp = ac.createBiquadFilter(); this.hallHp.type = 'highpass'; this.hallHp.frequency.value = this.spatial.hallHp;
        this.preDelay = ac.createDelay(0.2); this.preDelay.delayTime.value = this.spatial.preDelayMs * 0.001;
        this.convolver = ac.createConvolver();
        this.hallLp = ac.createBiquadFilter(); this.hallLp.type = 'lowpass'; this.hallLp.frequency.value = this.spatial.hallTone;

        // Pre-FX Rack Sum Bus -> Ableton Effects Rack -> Mid/Side Stereo Width -> Tape -> Limiter -> Master!
        this.preFxBus = ac.createGain(); this.preFxBus.gain.value = 1.0;
        this.postFxBus = ac.createGain(); this.postFxBus.gain.value = 1.0;

        // Mid/Side Stereo Width Matrix
        const split = ac.createChannelSplitter(2);
        const merge = ac.createChannelMerger(2);
        this.msMid = ac.createGain(); this.msMid.gain.value = 0.5;
        this.msSideL = ac.createGain(); this.msSideL.gain.value = 0.5 * this.spatial.stereoWidth;
        this.msSideR = ac.createGain(); this.msSideR.gain.value = -0.5 * this.spatial.stereoWidth;
        this.msSideInv = ac.createGain(); this.msSideInv.gain.value = -1.0;

        this.tapeShaper = ac.createWaveShaper();
        this.tapeShaper.curve = this._makeCurve(this.spatial.tapeDrive);
        this.tapeShaper.oversample = '2x';

        this.limiter = ac.createDynamicsCompressor();
        this.limiter.threshold.value = -2.2; this.limiter.knee.value = 6;
        this.limiter.ratio.value = 12; this.limiter.attack.value = 0.003; this.limiter.release.value = 0.12;

        this.masterGain = ac.createGain(); this.masterGain.gain.value = this.spatial.masterVol;
        this.analyser = ac.createAnalyser(); this.analyser.fftSize = 1024;
        this.timeBuf = new Float32Array(this.analyser.fftSize);

        // Wire Spatial Hall
        this.stageIn.connect(this.dryGain); this.dryGain.connect(this.preFxBus);
        this.stageIn.connect(this.earlySend); erMerge.connect(this.preFxBus);
        this.stageIn.connect(this.revSend);
        this.revSend.connect(this.hallHp); this.hallHp.connect(this.preDelay);
        this.preDelay.connect(this.convolver); this.convolver.connect(this.hallLp); this.hallLp.connect(this.preFxBus);

        // Build Ableton Effects Rack chain between preFxBus -> postFxBus
        this.rebuildFxRack();

        // Wire M/S Stereo Width -> Tape -> Limiter -> Master -> Analyser -> Speakers
        this.postFxBus.connect(split);
        split.connect(this.msMid, 0); split.connect(this.msMid, 1);
        split.connect(this.msSideL, 0); split.connect(this.msSideR, 1);
        const sideSum = ac.createGain(); sideSum.gain.value = 1.0;
        this.msSideL.connect(sideSum); this.msSideR.connect(sideSum);
        sideSum.connect(this.msSideInv);
        this.msMid.connect(merge, 0, 0); sideSum.connect(merge, 0, 0);
        this.msMid.connect(merge, 0, 1); this.msSideInv.connect(merge, 0, 1);

        merge.connect(this.tapeShaper);
        this.tapeShaper.connect(this.limiter);
        this.limiter.connect(this.masterGain);
        this.masterGain.connect(this.analyser);
        this.analyser.connect(ac.destination);

        await Promise.all([
          fetch('samples/studio/manifest.json').then((r) => r.json()).then((j) => { this.manifests.studio = j; }),
          fetch('samples/orchestra/manifest.json').then((r) => r.json()).then((j) => { this.manifests.orchestra = j; }),
          this.loadIr(this.spatial.ir),
        ]);
      }
      if (this.ac.state === 'suspended') await this.ac.resume();
    }

    async loadIr(url) {
      this.spatial.ir = url;
      if (!this.ac) return;
      if (!this.irCache.has(url)) {
        if (url.startsWith('synth://')) {
          this.irCache.set(url, this._synthStereoIr(url));
        } else {
          const resp = await fetch(url);
          const dec = await this.ac.decodeAudioData(await resp.arrayBuffer());
          this.irCache.set(url, dec);
        }
      }
      this.convolver.buffer = this.irCache.get(url);
    }

    applySpatial() {
      if (!this.ac) return;
      const s = this.spatial;
      this.dryGain.gain.value = Math.max(0.2, 1.0 - s.stageDepth * 0.55);
      this.earlySend.gain.value = s.earlyLevel * (0.65 + s.stageDepth * 0.7);
      this.revSend.gain.value = s.revWet * (0.75 + s.stageDepth * 0.65);
      this.preDelay.delayTime.value = s.preDelayMs * 0.001;
      this.hallLp.frequency.value = s.hallTone;
      this.hallHp.frequency.value = s.hallHp;
      this.msSideL.gain.value = 0.5 * s.stereoWidth;
      this.msSideR.gain.value = -0.5 * s.stereoWidth;
      this.tapeShaper.curve = this._makeCurve(s.tapeDrive);
      this.masterGain.gain.value = s.masterVol;
    }

    _wireSingleFxUnit(ac, cur, fx) {
      const inp = ac.createGain();
      const out = ac.createGain();
      const dry = ac.createGain();
      const wet = ac.createGain();
      const mix = fx.kind === 'eq3' || fx.kind === 'comp' || fx.kind === 'filter' ? 1.0 : Math.max(0, Math.min(1, fx.mix ?? 0.5));
      dry.gain.value = 1 - mix * 0.65;
      wet.gain.value = mix;
      cur.connect(inp);
      inp.connect(dry); dry.connect(out);
      let lfo = null;

      if (fx.kind === 'dist' || fx.kind === 'lofi') {
        const sh = ac.createWaveShaper();
        sh.curve = this._makeCurve(fx.kind === 'lofi' ? 0.2 + fx.p1 * 1.4 : fx.p1);
        sh.oversample = '2x';
        const lp = ac.createBiquadFilter(); lp.type = 'lowpass'; lp.frequency.value = Math.max(400, fx.p2 || 5000);
        inp.connect(sh); sh.connect(lp); lp.connect(wet); wet.connect(out);
      } else if (fx.kind === 'eq3') {
        const lo = ac.createBiquadFilter(); lo.type = 'lowshelf'; lo.frequency.value = 210; lo.gain.value = fx.p1;
        const md = ac.createBiquadFilter(); md.type = 'peaking'; md.frequency.value = 1200; md.Q.value = 1.0; md.gain.value = fx.p2;
        const hi = ac.createBiquadFilter(); hi.type = 'highshelf'; hi.frequency.value = 4600; hi.gain.value = fx.p3;
        dry.gain.value = 0; wet.gain.value = 1;
        inp.connect(lo); lo.connect(md); md.connect(hi); hi.connect(wet); wet.connect(out);
      } else if (fx.kind === 'chorus') {
        const dl = ac.createDelay(0.08); dl.delayTime.value = 0.018;
        const dr = ac.createDelay(0.08); dr.delayTime.value = 0.025;
        lfo = ac.createOscillator(); lfo.frequency.value = Math.max(0.05, fx.p1 || 0.6);
        const lg = ac.createGain(); lg.gain.value = 0.0045 * (fx.p2 || 0.5);
        const lg2 = ac.createGain(); lg2.gain.value = -0.0045 * (fx.p2 || 0.5);
        lfo.connect(lg); lg.connect(dl.delayTime);
        lfo.connect(lg2); lg2.connect(dr.delayTime);
        lfo.start();
        const mrg = ac.createChannelMerger(2);
        inp.connect(dl); inp.connect(dr); dl.connect(mrg, 0, 0); dr.connect(mrg, 0, 1);
        mrg.connect(wet); wet.connect(out);
      } else if (fx.kind === 'delay' || fx.kind === 'shimmer') {
        const tSec = fx.kind === 'shimmer' ? 0.19 : Math.max(0.03, Math.min(1.2, (fx.p1 || 340) * 0.001));
        const dl = ac.createDelay(1.5); dl.delayTime.value = tSec;
        const dr = ac.createDelay(1.5); dr.delayTime.value = Math.min(1.45, tSec * 1.33);
        const fb = ac.createGain(); fb.gain.value = Math.min(0.84, fx.p2 || 0.42);
        const flt = ac.createBiquadFilter();
        flt.type = fx.kind === 'shimmer' ? 'highshelf' : 'lowpass';
        flt.frequency.value = fx.kind === 'shimmer' ? (fx.p1 || 4800) : 4400;
        if (fx.kind === 'shimmer') flt.gain.value = 7.5;
        const mrg = ac.createChannelMerger(2);
        inp.connect(flt); flt.connect(dl); dl.connect(fb); fb.connect(dr); dr.connect(fb);
        dl.connect(mrg, 0, 0); dr.connect(mrg, 0, 1); mrg.connect(wet); wet.connect(out);
      } else if (fx.kind === 'filter') {
        const flt = ac.createBiquadFilter();
        flt.type = ['lowpass', 'bandpass', 'highpass'][Math.round(fx.p3 || 0)] || 'lowpass';
        flt.frequency.value = Math.max(80, Math.min(18000, fx.p1 || 4200));
        flt.Q.value = Math.max(0.5, fx.p2 || 2.0);
        dry.gain.value = 0; wet.gain.value = 1;
        inp.connect(flt); flt.connect(wet); wet.connect(out);
      } else if (fx.kind === 'comp') {
        const cmp = ac.createDynamicsCompressor();
        cmp.threshold.value = fx.p1 ?? -14; cmp.ratio.value = fx.p2 ?? 4.5; cmp.knee.value = 10;
        const mk = ac.createGain(); mk.gain.value = fx.p3 ?? 1.15;
        dry.gain.value = 0; wet.gain.value = 1;
        inp.connect(cmp); cmp.connect(mk); mk.connect(wet); wet.connect(out);
      } else {
        inp.connect(out);
      }
      this.fxNodes.push({ inp, out, lfo });
      return out;
    }

    rebuildFxRack() {
      if (!this.ac || !this.preFxBus || !this.postFxBus) return;
      try { this.preFxBus.disconnect(); } catch (_) {}
      for (const n of this.fxNodes) {
        try { if (n.lfo) n.lfo.stop(); } catch (_) {}
        try { n.out.disconnect(); } catch (_) {}
      }
      this.fxNodes = [];
      const ac = this.ac;

      // TRUE ABLETON PARALLEL SPLIT & MERGE GROUPS when fxGroups is populated!
      if (Array.isArray(this.fxGroups) && this.fxGroups.length > 0) {
        const anySolo = this.fxGroups.some((g) => g.solo);
        const mergeBus = ac.createGain(); mergeBus.gain.value = 1.0;
        this.fxNodes.push({ inp: mergeBus, out: mergeBus, lfo: null });
        let activeBranches = 0;
        for (const grp of this.fxGroups) {
          if (grp.enabled === false || grp.mute || (anySolo && !grp.solo)) continue;
          activeBranches++;
          let branch = ac.createGain(); branch.gain.value = 1.0;
          this.preFxBus.connect(branch);
          this.fxNodes.push({ inp: branch, out: branch, lfo: null });
          // Optional Band-Split Crossover (Low / Mid / High / Full)!
          if (grp.band === 'low') {
            const lp = ac.createBiquadFilter(); lp.type = 'lowpass'; lp.frequency.value = 260; lp.Q.value = 0.707;
            branch.connect(lp); branch = lp; this.fxNodes.push({ inp: lp, out: lp, lfo: null });
          } else if (grp.band === 'mid') {
            const hp = ac.createBiquadFilter(); hp.type = 'highpass'; hp.frequency.value = 260;
            const lp = ac.createBiquadFilter(); lp.type = 'lowpass'; lp.frequency.value = 3200;
            branch.connect(hp); hp.connect(lp); branch = lp; this.fxNodes.push({ inp: hp, out: lp, lfo: null });
          } else if (grp.band === 'high') {
            const hp = ac.createBiquadFilter(); hp.type = 'highpass'; hp.frequency.value = 3200; hp.Q.value = 0.707;
            branch.connect(hp); branch = hp; this.fxNodes.push({ inp: hp, out: hp, lfo: null });
          }
          for (const fx of (grp.fx || [])) {
            if (!fx.enabled) continue;
            branch = this._wireSingleFxUnit(ac, branch, fx);
          }
          const gGain = ac.createGain(); gGain.gain.value = grp.gain ?? 1.0;
          const gPan = ac.createStereoPanner(); gPan.pan.value = Math.max(-1, Math.min(1, grp.pan ?? 0));
          branch.connect(gGain); gGain.connect(gPan); gPan.connect(mergeBus);
          this.fxNodes.push({ inp: gGain, out: gPan, lfo: null });
        }
        if (activeBranches === 0) this.preFxBus.connect(this.postFxBus);
        else mergeBus.connect(this.postFxBus);
        return;
      }

      // Standard Serial Ableton FX Rack
      let cur = this.preFxBus;
      for (const fx of this.fxRack) {
        if (!fx.enabled) continue;
        cur = this._wireSingleFxUnit(ac, cur, fx);
      }
      cur.connect(this.postFxBus);
    }

    findZone(bank, key, midi) {
      const m = this.manifests[bank];
      if (!m || !m[key] || !m[key].length) return null;
      const zones = m[key];
      let best = zones[0], bd = Math.abs(zones[0].midi - midi);
      for (let i = 1; i < zones.length; i++) {
        const d = Math.abs(zones[i].midi - midi);
        if (d < bd) { bd = d; best = zones[i]; }
      }
      return { url: `samples/${bank}/${best.file}`, rootMidi: best.midi, semi: midi - best.midi };
    }

    _findZeroLoop(buf) {
      const ch = buf.getChannelData(0), n = ch.length;
      if (n < 4096) return { ls: 0, le: buf.duration };
      let ls = Math.floor(n * 0.28), le = Math.floor(n * 0.78);
      const lim = Math.min(4096, Math.floor(n * 0.12));
      for (let i = ls; i < Math.min(n - 2, ls + lim); i++) { if (ch[i] <= 0 && ch[i + 1] > 0) { ls = i; break; } }
      for (let i = Math.max(ls + 1024, le - lim); i < Math.min(n - 2, le); i++) { if (ch[i] <= 0 && ch[i + 1] > 0) { le = i; break; } }
      return { ls: ls / buf.sampleRate, le: le / buf.sampleRate };
    }

    async getSampleBuf(url) {
      if (this.bufCache.has(url)) return this.bufCache.get(url);
      const p = fetch(url).then((r) => r.arrayBuffer()).then((arr) => this.ac.decodeAudioData(arr)).then((buf) => {
        this.bufCache.set(url, buf);
        this.loopCache.set(url, this._findZeroLoop(buf));
        return buf;
      });
      this.bufCache.set(url, p);
      return p;
    }

    _registerVoice(voiceObj, cleanupMs) {
      this.activeVoices.add(voiceObj);
      if (cleanupMs > 0) {
        setTimeout(() => this.activeVoices.delete(voiceObj), cleanupMs);
      }
      return voiceObj;
    }

    // HARD BULLETPROOF STOP ALL NOTES — kills every sample, synth osc, legato voice & held stack!
    stopAllNotes() {
      this.legatoStack.length = 0;
      this.legatoVoice = null;
      if (!this.ac) { this.activeVoices.clear(); return; }
      const now = this.ac.currentTime;
      for (const v of Array.from(this.activeVoices)) {
        try {
          if (v.env) {
            v.env.gain.cancelScheduledValues(now);
            v.env.gain.setValueAtTime(Math.max(0.0001, v.env.gain.value || 0.001), now);
            v.env.gain.exponentialRampToValueAtTime(0.0001, now + 0.02);
          }
          if (v.nodes) v.nodes.forEach((nd) => { try { nd.stop(now + 0.03); } catch (_) {} });
        } catch (_) {}
      }
      if (this.wasmBridge) this.wasmBridge.stopAll();
      this.activeVoices.clear();
    }

    // Trigger ANY Real Studio Sample OR Built-In Synth Instrument (vel accepts 0..127 MIDI velocity OR 0..1!)
    async triggerInstrument(inst, midi, vel = 96, durSec = null, when = null, opts = {}) {
      await this.ensureReady();
      const ac = this.ac;
      const v127 = velTo127(vel);
      if (v127 <= 0) return null;
      const vNorm = v127 / 127;
      // Musical velocity curve: soft notes are genuinely whisper-soft & dark; vel 127 rings bright & bold!
      const vDyn = Math.pow(vNorm, 1.48);
      const hum = (opts.humanize && this.spatial.humanizeMs > 0) ? (Math.random() * this.spatial.humanizeMs * 0.001) : 0;
      const t0 = (when != null ? Math.max(ac.currentTime + 0.004, when) : ac.currentTime + 0.004) + hum;
      const vol = (inst.vol ?? 0.85) * vDyn;
      const panVal = Math.max(-0.95, Math.min(0.95, inst.pan ?? 0));

      if (inst.type === 'wasm_synth' && this.wasmBridge) {
        return this.wasmBridge.triggerPatchNote(inst.synth_patch, midi, v127, durSec);
      }

      if (inst.type === 'synth') {
        return this._triggerSynthVoice(inst, midi, vol, panVal, durSec, t0, vNorm);
      }

      const z = this.findZone(inst.bank, inst.key, midi);
      if (!z) return null;
      const buf = await this.getSampleBuf(z.url);
      const lp = this.loopCache.get(z.url) || { ls: 0.25, le: Math.max(0.5, buf.duration - 0.1) };
      const div = inst.divisi != null ? inst.divisi : this.spatial.divisi;
      const vib = inst.vibrato != null ? inst.vibrato : this.spatial.vibrato;
      const isEns = inst.sustain && (div > 0.12 || inst.key === 'string_ensemble_1');
      const layers = isEns ? [
        { det: 0, off: 0, pan: panVal, g: 0.62 },
        { det: -6.8 * Math.max(0.35, div), off: 0.015, pan: Math.max(-0.92, panVal - 0.28 * Math.max(0.4, div)), g: 0.44 },
        { det: +7.1 * Math.max(0.35, div), off: 0.029, pan: Math.min(0.92, panVal + 0.28 * Math.max(0.4, div)), g: 0.44 },
      ] : [{ det: 0, off: 0, pan: panVal, g: 1.0 }];

      const env = ac.createGain();
      const peakGain = Math.max(0.01, vol * 0.64);
      const atk = inst.sustain ? (0.075 - vNorm * 0.04) : 0.004;
      const rel = inst.release || 0.95;
      env.gain.setValueAtTime(0.0001, t0);
      env.gain.linearRampToValueAtTime(peakGain, t0 + atk);

      // Velocity-coupled acoustic brightness (soft MIDI vel = warm/felt; high MIDI vel = sparkling bright!)
      const filt = ac.createBiquadFilter();
      filt.type = 'lowpass';
      const velBrightHz = 1800 + Math.pow(vNorm, 1.35) * 15500;
      if (inst.sustain) {
        filt.frequency.setValueAtTime(Math.max(950, velBrightHz * 0.35), t0);
        filt.frequency.exponentialRampToValueAtTime(Math.min(16500, velBrightHz), t0 + 0.36);
      } else {
        filt.frequency.value = Math.min(18000, velBrightHz);
      }

      const nodes = [];
      let vibGain = null;
      if (inst.sustain && vib > 0.02) {
        const vo = ac.createOscillator(); vo.frequency.value = 5.15;
        vibGain = ac.createGain();
        vibGain.gain.setValueAtTime(0.0001, t0);
        vibGain.gain.setValueAtTime(0.0001, t0 + 0.16);
        vibGain.gain.linearRampToValueAtTime(vib * 24, t0 + 0.55);
        vo.connect(vibGain); vo.start(t0);
        nodes.push(vo);
      }

      const baseRate = Math.pow(2, z.semi / 12);
      const srcs = [];
      for (const ly of layers) {
        const src = ac.createBufferSource();
        src.buffer = buf;
        src.playbackRate.value = baseRate;
        src.detune.value = ly.det;
        if (inst.sustain && lp.le > lp.ls + 0.25) { src.loop = true; src.loopStart = lp.ls; src.loopEnd = lp.le; }
        if (vibGain) vibGain.connect(src.detune);
        const lg = ac.createGain(); lg.gain.value = ly.g;
        const p = ac.createStereoPanner(); p.pan.value = ly.pan;
        src.connect(lg); lg.connect(p); p.connect(filt);
        src.start(t0 + ly.off);
        srcs.push(src); nodes.push(src);
      }
      filt.connect(env); env.connect(this.stageIn);

      if (durSec != null) {
        const endT = t0 + Math.max(0.06, durSec);
        env.gain.setValueAtTime(peakGain, Math.max(t0 + atk + 0.01, endT));
        env.gain.exponentialRampToValueAtTime(0.0001, endT + rel);
        nodes.forEach((nd) => { try { nd.stop(endT + rel + 0.08); } catch (_) {} });
        return this._registerVoice({ env, nodes, srcs, rootMidi: z.rootMidi, curMidi: midi, inst }, Math.ceil((endT - ac.currentTime + rel + 0.25) * 1000));
      }
      return this._registerVoice({ env, nodes, srcs, rootMidi: z.rootMidi, curMidi: midi, inst, release: rel }, 0);
    }

    _triggerSynthVoice(inst, midi, vol, panVal, durSec, t0, vNorm = 0.78) {
      const ac = this.ac;
      const sk = inst.synthKind || 'cs80';
      const freq = 440 * Math.pow(2, (midi - 69) / 12);
      const env = ac.createGain();
      const filt = ac.createBiquadFilter();
      const panner = ac.createStereoPanner(); panner.pan.value = panVal;
      const nodes = [];
      const pitchOscs = [];
      const rel = inst.release || 1.2;
      const peak = Math.max(0.03, vol * 0.34);

      if (sk === 'rhodes') {
        // Exact Spacegame Dreadnought 1940s Suitcase Rhodes!
        const o1 = ac.createOscillator(); o1.type = 'sine'; o1.frequency.value = freq;
        const o2 = ac.createOscillator(); o2.type = 'sine'; o2.frequency.value = freq * 2;
        const o7 = ac.createOscillator(); o7.type = 'sine'; o7.frequency.value = freq * 7;
        const g2 = ac.createGain(); g2.gain.setValueAtTime(0.24, t0); g2.gain.exponentialRampToValueAtTime(0.01, t0 + 0.7);
        const g7 = ac.createGain(); g7.gain.setValueAtTime(0.18, t0); g7.gain.exponentialRampToValueAtTime(0.001, t0 + 0.16);
        const trem = ac.createOscillator(); trem.frequency.value = 3.6;
        const tg = ac.createGain(); tg.gain.value = 0.28;
        trem.connect(tg); tg.connect(panner.pan);
        o1.connect(filt); o2.connect(g2); g2.connect(filt); o7.connect(g7); g7.connect(filt);
        filt.type = 'lowpass'; filt.frequency.value = inst.cutoff || 8500;
        env.gain.setValueAtTime(0.0001, t0); env.gain.linearRampToValueAtTime(peak * 1.15, t0 + 0.006);
        env.gain.exponentialRampToValueAtTime(peak * 0.25, t0 + 1.4);
        [o1, o2, o7, trem].forEach((o) => { o.start(t0); nodes.push(o); });
        pitchOscs.push({ o: o1, mult: 1 }, { o: o2, mult: 2 }, { o: o7, mult: 7 });
      } else if (sk === 'crystal_bell') {
        const car = ac.createOscillator(); car.type = 'sine'; car.frequency.value = freq;
        const mod = ac.createOscillator(); mod.type = 'sine'; mod.frequency.value = freq * 2.756;
        const mg = ac.createGain(); mg.gain.setValueAtTime(freq * 2.2, t0); mg.gain.exponentialRampToValueAtTime(1.0, t0 + 1.1);
        mod.connect(mg); mg.connect(car.frequency); car.connect(filt);
        filt.type = 'lowpass'; filt.frequency.value = 14000;
        env.gain.setValueAtTime(0.0001, t0); env.gain.linearRampToValueAtTime(peak, t0 + 0.005);
        env.gain.exponentialRampToValueAtTime(peak * 0.15, t0 + 1.6);
        [car, mod].forEach((o) => { o.start(t0); nodes.push(o); });
        pitchOscs.push({ o: car, mult: 1 }, { o: mod, mult: 2.756 });
      } else {
        // CS-80 Brass/Strings, Moog Sub, Shimmer Pad, Analog Lead!
        const dets = sk === 'moog_sub' ? [-7, 7, 0] : sk === 'shimmer_pad' ? [-14, 14, 0, 1200] : [-11, 11, -3, 3];
        const types = sk === 'moog_sub' ? ['sawtooth', 'sawtooth', 'sine'] : sk === 'shimmer_pad' ? ['sawtooth', 'triangle', 'sine', 'sine'] : ['sawtooth', 'sawtooth', 'triangle', 'sawtooth'];
        dets.forEach((det, idx) => {
          const o = ac.createOscillator();
          o.type = types[idx % types.length];
          const mult = (sk === 'moog_sub' && idx === 2) ? 0.5 : (sk === 'shimmer_pad' && idx === 3) ? 2.0 : 1.0;
          o.frequency.value = freq * mult;
          o.detune.value = det === 1200 ? 0 : det;
          const og = ac.createGain(); og.gain.value = 1 / dets.length;
          o.connect(og); og.connect(filt);
          o.start(t0); nodes.push(o);
          pitchOscs.push({ o, mult });
        });
        filt.type = 'lowpass';
        const cStart = sk === 'moog_sub' ? 280 : sk === 'cs80' ? 680 : sk === 'shimmer_pad' ? 950 : 1400;
        const cPeak = (inst.cutoff || (sk === 'moog_sub' ? 950 : sk === 'cs80' ? 5400 : sk === 'shimmer_pad' ? 6200 : 7800)) * (0.45 + 0.75 * vNorm);
        filt.Q.value = sk === 'moog_sub' || sk === 'analog_lead' ? 3.8 : 1.6;
        filt.frequency.setValueAtTime(cStart, t0);
        filt.frequency.exponentialRampToValueAtTime(cPeak, t0 + (sk === 'cs80' ? 0.55 : sk === 'shimmer_pad' ? 0.85 : 0.14));
        const atk = sk === 'shimmer_pad' ? 0.45 : sk === 'cs80' ? 0.18 : 0.012;
        env.gain.setValueAtTime(0.0001, t0);
        env.gain.linearRampToValueAtTime(peak, t0 + atk);
      }

      filt.connect(env); env.connect(panner); panner.connect(this.stageIn);
      if (durSec != null) {
        const endT = t0 + Math.max(0.06, durSec);
        env.gain.setValueAtTime(Math.max(0.001, peak * 0.7), endT);
        env.gain.exponentialRampToValueAtTime(0.0001, endT + rel);
        nodes.forEach((nd) => { try { nd.stop(endT + rel + 0.08); } catch (_) {} });
        return this._registerVoice({ env, nodes, pitchOscs, curMidi: midi, inst }, Math.ceil((endT - ac.currentTime + rel + 0.25) * 1000));
      }
      return this._registerVoice({ env, nodes, pitchOscs, curMidi: midi, inst, release: rel }, 0);
    }

    releaseVoice(v, fast = false) {
      if (!v || !this.ac) return;
      const now = this.ac.currentTime;
      const rel = fast ? 0.05 : (v.release || 0.75);
      try {
        v.env.gain.cancelScheduledValues(now);
        v.env.gain.setValueAtTime(Math.max(0.0001, v.env.gain.value || 0.001), now);
        v.env.gain.exponentialRampToValueAtTime(0.0001, now + rel);
        v.nodes.forEach((nd) => { try { nd.stop(now + rel + 0.06); } catch (_) {} });
      } catch (_) {}
      setTimeout(() => this.activeVoices.delete(v), Math.ceil((rel + 0.12) * 1000));
    }

    glideVoiceTo(v, targetMidi, glideMs) {
      if (!v || !this.ac) return;
      const now = this.ac.currentTime;
      const gSec = Math.max(0.01, (glideMs ?? this.spatial.glideMs) * 0.001);
      if (v.srcs && v.rootMidi != null) {
        const rate = Math.pow(2, (targetMidi - v.rootMidi) / 12);
        v.srcs.forEach((s) => {
          s.playbackRate.cancelScheduledValues(now);
          s.playbackRate.setValueAtTime(Math.max(0.1, s.playbackRate.value), now);
          s.playbackRate.exponentialRampToValueAtTime(rate, now + gSec);
        });
      }
      if (v.pitchOscs) {
        const baseF = 440 * Math.pow(2, (targetMidi - 69) / 12);
        v.pitchOscs.forEach(({ o, mult }) => {
          o.frequency.cancelScheduledValues(now);
          o.frequency.setValueAtTime(Math.max(20, o.frequency.value), now);
          o.frequency.exponentialRampToValueAtTime(baseF * mult, now + gSec);
        });
      }
      v.curMidi = targetMidi;
    }
  }

  // ---------------- NATIVE CE-NET `.CELL/` TYPED CAPABILITY CLIENT (`POST /ops/<op>`) ----------------
  // Works seamlessly both under `ce-dot serve` (reading `window.__CE_CELL__` baseUrl + Bearer token)
  // AND on the local Aetherplant DAW server (`http://127.0.0.1:4190/ops/<op>`) with multi-tenant isolation!
  async function invokeDotOp(opName, payload = {}) {
    const ceCtx = global.__CE_CELL__ || {};
    const base = (ceCtx.baseUrl || ceCtx.dawUrl || '').replace(/\/+$/, '');
    const headers = {
      'Content-Type': 'application/json',
      'X-CE-Tenant': ceCtx.tenant_id || 'leif@ce-net',
      'X-CE-User': ceCtx.user_id || 'leif',
    };
    if (ceCtx.token) headers['Authorization'] = `Bearer ${ceCtx.token}`;
    const r = await fetch(`${base}/ops/${encodeURIComponent(opName)}`, {
      method: 'POST',
      headers,
      body: JSON.stringify(payload || {}),
    });
    return r.json();
  }

  const CellClient = {
    invoke: invokeDotOp,
    async describe() { return invokeDotOp('describe_daw_capabilities', {}); },
    async list(kind = '') { return invokeDotOp('list_assets', kind ? { kind } : {}); },
    async save(cellObj) {
      const k = cellObj && cellObj.kind;
      if (k === 'melody') return invokeDotOp('save_melody', cellObj);
      if (k === 'composition' || k === 'score' || k === 'project') return invokeDotOp('save_composition', cellObj);
      return invokeDotOp('save_instrument', cellObj);
    },
    async load(id) { return invokeDotOp('get_asset', { id }); },
    async remove(id) { return invokeDotOp('delete_asset', { id }); },
    downloadCell(cellObj) {
      const name = (cellObj.id || cellObj.name || 'aether-patch').toLowerCase().replace(/[^a-z0-9_-]+/g, '-') + '.cell.json';
      const a = document.createElement('a');
      a.href = URL.createObjectURL(new Blob([JSON.stringify(cellObj, null, 2)], { type: 'application/json' }));
      a.download = name; a.click();
    },
    // Export multi-track MIDI score as genuine binary Standard MIDI File (.mid Type-1)!
    exportStandardMidi(tracks, bpm = 100, filename = 'aetherplant-score.mid') {
      const tpq = 480;
      const writeVar = (v) => {
        const out = [v & 0x7f];
        let x = v >>> 7;
        while (x > 0) { out.unshift((x & 0x7f) | 0x80); x >>>= 7; }
        return out;
      };
      const u32 = (v) => [(v >>> 24) & 255, (v >>> 16) & 255, (v >>> 8) & 255, v & 255];
      const u16 = (v) => [(v >>> 8) & 255, v & 255];
      const chunks = [];
      // Track 0: tempo meta track
      const uspb = Math.round(60000000 / Math.max(30, bpm));
      const t0 = [0x00, 0xff, 0x51, 0x03, (uspb >>> 16) & 255, (uspb >>> 8) & 255, uspb & 255, 0x00, 0xff, 0x2f, 0x00];
      chunks.push([0x4d, 0x54, 0x72, 0x6b, ...u32(t0.length), ...t0]);

      tracks.forEach((tr, ti) => {
        const ch = ti % 15;
        const evs = [];
        for (const n of (tr.notes || [])) {
          const st = Math.max(0, Math.round(n.b * tpq));
          const en = Math.max(st + 20, Math.round((n.b + (n.d || 0.5)) * tpq));
          const vel = Math.max(1, Math.min(127, Math.round((n.v ?? 0.85) * 127)));
          evs.push({ t: st, b: [0x90 | ch, Math.max(0, Math.min(127, Math.round(n.n))), vel] });
          evs.push({ t: en, b: [0x80 | ch, Math.max(0, Math.min(127, Math.round(n.n))), 0] });
        }
        evs.sort((a, b) => a.t - b.t);
        const bytes = [];
        let last = 0;
        for (const e of evs) {
          bytes.push(...writeVar(Math.max(0, e.t - last)), ...e.b);
          last = e.t;
        }
        bytes.push(0x00, 0xff, 0x2f, 0x00);
        chunks.push([0x4d, 0x54, 0x72, 0x6b, ...u32(bytes.length), ...bytes]);
      });
      const hdr = [0x4d, 0x54, 0x68, 0x64, ...u32(6), ...u16(1), ...u16(chunks.length), ...u16(tpq)];
      const flat = new Uint8Array(hdr.length + chunks.reduce((s, c) => s + c.length, 0));
      flat.set(hdr, 0);
      let off = hdr.length;
      for (const c of chunks) { flat.set(c, off); off += c.length; }
      const a = document.createElement('a');
      a.href = URL.createObjectURL(new Blob([flat], { type: 'audio/midi' }));
      a.download = filename; a.click();
    },
    parseStandardMidi(arrayBuf) {
      const dv = new DataView(arrayBuf);
      const str = (o, n) => String.fromCharCode(...new Uint8Array(arrayBuf, o, n));
      if (str(0, 4) !== 'MThd') throw new Error('Invalid .MID file');
      const nTracks = dv.getUint16(10), div = dv.getUint16(12), tpq = (div & 0x8000) ? 480 : div;
      let off = 8 + dv.getUint32(4), bpm = 100;
      const outTracks = [];
      for (let t = 0; t < nTracks && off + 8 <= dv.byteLength; t++) {
        const id = str(off, 4), len = dv.getUint32(off + 4); off += 8;
        const end = Math.min(dv.byteLength, off + len);
        if (id !== 'MTrk') { off = end; continue; }
        let p = off, tick = 0, run = 0;
        const open = new Map(), notes = [];
        const rv = () => { let v = 0, b; do { b = dv.getUint8(p++); v = (v << 7) | (b & 0x7f); } while ((b & 0x80) && p < end); return v; };
        while (p < end) {
          tick += rv(); if (p >= end) break;
          let st = dv.getUint8(p);
          if (st & 0x80) { p++; if (st < 0xf0) run = st; } else { st = run; }
          const hi = st & 0xf0;
          if (st === 0xff) {
            const mt = dv.getUint8(p++), ml = rv();
            if (mt === 0x51 && ml === 3) {
              const us = (dv.getUint8(p) << 16) | (dv.getUint8(p + 1) << 8) | dv.getUint8(p + 2);
              if (us > 0) bpm = Math.round(60000000 / us);
            }
            p += ml;
          } else if (st === 0xf0 || st === 0xf7) { p += rv(); }
          else if (hi === 0x90 || hi === 0x80) {
            const note = dv.getUint8(p++), vel = dv.getUint8(p++), beat = tick / tpq;
            if (hi === 0x90 && vel > 0) open.set(note, { b: beat, v: vel / 127 });
            else {
              const on = open.get(note);
              if (on) { notes.push({ b: on.b, d: Math.max(0.12, beat - on.b), n: note, v: on.v }); open.delete(note); }
            }
          } else if (hi === 0xc0 || hi === 0xd0) p += 1;
          else p += 2;
        }
        if (notes.length) { notes.sort((a, b) => a.b - b.b); outTracks.push(notes); }
        off = end;
      }
      return { bpm, tracks: outTracks };
    },
  };

  // ---------------- RUST/WASM PHASE-PLANT BRIDGE (PLAYS EXACT SAVED .CELL SYNTHS IN MELODY & COMPOSER!) ----------------
  class AetherWasmSynthBridge {
    constructor(concertEngine) {
      this.engine = concertEngine;
      this.node = null;
      this.ready = false;
      this.loadedKey = '';
      this.initPromise = null;
    }
    async ensureWasm() {
      if (this.ready && this.node) return;
      if (this.initPromise) return this.initPromise;
      this.initPromise = (async () => {
        await this.engine.ensureReady();
        const ac = this.engine.ac;
        const ts = Date.now();
        const [wasmResp] = await Promise.all([
          fetch('aether_ship.wasm?v=82_' + ts),
          ac.audioWorklet.addModule('aether-ship-worklet.js?v=82_' + ts),
        ]);
        const bytes = await wasmResp.arrayBuffer();
        this.node = new AudioWorkletNode(ac, 'aether-ship-worklet', { numberOfInputs: 1, numberOfOutputs: 1, outputChannelCount: [2] });
        this.node.connect(this.engine.stageIn);
        await new Promise((resolve) => {
          this.node.port.onmessage = (ev) => {
            if (ev.data && ev.data.type === 'ready') {
              this.ready = true;
              this.node.port.postMessage({ type: 'params', list: [[72, 2.0], [31, 0.90]] });
              resolve();
            }
          };
          this.node.port.postMessage({ type: 'wasm', bytes }, [bytes]);
        });
      })();
      return this.initPromise;
    }
    async applySynthPatch(patch, keyId = '') {
      await this.ensureWasm();
      if (!patch || (keyId && this.loadedKey === keyId)) return;
      const p = this.node.port;
      if (Array.isArray(patch.sp)) p.postMessage({ type: 'synth_params', list: patch.sp.map((v, i) => [i, v]) });
      if (patch.ep) p.postMessage({ type: 'params', list: Object.entries(patch.ep).map(([k, v]) => [parseInt(k, 10), v]) });
      if (Array.isArray(patch.wt)) p.postMessage({ type: 'wt_update', frames: new Float32Array(patch.wt.slice(0, 2048)) });
      if (Array.isArray(patch.mseg)) {
        if (patch.mseg[0]) p.postMessage({ type: 'mseg_update', idx: 0, points: new Float32Array(patch.mseg[0].slice(0, 64)) });
        if (patch.mseg[1]) p.postMessage({ type: 'mseg_update', idx: 1, points: new Float32Array(patch.mseg[1].slice(0, 64)) });
      }
      if (Array.isArray(patch.modSlots)) {
        patch.modSlots.forEach((m, i) => p.postMessage({ type: 'mod_set', slot: i, active: !!m.active, src: m.src || 0, dst: m.dst || 0, amt: m.amt || 0 }));
      }
      if (Array.isArray(patch.lanes)) {
        patch.lanes.forEach((ln, li) => {
          p.postMessage({ type: 'lane_set', lane: li, gain: ln.gain ?? 1, pan: ln.pan ?? 0, mute: !!ln.mute, solo: !!ln.solo });
          (ln.slots || []).forEach((sl, si) => p.postMessage({ type: 'snapin_set', lane: li, slot: si, kind: sl.kind || 0, enabled: sl.enabled !== false, p1: sl.p1 || 0, p2: sl.p2 || 0, p3: sl.p3 || 0, mix: sl.mix ?? 1 }));
        });
      }
      this.loadedKey = keyId || 'custom';
    }
    async triggerPatchNote(patch, midi, v127 = 96, durSec = null) {
      await this.applySynthPatch(patch, patch?._key || '');
      const velNorm = velToNorm(v127);
      this.node.port.postMessage({ type: 'note_on', midi, vel: velNorm });
      if (durSec != null) {
        setTimeout(() => { if (this.node) this.node.port.postMessage({ type: 'note_off', midi }); }, Math.max(50, durSec * 1000));
      }
      return { wasmMidi: midi, isWasm: true };
    }
    releaseNote(midi) {
      if (this.node) this.node.port.postMessage({ type: 'note_off', midi });
    }
    stopAll() {
      if (this.node) this.node.port.postMessage({ type: 'note_off' });
    }
  }

  // ---------------- SHARED CE-NET `.CELL/` DAW CLIENT (MELODIES + INSTRUMENTS + COMPOSITIONS!) ----------------
  const DawClient = {
    async getProject(id = 'active') { return invokeDotOp('get_composition', { id }); },
    async saveProject(proj) { return invokeDotOp('save_composition', { ...proj, id: proj.id || 'active' }); },
    async addTrackToComposer(payload) { return invokeDotOp('add_track_to_composition', payload); },
    async listMelodies() {
      const r = await invokeDotOp('list_melodies', {});
      return (r && r.melodies) || [];
    },
    async listInstruments() {
      const r = await invokeDotOp('list_instruments', {});
      return (r && r.instruments) || [];
    },
  };

  // ---------------- ALWAYS-ON RETROSPECTIVE MIDI CAPTURE (ABLETON CAPTURE MIDI -> 1-CLICK MELODY STUDIO!) ----------------
  class AetherMidiCapture {
    constructor(onChange = null) {
      this.events = []; // completed + active { n, vel, tOn, tOff }
      this.open = new Map(); // midi -> event
      this.phraseStartIdx = 0;
      this.lastActivityMs = 0;
      this.onChange = onChange;
    }
    noteOn(midi, vel = 96) {
      const now = performance.now();
      const v127 = velTo127(vel);
      // If user paused > 4.2s and starts a fresh riff, start a clean new phrase window!
      if (this.events.length > 0 && this.open.size === 0 && (now - this.lastActivityMs) > 4200) {
        this.phraseStartIdx = this.events.length;
      }
      const ev = { n: Math.round(midi), vel: v127, tOn: now, tOff: null };
      this.events.push(ev);
      this.open.set(ev.n, ev);
      this.lastActivityMs = now;
      if (this.events.length > 320) {
        const drop = this.events.length - 320;
        this.events.splice(0, drop);
        this.phraseStartIdx = Math.max(0, this.phraseStartIdx - drop);
      }
      if (this.onChange) this.onChange(this.phraseCount());
    }
    noteOff(midi) {
      const now = performance.now();
      const k = Math.round(midi);
      const ev = this.open.get(k);
      if (ev) {
        ev.tOff = now;
        this.open.delete(k);
        this.lastActivityMs = now;
      }
    }
    closeAll() {
      const now = performance.now();
      for (const ev of this.open.values()) ev.tOff = now;
      this.open.clear();
    }
    clear() {
      this.events = []; this.open.clear(); this.phraseStartIdx = 0; this.lastActivityMs = 0;
      if (this.onChange) this.onChange(0);
    }
    phraseCount() {
      return Math.max(0, this.events.length - this.phraseStartIdx);
    }
    exportNotes(bpm = 90, quantizeStep = 0) {
      this.closeAll();
      const slice = this.events.slice(this.phraseStartIdx);
      if (!slice.length) return { notes: [], bars: 4 };
      const t0 = slice[0].tOn;
      const msPerBeat = 60000 / Math.max(40, Math.min(200, bpm));
      const notes = slice.map((ev) => {
        const bRaw = Math.max(0, (ev.tOn - t0) / msPerBeat);
        // HIGH RESOLUTION by default (0.001 beat precision ~ 0.6ms!) — quantize ONLY if requested!
        const b = quantizeStep > 0 ? Math.round(bRaw / quantizeStep) * quantizeStep : Math.round(bRaw * 1000) / 1000;
        const durMs = ev.tOff ? Math.max(60, ev.tOff - ev.tOn) : 450;
        const dRaw = durMs / msPerBeat;
        const d = quantizeStep > 0 ? Math.max(quantizeStep, Math.round(dRaw / quantizeStep) * quantizeStep) : Math.max(0.08, Math.round(dRaw * 1000) / 1000);
        return { b, d, n: ev.n, vel: ev.vel };
      });
      const maxEnd = notes.reduce((mx, x) => Math.max(mx, x.b + x.d), 4);
      const bars = maxEnd <= 8 ? 2 : maxEnd <= 16 ? 4 : 8;
      return { notes, bars };
    }
    async captureAndOpenMelodyStudio({ bpm = 90, rootKey = 2, scale = 'minor', sourceApp = 'orchestra', instKey = '', instCell = null, setup = null, quantizeStep = 0 } = {}) {
      const { notes, bars } = this.exportNotes(bpm, quantizeStep);
      if (!notes.length) { window.location.href = 'melody.html'; return; }
      const stamp = new Date().toTimeString().slice(0, 8).replace(/:/g, '');
      const id = `capture-${sourceApp}-${stamp}`;
      let instParam = instKey || '';
      if (instCell) {
        const savedInst = await CellClient.save(instCell);
        if (savedInst.ok) instParam = `cell:${savedInst.id}`;
      }
      await CellClient.save({
        id, schema: 'ce-dot/daw-asset@1', kind: 'melody',
        name: `Captured Riff ${new Date().toTimeString().slice(0, 5)} (${notes.length}n)`,
        author: 'leif@ce-net', engine_version: 'aetherplant-v82', source_app: sourceApp,
        bpm, bars, rootKey, scale, notes, setup: setup || null, inst_ref: instParam,
      });
      window.location.href = `melody.html?load=${encodeURIComponent(id)}${instParam ? '&inst=' + encodeURIComponent(instParam) : ''}`;
    }
    async captureAndSendToComposer({ bpm = 90, rootKey = 2, scale = 'minor', sourceApp = 'orchestra', trackBase = {}, spatial = null, fx_rack = null, fx_groups = null, quantizeStep = 0 } = {}) {
      const { notes, bars } = this.exportNotes(bpm, quantizeStep);
      const tr = { ...trackBase, notes };
      await DawClient.addTrackToComposer({ track: tr, bpm, bars: Math.max(4, bars), rootKey, scale, spatial, fx_rack, fx_groups });
      window.location.href = 'composer.html?added=1';
    }
  }

  // ---------------- MIDI EFFECTS PROCESSOR (SCALE LOCK, CHORD GEN, VELOCITY COMP, TRANSPOSE, ECHO) ----------------
  const MIDI_FX_CATALOG = [
    { kind: 'scale_lock', name: '🎹 Scale Lock',      l1: 'Root',  r1: [0, 11, 1],    d1: 2,  l2: 'Active', r2: [0, 1, 1],    d2: 1,   l3: '—',    r3: [0, 1, 1],   d3: 0 },
    { kind: 'chord_gen',  name: '🎼 Chord Expander',  l1: 'Voice', r1: [0, 5, 1],     d1: 2,  l2: 'Spread', r2: [0, 60, 2],   d2: 14,  l3: 'Vel%', r3: [40, 100, 2],d3: 85 },
    { kind: 'vel_comp',   name: '🎚 Velocity Shape',  l1: 'Min',   r1: [1, 120, 1],   d1: 42, l2: 'Max',    r2: [20, 127, 1], d2: 118, l3: 'Rand', r3: [0, 32, 1],  d3: 8 },
    { kind: 'transpose',  name: '↕ Pitch & Octave',   l1: 'Semi',  r1: [-24, 24, 1],  d1: 0,  l2: 'Oct+1',  r2: [0, 1, 1],    d2: 0,   l3: 'Sub-1',r3: [0, 1, 1],   d3: 0 },
    { kind: 'midi_echo',  name: '⏱ MIDI Delay Echo',  l1: 'Reps',  r1: [1, 4, 1],     d1: 2,  l2: 'ms',     r2: [60, 600, 10],d2: 220, l3: 'Dec%', r3: [30, 90, 5], d3: 68 },
  ];

  function applyMidiFxChain(midi, vel127, midiFxList, rootKey = 2, scaleId = 'minor') {
    let evs = [{ n: Math.round(midi), vel: velTo127(vel127), delayMs: 0 }];
    const VOICINGS = ['triad', '7th', '9th', 'maj7_open', 'sus4', 'add9'];
    for (const fx of (midiFxList || [])) {
      if (!fx.enabled) continue;
      if (fx.kind === 'scale_lock') {
        const sc = (SCALES[scaleId] || SCALES.minor).iv;
        const rk = fx.p1 != null ? Math.round(fx.p1) : rootKey;
        evs = evs.map((e) => {
          const rel = ((e.n - rk) % 12 + 12) % 12;
          let best = sc[0], bd = 99;
          for (const s of sc) { const d = Math.abs((s % 12) - rel); if (d < bd) { bd = d; best = s % 12; } }
          return { ...e, n: Math.floor((e.n - rk) / 12) * 12 + rk + best };
        });
      } else if (fx.kind === 'chord_gen') {
        const vName = VOICINGS[Math.round(fx.p1 || 0)] || '9th';
        const spr = fx.p2 || 0, vMul = (fx.p3 || 85) / 100;
        const next = [];
        for (const e of evs) {
          const ch = buildDynamicChordForMidi(e.n, rootKey, scaleId, vName);
          ch.notes.forEach((cn, i) => next.push({ n: cn, vel: i === 0 ? e.vel : Math.max(1, Math.round(e.vel * vMul)), delayMs: e.delayMs + i * spr }));
        }
        evs = next;
      } else if (fx.kind === 'vel_comp') {
        const mn = fx.p1 ?? 40, mx = fx.p2 ?? 120, rnd = fx.p3 ?? 0;
        evs = evs.map((e) => {
          let v = mn + (e.vel / 127) * Math.max(1, mx - mn) + (Math.random() - 0.5) * 2 * rnd;
          return { ...e, vel: Math.max(1, Math.min(127, Math.round(v))) };
        });
      } else if (fx.kind === 'transpose') {
        const semi = Math.round(fx.p1 || 0);
        const next = [];
        for (const e of evs) {
          const base = Math.max(12, Math.min(115, e.n + semi));
          next.push({ ...e, n: base });
          if (fx.p2 >= 0.5) next.push({ ...e, n: Math.min(115, base + 12), vel: Math.round(e.vel * 0.78) });
          if (fx.p3 >= 0.5) next.push({ ...e, n: Math.max(18, base - 12), vel: Math.round(e.vel * 0.82) });
        }
        evs = next;
      } else if (fx.kind === 'midi_echo') {
        const reps = Math.max(1, Math.min(4, Math.round(fx.p1 || 2)));
        const ms = fx.p2 || 220, dec = (fx.p3 || 68) / 100;
        const next = [...evs];
        for (const e of evs) {
          let vv = e.vel;
          for (let r = 1; r <= reps; r++) {
            vv = Math.max(8, Math.round(vv * dec));
            next.push({ n: e.n, vel: vv, delayMs: e.delayMs + r * ms });
          }
        }
        evs = next;
      }
    }
    return evs;
  }

  // Persistent UI State helper across reloads & pages
  const UiState = {
    load(page, defaults = {}) {
      try {
        const raw = localStorage.getItem(`aether_uistate_${page}_v1`);
        return raw ? { ...defaults, ...JSON.parse(raw) } : { ...defaults };
      } catch (_) { return { ...defaults }; }
    },
    save(page, obj) {
      try { localStorage.setItem(`aether_uistate_${page}_v1`, JSON.stringify(obj)); } catch (_) {}
    },
  };

  global.AetherSuite = {
    NOTE_NAMES, SCALES, ABLETON_NOTE_KEYS, CHORD_KEYS, INSTRUMENT_CATALOG, HALL_IRS, FX_CATALOG, MIDI_FX_CATALOG,
    loadCvbnmConfig, saveCvbnmConfig, buildScaleChord, buildDynamicChordForMidi, applyMidiFxChain,
    scaleNote, midiToName, velTo127, velToNorm, UiState,
    AetherConcertEngine, AetherWasmSynthBridge, AetherMidiCapture, CellClient, DawClient,
  };
})(window);
