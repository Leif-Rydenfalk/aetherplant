// 6 Dark, Grim, Moll, Slow-Evolving Space-Chord & Minecraft-Realm Tracks
// Built using the clean Aetherplant Composer API (aether-api.js) + 1:1 Real Studio Instruments:
//  - Overworld Dreaming / Space Moll: astrumMoll, nordicRequiem
//  - Deep Cave / Ruins: velvetAbyss
//  - The Nether (Grim, Overdriven, Volcanic): netherAshAndIron, netherObsidianCathedral
//  - The End (Cosmic Void, Endless Space Chords): endVoidHorizon

import { createComposition } from './composer.js';

function buildAstrumMoll() {
  // Overworld Night / Space Dreaming — C# minor (44 BPM, 64 beats ≈ 87s + 9s tail = ~96s)
  const c = createComposition({
    id: 'astrumMoll',
    name: 'Astrum Moll — Dreaming Space Piano & Strings (Overworld Night • C# minor)',
    genre: 'Space-Moll Ambient Orchestra',
    biome: 'overworld',
    bpm: 44,
    key: 'C# minor',
    reverbRt60: 13.0,
    reverbWet: 0.68,
    reverbDamp: 3400,
    reverbMod: 0.74,
    reverbTail: 8.5,
    delayWet: 0.38,
    delayFb: 0.50,
    delayDamp: 2100,
    busDrive: 0.24,
    busTone: 4600,
    exportFile: 'realm-01-overworld-astrum-moll-space.wav',
  });

  // Vast, dreaming, slow-evolving minor-9th / Lydian-b6 space chords
  const prog = [
    { bass: 'C#2', space: ['C#3', 'G#3', 'D#4', 'E4', 'B4'],  cello: ['C#3', 'G#3'], horn: 'G#3' }, // C#m9
    { bass: 'A1',  space: ['A2',  'E3',  'B3',  'C#4', 'G#4'], cello: ['A2',  'E3'],  horn: 'E3'  }, // Amaj9
    { bass: 'F#1', space: ['F#2', 'C#3', 'G#3', 'A3',  'E4'],  cello: ['F#2', 'C#3'], horn: 'A3'  }, // F#m9
    { bass: 'G#1', space: ['G#2', 'D#3', 'A3',  'B3',  'F#4'], cello: ['G#2', 'D#3'], horn: 'D#3' }, // G#m7(b9) grim ache
  ];

  // Act I (beats 0..16): Floating alone in space — slow Salamander Grand Piano space chords + sparse drifting melody
  prog.forEach((p, i) => {
    const b = i * 4;
    c.spaceChord('grandPianoSpace', b, 4.2, p.space, { strum: 0.22, vel: 0.68, gain: 0.44 });
    c.drone('contrabassSub', b + 0.3, 3.8, p.bass, { vel: 0.58, gain: 0.32 });
  });
  c.melody('grandPianoSpace', 1.0, [
    ['G#5', 2.0, 0.72], ['F#5', 1.0, 0.66], ['E5', 2.5, 0.70], [null, 0.5],
    ['D#5', 2.0, 0.68], ['C#5', 2.0, 0.72], ['B4', 3.0, 0.66], ['A4', 2.0, 0.64],
  ], { gain: 0.46, pan: 0.16 });

  // Act II (beats 16..32): Dream deepens — Real Studio Cello & Concert Harp enter beneath the piano
  prog.forEach((p, i) => {
    const b = 16 + i * 4;
    c.spaceChord('grandPianoSpace', b, 4.2, p.space, { strum: 0.18, vel: 0.74, gain: 0.44 });
    c.drone('contrabassSub', b, 4.0, p.bass, { vel: 0.72, gain: 0.40 });
    c.chord('soloCello', b + 0.15, 3.9, p.cello, { vel: 0.76, gain: 0.36 });
    c.arpeggio('concertHarpSpace', b + 0.5, [p.space[1], p.space[2], p.space[3], p.space[4]], 0.75, 3.2, { vel: 0.58, gain: 0.26 });
  });
  c.melody('soloViolin', 16.5, [
    ['E5', 2.5, 0.76], ['D#5', 1.5, 0.72], ['C#5', 3.0, 0.78], [null, 1.0],
    ['A4', 2.0, 0.74], ['B4', 1.5, 0.76], ['C#5', 2.0, 0.80], ['G#4', 2.0, 0.72],
  ], { gain: 0.46 });

  // Act III (beats 32..48): Epic Emotional Swell — Full Real Violin, Overdriven Cello, French Horn & Space Piano
  prog.forEach((p, i) => {
    const b = 32 + i * 4;
    c.spaceChord('grandPianoSpace', b, 4.2, p.space, { strum: 0.12, vel: 0.84, gain: 0.46, drive: 0.26 });
    c.drone('contrabassSub', b, 4.0, p.bass, { vel: 0.88, gain: 0.48, drive: 0.42 });
    c.chord('celloOverdriven', b, 4.0, p.cello, { vel: 0.84, gain: 0.34, drive: 0.38 });
    c.note('frenchHornEpic', b + 0.25, 3.6, p.horn, { vel: 0.78, gain: 0.36 });
  });
  c.melody('soloViolinGrim', 32.0, [
    ['G#5', 2.0, 0.90], ['A5', 1.0, 0.88], ['G#5', 1.0, 0.84],
    ['E5', 2.5, 0.88], ['C#5', 1.5, 0.84],
    ['F#5', 2.0, 0.90], ['E5', 1.0, 0.86], ['D#5', 1.0, 0.82],
    ['C#5', 2.5, 0.86], ['B4', 1.5, 0.80],
  ], { gain: 0.52 });

  // Act IV (beats 48..60): Drifting back into endless space — solitary piano + fading harmonic violin
  c.spaceChord('grandPianoSpace', 48, 5.5, ['A2', 'E3', 'B3', 'C#4', 'G#4'], { strum: 0.28, vel: 0.66, gain: 0.42 });
  c.drone('contrabassSub', 48, 5.5, 'A1', { vel: 0.60, gain: 0.36 });
  c.spaceChord('grandPianoSpace', 54, 7.0, ['C#2', 'G#2', 'C#3', 'E3', 'B3', 'D#4'], { strum: 0.32, vel: 0.68, gain: 0.46 });
  c.note('soloViolin', 55.0, 6.0, 'G#5', { vel: 0.64, gain: 0.36 });
  c.drone('contrabassSub', 54, 7.0, 'C#2', { vel: 0.62, gain: 0.38 });

  return c.toTrack();
}

