// 5 Original Multi-Section Orchestral Compositions for Aetherplant Hybrid Orchestra
// Real FluidR3_GM Violin, Viola, Cello, Contrabass, String Ensemble, Pizzicato, French Horn, Harp & Timpani
// blended with Rust/WASM Helmholtz Bowed-String Physical Modeling & 8-line Hadamard Concert Hall Reverb.

function addChord(events, inst, beat, dur, notes, vel, opts = {}) {
  notes.forEach((midi, i) => {
    events.push({
      inst, midi, beat: beat + i * (opts.strum || 0.02), dur,
      vel: vel * (0.92 + 0.08 * (i / Math.max(1, notes.length - 1))),
      gain: opts.gain ?? 0.24,
      expr: opts.expr ?? 0.78,
      ensembleMix: opts.ensembleMix,
      hybridSynthMix: opts.hybridSynthMix,
      pan: opts.pan,
    });
  });
}

function addMelody(events, inst, startBeat, notes, opts = {}) {
  let b = startBeat;
  for (const [midi, dur, vel = 0.85] of notes) {
    if (midi !== null) {
      events.push({
        inst, midi, beat: b, dur: dur * (opts.legato ?? 1.04),
        vel, gain: opts.gain ?? 0.42,
        expr: opts.expr ?? 0.84,
        vibrato: opts.vibrato,
        ensembleMix: opts.ensembleMix,
        hybridSynthMix: opts.hybridSynthMix,
        pan: opts.pan,
      });
    }
    b += dur;
  }
  return b;
}

