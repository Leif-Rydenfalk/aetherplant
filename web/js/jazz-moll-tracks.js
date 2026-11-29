// 3 Full-Length Dark Jazz-Moll Tracks (Bill Evans / Bohren & der Club of Gore / Esbjörn Svensson vibe)
// Rich extended dark moll harmony: m(maj9), m11, m7b5, 7(b9,#9,b13), maj9(#11), tritone substitutions!
// Intimate foreground Salamander Grand Piano + HUGE drenched Contrabass, Cello, Violin & French Horn!

import { createComposition } from './composer.js';

function jazzPianoBar(c, ch, b, style, vel = 0.72, gain = 0.48) {
  if (style === 'block') {
    c.chord('grandPianoRaw', b, 4.3, ch.voicing, { strum: 0.014, vel, gain });
  } else if (style === 'antic') {
    // Jazz syncopation: bass on beat 1, upper voicing anticipates on beat 1.5, soft ghost re-strike on beat 3.5!
    c.note('grandPianoRaw', b, 4.2, ch.bass, { vel: vel * 0.92, gain: gain * 0.94, pan: -0.20 });
    c.chord('grandPianoRaw', b + 0.5, 3.6, ch.upper, { strum: 0.016, vel: vel * 0.90, gain: gain * 0.90, pan: 0.14 });
    c.chord('grandPianoRaw', b + 3.25, 1.4, ch.upper.slice(1), { strum: 0.015, vel: vel * 0.54, gain: gain * 0.65, pan: 0.18 });
  } else if (style === 'split') {
    c.chord('grandPianoRaw', b, 4.2, [ch.bass, ch.voicing[1]], { strum: 0.012, vel: vel * 0.92, gain: gain * 0.92, pan: -0.18 });
    c.chord('grandPianoRaw', b + 1.0, 3.2, ch.upper, { strum: 0.018, vel: vel * 0.88, gain: gain * 0.88, pan: 0.16 });
  } else {
    c.spaceChord('grandPianoRaw', b, 4.4, ch.voicing, { strum: 0.11, vel: vel * 0.95, gain });
  }
}