function buildVelvetAbyss() {
  // Deep Cave / Ancient Ruins — F Phrygian / Minor (42 BPM, ~96s)
  const c = createComposition({
    id: 'velvetAbyss',
    name: 'Velvet Abyss — Grim Subterranean Moll & Weeping Cello (Deep Cave • F minor)',
    genre: 'Dark Cave / Subterranean Moll',
    biome: 'cave',
    bpm: 42,
    key: 'F Phrygian / minor',
    reverbRt60: 12.5,
    reverbWet: 0.66,
    reverbDamp: 2900,
    reverbMod: 0.70,
    reverbTail: 8.0,
    delayWet: 0.36,
    delayFb: 0.48,
    delayDamp: 1900,
    busDrive: 0.34,
    busTone: 4100,
    exportFile: 'realm-02-cave-velvet-abyss-moll.wav',
  });

  // Grim Phrygian bII (Gb over F) + half-diminished death tension
  const prog = [
    { bass: 'F1',  ch: ['F2', 'C3', 'G3',  'Ab3', 'C4'],  cello: 'F3'  }, // Fm9
    { bass: 'Gb1', ch: ['Gb2','Db3','Ab3', 'Bb3', 'F4'],  cello: 'Gb3' }, // Gbmaj9 (grim Phrygian bII!)
    { bass: 'Eb1', ch: ['Eb2','Bb2','F3',  'Gb3', 'Db4'], cello: 'Eb3' }, // Ebm9
    { bass: 'C1',  ch: ['C2', 'G2', 'Db3', 'E3',  'Bb3'], cello: 'E3'  }, // C7b9 (dark unresolved!)
  ];

  // Act I (0..16): Dripping cavern piano + deep sub contrabass
  prog.forEach((p, i) => {
    const b = i * 4;
    c.drone('contrabassNether', b, 4.0, p.bass, { vel: 0.72, gain: 0.44, drive: 0.48 });
    c.spaceChord('grandPianoCharred', b + 0.1, 4.0, p.ch, { strum: 0.24, vel: 0.66, gain: 0.42, drive: 0.26 });
  });
  c.melody('soloCello', 0.5, [
    ['C4', 2.0, 0.80], ['Db4', 1.0, 0.84], ['C4', 1.0, 0.78],
    ['Bb3', 2.5, 0.82], ['Ab3', 1.5, 0.76],
    ['Gb3', 2.0, 0.80], ['F3', 2.0, 0.78],
    ['E3', 3.0, 0.82], ['C3', 1.0, 0.72],
  ], { gain: 0.50 });

  // Act II (16..32): Grim distorted cello wall + aching high violin + distant timpani
  prog.forEach((p, i) => {
    const b = 16 + i * 4;
    c.drone('contrabassNether', b, 4.0, p.bass, { vel: 0.88, gain: 0.50, drive: 0.62 });
    c.note('timpaniThunder', b, 2.5, p.bass, { vel: 0.72, gain: 0.34 });
    c.spaceChord('grandPianoCharred', b, 4.0, p.ch, { strum: 0.14, vel: 0.76, gain: 0.42, drive: 0.34 });
    c.chord('celloOverdriven', b + 0.1, 3.9, [p.ch[0], p.ch[1]], { vel: 0.82, gain: 0.36 });
  });
  c.melody('soloViolinGrim', 16.5, [
    ['Ab4', 2.0, 0.86], ['G4', 1.0, 0.82], ['F4', 1.0, 0.80],
    ['Db5', 2.5, 0.90], ['C5', 1.5, 0.86],
    ['Bb4', 2.0, 0.88], ['Ab4', 1.0, 0.84], ['Gb4', 1.0, 0.80],
    ['G4', 2.5, 0.86], ['E4', 1.5, 0.80],
  ], { gain: 0.50 });

  // Act III (32..44): Slow subterranean fade into darkness
  c.drone('contrabassNether', 32, 8.0, 'F1', { vel: 0.80, gain: 0.46, drive: 0.52 });
  c.spaceChord('grandPianoCharred', 32.2, 8.0, ['F2', 'C3', 'G3', 'Ab3', 'C4', 'F4'], { strum: 0.32, vel: 0.70, gain: 0.46 });
  c.note('soloCello', 33.0, 7.0, 'F3', { vel: 0.76, gain: 0.44 });
  c.note('soloViolin', 34.5, 5.5, 'C5', { vel: 0.66, gain: 0.36 });

  return c.toTrack();
}

