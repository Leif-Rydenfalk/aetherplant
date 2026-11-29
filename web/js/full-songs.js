// 4 Full-Length (2.5 – 3.5 Minute) Evolving Multi-Movement Songs
// Dual-Bus Real-IR Architecture:
//   - Foreground Piano Bus: intimate, crisp real Salamander Grand Piano (natural block chords & splits)
//   - Background Orchestra/Atmosphere Bus: HUGE drenched Real Cathedral/Tunnel + Cosmic Space Reverb + Stereo Delay
// Zero repetitive arpeggios — massive evolving moll/space block chords!

import { createComposition } from './composer.js';

function addNaturalPiano(c, p, b, style, vel = 0.72, gain = 0.46) {
  if (style === 'block') {
    c.chord('grandPianoRaw', b, 4.4, p.ch, { strum: 0.012, vel, gain });
  } else if (style === 'huge') {
    // Massive 2-octave simultaneous space chord
    c.chord('grandPianoRaw', b, 5.2, [p.bass, ...p.ch], { strum: 0.015, vel, gain });
  } else if (style === 'split') {
    c.chord('grandPianoRaw', b, 4.3, p.lh, { strum: 0.010, vel: vel * 0.94, gain: gain * 0.95, pan: -0.18 });
    c.chord('grandPianoRaw', b + 0.75, 3.6, p.rh, { strum: 0.014, vel: vel * 0.90, gain: gain * 0.92, pan: 0.14 });
  } else if (style === 'double') {
    c.chord('grandPianoRaw', b, 3.8, p.ch, { strum: 0.012, vel, gain });
    c.chord('grandPianoRaw', b + 2.5, 2.2, p.rh, { strum: 0.016, vel: vel * 0.62, gain: gain * 0.74, pan: 0.16 });
  } else {
    c.spaceChord('grandPianoRaw', b, 4.4, p.ch, { strum: 0.14, vel: vel * 0.96, gain });
  }
}