function buildMidnightNoirMoll() {
  // Song 5 — Midnight Noir in C Moll (52 BPM, 136 beats ≈ 2:42!)
  // Extended dark jazz-moll: Cm(maj9) -> Am7(b5) -> Abmaj9(#11) -> G7(b9,b13) -> Fm11 -> Db7(#11) tritone sub -> Cm11!
  const c = createComposition({
    id: 'midnightNoirMoll',
    name: 'Midnight Noir in C Moll — Dark Jazz Piano & Strings (Jazz Moll • C minor)',
    genre: 'Dark Jazz Moll / Noir Orchestra',
    biome: 'overworld',
    bpm: 52,
    key: 'C minor / Jazz Altered',
    irFile: 'matrix-reverb3.mp3',
    exportFile: 'song-05-jazz-midnight-noir-moll.wav',
  });

  const prog = [
    { bass: 'C2',  voicing: ['C2','G2','B2','D3','Eb3','G3'],   upper: ['B3','D4','Eb4','G4'],  cello: ['C3','G3'],  horn: 'B3'  }, // Cm(maj9) — pure noir!
    { bass: 'A1',  voicing: ['A1','G2','C3','Eb3','G3'],        upper: ['G3','C4','Eb4','G4'],  cello: ['A2','Eb3'], horn: 'G3'  }, // Am7(b5)
    { bass: 'Ab1', voicing: ['Ab1','Eb2','G2','Bb2','C3','D3'], upper: ['G3','Bb3','C4','D4'],  cello: ['Ab2','Eb3'],horn: 'D4'  }, // Abmaj9(#11)
    { bass: 'G1',  voicing: ['G1','F2','Ab2','B2','Eb3'],       upper: ['F3','Ab3','B3','Eb4'], cello: ['G2','F3'],  horn: 'Eb4' }, // G7(b9,b13) altered!
    { bass: 'F1',  voicing: ['F1','C2','Eb2','G2','Ab2','Bb2'], upper: ['Eb3','G3','Ab3','Bb3'],cello: ['F2','C3'],  horn: 'G3'  }, // Fm11
    { bass: 'Db2', voicing: ['Db2','Cb3','F3','G3','Bb3'],      upper: ['F3','G3','B3','Eb4'],  cello: ['Db3','F3'], horn: 'G3'  }, // Db7(#11) tritone sub!
    { bass: 'D2',  voicing: ['D2','Ab2','C3','F3','G3'],        upper: ['Ab3','C4','F4','G4'],  cello: ['D3','Ab3'], horn: 'F3'  }, // Dm7(b5,11)
    { bass: 'G1',  voicing: ['G1','F2','Ab2','B2','E3'],        upper: ['F3','Ab3','B3','E4'],  cello: ['G2','B2'],  horn: 'Ab3' }, // G7(b9,13)
  ];

  // Movement I (0..32): Intimate late-night Bill Evans jazz piano + breathing contrabass
  const st1 = ['block','antic','split','block','antic','roll','split','block'];
  prog.forEach((ch, i) => {
    const b = i * 4;
    jazzPianoBar(c, ch, b, st1[i], 0.72, 0.48);
    if (i >= 4) {
      c.drone('contrabassSub', b, 2.2, ch.bass, { vel: 0.74, gain: 0.42, drive: 0.0 });
      c.note('contrabassSub', b + 2.5, 1.5, ch.cello[1], { vel: 0.62, gain: 0.36, drive: 0.0 });
    }
  });
  // Expressive, improvisational dark jazz-moll piano melody (chromatic approaches & b5 blue notes!)
  c.melody('grandPianoRaw', 1.5, [
    ['G5', 1.25, 0.76], ['F#5', 0.5, 0.70], ['G5', 0.75, 0.78], ['Eb5', 1.5, 0.74],
    ['D5', 1.0, 0.72], ['C5', 1.0, 0.70], ['Eb5', 1.5, 0.76], [null, 0.5],
    ['D5', 1.5, 0.78], ['C5', 0.75, 0.72], ['Bb4', 0.75, 0.70], ['Ab4', 1.0, 0.74],
    ['B4', 1.5, 0.80], ['Eb5', 1.0, 0.76], ['D5', 1.5, 0.72],
    ['C5', 1.0, 0.76], ['Bb4', 0.75, 0.72], ['Ab4', 0.75, 0.70], ['G4', 1.5, 0.74],
    ['Gb4', 1.25, 0.76], ['F4', 0.75, 0.72], ['Eb4', 2.0, 0.74],
    ['F4', 1.0, 0.72], ['Ab4', 1.0, 0.76], ['C5', 1.5, 0.80], [null, 0.5],
    ['B4', 2.0, 0.78], ['Ab4', 1.0, 0.72], ['G4', 1.0, 0.70],
  ], { gain: 0.50, pan: 0.14 });

  // Movement II (32..64): Drenched Noir Solo Violin & Cello join with smoky French Horn pads!
  prog.forEach((ch, i) => {
    const b = 32 + i * 4;
    jazzPianoBar(c, ch, b, i % 2 === 0 ? 'antic' : 'block', 0.76, 0.44);
    c.drone('contrabassSub', b, 3.0, ch.bass, { vel: 0.82, gain: 0.46, drive: 0.0 });
    c.note('contrabassSub', b + 3.0, 1.1, ch.cello[1], { vel: 0.68, gain: 0.38, drive: 0.0 });
    c.chord('soloCello', b + 0.1, 3.9, ch.cello, { vel: 0.78, gain: 0.42, drive: 0.0 });
    if (i % 2 === 1) c.note('frenchHornEpic', b + 0.4, 3.4, ch.horn, { vel: 0.74, gain: 0.40, drive: 0.0 });
  });
  c.melody('soloViolin', 32.75, [
    ['B5', 1.75, 0.82], ['C6', 0.75, 0.86], ['G5', 1.5, 0.80],
    ['Gb5', 1.5, 0.84], ['Eb5', 1.5, 0.78], ['D5', 1.0, 0.76],
    ['D5', 2.0, 0.84], ['C5', 1.0, 0.78], ['Bb4', 1.0, 0.76],
    ['Ab4', 1.5, 0.82], ['B4', 1.5, 0.84], ['D5', 1.0, 0.80],
    ['Eb5', 2.0, 0.86], ['F5', 1.0, 0.84], ['G5', 1.0, 0.82],
    ['Gb5', 2.0, 0.88], ['F5', 1.0, 0.82], ['Eb5', 1.0, 0.78],
    ['D5', 1.5, 0.82], ['C5', 1.0, 0.78], ['Ab4', 1.5, 0.76],
    ['B4', 2.5, 0.84], ['D5', 1.5, 0.80],
  ], { gain: 0.54, drive: 0.0 });

  // Movement III (64..96): Deep Experimental Jazz-Moll Climax — Smoky French Horn Solo + Piano Counterpoint + Full Strings
  prog.forEach((ch, i) => {
    const b = 64 + i * 4;
    jazzPianoBar(c, ch, b, i === 5 ? 'roll' : 'block', 0.84, 0.46);
    c.drone('contrabassSub', b, 4.1, ch.bass, { vel: 0.88, gain: 0.48, drive: 0.02 });
    c.chord('soloCello', b, 4.0, ch.cello, { vel: 0.86, gain: 0.44, drive: 0.02 });
    c.note('frenchHornEpic', b + 0.2, 3.6, ch.horn, { vel: 0.84, gain: 0.46, drive: 0.02 });
  });
  c.melody('soloViolin', 64.5, [
    ['D6', 1.5, 0.90], ['C6', 0.75, 0.86], ['B5', 1.25, 0.88], ['G5', 1.5, 0.82],
    ['Gb5', 1.5, 0.88], ['G5', 0.75, 0.84], ['Eb5', 1.75, 0.82],
    ['D5', 2.0, 0.86], ['Eb5', 1.0, 0.84], ['G5', 1.0, 0.86],
    ['Ab5', 1.5, 0.90], ['G5', 1.0, 0.84], ['F5', 1.5, 0.82],
    ['Eb5', 2.0, 0.88], ['D5', 1.0, 0.82], ['C5', 1.0, 0.80],
    ['Db5', 1.5, 0.88], ['Eb5', 1.0, 0.84], ['G5', 1.5, 0.86],
    ['F5', 2.0, 0.88], ['Eb5', 1.0, 0.82], ['D5', 1.0, 0.80],
    ['B4', 2.5, 0.86], ['C5', 1.5, 0.82],
  ], { gain: 0.56, drive: 0.0 });

  // Movement IV (96..124): Midnight Resolution — Cm(maj9) lingering in dark reverb
  c.chord('grandPianoRaw', 96, 6.0, prog[4].voicing, { strum: 0.016, vel: 0.66, gain: 0.44 });
  c.drone('contrabassSub', 96, 6.0, 'F1', { vel: 0.66, gain: 0.38, drive: 0.0 });
  c.chord('grandPianoRaw', 102, 6.0, prog[5].voicing, { strum: 0.016, vel: 0.64, gain: 0.44 }); // Db7(#11) tritone sub!
  c.drone('contrabassSub', 102, 6.0, 'Db2', { vel: 0.66, gain: 0.38, drive: 0.0 });
  c.chord('grandPianoRaw', 108, 10.0, ['C2','G2','B2','D3','Eb3','G3','D4','G4'], { strum: 0.025, vel: 0.68, gain: 0.48 });
  c.drone('contrabassSub', 108, 10.0, 'C2', { vel: 0.64, gain: 0.40, drive: 0.0 });
  c.note('soloViolin', 110, 7.5, 'B5', { vel: 0.60, gain: 0.38, drive: 0.0 });
  c.note('frenchHornEpic', 109, 7.5, 'G3', { vel: 0.58, gain: 0.36, drive: 0.0 });

  return c.toTrack();
}