function buildNordicRequiem() {
  // Overworld Dusk / Rain — A minor (48 BPM, ~92s)
  const c = createComposition({
    id: 'nordicRequiem',
    name: 'Nordic Requiem — Melancholic Moll Piano, Violin & Cello Duet (Overworld Dusk • A minor)',
    genre: 'Nordic Melancholic Orchestra',
    biome: 'overworld',
    bpm: 48,
    key: 'A minor',
    reverbRt60: 10.5,
    reverbWet: 0.60,
    reverbDamp: 3900,
    reverbMod: 0.64,
    reverbTail: 7.0,
    delayWet: 0.30,
    delayFb: 0.42,
    delayDamp: 2600,
    busDrive: 0.22,
    busTone: 5200,
    exportFile: 'realm-03-overworld-nordic-requiem.wav',
  });

  const prog = [
    { bass: 'A1', ch: ['A2', 'E3', 'B3', 'C4', 'G4'],  cello: ['A2', 'E3'], horn: 'E3' }, // Am9
    { bass: 'F1', ch: ['F2', 'C3', 'G3', 'A3', 'E4'],  cello: ['F2', 'C3'], horn: 'C3' }, // Fmaj9
    { bass: 'D2', ch: ['D3', 'A3', 'E4', 'F4', 'C5'],  cello: ['D3', 'A3'], horn: 'A3' }, // Dm9
    { bass: 'E1', ch: ['E2', 'B2', 'F3', 'G#3','D4'],  cello: ['E2', 'B2'], horn: 'B2' }, // E7b9
  ];

  // Act I (0..16): Intimate Nordic piano + solo cello counter-voice
  prog.forEach((p, i) => {
    const b = i * 4;
    c.spaceChord('grandPianoSpace', b, 4.1, p.ch, { strum: 0.16, vel: 0.74, gain: 0.46 });
    c.note('soloCello', b + 0.2, 3.8, p.cello[0], { vel: 0.74, gain: 0.40 });
  });
  c.melody('grandPianoSpace', 0.5, [
    ['E5', 1.5, 0.80], ['F5', 0.5, 0.76], ['E5', 1.0, 0.78], ['C5', 1.0, 0.74],
    ['B4', 2.0, 0.78], ['A4', 2.0, 0.74],
    ['D5', 1.5, 0.82], ['C5', 0.5, 0.76], ['B4', 1.0, 0.76], ['A4', 1.0, 0.72],
    ['G#4', 3.0, 0.78], ['E4', 1.0, 0.70],
  ], { gain: 0.48, pan: 0.15 });

  // Act II (16..32): Violin + Cello soaring duet + Contrabass + Harp
  prog.forEach((p, i) => {
    const b = 16 + i * 4;
    c.drone('contrabassSub', b, 4.0, p.bass, { vel: 0.82, gain: 0.44 });
    c.spaceChord('grandPianoSpace', b, 4.0, p.ch, { strum: 0.12, vel: 0.78, gain: 0.42 });
    c.chord('soloCello', b, 3.9, p.cello, { vel: 0.82, gain: 0.36 });
    c.arpeggio('concertHarpSpace', b + 0.25, [p.ch[1], p.ch[2], p.ch[3], p.ch[4]], 0.5, 2.8, { vel: 0.62, gain: 0.26 });
  });
  c.melody('soloViolin', 16.0, [
    ['A5', 2.0, 0.90], ['G5', 1.0, 0.84], ['E5', 1.0, 0.82],
    ['F5', 2.5, 0.88], ['E5', 1.5, 0.84],
    ['D5', 1.5, 0.88], ['E5', 0.5, 0.84], ['F5', 1.0, 0.86], ['D5', 1.0, 0.82],
    ['E5', 3.0, 0.90], ['B4', 1.0, 0.80],
  ], { gain: 0.52 });

  // Act III (32..48): Full Epic Climax with French Horn + Overdriven Cello + Resolution
  prog.forEach((p, i) => {
    const b = 32 + i * 4;
    c.drone('contrabassSub', b, 4.0, p.bass, { vel: 0.90, gain: 0.48, drive: 0.38 });
    c.chord('celloOverdriven', b, 4.0, p.cello, { vel: 0.86, gain: 0.36, drive: 0.34 });
    c.note('frenchHornEpic', b + 0.15, 3.7, p.horn, { vel: 0.84, gain: 0.38 });
    c.spaceChord('grandPianoSpace', b, 4.0, p.ch, { strum: 0.10, vel: 0.84, gain: 0.44 });
  });
  c.melody('soloViolinGrim', 32.0, [
    ['C6', 2.0, 0.92], ['B5', 1.0, 0.88], ['A5', 1.0, 0.86],
    ['G5', 2.0, 0.88], ['E5', 2.0, 0.84],
    ['F5', 2.0, 0.90], ['D5', 1.0, 0.84], ['C5', 1.0, 0.82],
    ['B4', 2.5, 0.86], ['E5', 1.5, 0.84],
  ], { gain: 0.52 });

  // Final Am9 home cadence
  c.drone('contrabassSub', 48, 6.5, 'A1', { vel: 0.78, gain: 0.44 });
  c.spaceChord('grandPianoSpace', 48.1, 6.5, ['A2', 'E3', 'B3', 'C4', 'E4', 'A4'], { strum: 0.25, vel: 0.72, gain: 0.46 });
  c.note('soloViolin', 48.5, 6.0, 'A5', { vel: 0.74, gain: 0.42 });

  return c.toTrack();
}