export const ORCHESTRA_TRACKS = {
  shatteredCathedral: {
    id: 'shatteredCathedral',
    name: 'Shattered Cathedral — Real Grand Piano, Overdriven Cello & Violin (D minor)',
    genre: 'Dark Post-Classical / Distorted Orchestra',
    bpm: 64,
    key: 'D minor',
    reverbRt60: 9.8,
    reverbWet: 0.62,
    reverbDamp: 3600,
    reverbMod: 0.68,
    reverbTail: 6.5,
    delayWet: 0.34,
    delayFb: 0.46,
    delayDamp: 2400,
    busDrive: 0.36,
    busTone: 4800,
    exportFile: 'orchestra-00-shattered-cathedral-piano-strings.wav',
    buildEvents() {
      const ev = [];
      const prog = [
        { bass: 38, piano: [50, 57, 62, 65], cello: [50, 57], horn: 57 }, // Dm9
        { bass: 34, piano: [46, 53, 58, 62], cello: [46, 53], horn: 58 }, // Bbmaj7
        { bass: 31, piano: [43, 50, 55, 58], cello: [43, 50], horn: 55 }, // Gm9
        { bass: 33, piano: [45, 52, 55, 61], cello: [45, 52], horn: 57 }, // A7
      ];

      // Section 1 (0..16): Real Salamander Grand Piano drenched in 10s cathedral reverb + tape delay + warm tube grit
      prog.forEach((c, i) => {
        const b = i * 4;
        ev.push({ inst: 'piano', midi: c.bass, beat: b, dur: 4.0, vel: 0.78, gain: 0.52, drive: 0.22, pan: -0.22 });
        c.piano.forEach((m, k) => {
          ev.push({ inst: 'piano', midi: m, beat: b + k * 0.5, dur: 3.6, vel: 0.68 + k * 0.04, gain: 0.42, drive: 0.18, pan: -0.1 + k * 0.08 });
        });
        ev.push({ inst: 'cello', midi: c.cello[0], beat: b + 0.1, dur: 3.85, vel: 0.74, gain: 0.38, drive: 0.35 });
      });
      // Expressive piano top-line melody
      addMelody(ev, 'piano', 0, [
        [69, 1.5, 0.86], [70, 0.5, 0.80], [69, 1.0, 0.84], [65, 1.0, 0.78],
        [62, 2.0, 0.82], [65, 1.0, 0.78], [69, 1.0, 0.84],
        [70, 1.5, 0.86], [69, 0.5, 0.80], [67, 1.0, 0.78], [65, 1.0, 0.76],
        [64, 3.0, 0.82], [61, 1.0, 0.74],
      ], { gain: 0.54, drive: 0.22, pan: 0.14 });

      // Section 2 (16..32): Heavy Overdriven Contrabass & Cello Wall + Soaring Real Studio Violin + French Horn + Timpani
      prog.forEach((c, i) => {
        const b = 16 + i * 4;
        ev.push({ inst: 'contrabass', midi: c.bass, beat: b, dur: 3.95, vel: 0.94, gain: 0.54, drive: 0.62 });
        ev.push({ inst: 'timpani', midi: c.bass, beat: b, dur: 2.2, vel: 0.86, gain: 0.42, drive: 0.40 });
        addChord(ev, 'cello', b, 3.9, c.cello, 0.90, { gain: 0.36, drive: 0.52 });
        ev.push({ inst: 'french_horn', midi: c.horn, beat: b + 0.25, dur: 3.5, vel: 0.82, gain: 0.36, drive: 0.32 });
        // Piano octave thunder on beat 1 & 3
        ev.push({ inst: 'piano', midi: c.bass, beat: b, dur: 3.8, vel: 0.88, gain: 0.46, drive: 0.35 });
        ev.push({ inst: 'piano', midi: c.piano[2], beat: b + 2.0, dur: 2.4, vel: 0.76, gain: 0.36, drive: 0.28 });
      });
      addMelody(ev, 'violin', 16, [
        [74, 1.5, 0.94], [76, 0.5, 0.88], [77, 1.5, 0.96], [76, 0.5, 0.88],
        [74, 1.5, 0.92], [70, 0.5, 0.86], [69, 2.0, 0.90],
        [79, 1.5, 0.95], [77, 0.5, 0.90], [76, 1.0, 0.88], [74, 1.0, 0.86],
        [73, 2.5, 0.92], [76, 0.75, 0.88], [74, 0.75, 0.90],
      ], { gain: 0.56, drive: 0.34 });

      // Section 3 (32..42): Dying Cathedral Piano + Distorted Sub Contrabass + Solo Violin Final Note
      ev.push({ inst: 'contrabass', midi: 38, beat: 32, dur: 6.5, vel: 0.84, gain: 0.48, drive: 0.55 });
      ev.push({ inst: 'cello', midi: 50, beat: 32, dur: 6.5, vel: 0.78, gain: 0.40, drive: 0.38 });
      [38, 50, 57, 62, 65, 69].forEach((m, k) => {
        ev.push({ inst: 'piano', midi: m, beat: 32 + k * 0.25, dur: 6.5, vel: 0.76, gain: 0.42, drive: 0.24 });
      });
      ev.push({ inst: 'violin', midi: 74, beat: 33.0, dur: 5.5, vel: 0.82, gain: 0.48, drive: 0.26 });

      return ev;
    },
  },

  northernElegy: {
    id: 'northernElegy',
    name: 'Northern Elegy for Solo Violin & Strings (D minor)',
    genre: 'Cinematic Chamber Orchestra',
    bpm: 64,
    key: 'D minor',
    reverbRt60: 6.2,
    reverbWet: 0.44,
    reverbDamp: 4800,
    reverbMod: 0.52,
    reverbTail: 4.5,
    exportFile: 'orchestra-01-northern-elegy-violin.wav',
    buildEvents() {
      const ev = [];
      // Progression: Dm9 -> Bbmaj7 -> Gm9 -> A7sus4 -> A7 (4 bars = 16 beats per phrase, 3 evolving phrases = 48 beats ~ 45s)
      const prog = [
        { bass: 38, cello: [50, 57], viola: [57, 62], ens: [50, 57, 62, 65] }, // Dm
        { bass: 34, cello: [46, 53], viola: [53, 58], ens: [46, 53, 58, 62] }, // Bbmaj7
        { bass: 31, cello: [43, 50], viola: [50, 55], ens: [43, 50, 55, 58] }, // Gm7
        { bass: 33, cello: [45, 52], viola: [52, 57], ens: [45, 52, 55, 61] }, // A7
      ];

      // Section A (beats 0..16): Intimate Solo Violin + Cello + Harp
      prog.forEach((c, i) => {
        const b = i * 4;
        ev.push({ inst: 'contrabass', midi: c.bass, beat: b, dur: 3.9, vel: 0.68, gain: 0.34, expr: 0.65 });
        addChord(ev, 'cello', b, 3.85, c.cello, 0.72, { gain: 0.28, expr: 0.72 });
        // Delicate harp broken arpeggio
        const harpNotes = [c.ens[0] + 12, c.ens[1] + 12, c.ens[2] + 12, c.ens[3] + 12];
        harpNotes.forEach((m, k) => ev.push({ inst: 'orchestral_harp', midi: m, beat: b + k * 1.0, dur: 2.2, vel: 0.56, gain: 0.22 }));
      });
      addMelody(ev, 'violin', 0, [
        [69, 1.5, 0.78], [70, 0.5, 0.74], [69, 1.0, 0.80], [65, 1.0, 0.74], // A4 Bb4 A4 F4
        [62, 2.0, 0.80], [65, 1.0, 0.76], [69, 1.0, 0.82],                   // D4 F4 A4
        [70, 1.5, 0.84], [69, 0.5, 0.78], [67, 1.0, 0.76], [65, 1.0, 0.72], // Bb4 A4 G4 F4
        [64, 3.0, 0.80], [61, 1.0, 0.70],                                    // E4 C#4
      ], { gain: 0.46, expr: 0.82, vibrato: 0.72, ensembleMix: 0.22 });

      // Section B (beats 16..32): Lush Symphonic String Swell + Soaring High Solo Violin + French Horn
      prog.forEach((c, i) => {
        const b = 16 + i * 4;
        ev.push({ inst: 'contrabass', midi: c.bass, beat: b, dur: 3.95, vel: 0.86, gain: 0.40, expr: 0.85 });
        addChord(ev, 'cello', b, 3.9, c.cello, 0.84, { gain: 0.30, expr: 0.85 });
        addChord(ev, 'viola', b, 3.9, c.viola, 0.78, { gain: 0.26, expr: 0.82 });
        addChord(ev, 'string_ensemble_1', b, 3.95, c.ens.map(n => n + 12), 0.84, { gain: 0.24, expr: 0.90, ensembleMix: 0.70 });
        if (i === 0 || i === 2) {
          ev.push({ inst: 'french_horn', midi: c.viola[1], beat: b + 0.5, dur: 3.2, vel: 0.74, gain: 0.30, expr: 0.80 });
        }
      });
      addMelody(ev, 'violin', 16, [
        [74, 1.5, 0.92], [76, 0.5, 0.88], [77, 1.5, 0.95], [76, 0.5, 0.86], // D5 E5 F5 E5
        [74, 1.5, 0.90], [70, 0.5, 0.84], [69, 2.0, 0.88],                   // D5 Bb4 A4
        [79, 1.5, 0.94], [77, 0.5, 0.88], [76, 1.0, 0.86], [74, 1.0, 0.84], // G5 F5 E5 D5
        [73, 2.5, 0.90], [76, 0.75, 0.86], [74, 0.75, 0.88],                 // C#5 E5 D5
      ], { gain: 0.50, expr: 0.94, vibrato: 0.82, ensembleMix: 0.32 });

      // Section C (beats 32..44): Bittersweet Resolution & Dying Hall Cadence
      const outro = [
        { bass: 34, ens: [46, 53, 58, 62] }, // Bbmaj7
        { bass: 33, ens: [45, 52, 57, 61] }, // A7
        { bass: 38, ens: [50, 57, 62, 65] }, // Dm home
      ];
      outro.forEach((c, i) => {
        const b = 32 + i * 4;
        ev.push({ inst: 'contrabass', midi: c.bass, beat: b, dur: i === 2 ? 6.0 : 3.9, vel: 0.64, gain: 0.34 });
        addChord(ev, 'string_ensemble_1', b, i === 2 ? 6.0 : 3.9, c.ens, 0.66, { gain: 0.22, expr: 0.70 });
      });
      addMelody(ev, 'violin', 32, [
        [70, 2.0, 0.80], [69, 2.0, 0.76],
        [67, 1.5, 0.74], [65, 1.5, 0.70], [64, 1.0, 0.68],
        [62, 5.5, 0.72],
      ], { gain: 0.44, expr: 0.74, vibrato: 0.78 });

      return ev;
    },
  },

  cathedralOfEmbers: {
    id: 'cathedralOfEmbers',
    name: 'Cathedral of Embers — Full Symphony Orchestra (C# minor)',
    genre: 'Epic Orchestral Score',
    bpm: 78,
    key: 'C# minor',
    reverbRt60: 7.5,
    reverbWet: 0.48,
    reverbDamp: 4200,
    reverbMod: 0.58,
    reverbTail: 5.0,
    exportFile: 'orchestra-02-cathedral-of-embers-symphony.wav',
    buildEvents() {
      const ev = [];
      // Epic progression: C#m -> A -> E -> G#7 (16 beats x 3 sections = 48 beats ~ 37s + 5s tail)
      const prog = [
        { bass: 37, timp: 37, ens: [49, 56, 61, 64], horn: 61 }, // C#m
        { bass: 33, timp: 33, ens: [45, 52, 57, 61], horn: 57 }, // A
        { bass: 40, timp: 40, ens: [52, 59, 64, 68], horn: 59 }, // E
        { bass: 32, timp: 32, ens: [44, 51, 56, 60], horn: 60 }, // G#7
      ];

      // Section 1 (0..16): Ominous Contrabass, Cellos, Timpani & French Horn Call
      prog.forEach((c, i) => {
        const b = i * 4;
        ev.push({ inst: 'contrabass', midi: c.bass, beat: b, dur: 3.9, vel: 0.85, gain: 0.42 });
        ev.push({ inst: 'timpani', midi: c.timp, beat: b, dur: 2.0, vel: 0.76, gain: 0.36 });
        addChord(ev, 'cello', b, 3.85, [c.ens[0], c.ens[1]], 0.80, { gain: 0.30 });
        ev.push({ inst: 'french_horn', midi: c.horn, beat: b + 0.5, dur: 3.2, vel: 0.84, gain: 0.40, expr: 0.88 });
      });

      // Section 2 (16..32): Sweeping Strings, Driving Cello Ostinato, Harp & Violins I
      prog.forEach((c, i) => {
        const b = 16 + i * 4;
        ev.push({ inst: 'contrabass', midi: c.bass, beat: b, dur: 3.95, vel: 0.90, gain: 0.42 });
        addChord(ev, 'string_ensemble_1', b, 3.95, c.ens.map(n => n + 12), 0.86, { gain: 0.26, ensembleMix: 0.72 });
        // Driving 8th-note cello/viola ostinato
        for (let k = 0; k < 8; k++) {
          ev.push({ inst: 'viola', midi: c.ens[k % 2], beat: b + k * 0.5, dur: 0.45, vel: k % 2 === 0 ? 0.78 : 0.60, gain: 0.22, expr: 0.82 });
        }
        ev.push({ inst: 'timpani', midi: c.timp, beat: b, dur: 1.8, vel: 0.86, gain: 0.38 });
        ev.push({ inst: 'timpani', midi: c.timp, beat: b + 2.5, dur: 1.4, vel: 0.72, gain: 0.30 });
      });
      addMelody(ev, 'violin', 16, [
        [73, 1.5, 0.92], [75, 0.5, 0.86], [76, 1.5, 0.96], [73, 0.5, 0.86], // C#5 D#5 E5 C#5
        [76, 1.5, 0.94], [78, 0.5, 0.90], [80, 2.0, 0.98],                   // E5 F#5 G#5
        [83, 1.5, 0.96], [80, 0.5, 0.90], [78, 1.0, 0.88], [76, 1.0, 0.86], // B5 G#5 F#5 E5
        [75, 2.5, 0.92], [76, 0.75, 0.88], [75, 0.75, 0.86],                 // D#5 E5 D#5
      ], { gain: 0.48, expr: 0.95, vibrato: 0.80, ensembleMix: 0.45 });

      // Section 3 (32..48): Grand Symphonic Climax + Final C#m Cathedral Chord
      prog.forEach((c, i) => {
        const b = 32 + i * 4;
        ev.push({ inst: 'contrabass', midi: c.bass, beat: b, dur: 3.95, vel: 0.95, gain: 0.44 });
        addChord(ev, 'string_ensemble_1', b, 3.95, [c.ens[0], c.ens[1] + 12, c.ens[2] + 12, c.ens[3] + 12], 0.94, { gain: 0.28, ensembleMix: 0.78 });
        ev.push({ inst: 'french_horn', midi: c.horn, beat: b, dur: 3.8, vel: 0.92, gain: 0.42, expr: 0.95 });
        ev.push({ inst: 'timpani', midi: c.timp, beat: b, dur: 2.0, vel: 0.94, gain: 0.44 });
        ev.push({ inst: 'timpani', midi: c.timp, beat: b + 3.0, dur: 1.0, vel: 0.82, gain: 0.36 });
        for (let k = 0; k < 4; k++) {
          ev.push({ inst: 'orchestral_harp', midi: c.ens[k] + 12, beat: b + k * 0.5, dur: 2.4, vel: 0.74, gain: 0.24 });
        }
      });
      // Final cathedral tonic chord
      ev.push({ inst: 'contrabass', midi: 37, beat: 48, dur: 6.0, vel: 0.88, gain: 0.42 });
      ev.push({ inst: 'timpani', midi: 37, beat: 48, dur: 4.0, vel: 0.95, gain: 0.46 });
      addChord(ev, 'string_ensemble_1', 48, 6.0, [49, 56, 61, 64, 73], 0.88, { gain: 0.25, ensembleMix: 0.75 });
      ev.push({ inst: 'french_horn', midi: 61, beat: 48, dur: 5.5, vel: 0.82, gain: 0.36 });

      return ev;
    },
  },

  winterValse: {
    id: 'winterValse',
    name: 'Winter Valse in 3/4 — Chamber Strings & Pizzicato (A minor)',
    genre: 'Chamber Waltz',
    bpm: 112,
    key: 'A minor',
    reverbRt60: 4.2,
    reverbWet: 0.36,
    reverbDamp: 5400,
    reverbMod: 0.45,
    reverbTail: 3.5,
    exportFile: 'orchestra-03-winter-valse-pizzicato.wav',
    buildEvents() {
      const ev = [];
      // Classic 3/4 waltz (3 beats per bar): Am -> Dm -> E7 -> Am -> F -> Dm -> E7 -> Am (8 bars = 24 beats, x2 = 48 beats)
      const bars = [
        { bass: 45, chord: [57, 60, 64] }, // Am
        { bass: 38, chord: [57, 62, 65] }, // Dm
        { bass: 40, chord: [56, 59, 64] }, // E7
        { bass: 45, chord: [57, 60, 64] }, // Am
        { bass: 41, chord: [57, 60, 65] }, // F
        { bass: 38, chord: [57, 62, 65] }, // Dm
        { bass: 40, chord: [56, 62, 64] }, // E7
        { bass: 45, chord: [57, 60, 64] }, // Am
      ];

      for (let pass = 0; pass < 2; pass++) {
        const base = pass * 24;
        bars.forEach((bar, i) => {
          const b = base + i * 3;
          // Beat 1: Pizzicato cello/bass oom!
          ev.push({ inst: 'pizzicato_strings', midi: bar.bass, beat: b, dur: 0.8, vel: 0.86, gain: 0.44 });
          // Beats 2 & 3: Pizzicato chord pah-pah!
          addChord(ev, 'pizzicato_strings', b + 1, 0.7, bar.chord, 0.70, { gain: 0.24, strum: 0.01 });
          addChord(ev, 'pizzicato_strings', b + 2, 0.7, bar.chord, 0.64, { gain: 0.22, strum: 0.01 });
          // Pass 2 adds lush bowed cello + viola counter-pad + harp sparkle
          if (pass === 1) {
            ev.push({ inst: 'cello', midi: bar.bass, beat: b, dur: 2.9, vel: 0.72, gain: 0.30 });
            addChord(ev, 'viola', b, 2.9, [bar.chord[0], bar.chord[1]], 0.62, { gain: 0.22 });
            ev.push({ inst: 'orchestral_harp', midi: bar.chord[2] + 12, beat: b, dur: 2.4, vel: 0.64, gain: 0.24 });
          }
        });
      }

      // Expressive soaring Solo Violin waltz melody (Pass 1 & Octave-lifted Pass 2)
      const waltzTheme = [
        [76, 1.5, 0.84], [77, 0.5, 0.78], [76, 1.0, 0.82], // E5 F5 E5
        [74, 2.0, 0.86], [69, 1.0, 0.76],                  // D5 A4
        [71, 1.5, 0.84], [72, 0.5, 0.78], [71, 1.0, 0.80], // B4 C5 B4
        [69, 3.0, 0.86],                                   // A4
        [72, 1.5, 0.88], [74, 0.5, 0.82], [76, 1.0, 0.86], // C5 D5 E5
        [77, 2.0, 0.90], [74, 1.0, 0.82],                  // F5 D5
        [76, 1.5, 0.88], [74, 0.5, 0.82], [71, 1.0, 0.80], // E5 D5 B4
        [69, 3.0, 0.86],                                   // A4
      ];
      addMelody(ev, 'violin', 0, waltzTheme, { gain: 0.48, expr: 0.85, vibrato: 0.72 });
      addMelody(ev, 'violin', 24, waltzTheme.map(([m, d, v]) => [m + 12 <= 88 ? m + 12 : m, d, Math.min(0.96, v + 0.06)]), {
        gain: 0.48, expr: 0.92, vibrato: 0.80, ensembleMix: 0.35,
      });

      // Gentle final Am pizzicato + sustained violin harmonic
      ev.push({ inst: 'pizzicato_strings', midi: 45, beat: 48, dur: 1.5, vel: 0.84, gain: 0.44 });
      addChord(ev, 'string_ensemble_1', 48, 5.0, [57, 60, 64, 69], 0.68, { gain: 0.24 });
      return ev;
    },
  },

  abyssalAdagio: {
    id: 'abyssalAdagio',
    name: 'Abyssal Adagio for Solo Cello & Contrabass (F minor)',
    genre: 'Dark Emotional Adagio',
    bpm: 52,
    key: 'F minor',
    reverbRt60: 9.2,
    reverbWet: 0.54,
    reverbDamp: 3400,
    reverbMod: 0.62,
    reverbTail: 6.0,
    exportFile: 'orchestra-04-abyssal-adagio-cello.wav',
    buildEvents() {
      const ev = [];
      // Deep mournful Fm -> Db -> Bbm -> C7sus4 -> C7 (32 beats ~ 37s + 6s cathedral tail)
      const prog = [
        { bass: 29, viola: [48, 53, 56], ens: [41, 48, 53, 56] }, // Fm
        { bass: 37, viola: [49, 53, 56], ens: [49, 53, 56, 61] }, // Db
        { bass: 34, viola: [46, 53, 58], ens: [46, 53, 58, 61] }, // Bbm
        { bass: 36, viola: [48, 52, 55], ens: [48, 52, 55, 60] }, // C
      ];

      for (let pass = 0; pass < 2; pass++) {
        prog.forEach((c, i) => {
          const b = pass * 16 + i * 4;
          ev.push({ inst: 'contrabass', midi: c.bass, beat: b, dur: 3.95, vel: pass === 0 ? 0.80 : 0.90, gain: 0.44, expr: 0.82 });
          addChord(ev, 'viola', b, 3.9, c.viola, pass === 0 ? 0.68 : 0.80, { gain: 0.26, expr: 0.78 });
          if (pass === 1) {
            addChord(ev, 'string_ensemble_1', b, 3.95, c.ens, 0.82, { gain: 0.24, ensembleMix: 0.75 });
          }
        });
      }

      // Weeping Solo Cello melody (rich baritone register C3..Ab4)
      addMelody(ev, 'cello', 0, [
        [53, 2.0, 0.84], [56, 1.0, 0.80], [55, 1.0, 0.78], // F3 Ab3 G3
        [53, 2.5, 0.86], [49, 1.5, 0.76],                  // F3 Db3
        [58, 2.0, 0.88], [56, 1.0, 0.82], [53, 1.0, 0.78], // Bb3 Ab3 F3
        [52, 3.0, 0.84], [48, 1.0, 0.74],                  // E3 C3
        // Pass 2: soaring emotional cello climax
        [60, 2.0, 0.94], [61, 1.0, 0.92], [60, 1.0, 0.88], // C4 Db4 C4
        [56, 2.0, 0.90], [53, 2.0, 0.86],                  // Ab3 F3
        [58, 1.5, 0.92], [56, 0.5, 0.86], [55, 1.0, 0.84], [53, 1.0, 0.82], // Bb3 Ab3 G3 F3
        [52, 2.5, 0.88], [53, 1.5, 0.84],                  // E3 -> F3
      ], { gain: 0.52, expr: 0.92, vibrato: 0.78 });

      // Final dying Fm chord
      ev.push({ inst: 'contrabass', midi: 29, beat: 32, dur: 6.0, vel: 0.78, gain: 0.42 });
      ev.push({ inst: 'cello', midi: 41, beat: 32, dur: 6.0, vel: 0.76, gain: 0.44 });
      addChord(ev, 'string_ensemble_1', 32, 6.0, [48, 53, 56, 60], 0.72, { gain: 0.24 });
      return ev;
    },
  },

  dawnOverTheFjord: {
    id: 'dawnOverTheFjord',
    name: 'Dawn Over the Fjord — Symphonic Overture (D major)',
    genre: 'Uplifting Scandinavian Orchestra',
    bpm: 84,
    key: 'D major',
    reverbRt60: 5.8,
    reverbWet: 0.42,
    reverbDamp: 5200,
    reverbMod: 0.50,
    reverbTail: 4.5,
    exportFile: 'orchestra-05-dawn-over-the-fjord-overture.wav',
    buildEvents() {
      const ev = [];
      // Uplifting nostalgic progression: D -> A/C# -> Bm7 -> Gmaj7 (16 beats x 3 = 48 beats ~ 34s + tail)
      const prog = [
        { bass: 38, timp: 38, ens: [50, 57, 62, 66], horn: 62 }, // D
        { bass: 37, timp: 33, ens: [49, 57, 61, 64], horn: 61 }, // A/C#
        { bass: 35, timp: 35, ens: [47, 54, 59, 62], horn: 59 }, // Bm7
        { bass: 31, timp: 31, ens: [43, 50, 55, 59], horn: 55 }, // Gmaj7
      ];

      // Section 1 (0..16): Golden Sunrise Harp + French Horn Theme + Warm Cellos
      prog.forEach((c, i) => {
        const b = i * 4;
        ev.push({ inst: 'cello', midi: c.bass + 12, beat: b, dur: 3.9, vel: 0.74, gain: 0.34 });
        for (let k = 0; k < 4; k++) {
          ev.push({ inst: 'orchestral_harp', midi: c.ens[k] + 12, beat: b + k * 0.5, dur: 2.5, vel: 0.68, gain: 0.26 });
          ev.push({ inst: 'orchestral_harp', midi: c.ens[3 - k] + 12, beat: b + 2.0 + k * 0.5, dur: 2.2, vel: 0.58, gain: 0.22 });
        }
      });
      addMelody(ev, 'french_horn', 0, [
        [62, 1.5, 0.82], [66, 0.5, 0.78], [69, 2.0, 0.86], // D4 F#4 A4
        [64, 1.5, 0.82], [66, 0.5, 0.78], [69, 2.0, 0.84], // E4 F#4 A4
        [71, 1.5, 0.88], [69, 0.5, 0.82], [66, 2.0, 0.84], // B4 A4 F#4
        [67, 2.0, 0.84], [66, 1.0, 0.80], [64, 1.0, 0.78], // G4 F#4 E4
      ], { gain: 0.44, expr: 0.86 });

      // Section 2 (16..32): Soaring Violins I & II + Full String Section + Contrabass
      prog.forEach((c, i) => {
        const b = 16 + i * 4;
        ev.push({ inst: 'contrabass', midi: c.bass, beat: b, dur: 3.95, vel: 0.86, gain: 0.40 });
        addChord(ev, 'string_ensemble_1', b, 3.95, c.ens.map(n => n + 12), 0.86, { gain: 0.26, ensembleMix: 0.72 });
        addChord(ev, 'viola', b, 3.9, [c.ens[1], c.ens[2]], 0.76, { gain: 0.24 });
        ev.push({ inst: 'timpani', midi: c.timp, beat: b, dur: 1.8, vel: 0.78, gain: 0.34 });
      });
      const violinTheme = [
        [74, 1.5, 0.90], [78, 0.5, 0.86], [81, 2.0, 0.94], // D5 F#5 A5
        [76, 1.5, 0.90], [78, 0.5, 0.86], [81, 2.0, 0.94], // E5 F#5 A5
        [83, 1.5, 0.96], [81, 0.5, 0.90], [78, 2.0, 0.92], // B5 A5 F#5
        [79, 2.0, 0.92], [78, 1.0, 0.88], [76, 1.0, 0.86], // G5 F#5 E5
      ];
      addMelody(ev, 'violin', 16, violinTheme, { gain: 0.48, expr: 0.94, vibrato: 0.78, ensembleMix: 0.40 });

      // Section 3 (32..48): Triumphant Full Orchestra Tutti + Heroic Resolution
      prog.forEach((c, i) => {
        const b = 32 + i * 4;
        ev.push({ inst: 'contrabass', midi: c.bass, beat: b, dur: 3.95, vel: 0.92, gain: 0.42 });
        addChord(ev, 'string_ensemble_1', b, 3.95, c.ens.map(n => n + 12), 0.92, { gain: 0.28, ensembleMix: 0.78 });
        ev.push({ inst: 'french_horn', midi: c.horn, beat: b, dur: 3.8, vel: 0.88, gain: 0.38 });
        ev.push({ inst: 'timpani', midi: c.timp, beat: b, dur: 2.0, vel: 0.90, gain: 0.42 });
        ev.push({ inst: 'orchestral_harp', midi: c.ens[3] + 12, beat: b, dur: 3.0, vel: 0.76, gain: 0.28 });
      });
      addMelody(ev, 'violin', 32, violinTheme, { gain: 0.50, expr: 0.96, vibrato: 0.82, ensembleMix: 0.45 });
      // Final bright D major cadence
      ev.push({ inst: 'contrabass', midi: 38, beat: 48, dur: 5.5, vel: 0.88, gain: 0.40 });
      ev.push({ inst: 'timpani', midi: 38, beat: 48, dur: 3.5, vel: 0.92, gain: 0.44 });
      addChord(ev, 'string_ensemble_1', 48, 5.5, [50, 57, 62, 66, 74], 0.88, { gain: 0.26, ensembleMix: 0.76 });
      ev.push({ inst: 'violin', midi: 86, beat: 48, dur: 5.2, vel: 0.86, gain: 0.40, vibrato: 0.82 });

      return ev;
    },
  },
};