function buildDreamingInMoll() {
  // Song 1 — Overworld Night / Dreaming in Moll (C# minor, 46 BPM, 152 beats ≈ 3:20!)
  // Evolves across 5 distinct movements: Intimate Dry Piano -> Drenched Strings -> Emaj9 Lift -> High Octave Climax -> Void Coda
  const c = createComposition({
    id: 'dreamingInMoll',
    name: 'Dreaming in Moll — Full 3:20 Evolving Piece (Overworld • C# minor)',
    genre: 'Full-Length Ambient Piano & Orchestra',
    biome: 'overworld',
    bpm: 46,
    key: 'C# minor',
    irFile: 'matrix-reverb3.mp3',
    reverbWet: 0.44,
    bgReverbWet: 0.90,
    reverbDamp: 4800,
    reverbTail: 7.5,
    delayWet: 0.24,
    delayFb: 0.40,
    exportFile: 'song-01-overworld-dreaming-in-moll.wav',
  });

  const progA = [
    { bass: 'C#2', lh: ['C#2', 'G#2'], rh: ['D#4', 'E4', 'B4'],  ch: ['C#3', 'G#3', 'D#4', 'E4', 'B4'],  cello: ['C#3', 'G#3'], horn: 'G#3' },
    { bass: 'A1',  lh: ['A1',  'E2'],  rh: ['B3',  'C#4','G#4'], ch: ['A2',  'E3',  'B3',  'C#4','G#4'], cello: ['A2',  'E3'],  horn: 'E3'  },
    { bass: 'F#1', lh: ['F#1', 'C#2'], rh: ['G#3', 'A3', 'E4'],  ch: ['F#2', 'C#3', 'G#3', 'A3', 'E4'],  cello: ['F#2', 'C#3'], horn: 'A3'  },
    { bass: 'G#1', lh: ['G#1', 'D#2'], rh: ['A3',  'B3', 'F#4'], ch: ['G#2', 'D#3', 'A3',  'B3', 'F#4'], cello: ['G#2', 'D#3'], horn: 'D#3' },
  ];
  const progB = [
    { bass: 'E2',  lh: ['E2',  'B2'],  rh: ['F#4', 'G#4','B4'],  ch: ['E3',  'B3',  'F#4', 'G#4','B4'],  cello: ['E3',  'B3'],  horn: 'B3'  },
    { bass: 'B1',  lh: ['B1',  'F#2'], rh: ['C#4', 'D#4','A4'],  ch: ['B2',  'F#3', 'C#4', 'D#4','A4'],  cello: ['B2',  'F#3'], horn: 'F#3' },
    { bass: 'A1',  lh: ['A1',  'E2'],  rh: ['B3',  'C#4','E4'],  ch: ['A2',  'E3',  'B3',  'C#4','E4'],  cello: ['A2',  'E3'],  horn: 'E3'  },
    { bass: 'G#1', lh: ['G#1', 'D#2'], rh: ['G#3', 'B3', 'D#4'], ch: ['G#2', 'D#3', 'G#3', 'B3', 'D#4'], cello: ['G#2', 'D#3'], horn: 'D#3' },
  ];

  // Movement I (0..32): Intimate dry-leaning piano — natural block chords & two-hand splits
  const st1 = ['block', 'split', 'block', 'roll', 'double', 'block', 'split', 'block'];
  for (let rep = 0; rep < 2; rep++) {
    progA.forEach((p, i) => {
      const b = rep * 16 + i * 4;
      addNaturalPiano(c, p, b, st1[rep * 4 + i], rep ? 0.74 : 0.66, 0.48);
      if (rep === 1) c.drone('contrabassSub', b + 0.2, 4.0, p.bass, { vel: 0.58, gain: 0.36, drive: 0.0 });
    });
  }
  c.melody('grandPianoRaw', 1.25, [
    ['G#5', 2.0, 0.72], ['F#5', 1.0, 0.66], ['E5', 2.75, 0.70], [null, 2.0],
    ['D#5', 2.0, 0.68], ['C#5', 2.0, 0.72], ['B4', 3.0, 0.64], [null, 1.0],
    ['E5', 1.5, 0.74], ['F#5', 0.5, 0.70], ['G#5', 2.0, 0.78], ['E5', 2.0, 0.72], [null, 2.0],
    ['F#5', 1.5, 0.74], ['E5', 1.0, 0.70], ['D#5', 1.5, 0.72], ['C#5', 3.0, 0.74], [null, 1.0],
  ], { gain: 0.48, pan: 0.12 });

  // Movement II (32..64): Drenched background Cello, Contrabass & weeping Solo Violin bloom out of the fog
  const st2 = ['block', 'block', 'split', 'roll', 'block', 'double', 'block', 'split'];
  for (let rep = 0; rep < 2; rep++) {
    progA.forEach((p, i) => {
      const b = 32 + rep * 16 + i * 4;
      addNaturalPiano(c, p, b, st2[rep * 4 + i], 0.72, 0.44);
      c.drone('contrabassSub', b, 4.2, p.bass, { vel: 0.74, gain: 0.42, drive: 0.0 });
      c.chord('soloCello', b + 0.1, 4.1, p.cello, { vel: 0.78, gain: 0.44, drive: 0.0 });
      if (i % 2 === 0) c.note('concertHarpSpace', b + 2.0, 4.0, p.rh[2], { vel: 0.58, gain: 0.34, drive: 0.0 });
    });
  }
  c.melody('soloViolin', 32.5, [
    ['E5', 2.5, 0.78], ['D#5', 1.5, 0.74], ['C#5', 3.0, 0.80], [null, 1.0],
    ['A4', 2.0, 0.74], ['B4', 1.5, 0.78], ['C#5', 2.5, 0.82], ['G#4', 2.0, 0.72],
    ['G#5', 2.0, 0.86], ['A5', 1.0, 0.84], ['G#5', 1.0, 0.80], ['E5', 2.5, 0.84], ['C#5', 1.5, 0.78],
    ['F#5', 2.0, 0.86], ['E5', 1.0, 0.82], ['D#5', 1.0, 0.78], ['C#5', 3.0, 0.82],
  ], { gain: 0.54, drive: 0.0 });

  // Movement III (64..96): Dream opens wide — Emaj9/Badd9 bittersweet lift with huge French Horn & high piano sparkles
  for (let rep = 0; rep < 2; rep++) {
    progB.forEach((p, i) => {
      const b = 64 + rep * 16 + i * 4;
      addNaturalPiano(c, p, b, i === 3 ? 'roll' : 'huge', 0.78, 0.44);
      c.drone('contrabassSub', b, 4.2, p.bass, { vel: 0.82, gain: 0.46, drive: 0.0 });
      c.chord('soloCello', b, 4.1, p.cello, { vel: 0.84, gain: 0.44, drive: 0.0 });
      c.note('frenchHornEpic', b + 0.25, 3.8, p.horn, { vel: 0.82, gain: 0.44, drive: 0.0 });
    });
  }
  c.melody('soloViolin', 64.0, [
    ['B5', 2.0, 0.88], ['G#5', 1.0, 0.84], ['F#5', 1.0, 0.82], ['E5', 2.5, 0.86], ['F#5', 1.5, 0.84],
    ['G#5', 2.0, 0.88], ['A5', 1.0, 0.86], ['G#5', 1.0, 0.82], ['F#5', 3.0, 0.84], [null, 1.0],
    ['B5', 2.0, 0.92], ['C#6', 1.0, 0.90], ['B5', 1.0, 0.86], ['G#5', 2.0, 0.88], ['E5', 2.0, 0.84],
    ['F#5', 2.0, 0.88], ['G#5', 1.0, 0.86], ['F#5', 1.0, 0.82], ['D#5', 3.0, 0.84],
  ], { gain: 0.56, drive: 0.0 });

  // Movement IV (96..128): Massive Evolving Apex — Full 2-octave simultaneous chords, Timpani, Horns, High Violin & Starlight Piano
  for (let rep = 0; rep < 2; rep++) {
    progA.forEach((p, i) => {
      const b = 96 + rep * 16 + i * 4;
      addNaturalPiano(c, p, b, 'huge', 0.88, 0.48);
      c.drone('contrabassSub', b, 4.2, p.bass, { vel: 0.90, gain: 0.50, drive: 0.0 });
      c.chord('soloCello', b, 4.1, p.cello, { vel: 0.88, gain: 0.46, drive: 0.0 });
      c.note('frenchHornEpic', b + 0.15, 3.8, p.horn, { vel: 0.88, gain: 0.46, drive: 0.0 });
      if (rep === 1) c.note('timpaniThunder', b, 3.0, p.bass, { vel: 0.72, gain: 0.34, drive: 0.0 });
      // High crystalline starlight piano octave shimmer on beat 2.5
      c.note('grandPianoRaw', b + 2.5, 3.0, p.rh[2], { vel: 0.60, gain: 0.36, pan: 0.28 });
    });
  }
  c.melody('soloViolin', 96.0, [
    ['G#5', 2.0, 0.92], ['A5', 1.0, 0.90], ['G#5', 1.0, 0.86], ['E5', 2.5, 0.90], ['C#5', 1.5, 0.84],
    ['F#5', 2.0, 0.92], ['E5', 1.0, 0.88], ['D#5', 1.0, 0.84], ['C#5', 3.0, 0.88], ['B4', 1.0, 0.80],
    ['C#6', 2.5, 0.94], ['B5', 1.5, 0.90], ['G#5', 2.5, 0.90], ['E5', 1.5, 0.84],
    ['F#5', 2.0, 0.90], ['G#5', 1.0, 0.88], ['F#5', 1.0, 0.84], ['E5', 3.0, 0.86],
  ], { gain: 0.58, drive: 0.0 });

  // Movement V (128..152): Dissolving into endless quiet reverb
  c.chord('grandPianoRaw', 128, 6.0, ['A2', 'E3', 'B3', 'C#4', 'G#4'], { strum: 0.015, vel: 0.64, gain: 0.42 });
  c.drone('contrabassSub', 128, 6.0, 'A1', { vel: 0.56, gain: 0.36, drive: 0.0 });
  c.chord('grandPianoRaw', 134, 6.0, ['F#2', 'C#3', 'G#3', 'A3', 'E4'], { strum: 0.018, vel: 0.60, gain: 0.40 });
  c.note('soloViolin', 135, 5.0, 'E5', { vel: 0.64, gain: 0.42, drive: 0.0 });
  c.chord('grandPianoRaw', 140, 9.0, ['C#2', 'G#2', 'C#3', 'E3', 'B3', 'D#4', 'G#4'], { strum: 0.025, vel: 0.66, gain: 0.46 });
  c.drone('contrabassSub', 140, 9.0, 'C#2', { vel: 0.58, gain: 0.38, drive: 0.0 });
  c.note('soloViolin', 142, 7.0, 'G#5', { vel: 0.58, gain: 0.38, drive: 0.0 });

  return c.toTrack();
}

