// Aetherplant Hybrid Orchestra Sampler — Real FluidR3_GM Acoustic Samples + Rust/WASM Physical Strings
// Works seamlessly in BOTH Browser (Web Audio API) and Node.js (offline WAV rendering via ffmpeg).

import * as wasm from './wasm.js';

export const ORCHESTRA_INSTRUMENTS = {
  violin:            { id: 0, label: 'Solo Violin',             stagePan: -0.34, defaultHybrid: 0.28, defaultEnsemble: 0.30, defaultBody: 0.65, defaultVib: 0.65 },
  viola:             { id: 1, label: 'Solo Viola',              stagePan: -0.06, defaultHybrid: 0.28, defaultEnsemble: 0.35, defaultBody: 0.62, defaultVib: 0.55 },
  cello:             { id: 2, label: 'Solo Cello',              stagePan:  0.28, defaultHybrid: 0.26, defaultEnsemble: 0.32, defaultBody: 0.65, defaultVib: 0.52 },
  contrabass:        { id: 3, label: 'Contrabass',              stagePan:  0.48, defaultHybrid: 0.25, defaultEnsemble: 0.30, defaultBody: 0.68, defaultVib: 0.25 },
  string_ensemble_1: { id: 4, label: 'Symphonic String Section',stagePan:  0.00, defaultHybrid: 0.34, defaultEnsemble: 0.62, defaultBody: 0.55, defaultVib: 0.50 },
  pizzicato_strings: { id: 5, label: 'Pizzicato Strings',       stagePan: -0.15, defaultHybrid: 0.18, defaultEnsemble: 0.25, defaultBody: 0.55, defaultVib: 0.00 },
  french_horn:       { id: 6, label: 'French Horn',             stagePan: -0.22, defaultHybrid: 0.24, defaultEnsemble: 0.32, defaultBody: 0.60, defaultVib: 0.35 },
  orchestral_harp:   { id: 7, label: 'Orchestral Concert Harp', stagePan: -0.45, defaultHybrid: 0.20, defaultEnsemble: 0.25, defaultBody: 0.50, defaultVib: 0.00 },
  timpani:           { id: 7, label: 'Orchestral Timpani',      stagePan:  0.12, defaultHybrid: 0.00, defaultEnsemble: 0.15, defaultBody: 0.45, defaultVib: 0.00 },
};

const midiToFreq = (m) => 440 * Math.pow(2, (m - 69) / 12);

let manifestCache = null;
const rawPcmCache = new Map(); // key: `${inst}/${file}@${sr}` -> { left: Float32Array, right: Float32Array }
const voiceRenderCache = new Map();

export async function loadManifest() {
  if (manifestCache) return manifestCache;
  const url = new URL('../samples/orchestra/manifest.json', import.meta.url);
  if (url.protocol === 'file:') {
    const fsName = 'node:fs/promises';
    const fs = await import(/* @vite-ignore */ fsName);
    manifestCache = JSON.parse(await fs.readFile(url, 'utf8'));
  } else {
    const r = await fetch(url);
    if (!r.ok) throw new Error('orchestra manifest ' + r.status);
    manifestCache = await r.json();
  }
  return manifestCache;
}

export function findNearestKeyzone(zones, targetMidi) {
  let best = zones[0];
  let bestDist = Math.abs(zones[0].midi - targetMidi);
  for (let i = 1; i < zones.length; i++) {
    const d = Math.abs(zones[i].midi - targetMidi);
    if (d < bestDist) {
      bestDist = d;
      best = zones[i];
    }
  }
  return best;
}

async function decodeSampleFile(relPath, sr, audioCtx = null) {
  const key = `${relPath}@${sr}`;
  if (rawPcmCache.has(key)) return rawPcmCache.get(key);

  const url = new URL(`../samples/orchestra/${relPath}`, import.meta.url);
  let stereo = null;

  if (url.protocol === 'file:') {
    // Node.js offline decoding via ffmpeg -> stereo f32le at target sampleRate
    const cpName = 'node:child_process';
    const urlModName = 'node:url';
    const cp = await import(/* @vite-ignore */ cpName);
    const { fileURLToPath } = await import(/* @vite-ignore */ urlModName);
    const filePath = fileURLToPath(url);
    const raw = cp.execFileSync('ffmpeg', [
      '-v', 'error', '-i', filePath,
      '-ac', '2', '-ar', String(sr), '-f', 'f32le', '-',
    ], { maxBuffer: 32 * 1024 * 1024 });
    const floats = new Float32Array(raw.buffer, raw.byteOffset, raw.byteLength >> 2);
    const frames = floats.length >> 1;
    const left = new Float32Array(frames);
    const right = new Float32Array(frames);
    for (let i = 0; i < frames; i++) {
      left[i] = floats[i * 2];
      right[i] = floats[i * 2 + 1];
    }
    stereo = { left, right };
  } else {
    // Browser Web Audio API decoding
    const resp = await fetch(url);
    if (!resp.ok) throw new Error(`Sample fetch failed: ${relPath}`);
    const arr = await resp.arrayBuffer();
    const ac = audioCtx || new (window.AudioContext || window.webkitAudioContext)();
    const decoded = await ac.decodeAudioData(arr);
    const left = decoded.getChannelData(0).slice();
    const right = decoded.numberOfChannels > 1 ? decoded.getChannelData(1).slice() : left.slice();
    stereo = { left, right, sr: decoded.sampleRate };
  }

  rawPcmCache.set(key, stereo);
  return stereo;
}

