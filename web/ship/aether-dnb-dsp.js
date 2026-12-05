// Aetherplant DAW — Stream 2: Dark Sci-Fi DnB & Studio DSP Engine (Features 21–40)
// Zero-dependency, production-grade browser & Node-testable module.
// Attaches to `window.AetherDnB` and safely augments `window.AetherSuite` when loaded.

(function (global) {
  'use strict';

  const TWO_PI = Math.PI * 2;
  const LN10 = Math.LN10;

  // ---------------- CORE DSP & MUSIC MATH HELPERS ----------------
  const SCALES = {
    phrygian:       [0, 1, 3, 5, 7, 8, 10],
    minor:          [0, 2, 3, 5, 7, 8, 10],
    harmonic_minor: [0, 2, 3, 5, 7, 8, 11],
    dorian:         [0, 2, 3, 5, 7, 9, 10],
    major:          [0, 2, 4, 5, 7, 9, 11],
    lydian:         [0, 2, 4, 6, 7, 9, 11],
    pentatonic:     [0, 3, 5, 7, 10],
  };

  function clamp(x, lo, hi) {
    return x < lo ? lo : x > hi ? hi : x;
  }

  function velTo127(v) {
    if (v == null || !Number.isFinite(+v)) return 100;
    const x = +v;
    if (x > 0 && x <= 1.0) return clamp(Math.round(x * 127), 1, 127);
    return clamp(Math.round(x), 0, 127);
  }

  function velToNorm(v) {
    return velTo127(v) / 127;
  }

  function midiToFreq(midi) {
    return 440 * Math.pow(2, (midi - 69) / 12);
  }

  function dbToGain(db) {
    return Math.pow(10, db / 20);
  }

  function gainToDb(g, floorDb = -96) {
    return g > 1e-6 ? Math.max(floorDb, 20 * Math.log10(g)) : floorDb;
  }

  function scaleNote(rootKey, scaleId, octBase, degree) {
    const iv = SCALES[scaleId] || SCALES.phrygian;
    const len = iv.length;
    const wraps = Math.floor(degree / len);
    const idx = ((degree % len) + len) % len;
    return octBase + rootKey + iv[idx] + wraps * 12;
  }

  function makeSoftClipCurve(amount = 0.25, n = 2048) {
    const curve = new Float32Array(n);
    const k = 1 + clamp(amount, 0, 1.5) * 3.2;
    const norm = Math.tanh(k);
    for (let i = 0; i < n; i++) {
      const x = (i * 2) / (n - 1) - 1;
      curve[i] = Math.tanh(x * k) / norm;
    }
    return curve;
  }

  const _noiseCache = new WeakMap();
  function getNoiseBuffer(ac, seconds = 2.5) {
    let buf = _noiseCache.get(ac);
    if (buf && buf.duration >= seconds) return buf;
    const sr = ac.sampleRate || 48000;
    const len = Math.max(4096, Math.floor(sr * Math.max(2.5, seconds)));
    buf = ac.createBuffer(2, len, sr);
    let seed = 0x51a7b3c9;
    const nextRand = () => {
      seed = (seed * 1664525 + 1013904223) >>> 0;
      return (seed / 4294967295) * 2 - 1;
    };
    for (let ch = 0; ch < 2; ch++) {
      const d = buf.getChannelData(ch);
      for (let i = 0; i < len; i++) d[i] = nextRand();
    }
    _noiseCache.set(ac, buf);
    return buf;
  }

  function safeTime(ac, when) {
    const now = ac.currentTime || 0;
    return when != null ? Math.max(now + 0.002, when) : now + 0.004;
  }

  function registerVoice(engine, voice, cleanupMs) {
    if (engine && typeof engine._registerVoice === 'function') {
      return engine._registerVoice(voice, cleanupMs);
    }
    if (engine && engine.activeVoices instanceof Set) {
      engine.activeVoices.add(voice);
      if (cleanupMs > 0 && typeof setTimeout === 'function') {
        setTimeout(() => engine.activeVoices.delete(voice), cleanupMs);
      }
    }
    return voice;
  }

  function getDryDest(engine) {
    return engine.directDryBus || engine.sidechainDryBus || engine.stageIn || engine.preFxBus || engine.ac.destination;
  }

  function getBassDest(engine) {
    return engine.sidechainDryBus || engine.directDryBus || engine.stageIn || engine.preFxBus || engine.ac.destination;
  }

  function getStageDest(engine, scDepth = 0) {
    if (scDepth > 0.05 && engine.sidechainBus) return engine.sidechainBus;
    return engine.stageIn || engine.preFxBus || engine.ac.destination;
  }

  // Deterministic pseudo-random helper for musical but repeatable pattern variations
  function hashFloat(seed) {
    let x = (Math.imul(seed | 0, 0x27d4eb2d) ^ 0x165667b1) >>> 0;
    x = Math.imul(x ^ (x >>> 15), 0x85ebca6b) >>> 0;
    x = (x ^ (x >>> 13)) >>> 0;
    return x / 4294967295;
  }

  // ---------------- FEATURE 22: CONSISTENT TWO-STEP DNB BREAKBEAT GENERATOR ----------------
  function generateDnBPattern(style = 'twostep', bars = 16) {
    const st = String(style || 'twostep').toLowerCase();
    const numBars = clamp(Math.round(bars || 16), 1, 128);
    const kickNotes = [];
    const snareNotes = [];
    const hatNotes = [];

    for (let bar = 0; bar < numBars; bar++) {
      const b0 = bar * 4;
      const isBar4 = (bar % 4) === 3;
      const isBar8 = (bar % 8) === 7;
      const isEven = (bar % 2) === 0;

      if (st === 'halftime') {
        // Massive dark halftime DnB at 174 BPM (snare on beat 2.0 = half-time backbeat)
        kickNotes.push({ b: b0 + 0.0, d: 0.28, n: 36, vel: 124 });
        kickNotes.push({ b: b0 + 1.5, d: 0.25, n: 36, vel: 108 });
        if (!isEven) kickNotes.push({ b: b0 + 3.25, d: 0.22, n: 36, vel: 112 });
        else if (isBar4) kickNotes.push({ b: b0 + 3.5, d: 0.22, n: 36, vel: 110 });

        snareNotes.push({ b: b0 + 2.0, d: 0.24, n: 38, vel: 124 });
        snareNotes.push({ b: b0 + 1.25, d: 0.12, n: 37, vel: 56 });
        snareNotes.push({ b: b0 + 2.75, d: 0.12, n: 37, vel: 62 });
        snareNotes.push({ b: b0 + 3.75, d: 0.12, n: 37, vel: 68 });

        for (let s = 0; s < 8; s++) {
          const pos = b0 + s * 0.5;
          const isOpen = (s === 7 && isBar4) || (s === 3 && !isEven);
          hatNotes.push({
            b: pos,
            d: isOpen ? 0.26 : 0.08,
            n: isOpen ? 46 : (s % 2 === 0 ? 42 : 44),
            vel: isOpen ? 92 : (s % 2 === 0 ? 86 : 62),
          });
        }
      } else if (st === 'amen_chop') {
        // Classic sliced Amen-style DnB breakbeat with bar-4 chop variation
        if (!isBar4) {
          kickNotes.push({ b: b0 + 0.0, d: 0.24, n: 36, vel: 122 });
          kickNotes.push({ b: b0 + 0.5, d: 0.20, n: 36, vel: 102 });
          kickNotes.push({ b: b0 + 2.5, d: 0.24, n: 36, vel: 118 });
          if (!isEven) kickNotes.push({ b: b0 + 2.75, d: 0.18, n: 36, vel: 96 });

          snareNotes.push({ b: b0 + 1.0, d: 0.20, n: 38, vel: 122 });
          snareNotes.push({ b: b0 + 1.75, d: 0.12, n: 37, vel: 66 });
          snareNotes.push({ b: b0 + 2.25, d: 0.12, n: 37, vel: 72 });
          snareNotes.push({ b: b0 + 3.0, d: 0.20, n: 38, vel: 120 });
          snareNotes.push({ b: b0 + 3.75, d: 0.12, n: 37, vel: 70 });
        } else {
          // Chopped turnaround bar
          kickNotes.push({ b: b0 + 0.0, d: 0.24, n: 36, vel: 124 });
          kickNotes.push({ b: b0 + 1.5, d: 0.20, n: 36, vel: 112 });
          kickNotes.push({ b: b0 + 3.25, d: 0.18, n: 36, vel: 106 });

          snareNotes.push({ b: b0 + 1.0, d: 0.20, n: 38, vel: 122 });
          snareNotes.push({ b: b0 + 2.25, d: 0.14, n: 38, vel: 104 });
          snareNotes.push({ b: b0 + 2.5, d: 0.18, n: 38, vel: 118 });
          snareNotes.push({ b: b0 + 3.0, d: 0.16, n: 38, vel: 114 });
          snareNotes.push({ b: b0 + 3.5, d: 0.12, n: 37, vel: 88 });
          snareNotes.push({ b: b0 + 3.75, d: 0.14, n: 38, vel: 110 });
        }

        for (let s = 0; s < 16; s++) {
          const isOpen = (s === 6 || s === 14);
          hatNotes.push({
            b: b0 + s * 0.25,
            d: isOpen ? 0.22 : 0.06,
            n: isOpen ? 46 : (s % 2 === 0 ? 42 : 44),
            vel: isOpen ? 94 : (s % 4 === 0 ? 96 : s % 2 === 0 ? 78 : 54),
          });
        }
      } else if (st === 'liquid') {
        // Silky, rolling Liquid DnB 2-step
        kickNotes.push({ b: b0 + 0.0, d: 0.26, n: 36, vel: 116 });
        kickNotes.push({ b: b0 + 2.5, d: 0.26, n: 36, vel: 112 });
        if (isBar4) kickNotes.push({ b: b0 + 3.5, d: 0.20, n: 36, vel: 94 });

        snareNotes.push({ b: b0 + 1.0, d: 0.20, n: 38, vel: 114 });
        snareNotes.push({ b: b0 + 1.75, d: 0.10, n: 37, vel: 50 });
        snareNotes.push({ b: b0 + 2.25, d: 0.10, n: 37, vel: 56 });
        snareNotes.push({ b: b0 + 3.0, d: 0.20, n: 38, vel: 112 });
        snareNotes.push({ b: b0 + 3.75, d: 0.10, n: 37, vel: 52 });

        for (let s = 0; s < 16; s++) {
          const isOpen = (s === 10 || (isBar4 && s === 14));
          const accent = s % 4 === 0 ? 84 : s % 2 === 0 ? 68 : 48;
          hatNotes.push({
            b: b0 + s * 0.25,
            d: isOpen ? 0.24 : 0.055,
            n: isOpen ? 46 : (s % 2 === 0 ? 42 : 44),
            vel: isOpen ? 82 : accent,
          });
        }
      } else if (st === 'neurofunk') {
        // Surgical, aggressive Dark Neurofunk 2-step with syncopated kick pushes & crisp ghosts
        kickNotes.push({ b: b0 + 0.0, d: 0.24, n: 36, vel: 126 });
        if (!isEven && !isBar8) kickNotes.push({ b: b0 + 1.5, d: 0.20, n: 36, vel: 108 });
        kickNotes.push({ b: b0 + 2.5, d: 0.24, n: 36, vel: 122 });
        if (isBar4 && !isBar8) kickNotes.push({ b: b0 + 3.5, d: 0.20, n: 36, vel: 114 });

        snareNotes.push({ b: b0 + 1.0, d: 0.20, n: 38, vel: 126 });
        snareNotes.push({ b: b0 + 1.75, d: 0.10, n: 37, vel: 64 });
        snareNotes.push({ b: b0 + 2.25, d: 0.10, n: 37, vel: 70 });
        snareNotes.push({ b: b0 + 3.0, d: 0.20, n: 38, vel: 124 });
        snareNotes.push({ b: b0 + 3.75, d: 0.10, n: 37, vel: 68 });

        for (let s = 0; s < 16; s++) {
          const isOpen = (s === 10) || (isBar4 && s === 14);
          const vBase = s % 4 === 0 ? 98 : s % 4 === 2 ? 82 : s % 4 === 1 ? 56 : 64;
          hatNotes.push({
            b: b0 + s * 0.25,
            d: isOpen ? 0.22 : 0.055,
            n: isOpen ? 46 : (s % 2 === 0 ? 42 : 44),
            vel: isOpen ? 92 : vBase,
          });
        }
      } else {
        // Default 'twostep' — iconic driving 174 BPM DnB 2-step!
        kickNotes.push({ b: b0 + 0.0, d: 0.25, n: 36, vel: 124 });
        kickNotes.push({ b: b0 + 2.5, d: 0.25, n: 36, vel: 120 });
        if (isBar4 && !isBar8) kickNotes.push({ b: b0 + 3.5, d: 0.20, n: 36, vel: 108 });

        snareNotes.push({ b: b0 + 1.0, d: 0.20, n: 38, vel: 124 });
        snareNotes.push({ b: b0 + 1.75, d: 0.10, n: 37, vel: 60 });
        snareNotes.push({ b: b0 + 2.25, d: 0.10, n: 37, vel: 66 });
        snareNotes.push({ b: b0 + 3.0, d: 0.20, n: 38, vel: 122 });
        snareNotes.push({ b: b0 + 3.75, d: 0.10, n: 37, vel: 62 });

        for (let s = 0; s < 16; s++) {
          const isOpen = (s === 10) || (isBar4 && s === 14);
          const vel = isOpen ? 90 : (s % 4 === 0 ? 94 : s % 2 === 0 ? 78 : 54);
          hatNotes.push({
            b: b0 + s * 0.25,
            d: isOpen ? 0.22 : 0.055,
            n: isOpen ? 46 : (s % 2 === 0 ? 42 : 44),
            vel,
          });
        }
      }
    }

    return { style: st, bars: numBars, kickNotes, snareNotes, hatNotes };
  }

  // ---------------- FEATURE 30: ONE-CLICK DRUM FILL & BREAKBEAT CHOPPER ----------------
  function generateDrumFill(barStart = 3, intensity = 0.8, opts = {}) {
    const b0 = Math.max(0, Math.floor(barStart)) * 4;
    const amt = clamp(Number.isFinite(+intensity) ? +intensity : 0.8, 0.1, 1.0);
    const kickNotes = [];
    const snareNotes = [];
    const hatNotes = [];

    // Kick lead-in on beat 2.0 or 2.5
    kickNotes.push({ b: b0 + 2.0, d: 0.22, n: 36, vel: Math.round(108 + amt * 16), role: 'kick' });
    if (amt >= 0.55) {
      kickNotes.push({ b: b0 + 2.75, d: 0.18, n: 36, vel: Math.round(98 + amt * 18), role: 'kick' });
    }

    // Crisp ghost chops leading into a rising snare roll on beats 3.0..3.875
    snareNotes.push({ b: b0 + 2.25, d: 0.10, n: 37, vel: Math.round(62 + amt * 18), role: 'snare' });
    snareNotes.push({ b: b0 + 2.5, d: 0.14, n: 38, vel: Math.round(96 + amt * 22), role: 'snare' });

    const rollSteps = amt >= 0.78
      ? [3.0, 3.25, 3.5, 3.625, 3.75, 3.875]
      : amt >= 0.45
        ? [3.0, 3.25, 3.5, 3.75]
        : [3.0, 3.5, 3.75];

    rollSteps.forEach((off, idx) => {
      const prog = idx / Math.max(1, rollSteps.length - 1);
      const vel = clamp(Math.round((72 + prog * 48) * (0.78 + amt * 0.24)), 48, 127);
      const isGhost = idx > 0 && idx < rollSteps.length - 1 && (off * 8) % 2 !== 0;
      snareNotes.push({
        b: b0 + off,
        d: idx === rollSteps.length - 1 ? 0.18 : 0.10,
        n: isGhost ? 37 : 38,
        vel,
        role: 'snare',
      });
    });

    // Open hat accent on beat 3.5 + 3.75 shimmer
    hatNotes.push({ b: b0 + 2.5, d: 0.16, n: 46, vel: Math.round(78 + amt * 20), role: 'hat' });
    hatNotes.push({ b: b0 + 3.5, d: 0.26, n: 46, vel: Math.round(88 + amt * 26), role: 'hat' });

    if (opts.includeAll !== false) {
      const allNotes = [...kickNotes, ...snareNotes, ...hatNotes].sort((a, b) => a.b - b.b);
      return { barStart: Math.floor(barStart), intensity: amt, kickNotes, snareNotes, hatNotes, allNotes };
    }
    return { barStart: Math.floor(barStart), intensity: amt, kickNotes, snareNotes, hatNotes };
  }

  // ---------------- FEATURE 29: SWING / MICRO-GROOVE HUMANIZER ENGINE ----------------
  const GROOVE_PROFILES = {
    neuro_tight: {
      swing16: 0.012,     // Razor-tight subtle 16th push
      swing8: 0.004,
      rushGhost: -0.008,  // Ghost snares slightly ahead for forward propulsion
      snareLayback: 0.004,
      velHumanize: 4,
    },
    jungle_push: {
      swing16: 0.036,     // Classic jungle breakbeat shuffle
      swing8: 0.016,
      rushGhost: -0.014,
      snareLayback: 0.008,
      velHumanize: 9,
    },
    mpc_56: {
      swing16: 0.030,     // Exact 56% MPC 16th swing ((0.56 - 0.5) * 0.5 beat = 0.03)
      swing8: 0.010,
      rushGhost: 0.002,
      snareLayback: 0.006,
      velHumanize: 6,
    },
    halftime_drag: {
      swing16: 0.022,
      swing8: 0.026,      // Heavy laid-back dark drag
      rushGhost: 0.012,
      snareLayback: 0.018,
      velHumanize: 7,
    },
  };

  function applyDnBGroove(notes, grooveId = 'neuro_tight', opts = {}) {
    if (!Array.isArray(notes)) return [];
    const profile = GROOVE_PROFILES[grooveId] || GROOVE_PROFILES.neuro_tight;
    const amount = clamp(opts.amount != null ? +opts.amount : 1.0, 0, 1.5);

    return notes.map((note, idx) => {
      const b = Number.isFinite(+note.b) ? +note.b : 0;
      const step16 = Math.round(b * 4);
      const isOff16 = Math.abs(b * 4 - step16) < 0.08 && (step16 % 2 === 1);
      const step8 = Math.round(b * 2);
      const isOff8 = Math.abs(b * 2 - step8) < 0.08 && (step8 % 2 === 1);
      const inBar = ((b % 4) + 4) % 4;
      const isBackbeat = Math.abs(inBar - 1) < 0.06 || Math.abs(inBar - 3) < 0.06;

      let shift = 0;
      if (isOff16) shift += profile.swing16;
      if (isOff8) shift += profile.swing8;
      if (note.n === 37 || (note.vel != null && velTo127(note.vel) < 75 && isOff16)) {
        shift += profile.rushGhost;
      } else if (isBackbeat && (note.n === 38 || note.n === 40)) {
        shift += profile.snareLayback;
      }

      // Subtle deterministic micro-jitter (+/- 3ms equivalent)
      const jitter = (hashFloat(idx * 31 + Math.round(b * 100) + grooveId.length * 17) - 0.5) * 0.006;
      const newB = Math.max(0, Math.round((b + (shift + jitter) * amount) * 10000) / 10000);

      const baseVel = velTo127(note.vel != null ? note.vel : note.v);
      const vDelta = Math.round((hashFloat(idx * 97 + step16 * 13) - 0.5) * 2 * profile.velHumanize * amount);
      const newVel = clamp(baseVel + vDelta, 1, 127);

      const out = { ...note, b: newB, vel: newVel };
      if ('v' in out && note.vel == null) out.v = Math.round((newVel / 127) * 1000) / 1000;
      return out;
    }).sort((a, b) => a.b - b.b);
  }

  // ---------------- FEATURE 31: DYNAMIC DARK NEURO BASSLINE GENERATOR ----------------
  function generateNeuroBassline(rootKey = 5, scale = 'phrygian', bars = 4, style = 'neurofunk') {
    const rk = ((Math.round(rootKey) % 12) + 12) % 12;
    const scId = SCALES[scale] ? scale : 'phrygian';
    const numBars = clamp(Math.round(bars || 4), 1, 64);
    const st = String(style || 'neurofunk').toLowerCase();
    // Keep sub fundamental in the chest-rattling 38-65 Hz sweet spot (F1 = MIDI 29 = 43.65 Hz)
    const baseOct = rk >= 7 ? 24 : 24;
    const rootMidi = baseOct + rk < 26 ? baseOct + rk + 12 : baseOct + rk; // F1 = 29, D1 = 26, E1 = 28

    const degNote = (deg, octOff = 0) => {
      const m = scaleNote(rk, scId, rootMidi - rk + octOff * 12, deg);
      return clamp(m, 24, 52);
    };

    const notes = [];
    // Dark Phrygian bar-level root movement: i -> i -> bVI -> bII (classic dark sci-fi neuro tension)
    const barRoots = [0, 0, 5, 1, 0, 3, 5, 1];

    for (let bar = 0; bar < numBars; bar++) {
      const b0 = bar * 4;
      const br = barRoots[bar % barRoots.length];
      const isTurn = (bar % 4) === 3;

      if (st === 'foghorn') {
        // Heavy syncopated foghorn stabs leaving pocket for the snare
        notes.push({ b: b0 + 0.0, d: 0.85, n: degNote(br), vel: 122, accent: true, glide: false });
        notes.push({ b: b0 + 1.5, d: 0.85, n: degNote(br + 1), vel: 114, accent: true, glide: true });
        notes.push({ b: b0 + 2.5, d: 0.45, n: degNote(br + 4), vel: 118, accent: false, glide: false });
        if (isTurn) {
          notes.push({ b: b0 + 3.25, d: 0.65, n: degNote(1, 1), vel: 124, accent: true, glide: true });
        } else {
          notes.push({ b: b0 + 3.5, d: 0.42, n: degNote(br, 1), vel: 112, accent: false, glide: false });
        }
      } else if (st === 'halftime') {
        notes.push({ b: b0 + 0.0, d: 1.75, n: degNote(br), vel: 124, accent: true, glide: false });
        notes.push({ b: b0 + 2.25, d: 1.15, n: degNote(br + (isTurn ? 1 : 4)), vel: 116, accent: false, glide: true });
        notes.push({ b: b0 + 3.5, d: 0.45, n: degNote(isTurn ? 6 : br, 1), vel: 118, accent: true, glide: false });
      } else if (st === 'roller') {
        // Rolling sustained Reese groove with octave step-ups
        notes.push({ b: b0 + 0.0, d: 2.35, n: degNote(br), vel: 118, accent: true, glide: false });
        notes.push({ b: b0 + 2.5, d: 0.90, n: degNote(br + 4), vel: 112, accent: false, glide: true });
        notes.push({ b: b0 + 3.5, d: 0.45, n: degNote(isTurn ? 1 : br + 2), vel: 116, accent: true, glide: false });
      } else if (st === 'liquid') {
        notes.push({ b: b0 + 0.0, d: 2.45, n: degNote(br), vel: 108, accent: false, glide: false });
        notes.push({ b: b0 + 2.5, d: 1.35, n: degNote(br + (bar % 2 === 0 ? 4 : 2)), vel: 104, accent: false, glide: true });
      } else {
        // 'neurofunk' — syncopated growling dark DnB bassline with Phrygian b2 & octave stabs
        notes.push({ b: b0 + 0.0, d: 0.90, n: degNote(br), vel: 124, accent: true, glide: false });
        notes.push({ b: b0 + 1.25, d: 0.65, n: degNote(br), vel: 108, accent: false, glide: false });
        notes.push({ b: b0 + 2.0, d: 0.42, n: degNote(br + 1), vel: 116, accent: true, glide: true });
        notes.push({ b: b0 + 2.5, d: 0.85, n: degNote(br + (bar % 2 === 0 ? 4 : 5)), vel: 120, accent: true, glide: true });
        if (isTurn) {
          notes.push({ b: b0 + 3.5, d: 0.22, n: degNote(1, 1), vel: 118, accent: true, glide: false });
          notes.push({ b: b0 + 3.75, d: 0.22, n: degNote(0, 1), vel: 122, accent: true, glide: true });
        } else {
          notes.push({ b: b0 + 3.5, d: 0.42, n: degNote(br + 2), vel: 112, accent: false, glide: false });
        }
      }
    }

    return notes;
  }

  // ---------------- FEATURE 23: SYNTHESIZED STUDIO DNB PUNCHY SNARE ENGINE ----------------
  function triggerDnBSnare(engine, vel = 112, when = null, opts = {}) {
    if (!engine || !engine.ac) return null;
    const ac = engine.ac;
    const t0 = safeTime(ac, when);
    const vNorm = velToNorm(vel);
    if (vNorm <= 0) return null;
    const vDyn = Math.pow(vNorm, 1.25);
    const isGhost = !!opts.ghost || opts.midi === 37 || vNorm < 0.56;
    const decayScale = isGhost ? 0.48 : clamp(opts.decayScale ?? 1.0, 0.35, 1.8);
    const pitchStart = opts.pitchStart ?? (isGhost ? 215 : 195);
    const pitchEnd = opts.pitchEnd ?? (isGhost ? 155 : 135);
    const vol = clamp((opts.vol ?? 0.90) * vDyn, 0.02, 0.95);

    const nodes = [];
    const sum = ac.createGain();
    sum.gain.value = 1.0;

    // 1. Tight 195 -> 135 Hz pitched punch body
    const bodyOsc = ac.createOscillator();
    bodyOsc.type = 'triangle';
    bodyOsc.frequency.setValueAtTime(pitchStart, t0);
    bodyOsc.frequency.exponentialRampToValueAtTime(pitchEnd, t0 + 0.042);
    bodyOsc.frequency.exponentialRampToValueAtTime(Math.max(85, pitchEnd * 0.86), t0 + 0.14 * decayScale);

    const bodySine = ac.createOscillator();
    bodySine.type = 'sine';
    bodySine.frequency.setValueAtTime(pitchStart * 1.02, t0);
    bodySine.frequency.exponentialRampToValueAtTime(pitchEnd, t0 + 0.042);

    const bodyEnv = ac.createGain();
    bodyEnv.gain.setValueAtTime(0.0001, t0);
    bodyEnv.gain.linearRampToValueAtTime(isGhost ? 0.42 : 0.72, t0 + 0.002);
    bodyEnv.gain.exponentialRampToValueAtTime(0.0001, t0 + 0.145 * decayScale);

    bodyOsc.connect(bodyEnv);
    bodySine.connect(bodyEnv);
    bodyEnv.connect(sum);

    // 2. Bandpassed 2.4 kHz crisp white noise snap + bright air sheen
    const noise = ac.createBufferSource();
    noise.buffer = getNoiseBuffer(ac, 2.5);
    const nOffset = hashFloat(Math.round(t0 * 1000)) * 1.4;

    const bp = ac.createBiquadFilter();
    bp.type = 'bandpass';
    bp.frequency.setValueAtTime(opts.snapHz ?? 2400, t0);
    bp.Q.value = opts.snapQ ?? 1.15;

    const air = ac.createBiquadFilter();
    air.type = 'highpass';
    air.frequency.value = 4600;

    const snapEnv = ac.createGain();
    snapEnv.gain.setValueAtTime(0.0001, t0);
    snapEnv.gain.linearRampToValueAtTime(isGhost ? 0.36 : 0.68, t0 + 0.0018);
    snapEnv.gain.exponentialRampToValueAtTime(0.0001, t0 + 0.175 * decayScale);

    const airEnv = ac.createGain();
    airEnv.gain.setValueAtTime(0.0001, t0);
    airEnv.gain.linearRampToValueAtTime(isGhost ? 0.16 : 0.28, t0 + 0.0015);
    airEnv.gain.exponentialRampToValueAtTime(0.0001, t0 + 0.125 * decayScale);

    noise.connect(bp); bp.connect(snapEnv); snapEnv.connect(sum);
    noise.connect(air); air.connect(airEnv); airEnv.connect(sum);

    // 3. Clean 4x soft-clip + HPF carve so snare sits razor-clean over sub bass
    const shaper = ac.createWaveShaper();
    shaper.curve = makeSoftClipCurve(isGhost ? 0.12 : (opts.drive ?? 0.24));
    shaper.oversample = '4x';

    const hp = ac.createBiquadFilter();
    hp.type = 'highpass';
    hp.frequency.value = opts.hpHz ?? 110;
    hp.Q.value = 0.707;

    const outEnv = ac.createGain();
    outEnv.gain.setValueAtTime(Math.min(0.50, vol * 0.48), t0);

    const panner = ac.createStereoPanner();
    panner.pan.value = clamp(opts.pan ?? 0, -0.95, 0.95);

    sum.connect(shaper);
    shaper.connect(hp);
    hp.connect(outEnv);
    outEnv.connect(panner);
    panner.connect(getDryDest(engine));

    const stopAt = t0 + Math.max(0.18, 0.24 * decayScale);
    bodyOsc.start(t0); bodyOsc.stop(stopAt);
    bodySine.start(t0); bodySine.stop(stopAt);
    noise.start(t0, nOffset, Math.max(0.18, 0.24 * decayScale));
    nodes.push(bodyOsc, bodySine, noise);

    return registerVoice(engine, { env: outEnv, nodes, kind: 'dnb_snare' }, Math.ceil((stopAt - ac.currentTime + 0.12) * 1000));
  }

  // ---------------- FEATURE 24: SYNTHESIZED ROLLING DNB HI-HAT & GHOST-HAT ENGINE ----------------
  const HAT_RATIOS = [205.3, 304.4, 369.6, 522.7, 540.0, 800.0];

  function triggerDnBHat(engine, midi = 42, vel = 88, dur = 0.08, when = null, opts = {}) {
    if (!engine || !engine.ac) return null;
    const ac = engine.ac;
    const t0 = safeTime(ac, when);
    const vNorm = velToNorm(vel);
    if (vNorm <= 0) return null;

    const isOpen = midi === 46 || (dur != null && dur >= 0.18);
    const isGhost = midi === 44 || (!isOpen && vNorm < 0.52);
    const decay = isOpen
      ? clamp(dur || 0.24, 0.16, 0.42)
      : isGhost
        ? 0.032
        : clamp(dur || 0.062, 0.038, 0.11);

    const vol = clamp((opts.vol ?? 0.65) * Math.pow(vNorm, 1.3), 0.01, 0.85);
    const nodes = [];

    // Metallic multi-ratio square oscillator bank
    const metalBus = ac.createGain();
    metalBus.gain.value = 0.22;
    const pitchMul = isOpen ? 1.04 : isGhost ? 1.12 : 1.0;

    for (let i = 0; i < HAT_RATIOS.length; i++) {
      const o = ac.createOscillator();
      o.type = 'square';
      o.frequency.value = HAT_RATIOS[i] * pitchMul;
      o.connect(metalBus);
      o.start(t0);
      o.stop(t0 + decay + 0.04);
      nodes.push(o);
    }

    // Crisp noise shimmer layer
    const noise = ac.createBufferSource();
    noise.buffer = getNoiseBuffer(ac, 2.5);
    const nGain = ac.createGain();
    nGain.gain.value = 0.72;
    noise.connect(nGain);
    noise.start(t0, hashFloat(Math.round(t0 * 1000) + midi) * 1.6, decay + 0.04);
    nodes.push(noise);

    const mixBus = ac.createGain();
    metalBus.connect(mixBus);
    nGain.connect(mixBus);

    // Highpass at 7.5 kHz + subtle metallic bandpass focus at 10.2 kHz
    const hp = ac.createBiquadFilter();
    hp.type = 'highpass';
    hp.frequency.value = opts.hpHz ?? 7500;
    hp.Q.value = 0.85;

    const bp = ac.createBiquadFilter();
    bp.type = 'peaking';
    bp.frequency.value = isOpen ? 9800 : 10800;
    bp.Q.value = 1.6;
    bp.gain.value = 3.5;

    const env = ac.createGain();
    env.gain.setValueAtTime(0.0001, t0);
    env.gain.linearRampToValueAtTime(Math.min(0.24, vol * 0.24), t0 + 0.0015);
    env.gain.exponentialRampToValueAtTime(0.0001, t0 + decay);

    const panner = ac.createStereoPanner();
    const autoPan = isOpen ? 0.16 : (isGhost ? -0.14 : 0.08);
    panner.pan.value = clamp(opts.pan ?? autoPan, -0.95, 0.95);

    mixBus.connect(hp);
    hp.connect(bp);
    bp.connect(env);
    env.connect(panner);
    panner.connect(getDryDest(engine));

    return registerVoice(engine, { env, nodes, kind: 'dnb_hat' }, Math.ceil((t0 + decay - ac.currentTime + 0.1) * 1000));
  }

  // ---------------- FEATURE 25: SUB-DROP / IMPACT & REVERSED SCI-FI RISER ENGINE ----------------
  function triggerDnBRiser(engine, dur = 2.5, when = null, opts = {}) {
    if (!engine || !engine.ac) return null;
    const ac = engine.ac;
    const t0 = safeTime(ac, when);
    const length = clamp(dur || 2.5, 0.4, 12.0);
    const vol = clamp(opts.vol ?? 0.65, 0.05, 0.95);
    const baseFreq = midiToFreq(opts.midi ?? 41); // F2 default
    const nodes = [];

    // 1. Reversed bandpass noise air sweep
    const noise = ac.createBufferSource();
    noise.buffer = getNoiseBuffer(ac, Math.max(2.5, length + 0.2));
    noise.loop = true;

    const bp = ac.createBiquadFilter();
    bp.type = 'bandpass';
    bp.frequency.setValueAtTime(240, t0);
    bp.frequency.exponentialRampToValueAtTime(opts.endHz ?? 8800, t0 + length * 0.96);
    bp.Q.setValueAtTime(1.2, t0);
    bp.Q.linearRampToValueAtTime(4.2, t0 + length * 0.95);

    const nEnv = ac.createGain();
    nEnv.gain.setValueAtTime(0.0001, t0);
    nEnv.gain.exponentialRampToValueAtTime(0.32, t0 + length * 0.95);
    nEnv.gain.linearRampToValueAtTime(0.0001, t0 + length);

    noise.connect(bp); bp.connect(nEnv);
    noise.start(t0); noise.stop(t0 + length + 0.04);
    nodes.push(noise);

    // 2. Detuned sci-fi pitch-rising swarm
    const swarmSum = ac.createGain();
    swarmSum.gain.value = 0.26;
    [-14, 0, +14].forEach((det) => {
      const o = ac.createOscillator();
      o.type = det === 0 ? 'sawtooth' : 'triangle';
      o.detune.value = det;
      o.frequency.setValueAtTime(baseFreq, t0);
      o.frequency.exponentialRampToValueAtTime(baseFreq * 4.0, t0 + length * 0.97);
      o.connect(swarmSum);
      o.start(t0); o.stop(t0 + length + 0.04);
      nodes.push(o);
    });

    const lp = ac.createBiquadFilter();
    lp.type = 'lowpass';
    lp.frequency.setValueAtTime(380, t0);
    lp.frequency.exponentialRampToValueAtTime(6400, t0 + length * 0.95);
    lp.Q.value = 2.4;

    const hp = ac.createBiquadFilter();
    hp.type = 'highpass';
    hp.frequency.value = opts.hpHz ?? 180;

    const outEnv = ac.createGain();
    outEnv.gain.setValueAtTime(0.0001, t0);
    outEnv.gain.exponentialRampToValueAtTime(Math.min(0.38, vol * 0.36), t0 + length * 0.96);
    outEnv.gain.linearRampToValueAtTime(0.0001, t0 + length);

    swarmSum.connect(lp); lp.connect(outEnv);
    nEnv.connect(outEnv);

    const panner = ac.createStereoPanner();
    panner.pan.value = clamp(opts.pan ?? 0, -0.95, 0.95);
    outEnv.connect(hp); hp.connect(panner);
    panner.connect(getStageDest(engine, opts.scDepth ?? 0.35));

    return registerVoice(engine, { env: outEnv, nodes, kind: 'dnb_riser' }, Math.ceil((t0 + length - ac.currentTime + 0.2) * 1000));
  }

  function triggerSubImpact(engine, when = null, opts = {}) {
    if (!engine || !engine.ac) return null;
    const ac = engine.ac;
    const t0 = safeTime(ac, when);
    const dur = clamp(opts.dur ?? 1.5, 0.35, 4.0);
    const vol = clamp(opts.vol ?? 0.85, 0.05, 0.95);
    const startHz = opts.startHz ?? 128;
    const endHz = opts.endHz ?? 38;
    const nodes = [];

    // Pure sub dive sine
    const sub = ac.createOscillator();
    sub.type = 'sine';
    sub.frequency.setValueAtTime(startHz, t0);
    sub.frequency.exponentialRampToValueAtTime(Math.max(28, endHz), t0 + dur * 0.72);

    const subEnv = ac.createGain();
    subEnv.gain.setValueAtTime(0.0001, t0);
    subEnv.gain.linearRampToValueAtTime(0.54, t0 + 0.006);
    subEnv.gain.exponentialRampToValueAtTime(0.0001, t0 + dur);
    sub.connect(subEnv);
    sub.start(t0); sub.stop(t0 + dur + 0.05);
    nodes.push(sub);

    // Dark lowpassed impact burst
    const noise = ac.createBufferSource();
    noise.buffer = getNoiseBuffer(ac, 2.5);
    const lp = ac.createBiquadFilter();
    lp.type = 'lowpass';
    lp.frequency.setValueAtTime(1400, t0);
    lp.frequency.exponentialRampToValueAtTime(140, t0 + dur * 0.65);

    const nEnv = ac.createGain();
    nEnv.gain.setValueAtTime(0.0001, t0);
    nEnv.gain.linearRampToValueAtTime(0.28, t0 + 0.004);
    nEnv.gain.exponentialRampToValueAtTime(0.0001, t0 + dur * 0.75);
    noise.connect(lp); lp.connect(nEnv);
    noise.start(t0, 0.1, dur);
    nodes.push(noise);

    const shaper = ac.createWaveShaper();
    shaper.curve = makeSoftClipCurve(0.18);
    shaper.oversample = '4x';

    const outEnv = ac.createGain();
    outEnv.gain.setValueAtTime(Math.min(0.55, vol * 0.52), t0);

    subEnv.connect(shaper);
    nEnv.connect(shaper);
    shaper.connect(outEnv);
    outEnv.connect(getDryDest(engine));

    return registerVoice(engine, { env: outEnv, nodes, kind: 'sub_impact' }, Math.ceil((t0 + dur - ac.currentTime + 0.15) * 1000));
  }

  // ---------------- FEATURE 26: DARK NEURO REESE BASS V2 VOICE ----------------
  function triggerDarkNeuroReese(engine, midi = 29, vel = 115, dur = 1.2, when = null, opts = {}) {
    if (!engine || !engine.ac) return null;
    const ac = engine.ac;
    const t0 = safeTime(ac, when);
    const vNorm = velToNorm(vel);
    if (vNorm <= 0) return null;

    const auto = opts.auto || {};
    const freq = midiToFreq(midi);
    const vol = clamp((auto.vol ?? opts.vol ?? 0.88) * Math.pow(vNorm, 1.2), 0.02, 0.95);
    const cutoff = clamp(auto.cutoff ?? opts.cutoff ?? 760, 140, 5600);
    const wobble = clamp(auto.wobble ?? opts.wobble ?? 0.42, 0.0, 1.0);
    const drive = clamp(auto.drive ?? opts.drive ?? 0.45, 0.05, 0.85);
    const rel = clamp(opts.release ?? 0.18, 0.04, 1.2);
    const nodes = [];
    const pitchOscs = [];

    // 1. Pure centered mono sub-sine anchor (rock-solid phase coherent sub!)
    const subOsc = ac.createOscillator();
    subOsc.type = 'sine';
    subOsc.frequency.setValueAtTime(freq, t0);
    const subGain = ac.createGain();
    subGain.gain.value = 0.56;
    subOsc.connect(subGain);
    subOsc.start(t0);
    nodes.push(subOsc);
    pitchOscs.push({ o: subOsc, mult: 1 });

    // 2. Wide stereo detuned phase-locked saws highpassed at 95 Hz
    const sawSpec = [
      { det: -22.0, pan: -0.84, g: 0.21 },
      { det: -9.5,  pan: -0.38, g: 0.24 },
      { det:  0.0,  pan:  0.00, g: 0.28 },
      { det: +9.5,  pan: +0.38, g: 0.24 },
      { det: +22.0, pan: +0.84, g: 0.21 },
    ];
    const midSum = ac.createGain();
    midSum.gain.value = 0.62;

    for (let i = 0; i < sawSpec.length; i++) {
      const sp = sawSpec[i];
      const o = ac.createOscillator();
      o.type = 'sawtooth';
      o.frequency.setValueAtTime(freq, t0);
      o.detune.value = sp.det;
      const g = ac.createGain(); g.gain.value = sp.g;
      const p = ac.createStereoPanner(); p.pan.value = sp.pan;
      o.connect(g); g.connect(p); p.connect(midSum);
      o.start(t0);
      nodes.push(o);
      pitchOscs.push({ o, mult: 1 });
    }

    // Strict 95 Hz HPF on stereo saws so <95Hz stays 100% pure mono sub!
    const midHp = ac.createBiquadFilter();
    midHp.type = 'highpass';
    midHp.frequency.value = 95;
    midHp.Q.value = 0.7071;

    // Moving Neuro notch filter + LFO wobble
    const notch = ac.createBiquadFilter();
    notch.type = 'notch';
    notch.Q.value = 2.6;
    notch.frequency.setValueAtTime(Math.max(180, cutoff * 0.58), t0);

    if (wobble > 0.03) {
      const lfo = ac.createOscillator();
      lfo.type = 'sine';
      lfo.frequency.value = 1.4 + wobble * 4.4;
      const lfoGain = ac.createGain();
      lfoGain.gain.value = cutoff * (0.26 + wobble * 0.44);
      lfo.connect(lfoGain);
      lfoGain.connect(notch.frequency);
      lfo.start(t0);
      nodes.push(lfo);
    }

    // 4x silky soft saturation (zero harsh clipping)
    const shaper = ac.createWaveShaper();
    shaper.curve = makeSoftClipCurve(0.14 + drive * 0.36);
    shaper.oversample = '4x';

    // Dark sculpted lowpass
    const lp = ac.createBiquadFilter();
    lp.type = 'lowpass';
    lp.Q.value = 1.9 + wobble * 1.8;
    lp.frequency.setValueAtTime(Math.max(130, cutoff * 0.55), t0);
    lp.frequency.exponentialRampToValueAtTime(cutoff, t0 + 0.12);

    midSum.connect(midHp);
    midHp.connect(notch);
    notch.connect(shaper);
    shaper.connect(lp);

    const reeseSum = ac.createGain();
    reeseSum.gain.value = 1.0;
    lp.connect(reeseSum);
    subGain.connect(reeseSum);

    // Optional sub-rumble safety HPF at 28 Hz
    const safeHp = ac.createBiquadFilter();
    safeHp.type = 'highpass';
    safeHp.frequency.value = opts.hpHz ?? 28;
    safeHp.Q.value = 0.7071;

    const env = ac.createGain();
    const peak = Math.min(0.42, vol * 0.36);
    env.gain.setValueAtTime(0.0001, t0);
    env.gain.linearRampToValueAtTime(peak, t0 + 0.016);

    reeseSum.connect(safeHp);
    safeHp.connect(env);
    env.connect(getBassDest(engine));

    if (dur != null) {
      const endT = t0 + Math.max(0.06, dur);
      env.gain.setValueAtTime(Math.max(0.001, peak * 0.92), endT);
      env.gain.exponentialRampToValueAtTime(0.0001, endT + rel);
      nodes.forEach((nd) => { try { nd.stop(endT + rel + 0.06); } catch (_) {} });
      return registerVoice(engine, { env, nodes, pitchOscs, curMidi: midi, kind: 'neuro_reese_v2' }, Math.ceil((endT - ac.currentTime + rel + 0.2) * 1000));
    }
    return registerVoice(engine, { env, nodes, pitchOscs, curMidi: midi, release: rel, kind: 'neuro_reese_v2' }, 0);
  }

  // ---------------- FEATURE 27: DARK FOGHORN / JUMP-UP SCI-FI BASS VOICE ----------------
  function triggerFoghornBass(engine, midi = 29, vel = 116, dur = 0.85, when = null, opts = {}) {
    if (!engine || !engine.ac) return null;
    const ac = engine.ac;
    const t0 = safeTime(ac, when);
    const vNorm = velToNorm(vel);
    if (vNorm <= 0) return null;

    const auto = opts.auto || {};
    const freq = midiToFreq(midi);
    const vol = clamp((auto.vol ?? opts.vol ?? 0.74) * Math.pow(vNorm, 1.25), 0.02, 0.92);
    const cutoff = clamp(auto.cutoff ?? opts.cutoff ?? 980, 220, 4200);
    const rel = clamp(opts.release ?? 0.22, 0.05, 1.0);
    const nodes = [];
    const pitchOscs = [];

    // FM metallic ratio 3.01 carrier + modulator with signature pitch-dive!
    const diveMul = Math.pow(2, (opts.diveSemis ?? 5) / 12);
    const car = ac.createOscillator();
    car.type = 'sawtooth';
    car.frequency.setValueAtTime(freq * diveMul, t0);
    car.frequency.exponentialRampToValueAtTime(freq, t0 + 0.065);

    const mod = ac.createOscillator();
    mod.type = 'sine';
    mod.frequency.setValueAtTime(freq * 3.01 * diveMul, t0);
    mod.frequency.exponentialRampToValueAtTime(freq * 3.01, t0 + 0.065);

    const modIdx = ac.createGain();
    modIdx.gain.setValueAtTime(freq * 5.2, t0);
    modIdx.gain.exponentialRampToValueAtTime(freq * 1.6, t0 + Math.max(0.25, (dur || 0.8) * 0.8));

    mod.connect(modIdx);
    modIdx.connect(car.frequency);

    // Resonant metallic bandpass growl
    const bp = ac.createBiquadFilter();
    bp.type = 'bandpass';
    bp.Q.value = opts.resQ ?? 3.2;
    bp.frequency.setValueAtTime(Math.min(4800, cutoff * 1.45), t0);
    bp.frequency.exponentialRampToValueAtTime(Math.max(180, cutoff * 0.58), t0 + Math.max(0.2, (dur || 0.8) * 0.75));

    const shaper = ac.createWaveShaper();
    shaper.curve = makeSoftClipCurve(0.32);
    shaper.oversample = '4x';

    // Clean low body harmonic underneath the horn
    const body = ac.createOscillator();
    body.type = 'triangle';
    body.frequency.setValueAtTime(freq * 2, t0);
    const bodyG = ac.createGain();
    bodyG.gain.value = 0.24;
    body.connect(bodyG);

    const hp = ac.createBiquadFilter();
    hp.type = 'highpass';
    hp.frequency.value = opts.hpHz ?? 115;

    const env = ac.createGain();
    const peak = Math.min(0.36, vol * 0.34);
    env.gain.setValueAtTime(0.0001, t0);
    env.gain.linearRampToValueAtTime(peak, t0 + 0.014);

    const panner = ac.createStereoPanner();
    panner.pan.value = clamp(opts.pan ?? 0.06, -0.95, 0.95);

    car.connect(bp);
    bp.connect(shaper);
    shaper.connect(hp);
    bodyG.connect(hp);
    hp.connect(env);
    env.connect(panner);
    panner.connect(getBassDest(engine));

    [car, mod, body].forEach((o) => { o.start(t0); nodes.push(o); });
    pitchOscs.push({ o: car, mult: 1 }, { o: mod, mult: 3.01 }, { o: body, mult: 2 });

    if (dur != null) {
      const endT = t0 + Math.max(0.08, dur);
      env.gain.setValueAtTime(Math.max(0.001, peak * 0.85), endT);
      env.gain.exponentialRampToValueAtTime(0.0001, endT + rel);
      nodes.forEach((nd) => { try { nd.stop(endT + rel + 0.06); } catch (_) {} });
      return registerVoice(engine, { env, nodes, pitchOscs, curMidi: midi, kind: 'foghorn_bass' }, Math.ceil((endT - ac.currentTime + rel + 0.2) * 1000));
    }
    return registerVoice(engine, { env, nodes, pitchOscs, curMidi: midi, release: rel, kind: 'foghorn_bass' }, 0);
  }

  // Helper pure mono sub-anchor voice (used by Sub-Bass Mono Anchor track)
  function triggerSubAnchor(engine, midi = 29, vel = 115, dur = 1.0, when = null, opts = {}) {
    if (!engine || !engine.ac) return null;
    const ac = engine.ac;
    const t0 = safeTime(ac, when);
    const vNorm = velToNorm(vel);
    if (vNorm <= 0) return null;

    const freq = midiToFreq(midi);
    const vol = clamp((opts.vol ?? 0.84) * Math.pow(vNorm, 1.15), 0.02, 0.92);
    const rel = clamp(opts.release ?? 0.14, 0.03, 0.6);

    const sub = ac.createOscillator();
    sub.type = 'sine';
    sub.frequency.setValueAtTime(freq, t0);

    // Subtle 2nd harmonic warmth so sub translates on laptop speakers without muddying low end
    const harm = ac.createOscillator();
    harm.type = 'sine';
    harm.frequency.setValueAtTime(freq * 2, t0);
    const hGain = ac.createGain();
    hGain.gain.value = 0.14;

    const lp = ac.createBiquadFilter();
    lp.type = 'lowpass';
    lp.frequency.value = 145;
    lp.Q.value = 0.7071;

    const env = ac.createGain();
    const peak = Math.min(0.42, vol * 0.36);
    env.gain.setValueAtTime(0.0001, t0);
    env.gain.linearRampToValueAtTime(peak, t0 + 0.012);

    sub.connect(lp);
    harm.connect(hGain); hGain.connect(lp);
    lp.connect(env);
    env.connect(getBassDest(engine));

    sub.start(t0); harm.start(t0);
    const nodes = [sub, harm];
    const pitchOscs = [{ o: sub, mult: 1 }, { o: harm, mult: 2 }];

    if (dur != null) {
      const endT = t0 + Math.max(0.06, dur);
      env.gain.setValueAtTime(peak * 0.9, endT);
      env.gain.exponentialRampToValueAtTime(0.0001, endT + rel);
      nodes.forEach((nd) => { try { nd.stop(endT + rel + 0.05); } catch (_) {} });
      return registerVoice(engine, { env, nodes, pitchOscs, curMidi: midi, kind: 'sub_anchor' }, Math.ceil((endT - ac.currentTime + rel + 0.18) * 1000));
    }
    return registerVoice(engine, { env, nodes, pitchOscs, curMidi: midi, release: rel, kind: 'sub_anchor' }, 0);
  }

  // ---------------- FEATURE 28: SUB-BASS PHASE ALIGNMENT & MONO-BELOW-110HZ CROSSOVER ----------------
  function createMonoSubSplitter(ac, crossoverHz = 110) {
    if (!ac) throw new Error('AudioContext required for createMonoSubSplitter');
    const hz = clamp(crossoverHz || 110, 40, 320);

    const input = ac.createGain();
    const output = ac.createGain();

    // 4th-order Linkwitz-Riley (24dB/oct) LP & HP filters — sums flat with aligned phase!
    const lp1 = ac.createBiquadFilter(); lp1.type = 'lowpass'; lp1.frequency.value = hz; lp1.Q.value = 0.7071;
    const lp2 = ac.createBiquadFilter(); lp2.type = 'lowpass'; lp2.frequency.value = hz; lp2.Q.value = 0.7071;

    const hp1 = ac.createBiquadFilter(); hp1.type = 'highpass'; hp1.frequency.value = hz; hp1.Q.value = 0.7071;
    const hp2 = ac.createBiquadFilter(); hp2.type = 'highpass'; hp2.frequency.value = hz; hp2.Q.value = 0.7071;

    // Low band mono-sum matrix: L_out = R_out = 0.5*(L + R)
    const lowSplit = ac.createChannelSplitter(2);
    const lowSum = ac.createGain(); lowSum.gain.value = 0.5;
    const lowMerge = ac.createChannelMerger(2);
    const lowStereoBypass = ac.createGain(); lowStereoBypass.gain.value = 0.0;
    const lowMonoEnable = ac.createGain(); lowMonoEnable.gain.value = 1.0;
    const lowOut = ac.createGain(); lowOut.gain.value = 1.0;

    // High band full-stereo pass
    const highOut = ac.createGain(); highOut.gain.value = 1.0;

    // Wire low path
    input.connect(lp1);
    lp1.connect(lp2);
    lp2.connect(lowSplit);
    lowSplit.connect(lowSum, 0);
    lowSplit.connect(lowSum, 1);
    lowSum.connect(lowMerge, 0, 0);
    lowSum.connect(lowMerge, 0, 1);
    lowMerge.connect(lowMonoEnable);
    lowMonoEnable.connect(lowOut);

    // Optional stereo-low bypass path
    lp2.connect(lowStereoBypass);
    lowStereoBypass.connect(lowOut);

    // Wire high path
    input.connect(hp1);
    hp1.connect(hp2);
    hp2.connect(highOut);

    // Phase-aligned recombine
    lowOut.connect(output);
    highOut.connect(output);

    return {
      input,
      output,
      lowOut,
      highOut,
      getCrossoverHz: () => lp1.frequency.value,
      setCrossover(newHz) {
        const f = clamp(newHz, 40, 320);
        const now = ac.currentTime;
        lp1.frequency.setTargetAtTime(f, now, 0.015);
        lp2.frequency.setTargetAtTime(f, now, 0.015);
        hp1.frequency.setTargetAtTime(f, now, 0.015);
        hp2.frequency.setTargetAtTime(f, now, 0.015);
      },
      setSubGain(g) {
        lowOut.gain.setTargetAtTime(clamp(g, 0, 2), ac.currentTime, 0.01);
      },
      setHighGain(g) {
        highOut.gain.setTargetAtTime(clamp(g, 0, 2), ac.currentTime, 0.01);
      },
      setMonoSub(enabled) {
        const now = ac.currentTime;
        lowMonoEnable.gain.setTargetAtTime(enabled ? 1 : 0, now, 0.01);
        lowStereoBypass.gain.setTargetAtTime(enabled ? 0 : 1, now, 0.01);
      },
      disconnect() {
        [input, lp1, lp2, hp1, hp2, lowSplit, lowSum, lowMerge, lowMonoEnable, lowStereoBypass, lowOut, highOut, output]
          .forEach((n) => { try { n.disconnect(); } catch (_) {} });
      },
    };
  }

  // ---------------- FEATURE 21: DARK SCI-FI DNB 174 BPM MASTER TRACK ----------------
  function buildDarkSciFiDnBScore() {
    const bpm = 174;
    const bars = 16;
    const rootKey = 5; // F (F1 = 43.65 Hz — iconic dark Neurofunk DnB sub frequency!)
    const scale = 'phrygian';
    // 16-bar dark F Phrygian progression: Fm -> Fm -> Db -> Gb/C | Fm -> Fm -> Bbm -> Csus4 | Drop I & II!
    const barDegrees = [0, 0, 5, 1, 0, 0, 3, 4, 0, 0, 5, 1, 0, 5, 3, 1];

    // Exact F Phrygian chord voicings per bar: [rootSubMidi, [pad/string chord tones]]
    const prog = [
      // Bars 0-3: Dark Sci-Fi Atmospheric Intro + Consistent Tight Beat
      [29, [53, 56, 60, 65]], [29, [53, 56, 60, 64]], [37, [53, 56, 61, 65]], [30, [54, 58, 61, 65]],
      // Bars 4-7: Dark Drop I (Full Driving Two-Step + Neuro Reese + Vocoder + Vocal Lead)
      [29, [53, 56, 60, 65]], [29, [53, 56, 60, 68]], [34, [53, 58, 61, 65]], [36, [55, 60, 63, 67]],
      // Bars 8-11: Neuro Switch-Up (Foghorn Stabs + Aggressive Reese + Vocal Chops)
      [29, [53, 56, 60, 65]], [29, [53, 56, 60, 65]], [37, [53, 56, 61, 65]], [30, [54, 58, 61, 65]],
      // Bars 12-15: Dark Climax II (Soaring Dark Violin + Full Choir + Maximum Energy)
      [29, [53, 56, 60, 65]], [37, [53, 56, 61, 68]], [34, [53, 58, 61, 65]], [30, [54, 58, 61, 65]],
    ];

    // Generate consistent driving 2-step & neuro DnB beat across all 16 bars
    const baseBeat = generateDnBPattern('twostep', bars);
    const neuroBeat = generateDnBPattern('neurofunk', bars);

    // Blend clean consistent 2-step across intro (bars 0-3) and tight neurofunk across drops (bars 4-15)
    let kickN = [];
    let snareN = [];
    let hatN = [];

    for (let bar = 0; bar < bars; bar++) {
      const lo = bar * 4, hi = (bar + 1) * 4;
      const src = bar < 4 ? baseBeat : neuroBeat;
      const velScale = bar < 2 ? 0.86 : bar < 4 ? 0.94 : 1.0;

      // Keep bars 3, 7, 11, 15 ending cleanly with drum fills (replace beats >= bar*4+2)
      const hasFill = (bar === 3 || bar === 7 || bar === 11 || bar === 15);
      const cutBeat = hasFill ? lo + 2.0 : hi;

      src.kickNotes.filter((n) => n.b >= lo && n.b < cutBeat).forEach((n) => {
        kickN.push({ ...n, vel: clamp(Math.round(n.vel * velScale), 50, 127) });
      });
      src.snareNotes.filter((n) => n.b >= lo && n.b < cutBeat).forEach((n) => {
        snareN.push({ ...n, vel: clamp(Math.round(n.vel * velScale), 42, 127) });
      });
      src.hatNotes.filter((n) => n.b >= lo && n.b < hi).forEach((n) => {
        hatN.push({ ...n, vel: clamp(Math.round(n.vel * (bar < 2 ? 0.82 : 1.0)), 38, 122) });
      });

      if (hasFill) {
        const fill = generateDrumFill(bar, bar === 3 || bar === 15 ? 0.92 : 0.72);
        kickN.push(...fill.kickNotes.map(({ b, d, n, vel }) => ({ b, d, n, vel })));
        snareN.push(...fill.snareNotes.map(({ b, d, n, vel }) => ({ b, d, n, vel })));
        hatN.push(...fill.hatNotes.map(({ b, d, n, vel }) => ({ b, d, n, vel })));
      }
    }

    // Apply razor-tight Neuro micro-groove to drums
    kickN = applyDnBGroove(kickN, 'neuro_tight', { amount: 0.45 });
    snareN = applyDnBGroove(snareN, 'neuro_tight', { amount: 0.85 });
    hatN = applyDnBGroove(hatN, 'neuro_tight', { amount: 0.95 });

    // Generate Dark Neuro Reese Bass & Sub-Bass Mono Anchor & Foghorn Stabs
    const introReese = generateNeuroBassline(rootKey, scale, 4, 'roller').map((n) => ({ ...n, vel: Math.round(n.vel * 0.82) }));
    const drop1Reese = generateNeuroBassline(rootKey, scale, 8, 'neurofunk').map((n) => ({ ...n, b: n.b + 16 }));
    const drop2Reese = generateNeuroBassline(rootKey, scale, 4, 'neurofunk').map((n) => ({ ...n, b: n.b + 48, vel: Math.min(126, n.vel + 4) }));
    const reeseN = [...introReese, ...drop1Reese, ...drop2Reese];

    const subN = [];
    const foghornN = [];
    const padN = [];
    const stringsN = [];
    const vocoderN = [];

    prog.forEach(([rt, ch], bar) => {
      const b0 = bar * 4;
      // Sub-Bass Mono Anchor locks the F1 (43.65 Hz) fundamental under every drop bar
      if (bar >= 4) {
        subN.push({ b: b0, d: 2.35, n: rt, vel: 118 });
        subN.push({ b: b0 + 2.5, d: 1.35, n: bar % 4 === 3 ? 30 : rt, vel: 112 });
      } else if (bar >= 2) {
        subN.push({ b: b0, d: 3.7, n: rt, vel: 92 });
      }

      // Dark Foghorn Stabs punctuate bars 4, 6, 8-15
      if (bar >= 4 && (bar % 2 === 0 || bar >= 8)) {
        foghornN.push({ b: b0 + 0.0, d: 0.72, n: rt, vel: 112 });
        if (bar >= 8) {
          foghornN.push({ b: b0 + 2.5, d: 0.55, n: rt + (bar % 4 === 3 ? 1 : 7), vel: 106 });
        }
      }

      // Dark Sci-Fi Pad/Drone (highpassed wide Phrygian bed)
      padN.push({ b: b0, d: 3.85, n: ch[0], vel: bar < 4 ? 76 : 84 });
      padN.push({ b: b0, d: 3.85, n: ch[2], vel: bar < 4 ? 70 : 80 });

      // Tense Dark Strings (minor 2nd Phrygian tension voicings)
      ch.slice(1).forEach((n) => {
        stringsN.push({ b: b0, d: 3.8, n, vel: bar < 4 ? 72 : bar < 12 ? 82 : 88 });
      });

      // Dark Vocoder Choir (prominent sci-fi vocal harmonies across all sections!)
      const vVel = bar < 4 ? 86 : bar < 12 ? 104 : 112;
      ch.forEach((n) => {
        vocoderN.push({ b: b0, d: 3.75, n, vel: vVel });
      });
    });

    // Dark Auto-Tune Vocal Lead (haunting F Phrygian hook right across the entire 16-bar track!)
    const vocalLeadN = [
      // Bars 0-3: Haunting dark opening vocal call
      { b: 0.0, d: 2.5, n: 65, vel: 96 }, { b: 2.5, d: 1.5, n: 68, vel: 102 },
      { b: 4.0, d: 3.0, n: 72, vel: 108 }, { b: 7.0, d: 1.0, n: 70, vel: 94 },
      { b: 8.0, d: 2.5, n: 68, vel: 100 }, { b: 10.5, d: 1.5, n: 66, vel: 106 },
      { b: 12.0, d: 3.2, n: 65, vel: 104 },
      // Bars 4-7: Drop I soaring dark sci-fi vocal hook
      { b: 16.0, d: 2.0, n: 72, vel: 114 }, { b: 18.0, d: 1.5, n: 73, vel: 118 },
      { b: 20.0, d: 3.2, n: 77, vel: 122 }, { b: 24.0, d: 2.0, n: 75, vel: 114 },
      { b: 26.0, d: 1.5, n: 73, vel: 110 }, { b: 28.0, d: 3.4, n: 72, vel: 116 },
      // Bars 8-11: Rhythmic Auto-Tune vocal stabs weaving with Foghorns
      { b: 32.0, d: 1.25, n: 77, vel: 116 }, { b: 34.5, d: 1.25, n: 75, vel: 112 },
      { b: 36.0, d: 2.5, n: 72, vel: 118 }, { b: 40.0, d: 1.5, n: 73, vel: 114 },
      { b: 42.0, d: 1.5, n: 72, vel: 110 }, { b: 44.0, d: 3.4, n: 66, vel: 118 },
      // Bars 12-15: Climax vocal anthem
      { b: 48.0, d: 2.5, n: 77, vel: 122 }, { b: 50.5, d: 1.5, n: 78, vel: 124 },
      { b: 52.0, d: 3.5, n: 80, vel: 126 }, { b: 56.0, d: 2.0, n: 77, vel: 118 },
      { b: 58.0, d: 2.0, n: 75, vel: 116 }, { b: 60.0, d: 3.8, n: 72, vel: 114 },
    ];

    // Tense Dark Solo Violin Counter-Melody (F Phrygian semitone tension Gb -> F)
    const violinN = [
      { b: 4.0, d: 2.5, n: 72, vel: 92 }, { b: 6.5, d: 1.5, n: 73, vel: 98 },
      { b: 8.0, d: 3.2, n: 77, vel: 104 }, { b: 12.0, d: 3.5, n: 78, vel: 108 },
      // Drop I & II dark symphonic counter-melody
      { b: 18.0, d: 2.0, n: 77, vel: 106 }, { b: 20.0, d: 2.5, n: 78, vel: 112 },
      { b: 22.5, d: 1.5, n: 77, vel: 104 }, { b: 24.0, d: 3.5, n: 75, vel: 108 },
      { b: 28.0, d: 3.5, n: 72, vel: 106 },
      { b: 36.0, d: 2.5, n: 80, vel: 112 }, { b: 38.5, d: 1.5, n: 78, vel: 108 },
      { b: 40.0, d: 3.5, n: 77, vel: 110 }, { b: 44.0, d: 3.6, n: 73, vel: 112 },
      { b: 48.0, d: 2.5, n: 84, vel: 118 }, { b: 50.5, d: 1.5, n: 85, vel: 122 },
      { b: 52.0, d: 3.6, n: 84, vel: 120 }, { b: 56.0, d: 2.5, n: 80, vel: 114 },
      { b: 58.5, d: 1.5, n: 78, vel: 112 }, { b: 60.0, d: 3.8, n: 77, vel: 110 },
    ];

    // Riser & Sub-Impact triggers at transition boundaries (bar 3->4, bar 7->8, bar 11->12)
    const riserN = [
      { b: 12.0, d: 4.0, n: 41, vel: 108 }, // Riser into Drop I
      { b: 16.0, d: 1.5, n: 29, vel: 120 }, // Sub-Impact on Drop I downbeat
      { b: 28.0, d: 4.0, n: 41, vel: 104 }, // Riser into Neuro Switch-up
      { b: 32.0, d: 1.5, n: 29, vel: 122 }, // Sub-Impact on Bar 9
      { b: 44.0, d: 4.0, n: 41, vel: 112 }, // Riser into Climax II
      { b: 48.0, d: 1.5, n: 29, vel: 124 }, // Sub-Impact on Bar 13
    ];

    const makeWavePeaks = (seedFreq) =>
      Array.from({ length: 160 }, (_, i) =>
        Math.round((0.16 + 0.72 * Math.abs(Math.sin(i * seedFreq)) * Math.sin((i / 159) * Math.PI)) * 100) / 100
      );

    // 3 PROMINENT VOCAL TRACKS PLACED RIGHT AT THE TOP (indices 0, 1, 2) + Vocal Chop Hook (index 3)!
    const tracks = [
      {
        uid: 'tr_dnb_vocal_lead', catId: 'vocal_autotune',
        name: '🎤 Dark Auto-Tune Vocal Lead',
        icon: '🎤', col: '#ec4899', type: 'synth', synthKind: 'vocal_autotune', groupId: 'bus_vocal',
        sampleUrl: 'samples/vocals/ethereal_lead_dm.wav',
        sx: 0.48, sy: 0.74, pan: -0.04, vol: 0.86, sustain: true, release: 1.15,
        highpassHz: 260, sidechainDepth: 0.48, cutoff: 7800,
        notes: vocalLeadN,
        automation: [
          {
            param: 'cutoff', label: 'Vocal Air & Shimmer (Hz)', color: '#ec4899', min: 1800, max: 11800,
            points: [{ b: 0, v: 0.42 }, { b: 15, v: 0.88 }, { b: 16, v: 0.72 }, { b: 32, v: 0.82 }, { b: 52, v: 0.98 }, { b: 64, v: 0.78 }],
          },
        ],
      },
      {
        uid: 'tr_dnb_vocoder_choir', catId: 'vocal_vocoder',
        name: '🤖 Dark Vocoder Choir',
        icon: '🤖', col: '#d946ef', type: 'synth', synthKind: 'vocal_vocoder', groupId: 'bus_vocal',
        sampleUrl: 'samples/vocals/celestial_choir_ah.wav',
        sx: 0.54, sy: 0.56, pan: 0.08, vol: 0.82, sustain: true, release: 1.05,
        highpassHz: 250, sidechainDepth: 0.68, cutoff: 6200,
        notes: vocoderN,
        automation: [
          {
            param: 'cutoff', label: 'Vocoder Formant Sweep (Hz)', color: '#d946ef', min: 1200, max: 9600,
            points: [{ b: 0, v: 0.30 }, { b: 15, v: 0.85 }, { b: 16, v: 0.64 }, { b: 48, v: 0.92 }, { b: 64, v: 0.74 }],
          },
        ],
      },
      {
        uid: 'tr_dnb_vocal_sample', catId: 'vocal_autotune',
        name: '🎙 Sci-Fi Vocal Sample ("Systems Online")',
        icon: '🎙', col: '#38bdf8', type: 'audio_sample', groupId: 'bus_vocal',
        sx: 0.50, sy: 0.78, pan: 0.0, vol: 0.90,
        highpassHz: 260, sidechainDepth: 0.22,
        sampleKey: 'samples/vocals/cinema_narrator_drop.wav',
        sampleUrl: 'samples/vocals/cinema_narrator_drop.wav',
        sampleStartBeat: 8.0, // Lands right before Bar 5 Dark DnB Drop I!
        sampleDurSec: 4.2,
        samplePeaks: makeWavePeaks(0.22),
        notes: [], automation: [],
      },
      {
        uid: 'tr_dnb_vocal_chop', catId: 'vocal_autotune',
        name: '🎤 Rhythmic Sci-Fi Vocal Chop Hook',
        icon: '🎤', col: '#f472b6', type: 'audio_sample', groupId: 'bus_vocal',
        sx: 0.58, sy: 0.66, pan: 0.14, vol: 0.74,
        highpassHz: 300, sidechainDepth: 0.54,
        sampleKey: 'samples/vocals/vocal_chop_hook.wav',
        sampleUrl: 'samples/vocals/vocal_chop_hook.wav',
        sampleStartBeat: 32.0, // Cuts in on Bar 9 Neuro Switch-Up!
        sampleDurSec: 6.1,
        samplePeaks: makeWavePeaks(0.31),
        notes: [], automation: [],
      },
      // DRUMS — Consistent Tight 174 BPM DnB 2-Step Engine
      {
        uid: 'tr_dnb_kick', catId: 'synth_kick',
        name: '💥 DnB Tight 2-Step Kick (SC Trigger)',
        icon: '💥', col: '#f43f5e', type: 'synth', synthKind: 'scifi_kick', groupId: 'bus_drums',
        sx: 0.50, sy: 0.96, pan: 0.0, vol: 0.94, sustain: false, release: 0.24,
        highpassHz: 28, sidechainTrigger: true, sidechainDepth: 0.0,
        notes: kickN, automation: [],
      },
      {
        uid: 'tr_dnb_snare', catId: 'synth_dnb_snare',
        name: '🥁 DnB Punchy Neuro Snare + Ghosts',
        icon: '🥁', col: '#fb7185', type: 'synth', synthKind: 'dnb_snare', groupId: 'bus_drums',
        sx: 0.50, sy: 0.90, pan: 0.0, vol: 0.90, sustain: false, release: 0.20,
        highpassHz: 110, sidechainDepth: 0.0,
        notes: snareN, automation: [],
      },
      {
        uid: 'tr_dnb_hats', catId: 'synth_dnb_hat',
        name: '⚡ Rolling 16th DnB Hi-Hats',
        icon: '⚡', col: '#38bdf8', type: 'synth', synthKind: 'dnb_hat', groupId: 'bus_drums',
        sx: 0.56, sy: 0.84, pan: 0.10, vol: 0.62, sustain: false, release: 0.12,
        highpassHz: 4200, sidechainDepth: 0.20,
        notes: hatN, automation: [],
      },
      // BASS — Dark Neuro Reese v2 + Pure Mono Sub + Dark Foghorns
      {
        uid: 'tr_dnb_reese', catId: 'synth_neuro_reese_v2',
        name: '☢️ Dark Neuro Reese Bass v2 (Automated)',
        icon: '☢️', col: '#10b981', type: 'synth', synthKind: 'neuro_reese_v2', groupId: 'bus_bass',
        sx: 0.50, sy: 0.90, pan: 0.0, vol: 0.88, sustain: true, release: 0.18,
        highpassHz: 30, sidechainDepth: 0.86, cutoff: 760, drive: 0.45, wobble: 0.42,
        notes: reeseN,
        automation: [
          {
            param: 'cutoff', label: 'Neuro Reese Cutoff (Hz)', color: '#10b981', min: 180, max: 4200,
            points: [
              { b: 0, v: 0.12 }, { b: 14, v: 0.42 }, { b: 15.75, v: 0.78 },
              { b: 16, v: 0.46 }, { b: 24, v: 0.68 }, { b: 31.5, v: 0.86 },
              { b: 32, v: 0.54 }, { b: 40, v: 0.76 }, { b: 48, v: 0.88 }, { b: 64, v: 0.72 },
            ],
          },
          {
            param: 'wobble', label: 'Neuro Notch Wobble', color: '#38bdf8', min: 0.08, max: 0.94,
            points: [
              { b: 0, v: 0.16 }, { b: 16, v: 0.52 }, { b: 32, v: 0.76 }, { b: 48, v: 0.90 }, { b: 64, v: 0.80 },
            ],
          },
          {
            param: 'drive', label: 'Silky 4x Saturation Drive', color: '#f59e0b', min: 0.18, max: 0.80,
            points: [
              { b: 0, v: 0.24 }, { b: 16, v: 0.52 }, { b: 32, v: 0.68 }, { b: 48, v: 0.78 }, { b: 64, v: 0.65 },
            ],
          },
        ],
      },
      {
        uid: 'tr_dnb_sub', catId: 'synth_sub_anchor',
        name: '🔊 Sub-Bass Mono Anchor (F1 · 43.6 Hz)',
        icon: '🔊', col: '#059669', type: 'synth', synthKind: 'sub_anchor', groupId: 'bus_bass',
        sx: 0.50, sy: 0.94, pan: 0.0, vol: 0.84, sustain: true, release: 0.14,
        highpassHz: 26, sidechainDepth: 0.88,
        notes: subN, automation: [],
      },
      {
        uid: 'tr_dnb_foghorn', catId: 'synth_foghorn',
        name: '📯 Dark Foghorn Stabs (FM 3.01)',
        icon: '📯', col: '#14b8a6', type: 'synth', synthKind: 'foghorn_bass', groupId: 'bus_bass',
        sx: 0.58, sy: 0.78, pan: 0.12, vol: 0.72, sustain: false, release: 0.22,
        highpassHz: 120, sidechainDepth: 0.72, cutoff: 1050,
        notes: foghornN,
        automation: [
          {
            param: 'cutoff', label: 'Foghorn Bandpass Growl (Hz)', color: '#14b8a6', min: 380, max: 2800,
            points: [{ b: 16, v: 0.35 }, { b: 32, v: 0.68 }, { b: 48, v: 0.86 }, { b: 64, v: 0.62 }],
          },
        ],
      },
      // ATMOSPHERE & ORCHESTRA — Highpass carved cleanly above the DnB low-end!
      {
        uid: 'tr_dnb_riser', catId: 'synth_dnb_riser',
        name: '🌀 Sci-Fi Riser & Sub-Impact FX',
        icon: '🌀', col: '#06b6d4', type: 'synth', synthKind: 'dnb_riser', groupId: 'bus_synth',
        sx: 0.50, sy: 0.52, pan: 0.0, vol: 0.66, sustain: false, release: 0.35,
        highpassHz: 180, sidechainDepth: 0.35,
        notes: riserN, automation: [],
      },
      {
        uid: 'tr_dnb_pad', catId: 'synth_pad',
        name: '🌌 Dark Sci-Fi Drone Pad (HP 260Hz)',
        icon: '🌌', col: '#818cf8', type: 'synth', synthKind: 'shimmer_pad', groupId: 'bus_synth',
        sx: 0.60, sy: 0.32, pan: 0.18, vol: 0.60, sustain: true, release: 1.8,
        highpassHz: 260, sidechainDepth: 0.68, cutoff: 2600,
        notes: padN,
        automation: [
          {
            param: 'cutoff', label: 'Dark Drone Filter (Hz)', color: '#818cf8', min: 520, max: 5200,
            points: [{ b: 0, v: 0.25 }, { b: 15, v: 0.74 }, { b: 16, v: 0.45 }, { b: 48, v: 0.80 }, { b: 64, v: 0.50 }],
          },
        ],
      },
      {
        uid: 'tr_dnb_strings', catId: 'string_ensemble_1',
        name: '🎻 Tense Dark Phrygian Strings (HP 240Hz)',
        icon: '🎻', col: '#fbbf24', type: 'sample', bank: 'orchestra', key: 'string_ensemble_1', groupId: 'bus_orch',
        sx: 0.44, sy: 0.42, pan: -0.10, vol: 0.68, sustain: true, release: 1.4,
        highpassHz: 240, sidechainDepth: 0.60, divisi: 0.82, vibrato: 0.28,
        notes: stringsN,
        automation: [
          {
            param: 'hpHz', label: 'Strings Highpass Carve (Hz)', color: '#fbbf24', min: 180, max: 420,
            points: [{ b: 0, v: 0.20 }, { b: 16, v: 0.65 }, { b: 64, v: 0.72 }],
          },
        ],
      },
      {
        uid: 'tr_dnb_violin', catId: 'violin',
        name: '🎻 Solo Dark Violin Counter-Melody (HP 260Hz)',
        icon: '🎻', col: '#f59e0b', type: 'sample', bank: 'studio', key: 'violin', groupId: 'bus_orch',
        sx: 0.28, sy: 0.58, pan: -0.38, vol: 0.76, sustain: true, release: 0.90,
        highpassHz: 260, sidechainDepth: 0.36, divisi: 0.35, vibrato: 0.42,
        notes: violinN,
        automation: [
          {
            param: 'vol', label: 'Violin Counter-Melody Swell', color: '#f59e0b', min: 0.50, max: 0.94,
            points: [{ b: 0, v: 0.55 }, { b: 16, v: 0.76 }, { b: 48, v: 0.92 }, { b: 64, v: 0.84 }],
          },
        ],
      },
    ];

    const groups = [
      { id: 'bus_vocal', name: '🎤 Dark Vocals & Vocoder', col: '#ec4899', vol: 0.94, hpHz: 250, scDepth: 0.48, mute: false, solo: false },
      { id: 'bus_drums', name: '💥 174 DnB Drums',         col: '#f43f5e', vol: 0.96, hpHz: 28,  scDepth: 0.0,  mute: false, solo: false },
      { id: 'bus_bass',  name: '☢️ Neuro Reese & Sub',     col: '#10b981', vol: 0.94, hpHz: 26,  scDepth: 0.84, mute: false, solo: false },
      { id: 'bus_synth', name: '🌌 Sci-Fi Drone & FX',     col: '#818cf8', vol: 0.88, hpHz: 200, scDepth: 0.58, mute: false, solo: false },
      { id: 'bus_orch',  name: '🎻 Dark Orchestra',        col: '#f59e0b', vol: 0.88, hpHz: 240, scDepth: 0.52, mute: false, solo: false },
    ];

    // Clean studio headroom fx_groups: ZERO mid-band dist, -1.4 dBFS limiter ceiling, tapeDrive 0.08!
    const fx_groups = [
      {
        id: 'grp_dnb_low', name: 'Low Band (<260Hz) — Mono Sub Punch & Tight 174 SC', enabled: true, mute: false, solo: false, gain: 0.90, pan: 0, band: 'low',
        fx: [
          { id: 'fx_dnb_sc', kind: 'sidechain', enabled: true, p1: 0.82, p2: 135, p3: 1.0, mix: 1.0 },
          { id: 'fx_dnb_cmp', kind: 'comp', enabled: true, p1: -14, p2: 3.2, p3: 1.02, mix: 1.0 },
        ],
      },
      {
        id: 'grp_dnb_mid', name: 'Mid Band (260–3.2kHz) — Zero-Distortion Vocal, Snare & Reese Clarity', enabled: true, mute: false, solo: false, gain: 0.82, pan: 0, band: 'mid',
        fx: [
          { id: 'fx_dnb_hall', kind: 'hall', enabled: true, p1: 0.32, p2: 10800, p3: 20, mix: 1.0, ir: 'synth://vienna_golden_hall' },
          { id: 'fx_dnb_eq', kind: 'eq3', enabled: true, p1: -1.0, p2: 0.6, p3: 1.4, mix: 1.0 },
        ],
      },
      {
        id: 'grp_dnb_high', name: 'High Air (>3.2kHz) — Crisp Hats, Vocal Air & -1.4 dBFS Limiter', enabled: true, mute: false, solo: false, gain: 0.80, pan: 0, band: 'high',
        fx: [
          { id: 'fx_dnb_spat', kind: 'spatial', enabled: true, p1: 1.32, p2: 0.30, p3: 0.26, mix: 1.0 },
          { id: 'fx_dnb_shim', kind: 'shimmer', enabled: true, p1: 6200, p2: 0.40, p3: 0, mix: 0.24 },
          { id: 'fx_dnb_mast', kind: 'master', enabled: true, p1: 0.08, p2: -1.4, p3: 0.90, mix: 1.0 },
        ],
      },
    ];

    return {
      id: 'dark-scifi-dnb-174',
      name: '☢️ Dark Sci-Fi Neurofunk DnB (174 BPM · F Phrygian)',
      bpm,
      bars,
      rootKey,
      scale,
      barDegrees,
      spatial: {
        ir: 'synth://vienna_golden_hall',
        revWet: 0.32,
        preDelayMs: 20,
        hallTone: 10800,
        stageDepth: 0.30,
        stereoWidth: 1.32,
        tapeDrive: 0.08,
        masterVol: 0.90,
      },
      groups,
      fx_groups,
      tracks,
    };
  }

  // ---------------- FEATURE 32: REAL-TIME MULTI-BAND FFT SPECTRUM ANALYZER ----------------
  function createSpectrumAnalyzer(engine, canvas, opts = {}) {
    const barCount = clamp(opts.bars ?? 64, 16, 128);
    const minHz = opts.minHz ?? 20;
    const maxHz = opts.maxHz ?? 20000;
    const minDb = opts.minDb ?? -84;
    const maxDb = opts.maxDb ?? -4;
    const peaks = new Float32Array(barCount);
    const smooth = new Float32Array(barCount);
    let freqData = null;
    let rafId = null;
    let running = false;

    const bandColor = (hz) => {
      if (hz < 90) return '#a855f7';     // Sub (20-90 Hz)
      if (hz < 260) return '#10b981';    // Low (90-260 Hz)
      if (hz < 3200) return '#38bdf8';   // Mid (260-3.2k Hz)
      return '#f472b6';                  // High (>3.2k Hz)
    };

    const sampleBands = () => {
      const analyser = engine && engine.analyser;
      const sr = (engine && engine.ac && engine.ac.sampleRate) || 48000;
      const out = new Array(barCount);
      if (!analyser) {
        for (let i = 0; i < barCount; i++) {
          const hz = minHz * Math.pow(maxHz / minHz, i / (barCount - 1));
          out[i] = { hz, norm: 0, peak: 0, zone: hz < 90 ? 'sub' : hz < 260 ? 'low' : hz < 3200 ? 'mid' : 'high' };
        }
        return out;
      }
      if (!freqData || freqData.length !== analyser.frequencyBinCount) {
        freqData = new Float32Array(analyser.frequencyBinCount);
      }
      analyser.getFloatFrequencyData(freqData);
      const nyq = sr * 0.5;
      const binCount = freqData.length;

      for (let i = 0; i < barCount; i++) {
        const f0 = minHz * Math.pow(maxHz / minHz, i / barCount);
        const f1 = minHz * Math.pow(maxHz / minHz, (i + 1) / barCount);
        const b0 = clamp(Math.floor((f0 / nyq) * binCount), 0, binCount - 1);
        const b1 = clamp(Math.max(b0, Math.ceil((f1 / nyq) * binCount)), b0, binCount - 1);
        let maxVal = minDb;
        for (let b = b0; b <= b1; b++) {
          if (freqData[b] > maxVal) maxVal = freqData[b];
        }
        const norm = clamp((maxVal - minDb) / (maxDb - minDb), 0, 1);
        smooth[i] = smooth[i] * 0.68 + norm * 0.32;
        peaks[i] = Math.max(smooth[i], peaks[i] - 0.008);
        const fc = Math.sqrt(f0 * f1);
        out[i] = {
          hz: Math.round(fc),
          norm: smooth[i],
          peak: peaks[i],
          zone: fc < 90 ? 'sub' : fc < 260 ? 'low' : fc < 3200 ? 'mid' : 'high',
        };
      }
      return out;
    };

    const renderFrame = () => {
      const bands = sampleBands();
      if (!canvas || typeof canvas.getContext !== 'function') return bands;
      const ctx = canvas.getContext('2d');
      if (!ctx) return bands;

      const w = canvas.width || 480;
      const h = canvas.height || 140;
      ctx.clearRect(0, 0, w, h);
      ctx.fillStyle = opts.bg || '#090d16';
      ctx.fillRect(0, 0, w, h);

      // Subtle dB grid lines
      ctx.strokeStyle = 'rgba(148,163,184,0.12)';
      ctx.lineWidth = 1;
      for (let g = 1; g <= 3; g++) {
        const y = Math.round((h - 18) * (g / 4)) + 0.5;
        ctx.beginPath(); ctx.moveTo(0, y); ctx.lineTo(w, y); ctx.stroke();
      }

      const plotH = Math.max(20, h - 18);
      const stepW = w / barCount;
      const barW = Math.max(1.5, stepW - 1.5);

      for (let i = 0; i < barCount; i++) {
        const b = bands[i];
        const x = i * stepW + 0.75;
        const bh = b.norm * plotH;
        const y = plotH - bh;
        ctx.fillStyle = bandColor(b.hz);
        ctx.globalAlpha = 0.88;
        ctx.fillRect(x, y, barW, bh);

        // Peak hold cap
        const py = plotH - b.peak * plotH;
        ctx.globalAlpha = 1.0;
        ctx.fillStyle = '#f8fafc';
        ctx.fillRect(x, Math.max(0, py - 1.5), barW, 1.5);
      }

      // Frequency labels
      ctx.fillStyle = 'rgba(148,163,184,0.72)';
      ctx.font = '10px monospace';
      [40, 100, 260, 1000, 3200, 10000].forEach((hz) => {
        const t = Math.log(hz / minHz) / Math.log(maxHz / minHz);
        const x = clamp(t * w, 8, w - 28);
        ctx.fillText(hz >= 1000 ? `${hz / 1000}k` : `${hz}`, x, h - 4);
      });
      return bands;
    };

    const tick = () => {
      if (!running) return;
      renderFrame();
      rafId = global.requestAnimationFrame ? global.requestAnimationFrame(tick) : null;
    };

    return {
      start() { if (!running) { running = true; tick(); } },
      stop() { running = false; if (rafId != null && global.cancelAnimationFrame) global.cancelAnimationFrame(rafId); rafId = null; },
      renderFrame,
      getBands: sampleBands,
      destroy() { this.stop(); },
    };
  }

  // ---------------- FEATURE 33: REAL-TIME STEREO PHASE CORRELATION & GONIOMETER SCOPE ----------------
  function createStereoScope(engine, canvas, opts = {}) {
    let splitter = null;
    let analyserL = null;
    let analyserR = null;
    let bufL = null;
    let bufR = null;
    let tapSource = null;
    let smoothCorr = 1.0;
    let rafId = null;
    let running = false;

    const ensureTap = () => {
      if (analyserL && analyserR) return true;
      if (!engine || !engine.ac) return false;
      const src = engine.masterGain || engine.analyser;
      if (!src) return false;
      const ac = engine.ac;
      splitter = ac.createChannelSplitter(2);
      analyserL = ac.createAnalyser(); analyserL.fftSize = opts.fftSize || 1024;
      analyserR = ac.createAnalyser(); analyserR.fftSize = opts.fftSize || 1024;
      bufL = new Float32Array(analyserL.fftSize);
      bufR = new Float32Array(analyserR.fftSize);
      try {
        src.connect(splitter);
        splitter.connect(analyserL, 0);
        splitter.connect(analyserR, 1);
        tapSource = src;
        return true;
      } catch (_) {
        return false;
      }
    };

    const getCorrelation = () => {
      if (!ensureTap()) return smoothCorr;
      analyserL.getFloatTimeDomainData(bufL);
      analyserR.getFloatTimeDomainData(bufR);
      let lr = 0, ll = 0, rr = 0;
      for (let i = 0; i < bufL.length; i++) {
        const l = bufL[i], r = bufR[i];
        lr += l * r;
        ll += l * l;
        rr += r * r;
      }
      const denom = Math.sqrt(ll * rr);
      const corr = denom > 1e-9 ? clamp(lr / denom, -1, 1) : 1.0;
      smoothCorr = smoothCorr * 0.78 + corr * 0.22;
      return Math.round(smoothCorr * 1000) / 1000;
    };

    const renderFrame = () => {
      const corr = getCorrelation();
      if (!canvas || typeof canvas.getContext !== 'function') return corr;
      const ctx = canvas.getContext('2d');
      if (!ctx) return corr;

      const w = canvas.width || 220;
      const h = canvas.height || 180;
      const scopeH = Math.max(40, h - 26);
      const cx = w * 0.5;
      const cy = scopeH * 0.5;
      const rad = Math.min(cx, cy) * 0.86;

      // Slight persistence fade for analog CRT goniometer glow
      ctx.fillStyle = 'rgba(9, 13, 22, 0.36)';
      ctx.fillRect(0, 0, w, scopeH);

      // Reference axes (M vertical, S horizontal, L/R diagonals)
      ctx.strokeStyle = 'rgba(148,163,184,0.18)';
      ctx.lineWidth = 1;
      ctx.beginPath();
      ctx.arc(cx, cy, rad, 0, TWO_PI);
      ctx.moveTo(cx, cy - rad); ctx.lineTo(cx, cy + rad);
      ctx.moveTo(cx - rad, cy); ctx.lineTo(cx + rad, cy);
      ctx.stroke();

      // Plot rotated Lissajous points: x = (L - R) * 0.707, y = -(L + R) * 0.707
      if (bufL && bufR) {
        ctx.strokeStyle = corr >= 0 ? '#38bdf8' : '#f43f5e';
        ctx.lineWidth = 1.25;
        ctx.beginPath();
        const step = Math.max(1, Math.floor(bufL.length / 256));
        for (let i = 0; i < bufL.length; i += step) {
          const l = bufL[i], r = bufR[i];
          const x = cx + (l - r) * 0.7071 * rad;
          const y = cy - (l + r) * 0.7071 * rad;
          if (i === 0) ctx.moveTo(x, y);
          else ctx.lineTo(x, y);
        }
        ctx.stroke();
      }

      // Correlation bar (-1.0 .. +1.0)
      ctx.fillStyle = '#090d16';
      ctx.fillRect(0, scopeH, w, h - scopeH);
      const barY = scopeH + 6;
      const barW = w - 64;
      ctx.fillStyle = 'rgba(148,163,184,0.16)';
      ctx.fillRect(8, barY, barW, 8);
      const midX = 8 + barW * 0.5;
      const fillW = (corr * 0.5) * barW;
      ctx.fillStyle = corr >= 0.2 ? '#10b981' : corr >= 0 ? '#f59e0b' : '#f43f5e';
      ctx.fillRect(fillW >= 0 ? midX : midX + fillW, barY, Math.abs(fillW), 8);

      ctx.fillStyle = '#e2e8f0';
      ctx.font = '11px monospace';
      ctx.fillText((corr >= 0 ? '+' : '') + corr.toFixed(2), w - 50, barY + 8);
      return corr;
    };

    const tick = () => {
      if (!running) return;
      renderFrame();
      rafId = global.requestAnimationFrame ? global.requestAnimationFrame(tick) : null;
    };

    return {
      start() { ensureTap(); if (!running) { running = true; tick(); } },
      stop() { running = false; if (rafId != null && global.cancelAnimationFrame) global.cancelAnimationFrame(rafId); rafId = null; },
      renderFrame,
      getCorrelation,
      destroy() {
        this.stop();
        try { if (tapSource && splitter) tapSource.disconnect(splitter); } catch (_) {}
        try { if (splitter) splitter.disconnect(); } catch (_) {}
        splitter = analyserL = analyserR = tapSource = null;
      },
    };
  }

  // ---------------- FEATURE 34: REAL-TIME LUFS SHORT-TERM & INTEGRATED LOUDNESS METER ----------------
  function createLufsMeter(engine, opts = {}) {
    // ITU-R BS.1770-4 K-weighting + 400ms Momentary + 3.0s Short-Term + Gated Integrated LUFS + Crest Factor
    const blockMs = 100;
    const blocksM = 4;    // 400 ms
    const blocksS = 30;   // 3000 ms
    let tapSrc = null;
    let kShelf = null;
    let kHp = null;
    let kSplit = null;
    let anL = null;
    let anR = null;
    let rawAn = null;
    let bufL = null;
    let bufR = null;
    let rawBuf = null;
    let timerId = null;

    const ringM = [];
    const ringS = [];
    const gatedBlocks = [];

    const state = {
      momentaryLufs: -70,
      shortTermLufs: -70,
      integratedLufs: -70,
      crestDb: 0,
      truePeakDb: -70,
    };

    const ensureChain = () => {
      if (anL && anR) return true;
      if (!engine || !engine.ac) return false;
      const src = engine.masterGain || engine.analyser;
      if (!src) return false;
      const ac = engine.ac;

      // Stage 1: BS.1770 pre-filter high-shelf (+4 dB around 1500 Hz)
      kShelf = ac.createBiquadFilter();
      kShelf.type = 'highshelf';
      kShelf.frequency.value = 1500;
      kShelf.gain.value = 4.0;

      // Stage 2: BS.1770 RLB high-pass (~38 Hz)
      kHp = ac.createBiquadFilter();
      kHp.type = 'highpass';
      kHp.frequency.value = 38;
      kHp.Q.value = 0.5;

      kSplit = ac.createChannelSplitter(2);
      anL = ac.createAnalyser(); anL.fftSize = 2048;
      anR = ac.createAnalyser(); anR.fftSize = 2048;
      rawAn = engine.analyser || ac.createAnalyser();
      if (!engine.analyser) { rawAn.fftSize = 2048; src.connect(rawAn); }

      bufL = new Float32Array(anL.fftSize);
      bufR = new Float32Array(anR.fftSize);
      rawBuf = new Float32Array(rawAn.fftSize);

      try {
        src.connect(kShelf);
        kShelf.connect(kHp);
        kHp.connect(kSplit);
        kSplit.connect(anL, 0);
        kSplit.connect(anR, 1);
        tapSrc = src;
        return true;
      } catch (_) {
        return false;
      }
    };

    const powerToLufs = (meanSqSum) => {
      if (meanSqSum <= 1e-10) return -70.0;
      return Math.max(-70.0, Math.round((-0.691 + 10 * Math.log10(meanSqSum)) * 10) / 10);
    };

    const sample = () => {
      if (!ensureChain()) return { ...state };
      anL.getFloatTimeDomainData(bufL);
      anR.getFloatTimeDomainData(bufR);
      rawAn.getFloatTimeDomainData(rawBuf);

      let sqL = 0, sqR = 0, rawSq = 0, rawPk = 0;
      for (let i = 0; i < bufL.length; i++) {
        sqL += bufL[i] * bufL[i];
        sqR += bufR[i] * bufR[i];
      }
      for (let i = 0; i < rawBuf.length; i++) {
        const a = Math.abs(rawBuf[i]);
        if (a > rawPk) rawPk = a;
        rawSq += a * a;
      }
      // Stereo channel-weighted mean square (L + R weights = 1.0 + 1.0)
      const blockPower = (sqL / bufL.length) + (sqR / bufR.length);

      ringM.push(blockPower);
      if (ringM.length > blocksM) ringM.shift();
      ringS.push(blockPower);
      if (ringS.length > blocksS) ringS.shift();

      const meanM = ringM.reduce((s, x) => s + x, 0) / ringM.length;
      const meanS = ringS.reduce((s, x) => s + x, 0) / ringS.length;

      state.momentaryLufs = powerToLufs(meanM);
      state.shortTermLufs = powerToLufs(meanS);

      // BS.1770 absolute gate (-70 LUFS) + relative gate (-10 LU)
      if (state.momentaryLufs > -70) {
        gatedBlocks.push(meanM);
        if (gatedBlocks.length > 3600) gatedBlocks.shift();
      }
      if (gatedBlocks.length > 0) {
        const ungatedMean = gatedBlocks.reduce((s, x) => s + x, 0) / gatedBlocks.length;
        const relGatePower = ungatedMean * Math.pow(10, -10 / 10); // -10 LU
        let sumG = 0, cntG = 0;
        for (let i = 0; i < gatedBlocks.length; i++) {
          if (gatedBlocks[i] >= relGatePower) { sumG += gatedBlocks[i]; cntG++; }
        }
        state.integratedLufs = cntG > 0 ? powerToLufs(sumG / cntG) : -70.0;
      }

      const rawRms = Math.sqrt(rawSq / rawBuf.length);
      const pkDb = gainToDb(rawPk, -70);
      const rmsDb = gainToDb(rawRms, -70);
      state.truePeakDb = Math.round(pkDb * 10) / 10;
      state.crestDb = rawRms > 1e-5 ? Math.round(Math.max(0, pkDb - rmsDb) * 10) / 10 : 0;
      return { ...state };
    };

    const meter = {
      get momentaryLufs() { return state.momentaryLufs; },
      get shortTermLufs() { return state.shortTermLufs; },
      get integratedLufs() { return state.integratedLufs; },
      get crestDb() { return state.crestDb; },
      get truePeakDb() { return state.truePeakDb; },
      sample,
      reset() {
        ringM.length = 0;
        ringS.length = 0;
        gatedBlocks.length = 0;
        state.momentaryLufs = -70;
        state.shortTermLufs = -70;
        state.integratedLufs = -70;
        state.crestDb = 0;
        state.truePeakDb = -70;
      },
      start() {
        ensureChain();
        if (timerId == null && typeof setInterval === 'function') {
          timerId = setInterval(sample, opts.intervalMs || blockMs);
        }
      },
      stop() {
        if (timerId != null && typeof clearInterval === 'function') {
          clearInterval(timerId);
          timerId = null;
        }
      },
      destroy() {
        this.stop();
        try { if (tapSrc && kShelf) tapSrc.disconnect(kShelf); } catch (_) {}
        [kShelf, kHp, kSplit].forEach((n) => { try { if (n) n.disconnect(); } catch (_) {} });
        tapSrc = kShelf = kHp = kSplit = anL = anR = null;
      },
    };

    if (opts.autoStart !== false && engine && engine.ac) meter.start();
    return meter;
  }

  // ---------------- FEATURE 35 & 36: OFFLINE WAV MASTER & STEM RENDERER ----------------
  function encodeWav16Stereo(audioBuffer) {
    const numCh = Math.min(2, Math.max(1, audioBuffer.numberOfChannels || 2));
    const sr = Math.round(audioBuffer.sampleRate || 48000);
    const len = audioBuffer.length;
    const chL = audioBuffer.getChannelData(0);
    const chR = numCh > 1 ? audioBuffer.getChannelData(1) : chL;

    const dataBytes = len * 2 * 2; // stereo * 16-bit
    const buf = new ArrayBuffer(44 + dataBytes);
    const dv = new DataView(buf);
    const writeStr = (off, s) => { for (let i = 0; i < s.length; i++) dv.setUint8(off + i, s.charCodeAt(i)); };

    writeStr(0, 'RIFF');
    dv.setUint32(4, 36 + dataBytes, true);
    writeStr(8, 'WAVE');
    writeStr(12, 'fmt ');
    dv.setUint32(16, 16, true);
    dv.setUint16(20, 1, true);           // PCM
    dv.setUint16(22, 2, true);           // Stereo
    dv.setUint32(24, sr, true);
    dv.setUint32(28, sr * 4, true);      // ByteRate
    dv.setUint16(32, 4, true);           // BlockAlign
    dv.setUint16(34, 16, true);          // BitsPerSample
    writeStr(36, 'data');
    dv.setUint32(40, dataBytes, true);

    let off = 44;
    for (let i = 0; i < len; i++) {
      const sL = clamp(chL[i], -1, 1);
      const sR = clamp(chR[i], -1, 1);
      dv.setInt16(off, sL < 0 ? Math.round(sL * 32768) : Math.round(sL * 32767), true);
      dv.setInt16(off + 2, sR < 0 ? Math.round(sR * 32768) : Math.round(sR * 32767), true);
      off += 4;
    }
    return buf;
  }

  function _evalTrackAutoAt(track, beat) {
    if (global.AetherSuite && typeof global.AetherSuite.evalTrackAutomation === 'function') {
      return global.AetherSuite.evalTrackAutomation(track, beat);
    }
    const out = {};
    if (!track || !Array.isArray(track.automation)) return out;
    for (const lane of track.automation) {
      if (lane.enabled === false || !Array.isArray(lane.points) || !lane.points.length) continue;
      const pts = lane.points;
      let norm = pts[0].v;
      if (beat <= pts[0].b) norm = pts[0].v;
      else if (beat >= pts[pts.length - 1].b) norm = pts[pts.length - 1].v;
      else {
        for (let i = 0; i < pts.length - 1; i++) {
          if (beat >= pts[i].b && beat <= pts[i + 1].b) {
            const t = (beat - pts[i].b) / Math.max(0.0001, pts[i + 1].b - pts[i].b);
            norm = pts[i].v + (pts[i + 1].v - pts[i].v) * t;
            break;
          }
        }
      }
      const mn = lane.min ?? 0, mx = lane.max ?? 1;
      out[lane.param] = mn + clamp(norm, 0, 1) * (mx - mn);
    }
    return out;
  }

  function _triggerOfflineGenericVoice(offEngine, tr, midi, vel, durSec, t0, auto) {
    const ac = offEngine.ac;
    const sk = tr.synthKind || tr.catId || 'pad';
    const vNorm = velToNorm(vel);
    if (vNorm <= 0) return;

    if (sk === 'dnb_snare') {
      triggerDnBSnare(offEngine, vel, t0, { vol: tr.vol, pan: tr.pan, hpHz: tr.highpassHz, midi });
      return;
    }
    if (sk === 'dnb_hat') {
      triggerDnBHat(offEngine, midi, vel, durSec, t0, { vol: tr.vol, pan: tr.pan });
      return;
    }
    if (sk === 'neuro_reese_v2' || sk === 'reese_bass') {
      triggerDarkNeuroReese(offEngine, midi, vel, durSec, t0, { vol: tr.vol, hpHz: tr.highpassHz, cutoff: tr.cutoff, drive: tr.drive, wobble: tr.wobble, release: tr.release, auto });
      return;
    }
    if (sk === 'foghorn_bass') {
      triggerFoghornBass(offEngine, midi, vel, durSec, t0, { vol: tr.vol, pan: tr.pan, hpHz: tr.highpassHz, cutoff: tr.cutoff, release: tr.release, auto });
      return;
    }
    if (sk === 'sub_anchor') {
      triggerSubAnchor(offEngine, midi, vel, durSec, t0, { vol: tr.vol, release: tr.release });
      return;
    }
    if (sk === 'dnb_riser') {
      if (midi <= 34) triggerSubImpact(offEngine, t0, { vol: tr.vol, dur: Math.max(0.8, durSec) });
      else triggerDnBRiser(offEngine, Math.max(0.8, durSec), t0, { vol: tr.vol, midi, hpHz: tr.highpassHz });
      return;
    }
    if (sk === 'scifi_kick') {
      // Crisp sub-punch kick
      const sub = ac.createOscillator(); sub.type = 'sine';
      sub.frequency.setValueAtTime(162, t0);
      sub.frequency.exponentialRampToValueAtTime(52, t0 + 0.034);
      sub.frequency.exponentialRampToValueAtTime(42, t0 + 0.22);
      const click = ac.createOscillator(); click.type = 'triangle';
      click.frequency.setValueAtTime(1250, t0);
      click.frequency.exponentialRampToValueAtTime(140, t0 + 0.015);
      const cg = ac.createGain();
      cg.gain.setValueAtTime(0.22 * vNorm, t0);
      cg.gain.exponentialRampToValueAtTime(0.001, t0 + 0.018);
      const env = ac.createGain();
      env.gain.setValueAtTime(0.0001, t0);
      env.gain.linearRampToValueAtTime(Math.min(0.56, (tr.vol ?? 0.94) * vNorm * 0.52), t0 + 0.003);
      env.gain.exponentialRampToValueAtTime(0.0001, t0 + 0.28);
      sub.connect(env); click.connect(cg); cg.connect(env);
      env.connect(offEngine.directDryBus);
      sub.start(t0); sub.stop(t0 + 0.30);
      click.start(t0); click.stop(t0 + 0.04);
      return;
    }

    // Clean warm harmonic pad / string / violin / vocal offline synthesizer
    const freq = midiToFreq(midi);
    const vol = clamp((auto.vol ?? tr.vol ?? 0.72) * Math.pow(vNorm, 1.35), 0.01, 0.9);
    const isVocal = sk === 'vocal_autotune' || sk === 'vocal_vocoder';
    const o1 = ac.createOscillator(); o1.type = isVocal ? 'sawtooth' : 'triangle'; o1.frequency.value = freq;
    const o2 = ac.createOscillator(); o2.type = 'sawtooth'; o2.frequency.value = freq; o2.detune.value = 9;
    const g2 = ac.createGain(); g2.gain.value = 0.45;
    const filt = ac.createBiquadFilter();
    filt.type = 'lowpass';
    filt.frequency.value = clamp(auto.cutoff ?? tr.cutoff ?? (isVocal ? 4600 : 3200), 300, 14000);
    filt.Q.value = isVocal ? 1.8 : 1.1;

    const hp = ac.createBiquadFilter();
    hp.type = 'highpass';
    hp.frequency.value = Math.max(24, auto.hpHz ?? tr.highpassHz ?? 180);

    const env = ac.createGain();
    const atk = tr.sustain ? 0.06 : 0.008;
    const rel = clamp(tr.release ?? 0.55, 0.06, 1.8);
    const peak = Math.min(0.28, vol * 0.24);
    env.gain.setValueAtTime(0.0001, t0);
    env.gain.linearRampToValueAtTime(peak, t0 + atk);
    env.gain.setValueAtTime(peak * 0.85, t0 + Math.max(atk + 0.02, durSec));
    env.gain.exponentialRampToValueAtTime(0.0001, t0 + Math.max(atk + 0.02, durSec) + rel);

    const panner = ac.createStereoPanner();
    panner.pan.value = clamp(tr.pan ?? 0, -0.95, 0.95);

    o1.connect(filt); o2.connect(g2); g2.connect(filt);
    filt.connect(hp); hp.connect(env); env.connect(panner);
    panner.connect(getStageDest(offEngine, tr.sidechainDepth ?? 0));

    const stopAt = t0 + Math.max(0.08, durSec) + rel + 0.05;
    o1.start(t0); o1.stop(stopAt);
    o2.start(t0); o2.stop(stopAt);
  }

  async function exportCompositionToWav(comp, opts = {}) {
    if (!comp || !Array.isArray(comp.tracks)) throw new Error('Valid composition object required');
    const OAC = global.OfflineAudioContext || global.webkitOfflineAudioContext;
    if (!OAC) throw new Error('OfflineAudioContext is not available in this environment');

    const sr = opts.sampleRate || 48000;
    const bpm = clamp(comp.bpm || 174, 30, 320);
    const bars = clamp(comp.bars || 16, 1, 128);
    const secPerBeat = 60 / bpm;
    const tailSec = opts.tailSec ?? 2.0;
    const totalSec = bars * 4 * secPerBeat + tailSec;
    const totalFrames = Math.ceil(totalSec * sr);

    const ac = new OAC(2, totalFrames, sr);

    // Build studio-clean offline summing & mastering bus
    const stageIn = ac.createGain(); stageIn.gain.value = 0.44;
    const sidechainBus = ac.createGain(); sidechainBus.gain.value = 1.0;
    const sidechainDryBus = ac.createGain(); sidechainDryBus.gain.value = 0.72;
    const directDryBus = ac.createGain(); directDryBus.gain.value = 0.68;
    const preMaster = ac.createGain(); preMaster.gain.value = 1.0;

    // Mono-sub alignment below 110 Hz
    const monoSub = createMonoSubSplitter(ac, 110);

    // Mastering glue + 4x soft tape + -1.4 dBFS brickwall limiter
    const glue = ac.createDynamicsCompressor();
    glue.threshold.value = -11.0; glue.knee.value = 12; glue.ratio.value = 2.5;
    glue.attack.value = 0.012; glue.release.value = 0.14;

    const tape = ac.createWaveShaper();
    tape.curve = makeSoftClipCurve(comp.spatial?.tapeDrive ?? 0.08);
    tape.oversample = '4x';

    const limiter = ac.createDynamicsCompressor();
    limiter.threshold.value = -1.4; limiter.knee.value = 2.0; limiter.ratio.value = 20;
    limiter.attack.value = 0.001; limiter.release.value = 0.08;

    const masterGain = ac.createGain();
    masterGain.gain.value = clamp(comp.spatial?.masterVol ?? 0.90, 0.1, 1.0);

    sidechainBus.connect(stageIn);
    stageIn.connect(preMaster);
    sidechainDryBus.connect(preMaster);
    directDryBus.connect(preMaster);
    preMaster.connect(monoSub.input);
    monoSub.output.connect(glue);
    glue.connect(tape);
    tape.connect(limiter);
    limiter.connect(masterGain);
    masterGain.connect(ac.destination);

    const offEngine = { ac, stageIn, sidechainBus, sidechainDryBus, directDryBus, masterGain, limiter };

    // Schedule sidechain pumping from any sidechainTrigger tracks (or ghost triggers for stem export)
    const scDepth = opts.sidechainDepth ?? 0.80;
    const scRelSec = (opts.sidechainReleaseMs ?? 135) * 0.001;
    const scTracks = (opts.sidechainSourceTracks || comp.tracks).filter((t) => t.sidechainTrigger && !t.mute);
    for (const tr of scTracks) {
      for (const n of (tr.notes || [])) {
        const t0 = Math.max(0, n.b * secPerBeat);
        if (t0 >= totalSec) continue;
        [
          { g: sidechainBus.gain, base: 1.0 },
          { g: sidechainDryBus.gain, base: 0.72 },
        ].forEach(({ g, base }) => {
          g.setValueAtTime(base, t0);
          g.linearRampToValueAtTime(Math.max(0.04, base * (1 - scDepth)), t0 + 0.004);
          g.exponentialRampToValueAtTime(base, Math.min(totalSec, t0 + 0.005 + scRelSec));
        });
      }
    }

    // Pre-fetch audio_sample tracks if fetch is available in browser
    const sampleBufs = new Map();
    if (typeof fetch === 'function') {
      const sampleTracks = comp.tracks.filter((t) => t.type === 'audio_sample' && t.sampleUrl && !t.mute);
      await Promise.all(sampleTracks.map(async (t) => {
        try {
          const resp = await fetch(t.sampleUrl);
          if (resp.ok) {
            const dec = await ac.decodeAudioData(await resp.arrayBuffer());
            sampleBufs.set(t.sampleUrl, dec);
          }
        } catch (_) {}
      }));
    }

    // Schedule all unmuted tracks (respecting solo if any)
    const anySolo = comp.tracks.some((t) => t.solo);
    for (const tr of comp.tracks) {
      if (tr.mute || (anySolo && !tr.solo)) continue;

      if (tr.type === 'audio_sample' && tr.sampleUrl && sampleBufs.has(tr.sampleUrl)) {
        const buf = sampleBufs.get(tr.sampleUrl);
        const src = ac.createBufferSource();
        src.buffer = buf;
        const hp = ac.createBiquadFilter();
        hp.type = 'highpass';
        hp.frequency.value = Math.max(24, tr.highpassHz || 220);
        const g = ac.createGain();
        g.gain.value = clamp(tr.vol ?? 0.85, 0, 1.0);
        const p = ac.createStereoPanner();
        p.pan.value = clamp(tr.pan ?? 0, -0.95, 0.95);
        src.connect(hp); hp.connect(g); g.connect(p);
        p.connect(getStageDest(offEngine, tr.sidechainDepth ?? 0));
        const startT = Math.max(0, (tr.sampleStartBeat || 0) * secPerBeat);
        if (startT < totalSec) src.start(startT);
        continue;
      }

      for (const note of (tr.notes || [])) {
        const t0 = Math.max(0, note.b * secPerBeat);
        if (t0 >= totalSec - 0.05) continue;
        const durSec = Math.max(0.04, (note.d || 0.25) * secPerBeat);
        const auto = _evalTrackAutoAt(tr, note.b);
        _triggerOfflineGenericVoice(offEngine, tr, note.n, note.vel ?? note.v ?? 100, durSec, t0, auto);
      }
    }

    const rendered = await ac.startRendering();
    const wavArrayBuffer = encodeWav16Stereo(rendered);
    const blob = typeof Blob !== 'undefined' ? new Blob([wavArrayBuffer], { type: 'audio/wav' }) : null;
    const baseName = (opts.filename || (comp.name || comp.id || 'aether-master').toLowerCase().replace(/[^a-z0-9_-]+/g, '-').replace(/^-+|-+$/g, '') + '.wav');
    const filename = baseName.endsWith('.wav') ? baseName : baseName + '.wav';

    if (opts.download !== false && blob && typeof document !== 'undefined' && typeof URL !== 'undefined') {
      const a = document.createElement('a');
      const url = URL.createObjectURL(blob);
      a.href = url;
      a.download = filename;
      document.body && document.body.appendChild(a);
      a.click();
      if (a.parentNode) a.parentNode.removeChild(a);
      setTimeout(() => { try { URL.revokeObjectURL(url); } catch (_) {} }, 5000);
    }

    return { filename, sampleRate: sr, durationSec: rendered.duration, channels: 2, buffer: rendered, wavArrayBuffer, blob };
  }

  async function exportTrackStemWav(comp, trackUid, opts = {}) {
    if (!comp || !Array.isArray(comp.tracks)) throw new Error('Valid composition object required');
    const target = comp.tracks.find((t) => t.uid === trackUid);
    if (!target) throw new Error(`Track not found: ${trackUid}`);

    const soloComp = {
      ...comp,
      tracks: [{ ...target, mute: false, solo: false }],
    };
    const safeComp = (comp.id || comp.name || 'aether').toLowerCase().replace(/[^a-z0-9_-]+/g, '-');
    const safeTrack = (target.uid || target.name || 'stem').toLowerCase().replace(/[^a-z0-9_-]+/g, '-');
    return exportCompositionToWav(soloComp, {
      ...opts,
      filename: opts.filename || `${safeComp}-${safeTrack}-stem.wav`,
      sidechainSourceTracks: opts.preserveSidechain !== false ? comp.tracks : [],
    });
  }

  // ---------------- FEATURE 37: BPM TAP-TEMPO & HALF-TIME / DOUBLE-TIME CONVERTER ----------------
  class TapTempo {
    constructor(opts = {}) {
      this.maxTaps = clamp(opts.maxTaps ?? 8, 2, 16);
      this.timeoutMs = clamp(opts.timeoutMs ?? 2500, 600, 8000);
      this.minBpm = opts.minBpm ?? 40;
      this.maxBpm = opts.maxBpm ?? 260;
      this.taps = [];
      this.bpm = opts.initialBpm ?? 174;
    }

    reset() {
      this.taps = [];
      return this.bpm;
    }

    tap(nowMs = null) {
      const t = nowMs != null ? +nowMs : (typeof performance !== 'undefined' ? performance.now() : Date.now());
      if (this.taps.length > 0 && (t - this.taps[this.taps.length - 1]) > this.timeoutMs) {
        this.taps = [];
      }
      this.taps.push(t);
      if (this.taps.length > this.maxTaps) this.taps.shift();

      if (this.taps.length >= 2) {
        const intervals = [];
        for (let i = 1; i < this.taps.length; i++) {
          const dt = this.taps[i] - this.taps[i - 1];
          if (dt > 50) intervals.push(dt);
        }
        if (intervals.length > 0) {
          // Trimmed mean when >= 4 intervals to resist accidental double-taps
          const sorted = intervals.slice().sort((a, b) => a - b);
          const slice = sorted.length >= 4 ? sorted.slice(1, sorted.length - 1) : sorted;
          const avgMs = slice.reduce((s, x) => s + x, 0) / slice.length;
          const rawBpm = 60000 / avgMs;
          this.bpm = Math.round(clamp(rawBpm, this.minBpm, this.maxBpm) * 10) / 10;
        }
      }

      const confidence = Math.min(1, Math.max(0, (this.taps.length - 1) / 4));
      return {
        bpm: this.bpm,
        taps: this.taps.length,
        confidence,
        halfTime: Math.round((this.bpm * 0.5) * 10) / 10,
        doubleTime: Math.round((this.bpm * 2.0) * 10) / 10,
      };
    }

    getBpm() {
      return this.bpm;
    }
  }

  function scaleCompositionTempo(comp, factor = 0.5, opts = {}) {
    if (!comp || typeof comp !== 'object') throw new Error('Composition object required');
    const f = clamp(Number(factor) || 1, 0.25, 4.0);
    const scaleGrid = opts.mode !== 'tempo_only' && opts.scaleGrid !== false;
    const round4 = (x) => Math.round(x * 10000) / 10000;

    const newBpm = Math.round(clamp((comp.bpm || 174) * f, 20, 400) * 100) / 100;
    const newBars = scaleGrid ? Math.max(1, Math.round((comp.bars || 16) * f)) : (comp.bars || 16);

    const newTracks = (comp.tracks || []).map((tr) => {
      const next = { ...tr };
      if (Array.isArray(tr.notes)) {
        next.notes = tr.notes.map((n) => (
          scaleGrid
            ? { ...n, b: round4(n.b * f), d: Math.max(0.03, round4((n.d || 0.25) * f)) }
            : { ...n }
        ));
      }
      if (Array.isArray(tr.automation)) {
        next.automation = tr.automation.map((lane) => ({
          ...lane,
          points: Array.isArray(lane.points)
            ? lane.points.map((pt) => (scaleGrid ? { ...pt, b: round4(pt.b * f) } : { ...pt }))
            : [],
        }));
      }
      if (scaleGrid && tr.sampleStartBeat != null) {
        next.sampleStartBeat = round4(tr.sampleStartBeat * f);
      }
      return next;
    });

    return {
      ...comp,
      bpm: newBpm,
      bars: newBars,
      tracks: newTracks,
    };
  }

  // ---------------- FEATURE 38: AUDIO METRONOME & 1-BAR COUNT-IN ENGINE ----------------
  class MetronomeEngine {
    constructor(engine, opts = {}) {
      this.engine = engine;
      this.bpm = clamp(opts.bpm ?? 174, 30, 320);
      this.beatsPerBar = clamp(opts.beatsPerBar ?? 4, 1, 12);
      this.subdivision = clamp(opts.subdivision ?? 1, 1, 4);
      this.volume = clamp(opts.volume ?? 0.55, 0, 1.0);
      this.running = false;
      this._timer = null;
      this._nextStepTime = 0;
      this._stepIdx = 0;
      this._onTick = opts.onTick || null;
    }

    setBpm(bpm) { this.bpm = clamp(+bpm || 174, 30, 320); }
    setVolume(v) { this.volume = clamp(+v, 0, 1.0); }
    setBeatsPerBar(b) { this.beatsPerBar = clamp(Math.round(b) || 4, 1, 12); }
    setSubdivision(s) { this.subdivision = clamp(Math.round(s) || 1, 1, 4); }
    isRunning() { return this.running; }

    _scheduleClick(when, accentLevel) {
      const ac = this.engine && this.engine.ac;
      if (!ac) return;
      const osc = ac.createOscillator();
      osc.type = accentLevel === 2 ? 'triangle' : 'sine';
      const freq = accentLevel === 2 ? 1560 : accentLevel === 1 ? 980 : 680;
      osc.frequency.setValueAtTime(freq, when);
      osc.frequency.exponentialRampToValueAtTime(freq * 0.72, when + 0.025);

      const env = ac.createGain();
      const lvl = this.volume * (accentLevel === 2 ? 0.42 : accentLevel === 1 ? 0.28 : 0.14);
      env.gain.setValueAtTime(0.0001, when);
      env.gain.linearRampToValueAtTime(Math.max(0.001, lvl), when + 0.0015);
      env.gain.exponentialRampToValueAtTime(0.0001, when + 0.032);

      osc.connect(env);
      env.connect(getDryDest(this.engine));
      osc.start(when);
      osc.stop(when + 0.04);
    }

    _scheduler() {
      const ac = this.engine && this.engine.ac;
      if (!ac || !this.running) return;
      const stepSec = (60 / this.bpm) / this.subdivision;
      const lookahead = 0.12;
      while (this._nextStepTime < ac.currentTime + lookahead) {
        const beatInBar = Math.floor(this._stepIdx / this.subdivision) % this.beatsPerBar;
        const isBeatBoundary = (this._stepIdx % this.subdivision) === 0;
        const accent = isBeatBoundary ? (beatInBar === 0 ? 2 : 1) : 0;
        this._scheduleClick(this._nextStepTime, accent);
        if (this._onTick && isBeatBoundary) {
          try { this._onTick({ beat: beatInBar + 1, bar: Math.floor(this._stepIdx / (this.beatsPerBar * this.subdivision)) + 1, time: this._nextStepTime }); } catch (_) {}
        }
        this._nextStepTime += stepSec;
        this._stepIdx++;
      }
    }

    async start() {
      if (this.engine && typeof this.engine.ensureReady === 'function') await this.engine.ensureReady();
      if (!this.engine || !this.engine.ac) return;
      if (this.running) return;
      this.running = true;
      this._stepIdx = 0;
      this._nextStepTime = this.engine.ac.currentTime + 0.02;
      this._scheduler();
      this._timer = setInterval(() => this._scheduler(), 25);
    }

    stop() {
      this.running = false;
      if (this._timer != null) { clearInterval(this._timer); this._timer = null; }
    }

    async countIn(bars = 1, onComplete = null) {
      if (this.engine && typeof this.engine.ensureReady === 'function') await this.engine.ensureReady();
      if (!this.engine || !this.engine.ac) {
        if (onComplete) onComplete();
        return;
      }
      const ac = this.engine.ac;
      const numBars = clamp(Math.round(bars) || 1, 1, 4);
      const totalBeats = numBars * this.beatsPerBar;
      const secPerBeat = 60 / this.bpm;
      const tStart = ac.currentTime + 0.02;
      for (let i = 0; i < totalBeats; i++) {
        this._scheduleClick(tStart + i * secPerBeat, (i % this.beatsPerBar) === 0 ? 2 : 1);
      }
      const totalMs = Math.ceil(totalBeats * secPerBeat * 1000);
      await new Promise((resolve) => setTimeout(resolve, totalMs));
      if (typeof onComplete === 'function') onComplete();
    }
  }

  // ---------------- FEATURE 39: REFERENCE TRACK A/B LOUDNESS-MATCHED COMPARATOR ----------------
  class ReferenceABPlayer {
    constructor(engine, opts = {}) {
      this.engine = engine;
      this.targetRmsDb = opts.targetRmsDb ?? -12.0;
      this.buffer = null;
      this.name = '';
      this.refRmsDb = -12.0;
      this.matchGainDb = 0.0;
      this.mode = 'A'; // 'A' = DAW Mix, 'B' = Reference Track
      this.playing = false;
      this._src = null;
      this._refGain = null;
      this._startCtxTime = 0;
      this._offsetSec = 0;
      this._savedMasterVol = null;
    }

    _measureRmsDb(audioBuf) {
      const ch0 = audioBuf.getChannelData(0);
      const ch1 = audioBuf.numberOfChannels > 1 ? audioBuf.getChannelData(1) : ch0;
      const step = Math.max(1, Math.floor(ch0.length / 65536));
      let sq = 0, cnt = 0;
      for (let i = 0; i < ch0.length; i += step) {
        sq += 0.5 * (ch0[i] * ch0[i] + ch1[i] * ch1[i]);
        cnt++;
      }
      return Math.round(gainToDb(Math.sqrt(sq / Math.max(1, cnt)), -60) * 10) / 10;
    }

    async loadArrayBuffer(arrayBuf, name = 'Reference Track') {
      if (this.engine && typeof this.engine.ensureReady === 'function') await this.engine.ensureReady();
      if (!this.engine || !this.engine.ac) throw new Error('AudioContext not ready');
      this.stop();
      this.buffer = await this.engine.ac.decodeAudioData(arrayBuf.slice(0));
      this.name = name;
      this.refRmsDb = this._measureRmsDb(this.buffer);
      // Compute loudness-matching trim clamped within +/-18 dB for safety
      this.matchGainDb = Math.round(clamp(this.targetRmsDb - this.refRmsDb, -18, 12) * 10) / 10;
      return { name: this.name, duration: this.buffer.duration, refRmsDb: this.refRmsDb, matchGainDb: this.matchGainDb };
    }

    async loadFile(file) {
      if (!file || typeof file.arrayBuffer !== 'function') throw new Error('Invalid File');
      return this.loadArrayBuffer(await file.arrayBuffer(), file.name || 'Reference File');
    }

    async loadUrl(url, name = null) {
      const resp = await fetch(url);
      if (!resp.ok) throw new Error(`Failed to fetch reference track: ${resp.status}`);
      return this.loadArrayBuffer(await resp.arrayBuffer(), name || url.split('/').pop());
    }

    setMatchGainDb(db) {
      this.matchGainDb = clamp(+db || 0, -24, 18);
      if (this._refGain && this.mode === 'B' && this.engine?.ac) {
        this._refGain.gain.setTargetAtTime(dbToGain(this.matchGainDb), this.engine.ac.currentTime, 0.015);
      }
    }

    play(offsetSec = 0) {
      if (!this.buffer || !this.engine || !this.engine.ac) return false;
      const ac = this.engine.ac;
      this.stop();
      this._src = ac.createBufferSource();
      this._src.buffer = this.buffer;
      this._src.loop = true;
      this._refGain = ac.createGain();
      this._refGain.gain.value = this.mode === 'B' ? dbToGain(this.matchGainDb) : 0.0;
      this._src.connect(this._refGain);
      this._refGain.connect(ac.destination);
      const off = ((offsetSec % this.buffer.duration) + this.buffer.duration) % this.buffer.duration;
      this._src.start(ac.currentTime + 0.005, off);
      this._startCtxTime = ac.currentTime + 0.005;
      this._offsetSec = off;
      this.playing = true;
      return true;
    }

    stop() {
      if (this._src) { try { this._src.stop(); this._src.disconnect(); } catch (_) {} this._src = null; }
      if (this._refGain) { try { this._refGain.disconnect(); } catch (_) {} this._refGain = null; }
      this.playing = false;
      if (this.mode === 'B') this.switchTo('A');
    }

    switchTo(targetMode = 'A') {
      const next = String(targetMode).toUpperCase() === 'B' ? 'B' : 'A';
      if (next === 'B' && !this.buffer) return 'A';
      this.mode = next;
      const ac = this.engine && this.engine.ac;
      if (!ac) return this.mode;
      const now = ac.currentTime;
      const fade = 0.015; // Click-free 15ms crossfade

      if (next === 'B') {
        if (!this.playing) this.play(this._offsetSec);
        if (this.engine.masterGain) {
          if (this._savedMasterVol == null) this._savedMasterVol = this.engine.spatial?.masterVol ?? this.engine.masterGain.gain.value ?? 0.9;
          this.engine.masterGain.gain.setTargetAtTime(0.0, now, fade);
        }
        if (this._refGain) this._refGain.gain.setTargetAtTime(dbToGain(this.matchGainDb), now, fade);
      } else {
        if (this._refGain) this._refGain.gain.setTargetAtTime(0.0, now, fade);
        if (this.engine.masterGain) {
          const restore = this._savedMasterVol ?? this.engine.spatial?.masterVol ?? 0.9;
          this.engine.masterGain.gain.setTargetAtTime(restore, now, fade);
          this._savedMasterVol = null;
        }
      }
      return this.mode;
    }

    toggle() {
      return this.switchTo(this.mode === 'A' ? 'B' : 'A');
    }

    getState() {
      return {
        mode: this.mode,
        loaded: !!this.buffer,
        name: this.name,
        playing: this.playing,
        refRmsDb: this.refRmsDb,
        matchGainDb: this.matchGainDb,
        duration: this.buffer ? this.buffer.duration : 0,
      };
    }
  }

  // ---------------- FEATURE 40: STUDIO MONITOR CONTROLLER ----------------
  class MonitorController {
    constructor(engine) {
      this.engine = engine;
      this.state = {
        mono: false,
        dim: false,
        mute: false,
        bandSolo: 'full', // 'full' | 'sub' | 'mids' | 'highs'
        masteringBypass: false,
      };
      this._installed = false;
      this._nodes = null;
    }

    _ensureInstalled() {
      if (this._installed) return true;
      const eng = this.engine;
      if (!eng || !eng.ac || !eng.masterGain || !eng.analyser) return false;
      const ac = eng.ac;

      // Insert monitor matrix cleanly between masterGain -> [MonitorController] -> analyser -> destination
      const input = ac.createGain();
      const output = ac.createGain();

      // Stereo vs Mono-Sum (-6 dB L+R) switch
      const stereoGain = ac.createGain(); stereoGain.gain.value = 1.0;
      const monoSplit = ac.createChannelSplitter(2);
      const monoSum = ac.createGain(); monoSum.gain.value = 0.5;
      const monoMerge = ac.createChannelMerger(2);
      const monoGain = ac.createGain(); monoGain.gain.value = 0.0;
      const postMono = ac.createGain();

      input.connect(stereoGain); stereoGain.connect(postMono);
      input.connect(monoSplit);
      monoSplit.connect(monoSum, 0); monoSplit.connect(monoSum, 1);
      monoSum.connect(monoMerge, 0, 0); monoSum.connect(monoMerge, 0, 1);
      monoMerge.connect(monoGain); monoGain.connect(postMono);

      // 4-way Band Solo Matrix: Full / Sub (<120 Hz) / Mids (250-3k Hz) / Highs (>3k Hz)
      const fullG = ac.createGain(); fullG.gain.value = 1.0;

      const subLp1 = ac.createBiquadFilter(); subLp1.type = 'lowpass'; subLp1.frequency.value = 120; subLp1.Q.value = 0.7071;
      const subLp2 = ac.createBiquadFilter(); subLp2.type = 'lowpass'; subLp2.frequency.value = 120; subLp2.Q.value = 0.7071;
      const subG = ac.createGain(); subG.gain.value = 0.0;

      const midHp = ac.createBiquadFilter(); midHp.type = 'highpass'; midHp.frequency.value = 250; midHp.Q.value = 0.7071;
      const midLp = ac.createBiquadFilter(); midLp.type = 'lowpass'; midLp.frequency.value = 3000; midLp.Q.value = 0.7071;
      const midG = ac.createGain(); midG.gain.value = 0.0;

      const hiHp1 = ac.createBiquadFilter(); hiHp1.type = 'highpass'; hiHp1.frequency.value = 3000; hiHp1.Q.value = 0.7071;
      const hiHp2 = ac.createBiquadFilter(); hiHp2.type = 'highpass'; hiHp2.frequency.value = 3000; hiHp2.Q.value = 0.7071;
      const hiG = ac.createGain(); hiG.gain.value = 0.0;

      const dimGain = ac.createGain(); dimGain.gain.value = 1.0;

      postMono.connect(fullG); fullG.connect(dimGain);
      postMono.connect(subLp1); subLp1.connect(subLp2); subLp2.connect(subG); subG.connect(dimGain);
      postMono.connect(midHp); midHp.connect(midLp); midLp.connect(midG); midG.connect(dimGain);
      postMono.connect(hiHp1); hiHp1.connect(hiHp2); hiHp2.connect(hiG); hiG.connect(dimGain);
      dimGain.connect(output);

      // Re-patch masterGain -> input ... output -> analyser cleanly
      try { eng.masterGain.disconnect(eng.analyser); } catch (_) {}
      eng.masterGain.connect(input);
      output.connect(eng.analyser);

      this._nodes = {
        input, output, stereoGain, monoSplit, monoSum, monoMerge, monoGain, postMono,
        fullG, subLp1, subLp2, subG, midHp, midLp, midG, hiHp1, hiHp2, hiG, dimGain,
      };
      this._installed = true;
      return true;
    }

    _apply() {
      if (!this._ensureInstalled()) return;
      const ac = this.engine.ac;
      const now = ac.currentTime;
      const n = this._nodes;
      const s = this.state;

      // Mono-Sum Check
      n.stereoGain.gain.setTargetAtTime(s.mono ? 0.0 : 1.0, now, 0.01);
      n.monoGain.gain.setTargetAtTime(s.mono ? 1.0 : 0.0, now, 0.01);

      // Band Solo
      n.fullG.gain.setTargetAtTime(s.bandSolo === 'full' ? 1.0 : 0.0, now, 0.01);
      n.subG.gain.setTargetAtTime(s.bandSolo === 'sub' ? 1.0 : 0.0, now, 0.01);
      n.midG.gain.setTargetAtTime(s.bandSolo === 'mids' ? 1.0 : 0.0, now, 0.01);
      n.hiG.gain.setTargetAtTime(s.bandSolo === 'highs' ? 1.0 : 0.0, now, 0.01);

      // -12 dB Dim & Mute
      const lvl = s.mute ? 0.0 : (s.dim ? dbToGain(-12) : 1.0);
      n.dimGain.gain.setTargetAtTime(lvl, now, 0.01);
    }

    setMono(enabled) {
      this.state.mono = !!enabled;
      this._apply();
      return this.getState();
    }

    setDim(enabled) {
      this.state.dim = !!enabled;
      this._apply();
      return this.getState();
    }

    setMute(enabled) {
      this.state.mute = !!enabled;
      this._apply();
      return this.getState();
    }

    setBandSolo(mode = 'full') {
      const valid = ['full', 'sub', 'mids', 'highs'];
      this.state.bandSolo = valid.includes(mode) ? mode : 'full';
      this._apply();
      return this.getState();
    }

    setMasteringBypass(bypass) {
      const eng = this.engine;
      const next = !!bypass;
      if (this.state.masteringBypass === next) return this.getState();
      this.state.masteringBypass = next;
      if (!eng || !eng.ac || !eng.postFxBus || !eng.masterGain || !eng.limiter) return this.getState();

      // Safely bypass glueComp -> tapeShaper -> limiter by routing postFxBus straight to masterGain (with -2 dB safety trim)
      if (next) {
        this._bypassTrim = eng.ac.createGain();
        this._bypassTrim.gain.value = 0.80;
        try { eng.limiter.disconnect(eng.masterGain); } catch (_) {}
        eng.postFxBus.connect(this._bypassTrim);
        this._bypassTrim.connect(eng.masterGain);
      } else {
        if (this._bypassTrim) {
          try { eng.postFxBus.disconnect(this._bypassTrim); } catch (_) {}
          try { this._bypassTrim.disconnect(); } catch (_) {}
          this._bypassTrim = null;
        }
        try { eng.limiter.connect(eng.masterGain); } catch (_) {}
      }
      return this.getState();
    }

    reset() {
      this.state.mono = false;
      this.state.dim = false;
      this.state.mute = false;
      this.state.bandSolo = 'full';
      this.setMasteringBypass(false);
      this._apply();
      return this.getState();
    }

    getState() {
      return { ...this.state };
    }

    destroy() {
      this.setMasteringBypass(false);
      if (this._installed && this.engine && this.engine.masterGain && this.engine.analyser && this._nodes) {
        try { this.engine.masterGain.disconnect(this._nodes.input); } catch (_) {}
        try { this._nodes.output.disconnect(this.engine.analyser); } catch (_) {}
        try { this.engine.masterGain.connect(this.engine.analyser); } catch (_) {}
        Object.values(this._nodes).forEach((nd) => { try { nd.disconnect(); } catch (_) {} });
      }
      this._installed = false;
      this._nodes = null;
    }
  }

  // ---------------- FEATURE REGISTRY (FEATURES 21–40) ----------------
  const FEATURES = [
    { id: 21, name: 'Dark Sci-Fi DnB 174 BPM Master Track',                 category: 'Dark DnB & DSP', ready: true },
    { id: 22, name: 'Consistent Two-Step DnB Breakbeat Generator',          category: 'Dark DnB & DSP', ready: true },
    { id: 23, name: 'Synthesized Studio DnB Punchy Snare Engine',           category: 'Dark DnB & DSP', ready: true },
    { id: 24, name: 'Synthesized Rolling DnB Hi-Hat & Ghost-Hat Engine',    category: 'Dark DnB & DSP', ready: true },
    { id: 25, name: 'Synthesized Sub-Drop / Impact & Reversed Riser Engine',category: 'Dark DnB & DSP', ready: true },
    { id: 26, name: 'Dark Neuro Reese Bass v2 Voice',                       category: 'Dark DnB & DSP', ready: true },
    { id: 27, name: 'Dark Foghorn / Jump-Up Sci-Fi Bass Voice',             category: 'Dark DnB & DSP', ready: true },
    { id: 28, name: 'Sub-Bass Phase Alignment & Mono-Below-110Hz Crossover',category: 'Dark DnB & DSP', ready: true },
    { id: 29, name: 'Swing / Micro-Groove Humanizer Engine',                category: 'Dark DnB & DSP', ready: true },
    { id: 30, name: 'One-Click Drum Fill & Breakbeat Chopper',              category: 'Dark DnB & DSP', ready: true },
    { id: 31, name: 'Dynamic Dark Neuro Bassline Generator',                category: 'Dark DnB & DSP', ready: true },
    { id: 32, name: 'Real-Time Multi-Band FFT Spectrum Analyzer',           category: 'Dark DnB & DSP', ready: true },
    { id: 33, name: 'Real-Time Stereo Phase Correlation & Goniometer Scope',category: 'Dark DnB & DSP', ready: true },
    { id: 34, name: 'Real-Time LUFS Short-Term & Integrated Loudness Meter',category: 'Dark DnB & DSP', ready: true },
    { id: 35, name: 'Offline WAV Master Renderer & Downloader',             category: 'Dark DnB & DSP', ready: true },
    { id: 36, name: 'Per-Track Stem WAV Renderer',                          category: 'Dark DnB & DSP', ready: true },
    { id: 37, name: 'BPM Tap-Tempo & Half-Time / Double-Time Converter',    category: 'Dark DnB & DSP', ready: true },
    { id: 38, name: 'Audio Metronome & 1-Bar Count-In Engine',              category: 'Dark DnB & DSP', ready: true },
    { id: 39, name: 'Reference Track A/B Loudness-Matched Comparator',      category: 'Dark DnB & DSP', ready: true },
    { id: 40, name: 'Studio Monitor Controller (Mono/Dim/Band-Solo/Bypass)',category: 'Dark DnB & DSP', ready: true },
  ];

  // ---------------- DNB INSTRUMENT CATALOG ENTRIES ----------------
  const DNB_INSTRUMENTS = [
    { id: 'synth_dnb_snare',      name: 'DnB Punchy Neuro Snare',          icon: '🥁', type: 'synth', synthKind: 'dnb_snare',      col: '#fb7185', pan: 0.00, vol: 0.90, sustain: false, release: 0.20, sx: 0.50, sy: 0.90, highpassHz: 110,  sidechainDepth: 0.0 },
    { id: 'synth_dnb_hat',        name: 'Rolling 16th DnB Hi-Hats',        icon: '⚡', type: 'synth', synthKind: 'dnb_hat',        col: '#38bdf8', pan: 0.10, vol: 0.62, sustain: false, release: 0.12, sx: 0.56, sy: 0.84, highpassHz: 4200, sidechainDepth: 0.20 },
    { id: 'synth_neuro_reese_v2', name: 'Dark Neuro Reese Bass v2',        icon: '☢️', type: 'synth', synthKind: 'neuro_reese_v2', col: '#10b981', pan: 0.00, vol: 0.88, sustain: true,  release: 0.18, sx: 0.50, sy: 0.90, highpassHz: 30,   sidechainDepth: 0.86, cutoff: 760, drive: 0.45, wobble: 0.42 },
    { id: 'synth_foghorn',        name: 'Dark Sci-Fi Foghorn Bass',        icon: '📯', type: 'synth', synthKind: 'foghorn_bass',   col: '#14b8a6', pan: 0.12, vol: 0.74, sustain: false, release: 0.22, sx: 0.58, sy: 0.78, highpassHz: 120,  sidechainDepth: 0.72, cutoff: 1050 },
    { id: 'synth_sub_anchor',     name: 'Sub-Bass Mono Anchor',            icon: '🔊', type: 'synth', synthKind: 'sub_anchor',     col: '#059669', pan: 0.00, vol: 0.84, sustain: true,  release: 0.14, sx: 0.50, sy: 0.94, highpassHz: 26,   sidechainDepth: 0.88 },
    { id: 'synth_dnb_riser',      name: 'Sci-Fi Riser & Sub-Impact FX',    icon: '🌀', type: 'synth', synthKind: 'dnb_riser',      col: '#06b6d4', pan: 0.00, vol: 0.68, sustain: false, release: 0.35, sx: 0.50, sy: 0.52, highpassHz: 180,  sidechainDepth: 0.35 },
  ];

  // ---------------- PUBLIC API OBJECT ----------------
  const AetherDnB = {
    VERSION: '2.0.0',
    FEATURES,
    DNB_INSTRUMENTS,
    GROOVE_PROFILES,
    // 21–31: Composition, Pattern, Synth & Groove DSP
    buildDarkSciFiDnBScore,
    generateDnBPattern,
    triggerDnBSnare,
    triggerDnBHat,
    triggerDnBRiser,
    triggerSubImpact,
    triggerDarkNeuroReese,
    triggerFoghornBass,
    triggerSubAnchor,
    createMonoSubSplitter,
    applyDnBGroove,
    generateDrumFill,
    generateNeuroBassline,
    // 32–34: Metering & Analyzers
    createSpectrumAnalyzer,
    createStereoScope,
    createLufsMeter,
    // 35–36: Offline WAV & Stem Bounce
    encodeWav16Stereo,
    exportCompositionToWav,
    exportTrackStemWav,
    // 37–40: Studio Utilities & Monitor Control
    TapTempo,
    scaleCompositionTempo,
    MetronomeEngine,
    ReferenceABPlayer,
    MonitorController,
  };

  // ---------------- SAFE AUGMENTATION OF `window.AetherSuite` ----------------
  function augmentAetherSuite(suite) {
    if (!suite || typeof suite !== 'object') return;
    suite.AetherDnB = AetherDnB;
    suite.buildDarkSciFiDnBScore = buildDarkSciFiDnBScore;
    suite.generateDnBPattern = generateDnBPattern;
    suite.generateDrumFill = generateDrumFill;
    suite.generateNeuroBassline = generateNeuroBassline;
    suite.applyDnBGroove = applyDnBGroove;
    suite.scaleCompositionTempo = scaleCompositionTempo;
    suite.exportCompositionToWav = exportCompositionToWav;
    suite.exportTrackStemWav = exportTrackStemWav;
    suite.TapTempo = TapTempo;
    suite.MetronomeEngine = MetronomeEngine;
    suite.ReferenceABPlayer = ReferenceABPlayer;
    suite.MonitorController = MonitorController;

    // Register DnB instruments into INSTRUMENT_CATALOG idempotently
    if (Array.isArray(suite.INSTRUMENT_CATALOG)) {
      const existing = new Set(suite.INSTRUMENT_CATALOG.map((x) => x.id));
      for (const inst of DNB_INSTRUMENTS) {
        if (!existing.has(inst.id)) suite.INSTRUMENT_CATALOG.push({ ...inst });
      }
    }

    // Safely extend AetherConcertEngine._triggerSynthVoice to natively dispatch all DnB synthKinds!
    const Engine = suite.AetherConcertEngine;
    if (Engine && Engine.prototype && !Engine.prototype._aetherDnBPatched) {
      const origTriggerSynth = Engine.prototype._triggerSynthVoice;
      Engine.prototype._triggerSynthVoice = function (inst, midi, vol, panVal, durSec, t0, vNorm = 0.78, meta = {}) {
        const sk = inst && inst.synthKind;
        const vel127 = velTo127(vNorm);
        const commonOpts = {
          vol: (meta.auto && meta.auto.vol != null) ? meta.auto.vol : (inst.vol ?? vol),
          pan: panVal,
          hpHz: meta.hpHz ?? inst.highpassHz,
          scDepth: meta.scDepth ?? inst.sidechainDepth,
          cutoff: inst.cutoff,
          drive: inst.drive,
          wobble: inst.wobble,
          release: inst.release,
          auto: meta.auto || {},
          midi,
        };
        if (sk === 'dnb_snare')      return triggerDnBSnare(this, vel127, t0, commonOpts);
        if (sk === 'dnb_hat')        return triggerDnBHat(this, midi, vel127, durSec, t0, commonOpts);
        if (sk === 'neuro_reese_v2') return triggerDarkNeuroReese(this, midi, vel127, durSec, t0, commonOpts);
        if (sk === 'foghorn_bass')   return triggerFoghornBass(this, midi, vel127, durSec, t0, commonOpts);
        if (sk === 'sub_anchor')     return triggerSubAnchor(this, midi, vel127, durSec, t0, commonOpts);
        if (sk === 'sub_impact')     return triggerSubImpact(this, t0, { ...commonOpts, dur: durSec || 1.5 });
        if (sk === 'dnb_riser') {
          if (midi <= 34) return triggerSubImpact(this, t0, { ...commonOpts, dur: durSec || 1.5 });
          return triggerDnBRiser(this, durSec || 2.5, t0, commonOpts);
        }
        return origTriggerSynth.call(this, inst, midi, vol, panVal, durSec, t0, vNorm, meta);
      };
      Engine.prototype._aetherDnBPatched = true;
    }
  }

  AetherDnB.augmentAetherSuite = augmentAetherSuite;

  global.AetherDnB = AetherDnB;
  if (global.AetherSuite) augmentAetherSuite(global.AetherSuite);

  if (typeof module !== 'undefined' && module.exports) {
    module.exports = AetherDnB;
  }
})(typeof window !== 'undefined' ? window : globalThis);