function buildVelvetTritoneMoll() {
  // Song 6 — Velvet Tritone (F# minor / Dorian-Altered Jazz Moll, 56 BPM, 136 beats ≈ 2:32!)
  const c = createComposition({
    id: 'velvetTritoneMoll',
    name: 'Velvet Tritone — Experimental Dark Jazz Moll (Jazz Moll • F# minor)',
    genre: 'Experimental Dark Jazz / Modern Classical',
    biome: 'overworld',
    bpm: 56,
    key: 'F# minor / Dorian-Altered',
    irFile: 'matrix-reverb3.mp3',
    exportFile: 'song-06-jazz-velvet-tritone-moll.wav',
  });

  const prog = [
    { bass: 'F#1', voicing: ['F#2','C#3','E3','G#3','A3','B3'],  upper: ['E3','G#3','A3','B3'],   cello: ['F#2','C#3'], horn: 'G#3' }, // F#m11
    { bass: 'B1',  voicing: ['B1','A2','C3','D#3','G#3'],        upper: ['A3','C4','D#4','G#4'],  cello: ['B2','A3'],   horn: 'D#3' }, // B13(b9)
    { bass: 'E1',  voicing: ['E2','B2','D#3','F#3','A#3'],       upper: ['D#3','F#3','G#3','A#3'],cello: ['E2','B2'],   horn: 'F#3' }, // Emaj9(#11)
    { bass: 'A#1', voicing: ['A#1','E2','G#2','C#3','F#3'],      upper: ['G#3','C#4','E4','F#4'], cello: ['A#2','E3'],  horn: 'E3'  }, // A#m7(b5)
    { bass: 'D#2', voicing: ['D#2','C#3','F#3','G3','B3'],       upper: ['C#4','F#4','G4','B4'],  cello: ['D#3','G3'],  horn: 'B3'  }, // D#7(#9,b13)
    { bass: 'G#1', voicing: ['G#1','D#2','F#2','A#2','B2'],      upper: ['F#3','A#3','B3','D#4'], cello: ['G#2','D#3'], horn: 'A#3' }, // G#m9
    { bass: 'C#2', voicing: ['C#2','B2','D3','F3','A3'],         upper: ['B3','D4','F4','A4'],    cello: ['C#3','B3'],  horn: 'D4'  }, // C#7(b9,#5)
    { bass: 'F#1', voicing: ['F#2','C#3','F3','G#3','A3'],       upper: ['F3','G#3','A3','C#4'],  cello: ['F#2','C#3'], horn: 'F3'  }, // F#m(maj9)
  ];

  // Part 1 (0..32): Experimental Jazz Piano + Soulful Solo Cello dialogue
  prog.forEach((ch, i) => {
    const b = i * 4;
    jazzPianoBar(c, ch, b, i % 3 === 0 ? 'block' : (i % 3 === 1 ? 'antic' : 'split'), 0.74, 0.48);
    c.drone('contrabassSub', b, 3.6, ch.bass, { vel: 0.76, gain: 0.42, drive: 0.0 });
  });
  c.melody('soloCello', 0.75, [
    ['C#4', 1.5, 0.82], ['B3', 0.75, 0.76], ['A3', 1.0, 0.80], ['G#3', 1.5, 0.78],
    ['F#3', 1.5, 0.80], ['D#3', 1.0, 0.76], ['G#3', 1.75, 0.84],
    ['A#3', 1.5, 0.86], ['G#3', 1.0, 0.80], ['F#3', 1.5, 0.78],
    ['E3', 2.0, 0.82], ['C#3', 2.0, 0.76],
    ['F#3', 1.25, 0.84], ['G3', 0.75, 0.86], ['B3', 2.0, 0.84],
    ['A#3', 1.5, 0.82], ['F#3', 1.5, 0.78], ['D#3', 1.0, 0.74],
    ['F3', 2.0, 0.84], ['D3', 1.0, 0.80], ['C#3', 1.0, 0.78],
    ['F3', 2.5, 0.82], ['F#3', 1.5, 0.80],
  ], { gain: 0.52, drive: 0.0 });

  // Part 2 (32..64): High Improvisational Solo Violin + Drenched Horns & Syncopated Jazz Piano
  prog.forEach((ch, i) => {
    const b = 32 + i * 4;
    jazzPianoBar(c, ch, b, i % 2 === 0 ? 'antic' : 'block', 0.78, 0.46);
    c.drone('contrabassSub', b, 3.8, ch.bass, { vel: 0.84, gain: 0.46, drive: 0.0 });
    c.chord('soloCello', b + 0.1, 3.8, ch.cello, { vel: 0.80, gain: 0.42, drive: 0.0 });
    c.note('frenchHornEpic', b + 0.3, 3.4, ch.horn, { vel: 0.76, gain: 0.42, drive: 0.0 });
  });
  c.melody('soloViolin', 32.5, [
    ['G#5', 1.25, 0.86], ['A5', 0.75, 0.84], ['B5', 1.5, 0.90], ['G#5', 0.5, 0.82],
    ['C6', 1.5, 0.92], ['A5', 1.0, 0.86], ['D#5', 1.5, 0.82],
    ['F#5', 1.5, 0.86], ['A#5', 1.5, 0.90], ['G#5', 1.0, 0.84],
    ['E5', 2.0, 0.86], ['C#5', 2.0, 0.80],
    ['F#5', 1.25, 0.88], ['G5', 0.75, 0.90], ['B5', 1.5, 0.92], ['G5', 0.5, 0.84],
    ['F#5', 2.0, 0.88], ['D#5', 1.0, 0.82], ['B4', 1.0, 0.78],
    ['D5', 1.5, 0.86], ['F5', 1.5, 0.88], ['A5', 1.0, 0.86],
    ['G#5', 2.5, 0.88], ['F#5', 1.5, 0.84],
  ], { gain: 0.56, drive: 0.0 });

  // Part 3 (64..96): Full Deep Noir Jazz Climax + Chromatic Piano Sparkles
  prog.forEach((ch, i) => {
    const b = 64 + i * 4;
    jazzPianoBar(c, ch, b, 'block', 0.86, 0.48);
    c.drone('contrabassSub', b, 4.1, ch.bass, { vel: 0.90, gain: 0.50, drive: 0.02 });
    c.chord('soloCello', b, 4.0, ch.cello, { vel: 0.86, gain: 0.44, drive: 0.0 });
    c.note('frenchHornEpic', b + 0.15, 3.7, ch.horn, { vel: 0.84, gain: 0.46, drive: 0.0 });
    if (i % 2 === 0) c.note('grandPianoRaw', b + 2.5, 2.8, ch.upper[3], { vel: 0.64, gain: 0.38, pan: 0.26 });
  });
  c.melody('soloViolin', 64.5, [
    ['C#6', 2.0, 0.92], ['B5', 1.0, 0.88], ['A5', 1.0, 0.86],
    ['G#5', 1.5, 0.88], ['A5', 0.5, 0.86], ['G#5', 1.0, 0.84], ['D#5', 1.0, 0.82],
    ['F#5', 2.0, 0.90], ['G#5', 1.0, 0.88], ['A#5', 1.0, 0.90],
    ['G#5', 2.0, 0.88], ['E5', 2.0, 0.82],
    ['G5', 1.5, 0.90], ['F#5', 1.0, 0.86], ['D#5', 1.5, 0.84],
    ['B4', 2.0, 0.86], ['C#5', 1.0, 0.82], ['D#5', 1.0, 0.82],
    ['F5', 2.0, 0.90], ['G#5', 1.0, 0.88], ['B5', 1.0, 0.90],
    ['A5', 2.5, 0.88], ['G#5', 1.5, 0.84],
  ], { gain: 0.56, drive: 0.0 });

  // Coda (96..116): Lingering F#m(maj9)
  c.chord('grandPianoRaw', 96, 6.0, prog[6].voicing, { strum: 0.018, vel: 0.66, gain: 0.44 });
  c.chord('grandPianoRaw', 102, 10.0, ['F#1','C#2','F#2','A2','C#3','F3','G#3','C#4'], { strum: 0.024, vel: 0.68, gain: 0.48 });
  c.drone('contrabassSub', 102, 10.0, 'F#1', { vel: 0.66, gain: 0.40, drive: 0.0 });
  c.note('soloViolin', 104, 7.5, 'F5', { vel: 0.60, gain: 0.38, drive: 0.0 });

  return c.toTrack();
}