/**
 * Resample & pitch-shift a decoded stereo sample to target pitch & duration,
 * with smooth crossfade looping if the requested note duration exceeds the sample length.
 */
function pitchShiftSample(src, rate, outFrames) {
  const inLen = src.left.length;
  const outL = new Float32Array(outFrames);
  const outR = new Float32Array(outFrames);
  if (inLen < 32) return { left: outL, right: outR };

  // Loop region in steady-state body (35%..78% of sample) for sustained strings/horns
  const loopStart = Math.floor(inLen * 0.35);
  const loopEnd = Math.floor(inLen * 0.78);
  const loopLen = Math.max(256, loopEnd - loopStart);

  let pos = 0;
  for (let i = 0; i < outFrames; i++) {
    let p = pos;
    if (p >= loopEnd && outFrames > inLen * 0.95) {
      p = loopStart + ((p - loopStart) % loopLen);
    }
    if (p >= inLen - 2) break;
    const i0 = p | 0;
    const f = p - i0;
    outL[i] = src.left[i0] * (1 - f) + src.left[i0 + 1] * f;
    outR[i] = src.right[i0] * (1 - f) + src.right[i0 + 1] * f;
    pos += rate;
  }
  return { left: outL, right: outR };
}

/**
 * Render one hybrid orchestral note (Real Acoustic Sample + Rust/WASM Physical String Evolution).
 */
export async function renderHybridNote(instName, midi, durSec, opts = {}) {
  await wasm.ready();
  const meta = ORCHESTRA_INSTRUMENTS[instName] || ORCHESTRA_INSTRUMENTS.violin;
  const sr = opts.sr || 22050;
  const vel = opts.vel ?? 0.85;
  const expr = opts.expr ?? 0.78;
  const vibrato = opts.vibrato ?? meta.defaultVib;
  const bodyRes = opts.bodyRes ?? meta.defaultBody;
  const ensembleMix = opts.ensembleMix ?? meta.defaultEnsemble;
  const hybridSynthMix = opts.hybridSynthMix ?? meta.defaultHybrid;
  const seed = opts.seed ?? ((midi * 131 + meta.id * 977) >>> 0);
  const freq = midiToFreq(midi);

  // Pure Rust physical synth mode when hybridSynthMix >= 0.99
  if (hybridSynthMix >= 0.99) {
    const ensSz = ensembleMix > 0.4 ? 6 : 2;
    return wasm.renderOrchestraVoice(sr, meta.id, freq, durSec, vel, expr, vibrato, ensSz, seed);
  }

  const cacheKey = `${instName}:${midi}:${Math.round(durSec * 20)}:${sr}:${Math.round(hybridSynthMix * 20)}:${Math.round(ensembleMix * 20)}`;
  if (voiceRenderCache.has(cacheKey)) return voiceRenderCache.get(cacheKey);

  const manifest = await loadManifest();
  const zones = manifest[instName];
  if (!zones || !zones.length) {
    return wasm.renderOrchestraVoice(sr, meta.id, freq, durSec, vel, expr, vibrato, 4, seed);
  }

  const zone = findNearestKeyzone(zones, midi);
  const src = await decodeSampleFile(zone.file, sr, opts.audioCtx || null);
  const srcRateRatio = (src.sr && src.sr !== sr) ? (src.sr / sr) : 1.0;
  const pitchRatio = Math.pow(2, (midi - zone.midi) / 12) * srcRateRatio;

  const tail = (instName === 'pizzicato_strings' || instName === 'timpani') ? 0.55 :
               (instName === 'orchestral_harp') ? 1.8 : 0.75;
  const totalFrames = Math.max(512, Math.floor((durSec + tail) * sr));
  const shifted = pitchShiftSample(src, pitchRatio, totalFrames);

  // Apply natural release fade on the raw sample before Rust hybrid evolution
  const noteFrames = Math.min(totalFrames, Math.floor(durSec * sr));
  const relFrames = Math.max(128, totalFrames - noteFrames);
  const isPerc = instName === 'pizzicato_strings' || instName === 'timpani' || instName === 'orchestral_harp';
  if (!isPerc) {
    for (let i = noteFrames; i < totalFrames; i++) {
      const u = (i - noteFrames) / relFrames;
      const g = (1 - u) * (1 - u);
      shifted.left[i] *= g;
      shifted.right[i] *= g;
    }
  }

  // Evolve the real sample inside Rust/WASM (bow swell, body formants, stereo ensemble, physical synth blend)
  const evolved = wasm.processHybridSample(
    shifted.left, shifted.right, sr,
    meta.id, freq, expr, vibrato, bodyRes, ensembleMix, hybridSynthMix, seed,
  );

  // Scale by velocity + stage pan
  const pan = opts.pan ?? meta.stagePan;
  const ang = (pan + 1) * 0.25 * Math.PI;
  const gL = Math.cos(ang) * vel * 1.18;
  const gR = Math.sin(ang) * vel * 1.18;
  const outL = new Float32Array(evolved.left.length);
  const outR = new Float32Array(evolved.right.length);
  for (let i = 0; i < outL.length; i++) {
    outL[i] = evolved.left[i] * gL;
    outR[i] = evolved.right[i] * gR;
  }

  const res = { left: outL, right: outR };
  if (voiceRenderCache.size > 240) voiceRenderCache.delete(voiceRenderCache.keys().next().value);
  voiceRenderCache.set(cacheKey, res);
  return res;
}

