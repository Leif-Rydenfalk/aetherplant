// 4 Full-Length (2.5 – 3.0 Minute) Evolving Multi-Movement Songs
// 100% Real Studio Salamander Grand Piano + Real Studio Violin, Cello, Contrabass, French Horn & Harp
// Convolved with REAL Recorded Acoustic Hall / Tunnel / Space Impulse Responses (zero synthetic noise hiss!).

import { createComposition } from './composer.js';

function buildDreamingInMoll() {
  // Song 1 — Overworld Night / Dreaming in Moll (C# minor, 46 BPM, ~3:00)
  // Natural human piano phrasing (block chords played together, two-hand splits, occasional gentle rolls)
  // + HUGE drenched space reverb on the background strings/horns/harp!
  const c = createComposition({
    id: 'dreamingInMoll',
    name: 'Dreaming in Moll — Full 3-Min Piece (Overworld • C# minor)',
    genre: 'Full-Length Ambient Piano & Orchestra',
    biome: 'overworld',
    bpm: 46,
    key: 'C# minor',
    irFile: 'matrix-reverb3.mp3',
    bgIrFile: 'cosmic-ping-long.mp3',
    reverbWet: 0.40,
    bgReverbWet: 0.85,
    reverbDamp: 5200,
    reverbTail: 6.5,
    delayWet: 0.16,
    delayFb: 0.34,
    delayDamp: 2800,
    busDrive: 0.03,
    exportFile: 'song-01-overworld-dreaming-in-moll.wav',
  });

  const progA = [
    { bass: 'C#2', lh: ['C#2', 'G#2'], rh: ['D#4', 'E4', 'B4'],  ch: ['C#3', 'G#3', 'D#4', 'E4', 'B4'],  cello: ['C#3', 'G#3'], horn: 'G#3' }, // C#m9
    { bass: 'A1',  lh: ['A1',  'E2'],  rh: ['B3',  'C#4','G#4'], ch: ['A2',  'E3',  'B3',  'C#4','G#4'], cello: ['A2',  'E3'],  horn: 'E3'  }, // Amaj9
    { bass: 'F#1', lh: ['F#1', 'C#2'], rh: ['G#3', 'A3', 'E4'],  ch: ['F#2', 'C#3', 'G#3', 'A3', 'E4'],  cello: ['F#2', 'C#3'], horn: 'A3'  }, // F#m9
    { bass: 'G#1', lh: ['G#1', 'D#2'], rh: ['A3',  'B3', 'F#4'], ch: ['G#2', 'D#3', 'A3',  'B3', 'F#4'], cello: ['G#2', 'D#3'], horn: 'D#3' }, // G#m7(b9)
  ];
  const progB = [
    { bass: 'E2',  lh: ['E2',  'B2'],  rh: ['F#4', 'G#4','B4'],  ch: ['E3',  'B3',  'F#4', 'G#4','B4'],  cello: ['E3',  'B3'],  horn: 'B3'  }, // Emaj9
    { bass: 'B1',  lh: ['B1',  'F#2'], rh: ['C#4', 'D#4','A4'],  ch: ['B2',  'F#3', 'C#4', 'D#4','A4'],  cello: ['B2',  'F#3'], horn: 'F#3' }, // Badd9
    { bass: 'A1',  lh: ['A1',  'E2'],  rh: ['B3',  'C#4','E4'],  ch: ['A2',  'E3',  'B3',  'C#4','E4'],  cello: ['A2',  'E3'],  horn: 'E3'  }, // Amaj9
    { bass: 'G#1', lh: ['G#1', 'D#2'], rh: ['G#3', 'B3', 'D#4'], ch: ['G#2', 'D#3', 'G#3', 'B3', 'D#4'], cello: ['G#2', 'D#3'], horn: 'D#3' }, // G#m
  ];

  // Natural human piano chord helper: alternates between simultaneous block chords, two-hand splits, and occasional gentle rolls
  function naturalPianoBar(p, b, style, vel = 0.72, gain = 0.46) {
    if (style === 'block') {
      // All notes struck together naturally (tiny 10ms human hand spread)
      c.chord('grandPianoRaw', b, 4.3, p.ch, { strum: 0.012, vel, gain });
    } else if (style === 'split') {
      // Left hand bass+fifth together on beat 1, right hand chord together on beat 1.75
      c.chord('grandPianoRaw', b, 4.2, p.lh, { strum: 0.01, vel: vel * 0.94, gain: gain * 0.95, pan: -0.18 });
      c.chord('grandPianoRaw', b + 0.75, 3.5, p.rh, { strum: 0.014, vel: vel * 0.90, gain: gain * 0.92, pan: 0.14 });
    } else if (style === 'double') {
      // Full block chord on beat 1, soft re-voiced right-hand echo on beat 3
      c.chord('grandPianoRaw', b, 3.8, p.ch, { strum: 0.012, vel, gain });
      c.chord('grandPianoRaw', b + 2.5, 2.0, p.rh, { strum: 0.015, vel: vel * 0.62, gain: gain * 0.72, pan: 0.16 });
    } else {
      // Occasional gentle emotional roll
      c.spaceChord('grandPianoRaw', b, 4.3, p.ch, { strum: 0.14, vel: vel * 0.96, gain });
    }
  }

  // Movement I (beats 0..32): Intimate human piano — mostly simultaneous block chords & two-hand splits
  const styles1 = ['block', 'split', 'block', 'roll', 'double', 'block', 'split', 'block'];
  for (let rep = 0; rep < 2; rep++) {
    progA.forEach((p, i) => {
      const b = rep * 16 + i * 4;
      naturalPianoBar(p, b, styles1[rep * 4 + i], rep ? 0.74 : 0.66, 0.48);
      if (rep === 1) c.drone('contrabassSub', b + 0.25, 3.9, p.bass, { vel: 0.56, gain: 0.34, drive: 0.0 });
    });
  }
  c.melody('grandPianoRaw', 1.25, [
    ['G#5', 2.0, 0.72], ['F#5', 1.0, 0.66], ['E5', 2.75, 0.70], [null, 2.0],
    ['D#5', 2.0, 0.68], ['C#5', 2.0, 0.72], ['B4', 3.0, 0.64], [null, 1.0],
    ['E5', 1.5, 0.74], ['F#5', 0.5, 0.70], ['G#5', 2.0, 0.78], ['E5', 2.0, 0.72], [null, 2.0],
    ['F#5', 1.5, 0.74], ['E5', 1.0, 0.70], ['D#5', 1.5, 0.72], ['C#5', 3.0, 0.74], [null, 1.0],
  ], { gain: 0.48, pan: 0.12 });

  // Movement II (beats 32..64): Background Cello, Violin & sparse Harp enter swimming in HUGE space reverb
  const styles2 = ['block', 'block', 'split', 'roll', 'block', 'double', 'block', 'split'];
  for (let rep = 0; rep < 2; rep++) {
    progA.forEach((p, i) => {
      const b = 32 + rep * 16 + i * 4;
      naturalPianoBar(p, b, styles2[rep * 4 + i], 0.72, 0.44);
      c.drone('contrabassSub', b, 4.1, p.bass, { vel: 0.72, gain: 0.40, drive: 0.02 });
      c.chord('soloCello', b + 0.1, 4.0, p.cello, { vel: 0.78, gain: 0.42, drive: 0.02 });
      // Sparse breathing harp notes (NOT mechanical arpeggios!)
      if (i % 2 === 0) c.note('concertHarpSpace', b + 2.0, 3.6, p.rh[2], { vel: 0.58, gain: 0.30, drive: 0.0 });
    });
  }
  c.melody('soloViolin', 32.5, [
    ['E5', 2.5, 0.78], ['D#5', 1.5, 0.74], ['C#5', 3.0, 0.80], [null, 1.0],
    ['A4', 2.0, 0.74], ['B4', 1.5, 0.78], ['C#5', 2.5, 0.82], ['G#4', 2.0, 0.72],
    ['G#5', 2.0, 0.86], ['A5', 1.0, 0.84], ['G#5', 1.0, 0.80], ['E5', 2.5, 0.84], ['C#5', 1.5, 0.78],
    ['F#5', 2.0, 0.86], ['E5', 1.0, 0.82], ['D#5', 1.0, 0.78], ['C#5', 3.0, 0.82],
  ], { gain: 0.52, drive: 0.02 });

  // Movement III (beats 64..96): Bittersweet Major-Lift Development (progB) with drenched French Horn & Strings
  for (let rep = 0; rep < 2; rep++) {
    progB.forEach((p, i) => {
      const b = 64 + rep * 16 + i * 4;
      naturalPianoBar(p, b, i === 3 ? 'roll' : (i % 2 === 0 ? 'block' : 'split'), 0.78, 0.44);
      c.drone('contrabassSub', b, 4.1, p.bass, { vel: 0.80, gain: 0.44, drive: 0.04 });
      c.chord('soloCello', b, 4.0, p.cello, { vel: 0.84, gain: 0.42, drive: 0.04 });
      c.note('frenchHornEpic', b + 0.25, 3.7, p.horn, { vel: 0.80, gain: 0.42, drive: 0.02 });
    });
  }
  c.melody('soloViolin', 64.0, [
    ['B5', 2.0, 0.88], ['G#5', 1.0, 0.84], ['F#5', 1.0, 0.82], ['E5', 2.5, 0.86], ['F#5', 1.5, 0.84],
    ['G#5', 2.0, 0.88], ['A5', 1.0, 0.86], ['G#5', 1.0, 0.82], ['F#5', 3.0, 0.84], [null, 1.0],
    ['B5', 2.0, 0.92], ['C#6', 1.0, 0.90], ['B5', 1.0, 0.86], ['G#5', 2.0, 0.88], ['E5', 2.0, 0.84],
    ['F#5', 2.0, 0.88], ['G#5', 1.0, 0.86], ['F#5', 1.0, 0.82], ['D#5', 3.0, 0.84],
  ], { gain: 0.54, drive: 0.03 });

  // Movement IV (beats 96..112): Emotional Climax Return to C#m9 — full simultaneous piano chords + huge drenched orchestra
  progA.forEach((p, i) => {
    const b = 96 + i * 4;
    naturalPianoBar(p, b, i === 0 || i === 2 ? 'block' : 'double', 0.86, 0.48);
    c.drone('contrabassSub', b, 4.1, p.bass, { vel: 0.88, gain: 0.48, drive: 0.06 });
    c.chord('soloCello', b, 4.0, p.cello, { vel: 0.88, gain: 0.44, drive: 0.05 });
    c.note('frenchHornEpic', b + 0.15, 3.8, p.horn, { vel: 0.86, gain: 0.44, drive: 0.04 });
  });
  c.melody('soloViolin', 96.0, [
    ['G#5', 2.0, 0.92], ['A5', 1.0, 0.90], ['G#5', 1.0, 0.86],
    ['E5', 2.5, 0.90], ['C#5', 1.5, 0.84],
    ['F#5', 2.0, 0.92], ['E5', 1.0, 0.88], ['D#5', 1.0, 0.84],
    ['C#5', 3.0, 0.88], ['B4', 1.0, 0.80],
  ], { gain: 0.56, drive: 0.04 });

  // Movement V (beats 112..136): Quiet Space Piano Coda (simultaneous chords!) & Endless Reverb Tail
  c.chord('grandPianoRaw', 112, 5.5, ['A2', 'E3', 'B3', 'C#4', 'G#4'], { strum: 0.015, vel: 0.66, gain: 0.44 });
  c.drone('contrabassSub', 112, 5.5, 'A1', { vel: 0.58, gain: 0.36, drive: 0.0 });
  c.chord('grandPianoRaw', 118, 5.5, ['F#2', 'C#3', 'G#3', 'A3', 'E4'], { strum: 0.018, vel: 0.62, gain: 0.42 });
  c.note('soloViolin', 119, 4.8, 'E5', { vel: 0.68, gain: 0.42, drive: 0.0 });
  c.chord('grandPianoRaw', 124, 8.0, ['C#2', 'G#2', 'C#3', 'E3', 'B3', 'D#4', 'G#4'], { strum: 0.025, vel: 0.66, gain: 0.48 });
  c.drone('contrabassSub', 124, 8.0, 'C#2', { vel: 0.58, gain: 0.38, drive: 0.0 });
  c.note('soloViolin', 126, 6.2, 'G#5', { vel: 0.60, gain: 0.38, drive: 0.0 });

  return c.toTrack();
}