function buildNetherAshAndIron() {
  // The Nether — B Phrygian / Locrian (46 BPM, ~88s): Grim, heavy, distorted, volcanic doom
  const c = createComposition({
    id: 'netherAshAndIron',
    name: 'Ash & Iron — The Nether (Grim Distorted Contrabass, Doom Horn & Charred Piano • B Phrygian)',
    genre: 'Nether Grim Industrial Orchestra',
    biome: 'nether',
    bpm: 46,
    key: 'B Phrygian / Locrian',
    reverbRt60: 11.5,
    reverbWet: 0.62,
    reverbDamp: 2600,
    reverbMod: 0.68,
    reverbTail: 7.5,
    delayWet: 0.34,
    delayFb: 0.48,
    delayDamp: 1800,
    busDrive: 0.56,
    busTone: 3600,
    exportFile: 'realm-04-nether-ash-and-iron.wav',
  });

  // Brutal Phrygian/Locrian Nether chords: Bm -> C(bII) -> Fdim(tritone!) -> Bm
  const prog = [
    { bass: 'B1', timp: 'B1', ch: ['B2', 'F#3', 'C4',  'D4'], horn: 'B2' },  // Bm(b9)
    { bass: 'C2', timp: 'C2', ch: ['C3', 'G3',  'B3',  'E4'], horn: 'C3' },  // Cmaj7/B (Phrygian doom!)
    { bass: 'F1', timp: 'F2', ch: ['F2', 'B2',  'D3',  'G#3'],horn: 'F3' },  // Fdim7 (devil's tritone!)
    { bass: 'F#1',timp: 'F#2',ch: ['F#2','C#3', 'G3',  'A#3'],horn: 'F#3' }, // F#7b9
  ];

  // Act I (0..16): Smoldering Nether wasteland — distorted contrabass drone + thunderous timpani + low doom horn
  prog.forEach((p, i) => {
    const b = i * 4;
    c.drone('contrabassNether', b, 4.0, p.bass, { vel: 0.94, gain: 0.56, drive: 0.78 });
    c.note('timpaniThunder', b, 2.8, p.timp, { vel: 0.90, gain: 0.48, drive: 0.52 });
    c.note('frenchHornDoom', b + 0.4, 3.4, p.horn, { vel: 0.86, gain: 0.44, drive: 0.54 });
    c.spaceChord('grandPianoCharred', b + 1.5, 2.8, p.ch, { strum: 0.14, vel: 0.72, gain: 0.38, drive: 0.48 });
  });

  // Act II (16..32): Rising magma & fortress dread — heavy overdriven cello wall + screaming grim violin
  prog.forEach((p, i) => {
    const b = 16 + i * 4;
    c.drone('contrabassNether', b, 4.0, p.bass, { vel: 0.96, gain: 0.58, drive: 0.82 });
    c.chord('celloOverdriven', b, 4.0, [p.ch[0], p.ch[1]], { vel: 0.92, gain: 0.44, drive: 0.68 });
    c.note('timpaniThunder', b, 2.2, p.timp, { vel: 0.95, gain: 0.50, drive: 0.55 });
    c.note('timpaniThunder', b + 2.5, 1.5, p.timp, { vel: 0.82, gain: 0.40, drive: 0.50 });
    c.note('frenchHornDoom', b + 0.2, 3.6, p.horn, { vel: 0.90, gain: 0.46, drive: 0.58 });
    c.spaceChord('grandPianoCharred', b, 3.8, p.ch, { strum: 0.08, vel: 0.82, gain: 0.42, drive: 0.52 });
  });
  c.melody('soloViolinGrim', 16.5, [
    ['F#5', 2.0, 0.92], ['G5', 1.0, 0.94], ['F#5', 1.0, 0.88],
    ['E5', 2.0, 0.90], ['C5', 2.0, 0.88],
    ['B4', 1.5, 0.90], ['C5', 0.5, 0.88], ['D5', 1.0, 0.92], ['F5', 1.0, 0.95], // tritone climb!
    ['F#5', 3.0, 0.94], ['C5', 1.0, 0.86],
  ], { gain: 0.52, drive: 0.48 });

  // Act III (32..44): Slow volcanic collapse into ash
  c.drone('contrabassNether', 32, 8.0, 'B1', { vel: 0.92, gain: 0.54, drive: 0.76 });
  c.note('timpaniThunder', 32, 4.0, 'B1', { vel: 0.96, gain: 0.52, drive: 0.56 });
  c.note('frenchHornDoom', 32.5, 6.5, 'B2', { vel: 0.84, gain: 0.42, drive: 0.52 });
  c.spaceChord('grandPianoCharred', 33.0, 7.0, ['B1', 'F#2', 'B2', 'C3', 'D3', 'F#3'], { strum: 0.28, vel: 0.76, gain: 0.46, drive: 0.48 });

  return c.toTrack();
}