/**
 * Render a complete multi-track orchestral composition offline into stereo Float32Arrays
 * with Rust/WASM 8-line Hadamard FDN Concert Hall / Cathedral Reverb + gentle master limiter.
 */
export async function renderOrchestraTrackOffline(track, opts = {}) {
  await wasm.ready();
  const sr = opts.sr || 22050;
  const hybridOverride = opts.hybridSynthMix;
  const beatSec = 60 / track.bpm;
  const events = track.buildEvents();

  let maxEndSec = 0;
  for (const ev of events) {
    const end = (ev.beat + ev.dur) * beatSec + 2.5;
    if (end > maxEndSec) maxEndSec = end;
  }
  const reverbTail = track.reverbTail ?? 4.5;
  const totalFrames = Math.ceil((maxEndSec + reverbTail) * sr);
  const mixL = new Float32Array(totalFrames);
  const mixR = new Float32Array(totalFrames);

  for (let idx = 0; idx < events.length; idx++) {
    const ev = events[idx];
    const startSec = Math.max(0, ev.beat * beatSec + (ev.humanize || 0));
    const durSec = Math.max(0.12, ev.dur * beatSec);
    const rendered = await renderHybridNote(ev.inst, ev.midi, durSec, {
      sr,
      vel: ev.vel ?? 0.8,
      expr: ev.expr ?? 0.78,
      vibrato: ev.vibrato,
      bodyRes: ev.bodyRes,
      ensembleMix: ev.ensembleMix,
      hybridSynthMix: hybridOverride !== undefined ? hybridOverride : ev.hybridSynthMix,
      pan: ev.pan,
      seed: (idx * 7919 + ev.midi * 31) >>> 0,
    });
    const offset = Math.floor(startSec * sr);
    const gain = ev.gain ?? 0.42;
    const len = Math.min(rendered.left.length, totalFrames - offset);
    for (let i = 0; i < len; i++) {
      mixL[offset + i] += rendered.left[i] * gain;
      mixR[offset + i] += rendered.right[i] * gain;
    }
  }

  // Pass through Rust/WASM 8-line Hadamard FDN Concert Hall / Cathedral Reverb
  const wet = wasm.applyLongHallReverb(
    mixL, mixR, sr,
    track.reverbRt60 ?? 5.8,
    track.reverbWet ?? 0.42,
    track.reverbDamp ?? 4600,
    track.reverbMod ?? 0.55,
  );

  // Master peak normalization + warm analog soft-clipper (-1 dBFS ceiling)
  let peak = 0;
  for (let i = 0; i < wet.left.length; i++) {
    const a = Math.abs(wet.left[i]);
    const b = Math.abs(wet.right[i]);
    if (a > peak) peak = a;
    if (b > peak) peak = b;
  }
  const scale = peak > 0.001 ? (0.88 / peak) : 1.0;
  for (let i = 0; i < wet.left.length; i++) {
    wet.left[i] = Math.tanh(wet.left[i] * scale * 1.08) * 0.92;
    wet.right[i] = Math.tanh(wet.right[i] * scale * 1.08) * 0.92;
  }

  return { left: wet.left, right: wet.right, sampleRate: sr, durationSec: wet.left.length / sr };
}