function buildAutumnCathedral() {
  // Song 2 — Overworld Dusk / Autumn Cathedral (D minor, 54 BPM, 136 beats ≈ 2:35!)
  const c = createComposition({
    id: 'autumnCathedral',
    name: 'Autumn Cathedral — Full 2.5-Min Symphony (Overworld • D minor)',
    genre: 'Full-Length Symphonic Orchestra',
    biome: 'overworld',
    bpm: 54,
    key: 'D minor',
    irFile: 'matrix-reverb3.mp3',
    reverbWet: 0.46,
    reverbDamp: 5000,
    reverbTail: 5.5,
    delayWet: 0.14,
    delayFb: 0.30,
    delayDamp: 2800,
    busDrive: 0.05,
    exportFile: 'song-02-overworld-autumn-cathedral.wav',
  });

  const prog = [
    { bass: 'D2',  ch: ['D3', 'A3', 'E4', 'F4', 'A4'], cello: ['D3', 'A3'], horn: 'A3' }, // Dm9
    { bass: 'Bb1', ch: ['Bb2','F3', 'C4', 'D4', 'A4'], cello: ['Bb2','F3'], horn: 'F3' }, // Bbmaj9
    { bass: 'G1',  ch: ['G2', 'D3', 'A3', 'Bb3','F4'], cello: ['G2', 'D3'], horn: 'D3' }, // Gm9
    { bass: 'A1',  ch: ['A2', 'E3', 'G3', 'C#4','E4'], cello: ['A2', 'E3'], horn: 'E3' }, // A7
  ];

  // Part 1 (0..32): Warm Grand Piano + Harp + Cello introduction
  for (let rep = 0; rep < 2; rep++) {
    prog.forEach((p, i) => {
      const b = rep * 16 + i * 4;
      c.spaceChord('grandPianoRaw', b, 4.1, p.ch, { strum: 0.16, vel: 0.72, gain: 0.46 });
      c.note('soloCello', b + 0.1, 3.9, p.cello[0], { vel: 0.74, gain: 0.38, drive: 0.03 });
      c.arpeggio('concertHarpSpace', b + 0.5, [p.ch[1], p.ch[2], p.ch[3], p.ch[4]], 0.75, 2.8, { vel: 0.58, gain: 0.26, drive: 0.0 });
    });
  }
  c.melody('grandPianoRaw', 0.5, [
    ['A4', 1.5, 0.78], ['Bb4', 0.5, 0.74], ['A4', 1.0, 0.76], ['F4', 1.0, 0.72],
    ['D4', 2.0, 0.76], ['F4', 1.0, 0.74], ['A4', 1.0, 0.78],
    ['Bb4', 1.5, 0.80], ['A4', 0.5, 0.76], ['G4', 1.0, 0.74], ['F4', 1.0, 0.72],
    ['E4', 3.0, 0.78], ['C#4', 1.0, 0.70],
  ], { gain: 0.48, pan: 0.12 });
  c.melody('soloCello', 16.0, [
    ['A3', 2.0, 0.82], ['Bb3', 1.0, 0.80], ['A3', 1.0, 0.78],
    ['F3', 2.0, 0.80], ['D3', 2.0, 0.78],
    ['G3', 2.0, 0.84], ['A3', 1.0, 0.82], ['Bb3', 1.0, 0.80],
    ['A3', 3.0, 0.82], ['E3', 1.0, 0.74],
  ], { gain: 0.48, drive: 0.04 });

  // Part 2 (32..64): Solo Violin soaring melody over full strings & contrabass
  for (let rep = 0; rep < 2; rep++) {
    prog.forEach((p, i) => {
      const b = 32 + rep * 16 + i * 4;
      c.drone('contrabassSub', b, 4.0, p.bass, { vel: 0.80, gain: 0.42, drive: 0.04 });
      c.spaceChord('grandPianoRaw', b, 4.0, p.ch, { strum: 0.12, vel: 0.78, gain: 0.42 });
      c.chord('soloCello', b, 3.9, p.cello, { vel: 0.80, gain: 0.36, drive: 0.04 });
      if (rep === 1) c.note('frenchHornEpic', b + 0.2, 3.6, p.horn, { vel: 0.78, gain: 0.36, drive: 0.04 });
    });
  }
  const vTheme = [
    ['D5', 1.5, 0.88], ['E5', 0.5, 0.84], ['F5', 1.5, 0.90], ['E5', 0.5, 0.84],
    ['D5', 1.5, 0.86], ['Bb4', 0.5, 0.82], ['A4', 2.0, 0.84],
    ['G5', 1.5, 0.90], ['F5', 0.5, 0.86], ['E5', 1.0, 0.84], ['D5', 1.0, 0.82],
    ['C#5', 2.5, 0.88], ['E5', 0.75, 0.84], ['D5', 0.75, 0.86],
  ];
  c.melody('soloViolin', 32.0, vTheme, { gain: 0.50, drive: 0.04 });
  c.melody('soloViolin', 48.0, vTheme, { gain: 0.52, drive: 0.05 });

  // Part 3 (64..96): Symphonic Climax with Timpani, French Horns, Harp & Octave Piano
  for (let rep = 0; rep < 2; rep++) {
    prog.forEach((p, i) => {
      const b = 64 + rep * 16 + i * 4;
      c.drone('contrabassSub', b, 4.0, p.bass, { vel: 0.90, gain: 0.46, drive: 0.08 });
      c.note('timpaniThunder', b, 2.2, p.bass === 'Bb1' ? 'A2' : p.bass, { vel: 0.82, gain: 0.36, drive: 0.06 });
      c.chord('soloCello', b, 4.0, p.cello, { vel: 0.86, gain: 0.38, drive: 0.06 });
      c.note('frenchHornEpic', b + 0.15, 3.7, p.horn, { vel: 0.86, gain: 0.40, drive: 0.05 });
      c.spaceChord('grandPianoRaw', b, 4.0, p.ch, { strum: 0.08, vel: 0.86, gain: 0.46 });
      c.arpeggio('concertHarpSpace', b + 0.25, [p.ch[1], p.ch[2], p.ch[3], p.ch[4]], 0.5, 2.6, { vel: 0.68, gain: 0.28, drive: 0.0 });
    });
  }
  c.melody('soloViolin', 64.0, [
    ['A5', 2.0, 0.94], ['Bb5', 1.0, 0.92], ['A5', 1.0, 0.88],
    ['F5', 2.0, 0.90], ['D5', 2.0, 0.86],
    ['G5', 2.0, 0.92], ['F5', 1.0, 0.88], ['E5', 1.0, 0.86],
    ['E5', 3.0, 0.90], ['A4', 1.0, 0.82],
  ], { gain: 0.54, drive: 0.06 });
  c.melody('soloViolin', 80.0, vTheme, { gain: 0.54, drive: 0.06 });

  // Part 4 (96..124): Quiet Reflective Piano & Violin Finale
  c.spaceChord('grandPianoRaw', 96, 5.5, ['Bb2', 'F3', 'C4', 'D4', 'A4'], { strum: 0.24, vel: 0.68, gain: 0.44 });
  c.spaceChord('grandPianoRaw', 102, 5.5, ['A2', 'E3', 'G3', 'C#4', 'E4'], { strum: 0.24, vel: 0.64, gain: 0.42 });
  c.spaceChord('grandPianoRaw', 108, 8.0, ['D2', 'A2', 'D3', 'F3', 'A3', 'D4', 'F4'], { strum: 0.30, vel: 0.70, gain: 0.48 });
  c.drone('contrabassSub', 108, 8.0, 'D2', { vel: 0.62, gain: 0.36, drive: 0.0 });
  c.note('soloViolin', 109, 6.5, 'D5', { vel: 0.66, gain: 0.38, drive: 0.0 });

  return c.toTrack();
}

