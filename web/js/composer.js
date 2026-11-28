// Aetherplant Core Composer & 1:1 Studio Preset Registry (acyclic base module)
import * as wasm from './wasm.js';
import { renderOrchestraTrackOffline } from './orchestra-sampler.js';

const NOTE_SEMITONES = {
  C: 0, 'C#': 1, Db: 1, D: 2, 'D#': 3, Eb: 3, E: 4, F: 5,
  'F#': 6, Gb: 6, G: 7, 'G#': 8, Ab: 8, A: 9, 'A#': 10, Bb: 10, B: 11,
};

export function toMidi(note) {
  if (typeof note === 'number') return note;
  const m = /^([A-G][#b]?)(-?\d)$/.exec(String(note).trim());
  if (!m) throw new Error(`Invalid note name: ${note}`);
  return 12 * (parseInt(m[2], 10) + 1) + NOTE_SEMITONES[m[1]];
}

export const STUDIO_PRESETS = {
  grandPianoRaw:       { inst: 'piano',             drive: 0.00, hybridSynthMix: 0.00, gain: 0.52, pan:  0.00, desc: 'Pure 1:1 Salamander Yamaha C5 Concert Grand' },
  grandPianoSpace:     { inst: 'piano',             drive: 0.14, hybridSynthMix: 0.00, gain: 0.50, pan:  0.00, desc: 'Dreamy Salamander Grand with warm tape glow' },
  grandPianoCharred:   { inst: 'piano',             drive: 0.42, hybridSynthMix: 0.00, gain: 0.48, pan: -0.08, desc: 'Dark overdriven Nether piano' },
  soloViolin:          { inst: 'violin',            drive: 0.14, hybridSynthMix: 0.00, gain: 0.52, pan: -0.32, desc: 'Real studio solo violin' },
  soloViolinGrim:      { inst: 'violin',            drive: 0.38, hybridSynthMix: 0.00, gain: 0.50, pan: -0.28, desc: 'Overdriven emotional dark violin' },
  soloCello:           { inst: 'cello',             drive: 0.18, hybridSynthMix: 0.00, gain: 0.48, pan:  0.26, desc: 'Real studio solo cello' },
  celloOverdriven:     { inst: 'cello',             drive: 0.58, hybridSynthMix: 0.00, gain: 0.46, pan:  0.24, desc: 'Gritty overdriven cello wall' },
  contrabassSub:       { inst: 'contrabass',        drive: 0.28, hybridSynthMix: 0.00, gain: 0.50, pan:  0.44, desc: 'Deep acoustic contrabass' },
  contrabassNether:    { inst: 'contrabass',        drive: 0.72, hybridSynthMix: 0.00, gain: 0.52, pan:  0.38, desc: 'Heavy distorted Nether contrabass drone' },
  frenchHornEpic:      { inst: 'french_horn',       drive: 0.22, hybridSynthMix: 0.00, gain: 0.42, pan: -0.20, desc: 'Warm studio French horn' },
  frenchHornDoom:      { inst: 'french_horn',       drive: 0.50, hybridSynthMix: 0.00, gain: 0.44, pan: -0.18, desc: 'Grim saturated Nether horn call' },
  concertHarpSpace:    { inst: 'orchestral_harp',   drive: 0.08, hybridSynthMix: 0.00, gain: 0.36, pan: -0.44, desc: 'Ethereal space concert harp' },
  stringSectionLush:   { inst: 'string_ensemble_1', drive: 0.16, hybridSynthMix: 0.00, gain: 0.30, pan:  0.00, desc: 'Wide symphonic string bed' },
  pizzicatoChamber:    { inst: 'pizzicato_strings', drive: 0.10, hybridSynthMix: 0.00, gain: 0.38, pan: -0.14, desc: 'Plucked chamber pizzicato' },
  timpaniThunder:      { inst: 'timpani',           drive: 0.38, hybridSynthMix: 0.00, gain: 0.46, pan:  0.12, desc: 'Booming orchestral timpani' },
  violaDark:           { inst: 'viola',             drive: 0.20, hybridSynthMix: 0.00, gain: 0.34, pan: -0.06, desc: 'Dark alto viola harmony' },
};

export function createComposition(meta = {}) {
  const events = [];

  const resolvePreset = (presetOrInst, opts = {}) => {
    const p = STUDIO_PRESETS[presetOrInst];
    if (p) {
      return {
        inst: p.inst,
        drive: opts.drive ?? p.drive,
        hybridSynthMix: opts.hybridSynthMix ?? p.hybridSynthMix,
        gain: opts.gain ?? p.gain,
        pan: opts.pan ?? p.pan,
        expr: opts.expr ?? 0.84,
        vibrato: opts.vibrato,
        ensembleMix: opts.ensembleMix,
      };
    }
    return {
      inst: presetOrInst,
      drive: opts.drive,
      hybridSynthMix: opts.hybridSynthMix ?? 0.0,
      gain: opts.gain ?? 0.44,
      pan: opts.pan,
      expr: opts.expr ?? 0.84,
      vibrato: opts.vibrato,
      ensembleMix: opts.ensembleMix,
    };
  };

  const api = {
    meta,
    events,
    note(presetOrInst, beat, dur, note, opts = {}) {
      const cfg = resolvePreset(presetOrInst, opts);
      events.push({ ...cfg, midi: toMidi(note), beat, dur, vel: opts.vel ?? 0.82, humanize: opts.humanize ?? 0 });
      return api;
    },
    chord(presetOrInst, beat, dur, notes, opts = {}) {
      const cfg = resolvePreset(presetOrInst, opts);
      const strum = opts.strum ?? 0.04;
      const spread = opts.spread ?? 0.32;
      const vel = opts.vel ?? 0.78;
      notes.forEach((n, i) => {
        const frac = notes.length > 1 ? (i / (notes.length - 1)) * 2 - 1 : 0;
        events.push({
          ...cfg, midi: toMidi(n), beat: beat + i * strum, dur,
          vel: vel * (0.90 + 0.10 * (i / Math.max(1, notes.length - 1))),
          pan: opts.pan !== undefined ? opts.pan : Math.max(-0.85, Math.min(0.85, (cfg.pan || 0) + frac * spread)),
        });
      });
      return api;
    },
    spaceChord(presetOrInst, beat, dur, notes, opts = {}) {
      return api.chord(presetOrInst, beat, dur, notes, {
        strum: opts.strum ?? 0.16, spread: opts.spread ?? 0.55, vel: opts.vel ?? 0.74, ...opts,
      });
    },
    arpeggio(presetOrInst, beat, notes, stepBeats = 0.5, noteDur = 2.6, opts = {}) {
      const cfg = resolvePreset(presetOrInst, opts);
      const vel = opts.vel ?? 0.72;
      notes.forEach((n, i) => {
        if (n !== null) {
          events.push({ ...cfg, midi: toMidi(n), beat: beat + i * stepBeats, dur: noteDur, vel: vel * (0.88 + 0.12 * Math.sin(i * 0.9)) });
        }
      });
      return api;
    },
    drone(presetOrInst, beat, dur, note, opts = {}) {
      return api.note(presetOrInst, beat, dur, note, { vel: opts.vel ?? 0.88, ...opts });
    },
    melody(presetOrInst, startBeat, notes, opts = {}) {
      const cfg = resolvePreset(presetOrInst, opts);
      const legato = opts.legato ?? 1.05;
      let b = startBeat;
      for (const item of notes) {
        const [n, d, v = opts.vel ?? 0.84] = item;
        if (n !== null && n !== undefined) {
          events.push({ ...cfg, midi: toMidi(n), beat: b, dur: d * legato, vel: v });
        }
        b += d;
      }
      return b;
    },
    toTrack() {
      return {
        id: meta.id || 'customTrack',
        name: meta.name || 'Untitled Composition',
        genre: meta.genre || 'Orchestral',
        biome: meta.biome || 'overworld',
        bpm: meta.bpm || 56,
        key: meta.key || 'D minor',
        reverbRt60: meta.reverbRt60 ?? 9.0,
        reverbWet: meta.reverbWet ?? 0.58,
        reverbDamp: meta.reverbDamp ?? 3800,
        reverbMod: meta.reverbMod ?? 0.65,
        reverbTail: meta.reverbTail ?? 6.5,
        delayWet: meta.delayWet ?? 0.30,
        delayFb: meta.delayFb ?? 0.44,
        delayDamp: meta.delayDamp ?? 2400,
        busDrive: meta.busDrive ?? 0.24,
        busTone: meta.busTone ?? 5000,
        exportFile: meta.exportFile || `${meta.id || 'custom'}.wav`,
        buildEvents: () => events.slice(),
      };
    },
    async render(opts = {}) {
      const res = await renderOrchestraTrackOffline(api.toTrack(), opts);
      return { ...res, toWav: () => wasm.encodeWav(res.left, res.right, res.sampleRate) };
    },
  };
  return api;
}