function buildAutumnCathedral() {
  // Song 2 — Autumn Cathedral (D minor, 52 BPM, 152 beats ≈ 3:00!)
  // Keeps the beloved Autumn Cathedral chords & melodies, starts with intimate dry-ish piano,
  // then swells into MASSIVE drenched cathedral reverb + stereo delay + 5 evolving movements!
  const c = createComposition({
    id: 'autumnCathedral',
    name: 'Autumn Cathedral — Full 3-Min Lush Cathedral Symphony (Overworld • D minor)',
    genre: 'Full-Length Symphonic Cathedral Orchestra',
    biome: 'overworld',
    bpm: 52,
    key: 'D minor',
    irFile: 'matrix-reverb3.mp3',
    reverbWet: 0.50,
    bgReverbWet: 0.90,
    reverbDamp: 4600,
    reverbTail: 7.5,
    delayWet: 0.26,
    delayFb: 0.42,
    exportFile: 'song-02-overworld-autumn-cathedral.wav',
  });

  const prog = [
    { bass: 'D2',  lh: ['D2', 'A2'],  rh: ['E4', 'F4', 'A4'],  ch: ['D3', 'A3', 'E4', 'F4', 'A4'], cello: ['D3', 'A3'], horn: 'A3' },
    { bass: 'Bb1', lh: ['Bb1','F2'],  rh: ['C4', 'D4', 'A4'],  ch: ['Bb2','F3', 'C4', 'D4', 'A4'], cello: ['Bb2','F3'], horn: 'F3' },
    { bass: 'G1',  lh: ['G1', 'D2'],  rh: ['A3', 'Bb3','F4'],  ch: ['G2', 'D3', 'A3', 'Bb3','F4'], cello: ['G2', 'D3'], horn: 'D3' },
    { bass: 'A1',  lh: ['A1', 'E2'],  rh: ['G3', 'C#4','E4'],  ch: ['A2', 'E3', 'G3', 'C#4','E4'], cello: ['A2', 'E3'], horn: 'E3' },
  ];
  const bridge = [
    { bass: 'F1',  lh: ['F1', 'C2'],  rh: ['G3', 'A3', 'E4'],  ch: ['F2', 'C3', 'G3', 'A3', 'E4'], cello: ['F2', 'C3'], horn: 'C3' }, // Fmaj9
    { bass: 'C2',  lh: ['C2', 'G2'],  rh: ['D4', 'E4', 'B4'],  ch: ['C3', 'G3', 'D4', 'E4', 'B4'], cello: ['C3', 'G3'], horn: 'G3' }, // Cmaj9
    { bass: 'Bb1', lh: ['Bb1','F2'],  rh: ['C4', 'D4', 'A4'],  ch: ['Bb2','F3', 'C4', 'D4', 'A4'], cello: ['Bb2','F3'], horn: 'F3' }, // Bbmaj9
    { bass: 'A1',  lh: ['A1', 'E2'],  rh: ['G3', 'C#4','E4'],  ch: ['A2', 'E3', 'G3', 'C#4','E4'], cello: ['A2', 'E3'], horn: 'E3' }, // A7
  ];

  // Movement I (0..32): Intimate foreground Salamander Piano + warm distant Cello
  const st1 = ['block', 'split', 'block', 'roll', 'double', 'block', 'split', 'block'];
  for (let rep = 0; rep < 2; rep++) {
    prog.forEach((p, i) => {
      const b = rep * 16 + i * 4;
      addNaturalPiano(c, p, b, st1[rep * 4 + i], 0.72, 0.48);
      if (rep === 1) c.note('soloCello', b + 0.1, 4.0, p.cello[0], { vel: 0.76, gain: 0.42, drive: 0.0 });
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
  ], { gain: 0.50, drive: 0.0 });

  // Movement II (32..64): Soaring Solo Violin over drenched Strings, Contrabass & French Horn
  for (let rep = 0; rep < 2; rep++) {
    prog.forEach((p, i) => {
      const b = 32 + rep * 16 + i * 4;
      addNaturalPiano(c, p, b, i % 2 === 0 ? 'block' : 'split', 0.76, 0.44);
      c.drone('contrabassSub', b, 4.2, p.bass, { vel: 0.82, gain: 0.44, drive: 0.0 });
      c.chord('soloCello', b, 4.1, p.cello, { vel: 0.82, gain: 0.42, drive: 0.0 });
      if (rep === 1) c.note('frenchHornEpic', b + 0.2, 3.7, p.horn, { vel: 0.82, gain: 0.42, drive: 0.0 });
    });
  }
  const vTheme = [
    ['D5', 1.5, 0.88], ['E5', 0.5, 0.84], ['F5', 1.5, 0.90], ['E5', 0.5, 0.84],
    ['D5', 1.5, 0.86], ['Bb4', 0.5, 0.82], ['A4', 2.0, 0.84],
    ['G5', 1.5, 0.90], ['F5', 0.5, 0.86], ['E5', 1.0, 0.84], ['D5', 1.0, 0.82],
    ['C#5', 2.5, 0.88], ['E5', 0.75, 0.84], ['D5', 0.75, 0.86],
  ];
  c.melody('soloViolin', 32.0, vTheme, { gain: 0.54, drive: 0.0 });
  c.melody('soloViolin', 48.0, vTheme, { gain: 0.56, drive: 0.0 });

  // Movement III (64..96): Golden Autumn Bridge (Fmaj9 -> Cmaj9 -> Bbmaj9 -> A7) — huge cathedral swell!
  for (let rep = 0; rep < 2; rep++) {
    bridge.forEach((p, i) => {
      const b = 64 + rep * 16 + i * 4;
      addNaturalPiano(c, p, b, 'huge', 0.82, 0.46);
      c.drone('contrabassSub', b, 4.2, p.bass, { vel: 0.86, gain: 0.46, drive: 0.0 });
      c.chord('soloCello', b, 4.1, p.cello, { vel: 0.86, gain: 0.44, drive: 0.0 });
      c.note('frenchHornEpic', b + 0.15, 3.8, p.horn, { vel: 0.86, gain: 0.44, drive: 0.0 });
      if (i % 2 === 0) c.note('concertHarpSpace', b + 2.0, 3.8, p.rh[2], { vel: 0.64, gain: 0.34, drive: 0.0 });
    });
  }
  c.melody('soloViolin', 64.0, [
    ['A5', 2.0, 0.90], ['G5', 1.0, 0.86], ['F5', 1.0, 0.84], ['E5', 2.5, 0.88], ['G5', 1.5, 0.86],
    ['F5', 2.0, 0.90], ['D5', 2.0, 0.84], ['E5', 3.0, 0.88], ['A4', 1.0, 0.80],
    ['C6', 2.0, 0.94], ['B5', 1.0, 0.90], ['A5', 1.0, 0.88], ['G5', 2.0, 0.90], ['E5', 2.0, 0.86],
    ['F5', 2.0, 0.92], ['G5', 1.0, 0.90], ['F5', 1.0, 0.86], ['E5', 3.0, 0.90],
  ], { gain: 0.56, drive: 0.0 });

  // Movement IV (96..128): Full Symphonic Cathedral Climax with Timpani & Huge Simultaneous Chords
  for (let rep = 0; rep < 2; rep++) {
    prog.forEach((p, i) => {
      const b = 96 + rep * 16 + i * 4;
      addNaturalPiano(c, p, b, 'huge', 0.88, 0.48);
      c.drone('contrabassSub', b, 4.2, p.bass, { vel: 0.92, gain: 0.50, drive: 0.0 });
      c.note('timpaniThunder', b, 2.6, p.bass === 'Bb1' ? 'A2' : p.bass, { vel: 0.84, gain: 0.40, drive: 0.0 });
      c.chord('soloCello', b, 4.1, p.cello, { vel: 0.88, gain: 0.46, drive: 0.0 });
      c.note('frenchHornEpic', b + 0.15, 3.8, p.horn, { vel: 0.88, gain: 0.46, drive: 0.0 });
    });
  }
  c.melody('soloViolin', 96.0, [
    ['A5', 2.0, 0.94], ['Bb5', 1.0, 0.92], ['A5', 1.0, 0.88], ['F5', 2.0, 0.90], ['D5', 2.0, 0.86],
    ['G5', 2.0, 0.92], ['F5', 1.0, 0.88], ['E5', 1.0, 0.86], ['E5', 3.0, 0.90], ['A4', 1.0, 0.82],
  ], { gain: 0.58, drive: 0.0 });
  c.melody('soloViolin', 112.0, vTheme, { gain: 0.58, drive: 0.0 });

  // Movement V (128..152): Quiet Reflective Cathedral Finale
  c.chord('grandPianoRaw', 128, 6.0, ['Bb2', 'F3', 'C4', 'D4', 'A4'], { strum: 0.015, vel: 0.66, gain: 0.44 });
  c.chord('grandPianoRaw', 134, 6.0, ['A2', 'E3', 'G3', 'C#4', 'E4'], { strum: 0.015, vel: 0.62, gain: 0.42 });
  c.chord('grandPianoRaw', 140, 9.0, ['D2', 'A2', 'D3', 'F3', 'A3', 'D4', 'F4'], { strum: 0.025, vel: 0.70, gain: 0.48 });
  c.drone('contrabassSub', 140, 9.0, 'D2', { vel: 0.62, gain: 0.40, drive: 0.0 });
  c.note('soloViolin', 141, 7.5, 'D5', { vel: 0.66, gain: 0.42, drive: 0.0 });

  return c.toTrack();
}

function buildNetherVastFurnace() {
  // Song 3 — The Nether: VAST FURNACE (C# Phrygian / Moll, 40 BPM, 108 beats ≈ 2:45!)
  // ZERO arpeggios! HUGE, SLOW, MASSIVE simultaneous moll/Phrygian block chords struck every 6 beats,
  // drenched in cavernous real Berlin Tunnel + Cosmic Space reverb — vast, dark, ancient, oppressive!
  const c = createComposition({
    id: 'obsidianDirgeNether',
    name: 'Vast Furnace — The Nether (Huge Slow Block Chords & Cavern Reverb • C# Phrygian)',
    genre: 'Nether Monumental Dark Ambient',
    biome: 'nether',
    bpm: 40,
    key: 'C# Phrygian / Moll',
    irFile: 'berlin_tunnel_ir.wav',
    reverbWet: 0.72,
    bgReverbWet: 0.94,
    reverbDamp: 3000,
    reverbTail: 9.0,
    delayWet: 0.34,
    delayFb: 0.50,
    exportFile: 'song-03-nether-obsidian-dirge.wav',
  });

  // Massive 6-note monumental dark moll & Phrygian bII block chords (ZERO arpeggios!)
  const chords = [
    { bass: 'C#1', timp: 'C#2', piano: ['C#2','G#2','C#3','E3','G#3','D4'], cello: ['C#2','G#2','E3'], horn: ['C#3','G#3'] }, // C#m(b9)
    { bass: 'D1',  timp: 'D2',  piano: ['D2', 'A2', 'D3', 'F#3','A3','C#4'],cello: ['D2', 'A2', 'F#3'],horn: ['D3', 'A3']  }, // Dmaj7 (Phrygian doom)
    { bass: 'A1',  timp: 'A2',  piano: ['A1', 'E2', 'A2', 'C#3','E3','B3'], cello: ['A1', 'E2', 'C#3'],horn: ['A2', 'E3']  }, // Amaj9
    { bass: 'G#1', timp: 'G#2', piano: ['G#1','D#2','G#2','B2', 'D#3','A3'],cello: ['G#1','D#2','B2'], horn: ['G#2','D#3'] }, // G#m(b9)
  ];

  // Act I (0..24): Colossal slow piano + sub contrabass block chords every 6 beats in an infinite cavern
  chords.forEach((ch, i) => {
    const b = i * 6;
    c.chord('grandPianoRaw', b, 6.2, ch.piano, { strum: 0.015, vel: 0.78, gain: 0.50 });
    c.drone('contrabassSub', b + 0.05, 6.0, ch.bass, { vel: 0.88, gain: 0.54, drive: 0.14 });
  });

  // Act II (24..48): Deep Cello wall + low distant French Horn chords join the giant hits
  chords.forEach((ch, i) => {
    const b = 24 + i * 6;
    c.chord('grandPianoRaw', b, 6.2, ch.piano, { strum: 0.014, vel: 0.84, gain: 0.50 });
    c.drone('contrabassSub', b, 6.2, ch.bass, { vel: 0.92, gain: 0.56, drive: 0.18 });
    c.chord('soloCello', b + 0.1, 6.0, ch.cello, { strum: 0.02, vel: 0.84, gain: 0.46, drive: 0.14 });
    c.chord('frenchHornEpic', b + 0.4, 5.4, ch.horn, { strum: 0.02, vel: 0.80, gain: 0.44, drive: 0.12 });
  });

  // Act III (48..72): Monumental Nether Climax — booming Timpani + huge block chords + slow weeping solo violin sustained tones
  const violinLong = ['G#4', 'A4', 'E5', 'D#5'];
  chords.forEach((ch, i) => {
    const b = 48 + i * 6;
    c.chord('grandPianoRaw', b, 6.4, ch.piano, { strum: 0.012, vel: 0.90, gain: 0.52 });
    c.drone('contrabassSub', b, 6.2, ch.bass, { vel: 0.96, gain: 0.58, drive: 0.22 });
    c.note('timpaniThunder', b, 4.5, ch.timp, { vel: 0.88, gain: 0.48, drive: 0.14 });
    c.chord('soloCello', b + 0.08, 6.0, ch.cello, { strum: 0.02, vel: 0.88, gain: 0.48, drive: 0.16 });
    c.chord('frenchHornEpic', b + 0.25, 5.6, ch.horn, { strum: 0.02, vel: 0.86, gain: 0.46, drive: 0.14 });
    c.note('soloViolin', b + 1.2, 4.8, violinLong[i], { vel: 0.78, gain: 0.46, drive: 0.06 });
  });

  // Act IV (72..96): Slow cavernous decay — huge final chords dissolving into the abyss
  c.chord('grandPianoRaw', 72, 7.5, chords[1].piano, { strum: 0.018, vel: 0.74, gain: 0.48 });
  c.drone('contrabassSub', 72, 7.5, 'D1', { vel: 0.84, gain: 0.52, drive: 0.14 });
  c.chord('soloCello', 72.2, 7.2, chords[1].cello, { vel: 0.76, gain: 0.44, drive: 0.10 });

  c.chord('grandPianoRaw', 80, 12.0, chords[0].piano, { strum: 0.022, vel: 0.80, gain: 0.52 });
  c.drone('contrabassSub', 80, 12.0, 'C#1', { vel: 0.88, gain: 0.54, drive: 0.16 });
  c.note('timpaniThunder', 80, 6.0, 'C#2', { vel: 0.86, gain: 0.46, drive: 0.12 });
  c.chord('frenchHornEpic', 80.5, 10.0, chords[0].horn, { vel: 0.74, gain: 0.42, drive: 0.10 });

  return c.toTrack();
}

function buildStarlightVoidEnd() {
  // Song 4 — The End: TRUE STARLIGHT VOID (F# minor / Lydian Cosmic Space, 36 BPM, 96 beats ≈ 2:50!)
  // ZERO arpeggios! Ultra-sparse crystalline high starlight piano drops + glacial 6-note simultaneous space chords
  // floating in 92% WET endless cosmic space reverb + ghostly distant high violin harmonics & sub gravity waves!
  const c = createComposition({
    id: 'starlightVoidEnd',
    name: 'Starlight Void — True Cosmic Space Score (The End • F# minor)',
    genre: 'The End / Infinite Cosmic Void',
    biome: 'end',
    bpm: 36,
    key: 'F# minor / Cosmic Lydian',
    irFile: 'cosmic-ping-long.mp3',
    reverbWet: 0.68,
    bgReverbWet: 0.94,
    reverbDamp: 4400,
    reverbTail: 10.0,
    delayWet: 0.42,
    delayFb: 0.56,
    exportFile: 'song-04-end-starlight-void.wav',
  });

  // Vast, weightless 4-octave simultaneous space chords (struck together, hanging in pure void for 6 beats!)
  const spaceChords = [
    { bass: 'F#1', ch: ['F#2', 'C#3', 'G#3', 'A3',  'E4',  'C#5'], stars: ['F#6', 'C#6', 'G#5'], violin: 'C#6', horn: 'C#3' }, // F#m9
    { bass: 'D1',  ch: ['D2',  'A2',  'E3',  'F#3', 'C#4', 'G#4'], stars: ['E6',  'A5',  'C#6'], violin: 'A5',  horn: 'A2'  }, // Dmaj9#11
    { bass: 'B1',  ch: ['B2',  'F#3', 'C#4', 'D4',  'A4',  'F#5'], stars: ['F#6', 'D6',  'A5'],  violin: 'F#5', horn: 'F#3' }, // Bm9
    { bass: 'C#1', ch: ['C#2', 'G#2', 'D#3', 'E3',  'B3',  'G#4'], stars: ['G#6', 'E6',  'B5'],  violin: 'G#5', horn: 'G#2' }, // C#m9
  ];

  // Act I (0..24): Pure Black Starlight — sparse single crystalline high piano drops + huge floating space chords
  spaceChords.forEach((sc, i) => {
    const b = i * 6;
    c.chord('grandPianoRaw', b, 6.2, sc.ch, { strum: 0.018, vel: 0.60, gain: 0.44 });
    // Single isolated starlight drops echoing across the void
    c.note('grandPianoRaw', b + 2.2, 4.0, sc.stars[0], { vel: 0.54, gain: 0.36, pan: -0.35 });
    c.note('grandPianoRaw', b + 4.4, 3.8, sc.stars[1], { vel: 0.46, gain: 0.32, pan: 0.38 });
  });

  // Act II (24..48): Deep Gravity Contrabass & Ghostly Distant Violin harmonics drift through the void
  spaceChords.forEach((sc, i) => {
    const b = 24 + i * 6;
    c.chord('grandPianoRaw', b, 6.4, sc.ch, { strum: 0.016, vel: 0.68, gain: 0.44 });
    c.drone('contrabassSub', b + 0.1, 6.2, sc.bass, { vel: 0.78, gain: 0.46, drive: 0.0 });
    c.note('soloViolin', b + 1.0, 5.2, sc.violin, { vel: 0.64, gain: 0.42, drive: 0.0 });
    c.note('concertHarpSpace', b + 3.5, 4.8, sc.stars[2], { vel: 0.54, gain: 0.34, drive: 0.0, pan: -0.4 });
  });

  // Act III (48..72): Infinite Cosmic Horizon — drenched Cello + French Horn + Huge Space Piano Chords + High Starlight
  spaceChords.forEach((sc, i) => {
    const b = 48 + i * 6;
    c.chord('grandPianoRaw', b, 6.5, [sc.bass, ...sc.ch], { strum: 0.016, vel: 0.78, gain: 0.48 });
    c.drone('contrabassSub', b, 6.4, sc.bass, { vel: 0.86, gain: 0.50, drive: 0.0 });
    c.chord('soloCello', b + 0.15, 6.0, [sc.ch[0], sc.ch[1]], { strum: 0.02, vel: 0.76, gain: 0.44, drive: 0.0 });
    c.note('frenchHornEpic', b + 0.6, 5.4, sc.horn, { vel: 0.74, gain: 0.42, drive: 0.0 });
    c.note('soloViolin', b + 1.5, 5.0, sc.violin, { vel: 0.76, gain: 0.46, drive: 0.0 });
    c.note('grandPianoRaw', b + 3.8, 4.2, sc.stars[0], { vel: 0.58, gain: 0.38, pan: 0.32 });
  });

  // Act IV (72..92): Dissolving into pure weightless starlight & 10s void reverb tail
  c.chord('grandPianoRaw', 72, 7.5, spaceChords[1].ch, { strum: 0.020, vel: 0.60, gain: 0.42 });
  c.note('grandPianoRaw', 75.5, 5.0, 'E6', { vel: 0.48, gain: 0.34, pan: -0.3 });

  c.chord('grandPianoRaw', 80, 12.0, spaceChords[0].ch, { strum: 0.025, vel: 0.64, gain: 0.46 });
  c.drone('contrabassSub', 80, 11.0, 'F#1', { vel: 0.64, gain: 0.40, drive: 0.0 });
  c.note('soloViolin', 82.0, 9.0, 'C#6', { vel: 0.56, gain: 0.38, drive: 0.0 });
  c.note('grandPianoRaw', 85.0, 7.0, 'F#6', { vel: 0.46, gain: 0.34, pan: 0.35 });

  return c.toTrack();
}

export const FULL_SONGS = {
  dreamingInMoll: buildDreamingInMoll(),
  autumnCathedral: buildAutumnCathedral(),
  obsidianDirgeNether: buildNetherVastFurnace(),
  starlightVoidEnd: buildStarlightVoidEnd(),
};