function buildBohrenAbyssMoll() {
  // Song 7 — Bohren Abyss (Ultra-Slow Doom Jazz Moll in D minor, 42 BPM, 108 beats ≈ 2:40!)
  // Glacial Bohren & der Club of Gore dark jazz chords swimming in midnight tunnel & space reverb!
  const c = createComposition({
    id: 'bohrenAbyssMoll',
    name: 'Bohren Abyss — Ultra-Slow Doom Jazz Moll (Cave / Night • D minor)',
    genre: 'Doom Jazz / Dark Noir Ambient',
    biome: 'cave',
    bpm: 42,
    key: 'D minor / Doom Jazz',
    irFile: 'berlin_tunnel_ir.wav',
    exportFile: 'song-07-jazz-bohren-abyss-moll.wav',
  });

  const prog = [
    { bass: 'D1',  voicing: ['D2','A2','C#3','E3','F3','A3'],   upper: ['C#4','E4','F4','A4'],  cello: ['D2','A2'],  horn: 'C#3' }, // Dm(maj9)
    { bass: 'Eb1', voicing: ['Eb2','Bb2','D3','F3','G3','A3'],  upper: ['D4','F4','G4','A4'],   cello: ['Eb2','Bb2'],horn: 'A3'  }, // Ebmaj9(#11)
    { bass: 'G1',  voicing: ['G2','D3','F3','A3','Bb3','C4'],   upper: ['F3','A3','Bb3','C4'],  cello: ['G2','D3'],  horn: 'A3'  }, // Gm11
    { bass: 'A1',  voicing: ['A1','G2','Bb2','C#3','F3'],       upper: ['G3','Bb3','C#4','F4'], cello: ['A2','G3'],  horn: 'F3'  }, // A7(b9,#5)
  ];

  // Act I (0..24): Ultra-slow 6-beat smoky piano chords + deep contrabass heartbeat
  prog.forEach((ch, i) => {
    const b = i * 6;
    c.chord('grandPianoRaw', b, 6.2, ch.voicing, { strum: 0.018, vel: 0.72, gain: 0.48 });
    c.drone('contrabassSub', b + 0.05, 5.8, ch.bass, { vel: 0.84, gain: 0.50, drive: 0.06 });
    c.note('grandPianoRaw', b + 3.5, 2.8, ch.upper[3], { vel: 0.52, gain: 0.36, pan: 0.24 });
  });

  // Act II (24..48): Smoky French Horn & weeping low Solo Cello enter in huge dark cavern reverb
  prog.forEach((ch, i) => {
    const b = 24 + i * 6;
    c.chord('grandPianoRaw', b, 6.2, ch.voicing, { strum: 0.016, vel: 0.78, gain: 0.46 });
    c.drone('contrabassSub', b, 6.0, ch.bass, { vel: 0.88, gain: 0.52, drive: 0.08 });
    c.chord('soloCello', b + 0.15, 5.8, ch.cello, { vel: 0.82, gain: 0.46, drive: 0.04 });
    c.note('frenchHornEpic', b + 0.8, 5.0, ch.horn, { vel: 0.80, gain: 0.46, drive: 0.04 });
  });
  c.melody('soloCello', 25.5, [
    ['A3', 2.5, 0.84], ['C#4', 2.0, 0.86], ['A3', 1.5, 0.78],
    ['Bb3', 2.5, 0.84], ['A3', 1.5, 0.80], ['G3', 2.0, 0.78],
    ['F3', 2.5, 0.84], ['G3', 1.5, 0.82], ['A3', 2.0, 0.84],
    ['Bb3', 2.5, 0.86], ['G3', 1.5, 0.80], ['F3', 2.0, 0.78],
  ], { gain: 0.52, drive: 0.04 });

  // Act III (48..72): Deep Noir Violin & Full Doom-Jazz Swell
  prog.forEach((ch, i) => {
    const b = 48 + i * 6;
    c.chord('grandPianoRaw', b, 6.4, ch.voicing, { strum: 0.015, vel: 0.84, gain: 0.48 });
    c.drone('contrabassSub', b, 6.2, ch.bass, { vel: 0.92, gain: 0.54, drive: 0.10 });
    c.chord('soloCello', b + 0.1, 6.0, ch.cello, { vel: 0.86, gain: 0.46, drive: 0.06 });
    c.note('frenchHornEpic', b + 0.4, 5.4, ch.horn, { vel: 0.84, gain: 0.48, drive: 0.06 });
  });
  c.melody('soloViolin', 49.0, [
    ['E5', 2.5, 0.86], ['F5', 1.5, 0.88], ['C#5', 2.0, 0.84],
    ['D5', 2.5, 0.88], ['A4', 1.5, 0.82], ['G4', 2.0, 0.80],
    ['Bb4', 2.0, 0.86], ['C5', 1.5, 0.88], ['D5', 2.5, 0.86],
    ['C#5', 2.5, 0.90], ['Bb4', 1.5, 0.84], ['A4', 2.0, 0.82],
  ], { gain: 0.54, drive: 0.04 });

  // Act IV (72..92): Midnight Smoke Fadeout on Dm(maj9)
  c.chord('grandPianoRaw', 72, 7.0, prog[3].voicing, { strum: 0.020, vel: 0.68, gain: 0.44 });
  c.drone('contrabassSub', 72, 7.0, 'A1', { vel: 0.78, gain: 0.46, drive: 0.06 });
  c.chord('grandPianoRaw', 80, 12.0, ['D2','A2','C#3','E3','F3','A3','E4'], { strum: 0.028, vel: 0.72, gain: 0.48 });
  c.drone('contrabassSub', 80, 12.0, 'D1', { vel: 0.80, gain: 0.48, drive: 0.06 });
  c.note('frenchHornEpic', 81, 9.0, 'C#3', { vel: 0.68, gain: 0.42, drive: 0.04 });
  c.note('soloViolin', 82, 8.5, 'E5', { vel: 0.62, gain: 0.40, drive: 0.0 });

  return c.toTrack();
}

export const JAZZ_MOLL_TRACKS = {
  midnightNoirMoll: buildMidnightNoirMoll(),
  velvetTritoneMoll: buildVelvetTritoneMoll(),
  bohrenAbyssMoll: buildBohrenAbyssMoll(),
};