function buildObsidianDirgeNether() {
  // Song 3 — The Nether (B Phrygian, 48 BPM, 112 beats ≈ 2:25!) — Cavernous real Berlin Tunnel IR + controlled warm grit
  const c = createComposition({
    id: 'obsidianDirgeNether',
    name: 'Obsidian Dirge — Full 2.5-Min Nether Score (The Nether • B Phrygian)',
    genre: 'Nether Cavernous Orchestra',
    biome: 'nether',
    bpm: 48,
    key: 'B Phrygian',
    irFile: 'berlin_tunnel_ir.wav',
    reverbWet: 0.52,
    reverbDamp: 3400,
    reverbTail: 6.0,
    delayWet: 0.22,
    delayFb: 0.38,
    delayDamp: 2000,
    busDrive: 0.22, // tasteful warm grit for Nether — zero harsh fuzz!
    exportFile: 'song-03-nether-obsidian-dirge.wav',
  });

  const prog = [
    { bass: 'B1',  timp: 'B1',  ch: ['B2', 'F#3', 'C4', 'D4'],  horn: 'B2'  }, // Bm(b9)
    { bass: 'C2',  timp: 'C2',  ch: ['C3', 'G3',  'B3', 'E4'],  horn: 'C3'  }, // Cmaj7 (Phrygian bII)
    { bass: 'G1',  timp: 'G2',  ch: ['G2', 'D3',  'A3', 'B3'],  horn: 'D3'  }, // Gmaj9
    { bass: 'F#1', timp: 'F#2', ch: ['F#2','C#3', 'G3', 'A#3'], horn: 'F#3' }, // F#7b9
  ];

  // Act I (0..32): Deep Nether caverns — contrabass, brooding piano & distant timpani
  for (let rep = 0; rep < 2; rep++) {
    prog.forEach((p, i) => {
      const b = rep * 16 + i * 4;
      c.drone('contrabassSub', b, 4.0, p.bass, { vel: 0.86, gain: 0.48, drive: 0.28 });
      c.note('timpaniThunder', b, 2.6, p.timp, { vel: 0.80, gain: 0.40, drive: 0.18 });
      c.spaceChord('grandPianoSpace', b + 0.4, 3.6, p.ch, { strum: 0.18, vel: 0.70, gain: 0.42, drive: 0.16 });
      if (rep === 1) c.note('frenchHornEpic', b + 0.5, 3.3, p.horn, { vel: 0.78, gain: 0.38, drive: 0.20 });
    });
  }
  c.melody('soloCello', 16.5, [
    ['F#3', 2.0, 0.84], ['G3', 1.0, 0.86], ['F#3', 1.0, 0.80],
    ['E3', 2.5, 0.82], ['C3', 1.5, 0.78],
    ['B2', 2.0, 0.84], ['D3', 2.0, 0.82],
    ['C#3', 3.0, 0.84], ['B2', 1.0, 0.76],
  ], { gain: 0.50, drive: 0.22 });

  // Act II (32..64): Grim Fortress Hymn — Solo Violin enters over brooding cello & horn
  for (let rep = 0; rep < 2; rep++) {
    prog.forEach((p, i) => {
      const b = 32 + rep * 16 + i * 4;
      c.drone('contrabassSub', b, 4.0, p.bass, { vel: 0.90, gain: 0.50, drive: 0.32 });
      c.chord('soloCello', b, 3.95, [p.ch[0], p.ch[1]], { vel: 0.84, gain: 0.38, drive: 0.26 });
      c.note('frenchHornEpic', b + 0.2, 3.6, p.horn, { vel: 0.84, gain: 0.40, drive: 0.24 });
      c.note('timpaniThunder', b, 2.2, p.timp, { vel: 0.88, gain: 0.44, drive: 0.20 });
      c.spaceChord('grandPianoSpace', b, 3.8, p.ch, { strum: 0.12, vel: 0.76, gain: 0.40, drive: 0.20 });
    });
  }
  const nTheme = [
    ['F#5', 2.0, 0.88], ['G5', 1.0, 0.90], ['F#5', 1.0, 0.84],
    ['E5', 2.0, 0.86], ['C5', 2.0, 0.84],
    ['B4', 1.5, 0.86], ['C5', 0.5, 0.84], ['D5', 1.0, 0.88], ['E5', 1.0, 0.86],
    ['F#5', 3.0, 0.90], ['C5', 1.0, 0.80],
  ];
  c.melody('soloViolin', 32.5, nTheme, { gain: 0.50, drive: 0.18 });
  c.melody('soloViolin', 48.5, nTheme, { gain: 0.52, drive: 0.22 });

  // Act III (64..96): Volcanic Climax + Slow Ash Outro
  prog.forEach((p, i) => {
    const b = 64 + i * 4;
    c.drone('contrabassSub', b, 4.0, p.bass, { vel: 0.94, gain: 0.52, drive: 0.36 });
    c.chord('soloCello', b, 4.0, [p.ch[0], p.ch[1]], { vel: 0.88, gain: 0.40, drive: 0.28 });
    c.note('frenchHornEpic', b + 0.15, 3.7, p.horn, { vel: 0.88, gain: 0.42, drive: 0.26 });
    c.note('timpaniThunder', b, 2.2, p.timp, { vel: 0.92, gain: 0.46, drive: 0.22 });
    c.note('timpaniThunder', b + 2.5, 1.5, p.timp, { vel: 0.78, gain: 0.36, drive: 0.18 });
    c.spaceChord('grandPianoSpace', b, 4.0, p.ch, { strum: 0.10, vel: 0.82, gain: 0.42, drive: 0.22 });
  });
  c.melody('soloViolin', 64.0, nTheme, { gain: 0.54, drive: 0.24 });

  // Final B minor volcanic collapse
  c.drone('contrabassSub', 80, 9.0, 'B1', { vel: 0.86, gain: 0.48, drive: 0.28 });
  c.note('timpaniThunder', 80, 4.5, 'B1', { vel: 0.92, gain: 0.46, drive: 0.20 });
  c.spaceChord('grandPianoSpace', 80.5, 8.5, ['B1', 'F#2', 'B2', 'C3', 'D3', 'F#3'], { strum: 0.30, vel: 0.72, gain: 0.46, drive: 0.16 });
  c.note('frenchHornEpic', 81.5, 7.0, 'B2', { vel: 0.74, gain: 0.36, drive: 0.18 });

  return c.toTrack();
}