function buildNetherObsidianCathedral() {
  // Nether Fortress — D Phrygian (50 BPM, ~86s): Tragic gothic Nether hymn with weeping violin & distorted bass
  const c = createComposition({
    id: 'netherObsidianCathedral',
    name: 'Obsidian Cathedral — The Nether Fortress (Gothic Violin, Charred Piano & Distorted Bass • D Phrygian)',
    genre: 'Nether Gothic Orchestra',
    biome: 'nether',
    bpm: 50,
    key: 'D Phrygian',
    reverbRt60: 11.0,
    reverbWet: 0.64,
    reverbDamp: 3000,
    reverbMod: 0.65,
    reverbTail: 7.5,
    delayWet: 0.32,
    delayFb: 0.46,
    delayDamp: 2000,
    busDrive: 0.48,
    busTone: 4000,
    exportFile: 'realm-05-nether-obsidian-cathedral.wav',
  });

  const prog = [
    { bass: 'D1',  ch: ['D2',  'A2', 'Eb3', 'F3', 'A3'],  horn: 'A3'  }, // Dm(b9)
    { bass: 'Eb1', ch: ['Eb2', 'Bb2','F3',  'G3', 'D4'],  horn: 'Bb3' }, // Ebmaj9 (Phrygian bII)
    { bass: 'C1',  ch: ['C2',  'G2', 'Bb2', 'Eb3','G3'],  horn: 'G3'  }, // Cm7
    { bass: 'A1',  ch: ['A2',  'E3', 'Bb3', 'C#4','G4'],  horn: 'E3'  }, // A7b9
  ];

  for (let pass = 0; pass < 2; pass++) {
    prog.forEach((p, i) => {
      const b = pass * 16 + i * 4;
      c.drone('contrabassNether', b, 4.0, p.bass, { vel: pass ? 0.94 : 0.80, gain: 0.52, drive: pass ? 0.72 : 0.54 });
      c.spaceChord('grandPianoCharred', b, 4.0, p.ch, { strum: 0.14, vel: 0.76, gain: 0.44, drive: 0.40 });
      c.chord('celloOverdriven', b + 0.1, 3.9, [p.ch[0], p.ch[1]], { vel: pass ? 0.88 : 0.74, gain: 0.38, drive: pass ? 0.62 : 0.45 });
      if (pass === 1) {
        c.note('timpaniThunder', b, 2.4, p.bass === 'Eb1' ? 'D2' : p.bass, { vel: 0.90, gain: 0.46 });
        c.note('frenchHornDoom', b + 0.25, 3.5, p.horn, { vel: 0.86, gain: 0.42 });
      }
    });
  }

  // Pass 1: Low weeping solo cello gothic theme
  c.melody('soloCello', 0.5, [
    ['A3', 2.0, 0.84], ['Bb3', 1.0, 0.88], ['A3', 1.0, 0.82],
    ['G3', 2.0, 0.84], ['F3', 1.0, 0.80], ['Eb3', 1.0, 0.82],
    ['D3', 2.5, 0.86], ['C3', 1.5, 0.78],
    ['C#3', 3.0, 0.86], ['A2', 1.0, 0.76],
  ], { gain: 0.52, drive: 0.38 });

  // Pass 2: Soaring gothic solo violin octave above
  c.melody('soloViolinGrim', 16.0, [
    ['A5', 2.0, 0.94], ['Bb5', 1.0, 0.96], ['A5', 1.0, 0.90],
    ['G5', 2.0, 0.92], ['F5', 1.0, 0.88], ['Eb5', 1.0, 0.90],
    ['D5', 2.5, 0.92], ['C5', 1.5, 0.86],
    ['C#5', 2.5, 0.92], ['E5', 0.75, 0.90], ['D5', 0.75, 0.92],
  ], { gain: 0.54, drive: 0.44 });

  // Final obsidian cadence
  c.drone('contrabassNether', 32, 7.5, 'D1', { vel: 0.90, gain: 0.52, drive: 0.68 });
  c.note('timpaniThunder', 32, 4.0, 'D2', { vel: 0.92, gain: 0.48 });
  c.spaceChord('grandPianoCharred', 32.2, 7.5, ['D2', 'A2', 'D3', 'F3', 'A3', 'D4'], { strum: 0.25, vel: 0.78, gain: 0.46 });
  c.note('soloViolinGrim', 33.0, 6.5, 'D5', { vel: 0.82, gain: 0.46 });

  return c.toTrack();
}