function buildStarlightVoidEnd() {
  // Song 4 — The End (F# minor / Cosmic Space, 42 BPM, 116 beats ≈ 2:52!) — Real Cosmic Space IR, zero harsh distortion!
  const c = createComposition({
    id: 'starlightVoidEnd',
    name: 'Starlight Void — Full 3-Min End Dimension Score (The End • F# minor)',
    genre: 'The End / Cosmic Space Orchestra',
    biome: 'end',
    bpm: 42,
    key: 'F# minor / Cosmic Space',
    irFile: 'cosmic-ping-long.mp3',
    reverbWet: 0.52,
    reverbDamp: 4600,
    reverbTail: 7.0,
    delayWet: 0.28,
    delayFb: 0.44,
    delayDamp: 2400,
    busDrive: 0.04,
    exportFile: 'song-04-end-starlight-void.wav',
  });

  const prog = [
    { bass: 'F#1', sp: ['F#2', 'C#3', 'G#3', 'A3',  'E4', 'C#5'], harp: ['C#4','G#4','A4','E5'],  horn: 'C#3' },
    { bass: 'D1',  sp: ['D2',  'A2',  'E3',  'F#3', 'C#4','G#4'], harp: ['A3', 'E4', 'G#4','C#5'],horn: 'A2'  },
    { bass: 'G1',  sp: ['G2',  'D3',  'A3',  'B3',  'F#4','C#5'], harp: ['D4', 'A4', 'C#5','F#5'],horn: 'B2'  },
    { bass: 'C#1', sp: ['C#2', 'G#2', 'D3',  'E3',  'B3', 'G#4'], harp: ['G#3','D4', 'E4', 'B4'], horn: 'G#2' },
  ];

  // Act I (0..32): Weightless cosmic piano & concert harp floating in The End
  for (let rep = 0; rep < 2; rep++) {
    prog.forEach((p, i) => {
      const b = rep * 16 + i * 4;
      c.spaceChord('grandPianoRaw', b, 4.6, p.sp, { strum: 0.30, vel: 0.64, gain: 0.44 });
      c.arpeggio('concertHarpSpace', b + 1.0, p.harp, 0.70, 3.6, { vel: 0.56, gain: 0.28, drive: 0.0 });
      if (rep === 1) c.drone('contrabassSub', b + 0.3, 3.8, p.bass, { vel: 0.62, gain: 0.34, drive: 0.0 });
    });
  }

  // Act II (32..64): Ghost Violin harmonics & deep contrabass gravity waves
  for (let rep = 0; rep < 2; rep++) {
    prog.forEach((p, i) => {
      const b = 32 + rep * 16 + i * 4;
      c.drone('contrabassSub', b, 4.2, p.bass, { vel: 0.78, gain: 0.42, drive: 0.04 });
      c.spaceChord('grandPianoRaw', b, 4.4, p.sp, { strum: 0.22, vel: 0.72, gain: 0.42 });
      c.arpeggio('concertHarpSpace', b + 0.8, p.harp, 0.65, 3.4, { vel: 0.60, gain: 0.28, drive: 0.0 });
      c.note('frenchHornEpic', b + 0.5, 3.6, p.horn, { vel: 0.68, gain: 0.32, drive: 0.03 });
    });
  }
  c.melody('soloViolin', 33.0, [
    ['C#6', 2.5, 0.72], [null, 0.5], ['A5', 2.0, 0.68], ['G#5', 3.0, 0.74],
    ['F#5', 2.0, 0.70], ['G5', 1.5, 0.72], ['F#5', 2.0, 0.68], ['E5', 2.5, 0.66],
    ['A5', 2.5, 0.76], ['B5', 1.5, 0.74], ['C#6', 3.0, 0.78], [null, 1.0],
    ['G#5', 2.0, 0.74], ['F#5', 2.0, 0.72], ['E5', 2.5, 0.70], ['C#5', 1.5, 0.66],
  ], { gain: 0.44, drive: 0.02 });

  // Act III (64..96): Cosmic Apex — Full Cello, Contrabass, Horn, Piano & Violin
  prog.forEach((p, i) => {
    const b = 64 + i * 4;
    c.drone('contrabassSub', b, 4.2, p.bass, { vel: 0.86, gain: 0.46, drive: 0.06 });
    c.chord('soloCello', b + 0.1, 4.0, [p.sp[0], p.sp[1]], { vel: 0.80, gain: 0.36, drive: 0.05 });
    c.spaceChord('grandPianoRaw', b, 4.4, p.sp, { strum: 0.16, vel: 0.80, gain: 0.46 });
    c.note('frenchHornEpic', b + 0.3, 3.7, p.horn, { vel: 0.78, gain: 0.36, drive: 0.04 });
    c.arpeggio('concertHarpSpace', b + 0.5, p.harp, 0.55, 3.2, { vel: 0.64, gain: 0.28, drive: 0.0 });
  });
  c.melody('soloViolin', 64.5, [
    ['F#5', 2.0, 0.86], ['G#5', 1.0, 0.84], ['A5', 2.5, 0.88], [null, 0.5],
    ['C#6', 2.0, 0.88], ['B5', 1.5, 0.84], ['G#5', 2.5, 0.86], ['F#5', 3.5, 0.80],
  ], { gain: 0.48, drive: 0.04 });

  // Act IV (80..108): Infinite Cosmic Drift & Silence
  c.spaceChord('grandPianoRaw', 80, 6.0, ['D2', 'A2', 'E3', 'F#3', 'C#4', 'G#4'], { strum: 0.32, vel: 0.64, gain: 0.42 });
  c.spaceChord('grandPianoRaw', 88, 9.0, ['F#2', 'C#3', 'G#3', 'A3', 'E4', 'C#5'], { strum: 0.42, vel: 0.66, gain: 0.46 });
  c.drone('contrabassSub', 88, 9.0, 'F#1', { vel: 0.64, gain: 0.36, drive: 0.0 });
  c.note('concertHarpSpace', 91, 6.5, 'F#5', { vel: 0.60, gain: 0.30, drive: 0.0 });
  c.note('soloViolin', 92, 6.0, 'C#6', { vel: 0.58, gain: 0.32, drive: 0.0 });

  return c.toTrack();
}

export const FULL_SONGS = {
  dreamingInMoll: buildDreamingInMoll(),
  autumnCathedral: buildAutumnCathedral(),
  obsidianDirgeNether: buildObsidianDirgeNether(),
  starlightVoidEnd: buildStarlightVoidEnd(),
};