function buildEndVoidHorizon() {
  // The End — F# minor / Cosmic Space (40 BPM, 56 beats ≈ 84s + 10s tail = ~94s)
  // Glacial, infinite, cosmic space-chords, broken dreaming piano & harp, eerie high violin harmonics
  const c = createComposition({
    id: 'endVoidHorizon',
    name: 'Void Horizon — The End (Endless Cosmic Space Chords, Broken Piano & Ghost Violin • F# minor)',
    genre: 'The End / Cosmic Space Orchestra',
    biome: 'end',
    bpm: 40,
    key: 'F# minor / Cosmic Lydian',
    reverbRt60: 14.0,
    reverbWet: 0.74,
    reverbDamp: 3200,
    reverbMod: 0.80,
    reverbTail: 9.5,
    delayWet: 0.44,
    delayFb: 0.56,
    delayDamp: 2000,
    busDrive: 0.26,
    busTone: 4400,
    exportFile: 'realm-06-end-void-horizon-space.wav',
  });

  // Huge, open, weightless cosmic space voicings spanning 4 octaves!
  const prog = [
    { bass: 'F#1', space: ['F#2', 'C#3', 'G#3', 'A3',  'E4',  'C#5'], harp: ['C#4','G#4','A4','E5'],  horn: 'C#3' }, // F#m9 (endless void)
    { bass: 'D1',  space: ['D2',  'A2',  'E3',  'F#3', 'C#4', 'G#4'], harp: ['A3', 'E4', 'G#4','C#5'],horn: 'A2'  }, // Dmaj9#11 (cosmic awe)
    { bass: 'G1',  space: ['G2',  'D3',  'A3',  'B3',  'F#4', 'C#5'], harp: ['D4', 'A4', 'C#5','F#5'],horn: 'B2'  }, // Gmaj9#11 (alien Phrygian bII!)
    { bass: 'C#1', space: ['C#2', 'G#2', 'D3',  'E3',  'B3',  'G#4'], harp: ['G#3','D4', 'E4', 'B4'], horn: 'G#2' }, // C#m7(b9) (void gravity)
  ];

  // Act I (0..16): Weightless floating in The End — glacial space piano & echoing concert harp
  prog.forEach((p, i) => {
    const b = i * 4;
    c.spaceChord('grandPianoSpace', b, 4.5, p.space, { strum: 0.30, vel: 0.64, gain: 0.42, drive: 0.18 });
    c.arpeggio('concertHarpSpace', b + 1.2, p.harp, 0.65, 3.6, { vel: 0.56, gain: 0.28 });
  });

  // Act II (16..32): Gravity waves — deep contrabass + eerie high solo violin floating above + ghostly horn
  prog.forEach((p, i) => {
    const b = 16 + i * 4;
    c.drone('contrabassSub', b, 4.2, p.bass, { vel: 0.80, gain: 0.46, drive: 0.38 });
    c.spaceChord('grandPianoSpace', b, 4.4, p.space, { strum: 0.22, vel: 0.72, gain: 0.42, drive: 0.24 });
    c.note('frenchHornEpic', b + 0.6, 3.6, p.horn, { vel: 0.68, gain: 0.32 });
    c.arpeggio('concertHarpSpace', b + 0.8, p.harp, 0.70, 3.4, { vel: 0.60, gain: 0.28 });
  });
  // Sparse, broken, dreaming ghost-violin melody in high register
  c.melody('soloViolin', 17.0, [
    ['C#6', 2.5, 0.72], [null, 0.5], ['A5', 2.0, 0.68], ['G#5', 3.0, 0.74],
    ['F#5', 2.0, 0.70], ['G5', 1.5, 0.72], ['F#5', 2.0, 0.68], ['E5', 2.5, 0.66],
  ], { gain: 0.44, drive: 0.22 });

  // Act III (32..48): Cosmic Void Apex — overdriven cello swells + huge space chords + broken piano echoes
  prog.forEach((p, i) => {
    const b = 32 + i * 4;
    c.drone('contrabassNether', b, 4.2, p.bass, { vel: 0.88, gain: 0.48, drive: 0.52 });
    c.chord('celloOverdriven', b + 0.1, 4.0, [p.space[0], p.space[1]], { vel: 0.82, gain: 0.36, drive: 0.42 });
    c.spaceChord('grandPianoCharred', b, 4.4, p.space, { strum: 0.16, vel: 0.80, gain: 0.44, drive: 0.30 });
    c.note('frenchHornDoom', b + 0.3, 3.7, p.horn, { vel: 0.78, gain: 0.36, drive: 0.36 });
  });
  c.melody('soloViolinGrim', 32.5, [
    ['F#5', 2.0, 0.86], ['G#5', 1.0, 0.84], ['A5', 2.5, 0.90], [null, 0.5],
    ['C#6', 2.0, 0.88], ['B5', 1.5, 0.84], ['G#5', 2.5, 0.86], ['F#5', 3.5, 0.80],
  ], { gain: 0.48, drive: 0.32 });

  // Act IV (48..56): Infinite cosmic silence & dying 14s reverb tail
  c.drone('contrabassSub', 48, 8.0, 'F#1', { vel: 0.70, gain: 0.40 });
  c.spaceChord('grandPianoSpace', 48.2, 8.0, ['F#2', 'C#3', 'G#3', 'A3', 'E4', 'C#5'], { strum: 0.40, vel: 0.66, gain: 0.44 });
  c.note('concertHarpSpace', 50.0, 6.0, 'F#5', { vel: 0.60, gain: 0.32 });
  c.note('soloViolin', 51.0, 5.5, 'C#6', { vel: 0.58, gain: 0.34 });

  return c.toTrack();
}

export const REALM_TRACKS = {
  astrumMoll: buildAstrumMoll(),
  velvetAbyss: buildVelvetAbyss(),
  nordicRequiem: buildNordicRequiem(),
  netherAshAndIron: buildNetherAshAndIron(),
  netherObsidianCathedral: buildNetherObsidianCathedral(),
  endVoidHorizon: buildEndVoidHorizon(),
};
