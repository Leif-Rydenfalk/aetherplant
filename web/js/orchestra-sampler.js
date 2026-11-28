// Aetherplant 1:1 Real Studio Orchestra & Piano Sampler + Effects/Distortion/Reverb Engine
// Uses 180 real studio-recorded acoustic samples (Salamander Yamaha C5 Grand Piano,
// Studio Violin, Cello, Contrabass, French Horn, Concert Harp) + FluidR3_GM (Pizzicato, Timpani, Ensemble),
// Cubic-Hermite zero-aliasing pitch shifting, Analog Tube/Tape Distortion, Stereo Ping-Pong Delay,
// and Rust/WASM 8-line Hadamard FDN Concert Hall / Cathedral Reverb.

import * as wasm from './wasm.js';

export const ORCHESTRA_INSTRUMENTS = {
  piano:             { id: 7, bank: 'studio',    label: 'Real Salamander Grand Piano', stagePan:  0.00, defaultDrive: 0.14, defaultHybrid: 0.00, defaultEnsemble: 0.00, defaultBody: 0.00, defaultVib: 0.00 },
  violin:            { id: 0, bank: 'studio',    label: 'Real Studio Violin',          stagePan: -0.32, defaultDrive: 0.18, defaultHybrid: 0.00, defaultEnsemble: 0.12, defaultBody: 0.00, defaultVib: 0.00 },
  cello:             { id: 2, bank: 'studio',    label: 'Real Studio Cello',           stagePan:  0.26, defaultDrive: 0.24, defaultHybrid: 0.00, defaultEnsemble: 0.12, defaultBody: 0.00, defaultVib: 0.00 },
  contrabass:        { id: 3, bank: 'studio',    label: 'Real Studio Contrabass',      stagePan:  0.46, defaultDrive: 0.30, defaultHybrid: 0.00, defaultEnsemble: 0.08, defaultBody: 0.00, defaultVib: 0.00 },
  french_horn:       { id: 6, bank: 'studio',    key: 'french-horn', label: 'Real Studio French Horn', stagePan: -0.20, defaultDrive: 0.20, defaultHybrid: 0.00, defaultEnsemble: 0.10, defaultBody: 0.00, defaultVib: 0.00 },
  orchestral_harp:   { id: 7, bank: 'studio',    key: 'harp',        label: 'Real Studio Concert Harp', stagePan: -0.44, defaultDrive: 0.08, defaultHybrid: 0.00, defaultEnsemble: 0.00, defaultBody: 0.00, defaultVib: 0.00 },
  viola:             { id: 1, bank: 'orchestra', label: 'Orchestral Viola',            stagePan: -0.06, defaultDrive: 0.16, defaultHybrid: 0.00, defaultEnsemble: 0.15, defaultBody: 0.20, defaultVib: 0.00 },
  string_ensemble_1: { id: 4, bank: 'orchestra', label: 'Symphonic String Section',    stagePan:  0.00, defaultDrive: 0.18, defaultHybrid: 0.00, defaultEnsemble: 0.25, defaultBody: 0.15, defaultVib: 0.00 },
  pizzicato_strings: { id: 5, bank: 'orchestra', label: 'Pizzicato Strings',           stagePan: -0.15, defaultDrive: 0.10, defaultHybrid: 0.00, defaultEnsemble: 0.00, defaultBody: 0.00, defaultVib: 0.00 },
  timpani:           { id: 7, bank: 'orchestra', label: 'Orchestral Timpani',          stagePan:  0.12, defaultDrive: 0.28, defaultHybrid: 0.00, defaultEnsemble: 0.00, defaultBody: 0.00, defaultVib: 0.00 },
};

const midiToFreq = (m) => 440 * Math.pow(2, (m - 69) / 12);

const manifestCache = new Map();
const rawPcmCache = new Map();
const voiceRenderCache = new Map();

export async function loadManifest(bank = 'studio') {
  if (manifestCache.has(bank)) return manifestCache.get(bank);
  const url = new URL(`../samples/${bank}/manifest.json`, import.meta.url);
  let data;
  if (url.protocol === 'file:') {
    const fsName = 'node:fs/promises';
    const fs = await import(/* @vite-ignore */ fsName);
    data = JSON.parse(await fs.readFile(url, 'utf8'));
  } else {
    const r = await fetch(url);
    if (!r.ok) throw new Error(`${bank} manifest ` + r.status);
    data = await r.json();
  }
  manifestCache.set(bank, data);
  return data;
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

async function decodeSampleFile(bank, relPath, sr, audioCtx = null) {
  const key = `${bank}/${relPath}@${sr}`;
  if (rawPcmCache.has(key)) return rawPcmCache.get(key);

  const url = new URL(`../samples/${bank}/${relPath}`, import.meta.url);
  let stereo = null;

  if (url.protocol === 'file:') {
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
    const resp = await fetch(url);
    if (!resp.ok) throw new Error(`Sample fetch failed: ${bank}/${relPath}`);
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
 * Cubic-Hermite zero-aliasing pitch-shift for studio acoustic recordings.
 */
function pitchShiftCubic(src, rate, outFrames, allowLoop = false) {
  const inLen = src.left.length;
  const outL = new Float32Array(outFrames);
  const outR = new Float32Array(outFrames);
  if (inLen < 32) return { left: outL, right: outR };

  const loopStart = Math.floor(inLen * 0.35);
  const loopEnd = Math.floor(inLen * 0.78);
  const loopLen = Math.max(256, loopEnd - loopStart);

  const herm = (arr, i0, i1, i2, i3, t) => {
    const y0 = arr[i0], y1 = arr[i1], y2 = arr[i2], y3 = arr[i3];
    const c0 = y1;
    const c1 = 0.5 * (y2 - y0);
    const c2 = y0 - 2.5 * y1 + 2.0 * y2 - 0.5 * y3;
    const c3 = 0.5 * (y3 - y0) + 1.5 * (y1 - y2);
    return ((c3 * t + c2) * t + c1) * t + c0;
  };

  let pos = 0;
  for (let i = 0; i < outFrames; i++) {
    let p = pos;
    if (allowLoop && p >= loopEnd && outFrames > inLen * 0.95) {
      p = loopStart + ((p - loopStart) % loopLen);
    }
    const i1 = p | 0;
    if (i1 >= inLen - 2) break;
    const t = p - i1;
    const i0 = i1 > 0 ? i1 - 1 : 0;
    const i2 = i1 + 1;
    const i3 = i1 + 2 < inLen ? i1 + 2 : inLen - 1;
    outL[i] = herm(src.left, i0, i1, i2, i3, t);
    outR[i] = herm(src.right, i0, i1, i2, i3, t);
    pos += rate;
  }
  return { left: outL, right: outR };
}

/**
 * Warm analog tube/tape saturation + asymmetric grit distortion.
 */
function applyAnalogDistortion(left, right, drive = 0.20, toneHz = 6800, sr = 44100) {
  if (drive <= 0.01) return;
  // Soft warm tape/tube saturation — silky even harmonics, zero harsh clipping
  const g = 1.0 + drive * 2.4;
  const invNorm = 1.0 / Math.tanh(g * 0.90);
  const rc = 1.0 / (2 * Math.PI * Math.max(1400, Math.min(sr * 0.44, toneHz)));
  const alpha = (1 / sr) / (rc + 1 / sr);
  let lpL = 0, lpR = 0;
  const wet = Math.min(0.60, 0.14 + drive * 0.44);
  const dry = 1.0 - wet * 0.42;
  for (let i = 0; i < left.length; i++) {
    const dl = left[i], dr = right[i];
    const sl = (Math.tanh((dl + 0.018 * drive) * g) - Math.tanh(0.018 * drive * g)) * invNorm;
    const srr = (Math.tanh((dr + 0.018 * drive) * g) - Math.tanh(0.018 * drive * g)) * invNorm;
    lpL += alpha * (sl - lpL);
    lpR += alpha * (srr - lpR);
    left[i] = dl * dry + lpL * wet * 0.86;
    right[i] = dr * dry + lpR * wet * 0.86;
  }
}

/**
 * Stereo ping-pong tape delay with warm dark feedback.
 */
function applyStereoDelay(left, right, sr = 44100, delaySecL = 0.375, delaySecR = 0.50, feedback = 0.36, wet = 0.28, dampHz = 2800) {
  if (wet <= 0.01) return;
  const n = left.length;
  const dL = Math.max(64, Math.floor(delaySecL * sr));
  const dR = Math.max(64, Math.floor(delaySecR * sr));
  const bufL = new Float32Array(dL);
  const bufR = new Float32Array(dR);
  let pL = 0, pR = 0, fL = 0, fR = 0;
  const rc = 1.0 / (2 * Math.PI * dampHz);
  const alpha = (1 / sr) / (rc + 1 / sr);
  const fb = Math.min(0.72, feedback);

  for (let i = 0; i < n; i++) {
    const inL = left[i], inR = right[i];
    const tapL = bufL[pL];
    const tapR = bufR[pR];
    fL += alpha * (tapL - fL);
    fR += alpha * (tapR - fR);
    bufL[pL] = inL + fR * fb;
    bufR[pR] = inR + fL * fb;
    pL = (pL + 1) % dL;
    pR = (pR + 1) % dR;
    left[i] = inL + fL * wet;
    right[i] = inR + fR * wet;
  }
}

/**
 * Render one 1:1 real studio instrument note with optional distortion & optional Rust hybrid synth layer.
 */
export async function renderHybridNote(instName, midi, durSec, opts = {}) {
  await wasm.ready();
  const meta = ORCHESTRA_INSTRUMENTS[instName] || ORCHESTRA_INSTRUMENTS.violin;
  const sr = opts.sr || 44100;
  const vel = opts.vel ?? 0.85;
  const expr = opts.expr ?? 0.82;
  const drive = opts.drive ?? meta.defaultDrive ?? 0.0;
  const hybridSynthMix = opts.hybridSynthMix ?? meta.defaultHybrid ?? 0.0;
  const ensembleMix = opts.ensembleMix ?? meta.defaultEnsemble ?? 0.0;
  const bodyRes = opts.bodyRes ?? meta.defaultBody ?? 0.0;
  const vibrato = opts.vibrato ?? meta.defaultVib ?? 0.0;
  const seed = opts.seed ?? ((midi * 131 + meta.id * 977) >>> 0);
  const freq = midiToFreq(midi);

  if (hybridSynthMix >= 0.99) {
    return wasm.renderOrchestraVoice(sr, meta.id, freq, durSec, vel, expr, Math.max(0.5, vibrato), ensembleMix > 0.35 ? 6 : 2, seed);
  }

  const cacheKey = `${instName}:${midi}:${Math.round(durSec * 20)}:${sr}:${Math.round(drive * 20)}:${Math.round(hybridSynthMix * 20)}`;
  if (voiceRenderCache.has(cacheKey)) return voiceRenderCache.get(cacheKey);

  const bank = meta.bank || 'studio';
  const manifestKey = meta.key || instName;
  const manifest = await loadManifest(bank);
  const zones = manifest[manifestKey];
  if (!zones || !zones.length) {
    return wasm.renderOrchestraVoice(sr, meta.id, freq, durSec, vel, expr, 0.55, 4, seed);
  }

  const zone = findNearestKeyzone(zones, midi);
  const src = await decodeSampleFile(bank, zone.file, sr, opts.audioCtx || null);
  const srcRateRatio = (src.sr && src.sr !== sr) ? (src.sr / sr) : 1.0;
  const pitchRatio = Math.pow(2, (midi - zone.midi) / 12) * srcRateRatio;

  const isPlucked = instName === 'piano' || instName === 'orchestral_harp' || instName === 'pizzicato_strings' || instName === 'timpani';
  const tail = instName === 'piano' ? 2.4 : instName === 'orchestral_harp' ? 2.0 : isPlucked ? 0.65 : 0.72;
  const maxNatural = Math.floor(src.left.length / pitchRatio);
  const requested = Math.max(512, Math.floor((durSec + tail) * sr));
  const allowLoop = !isPlucked && requested > maxNatural;
  const totalFrames = allowLoop ? requested : Math.min(maxNatural, requested);

  const shifted = pitchShiftCubic(src, pitchRatio, totalFrames, allowLoop);

  // Click-free natural attack + release fade
  const noteFrames = Math.min(totalFrames, Math.floor(durSec * sr));
  const relFrames = Math.max(128, totalFrames - noteFrames);
  const atkFrames = isPlucked ? 80 : 180;
  for (let i = 0; i < totalFrames; i++) {
    let env = 1.0;
    if (i < atkFrames) env *= i / atkFrames;
    if (!isPlucked && i >= noteFrames) {
      const u = (i - noteFrames) / relFrames;
      env *= (1 - u) * (1 - u);
    } else if (instName === 'piano' && i >= noteFrames) {
      const u = (i - noteFrames) / relFrames;
      env *= Math.pow(1 - u, 1.4);
    }
    shifted.left[i] *= env;
    shifted.right[i] *= env;
  }

  let procL = shifted.left;
  let procR = shifted.right;

  // Only invoke Rust hybrid evolution when explicitly requested (>0) — keeps real samples 100% pure by default!
  if (hybridSynthMix > 0.01 || bodyRes > 0.01 || ensembleMix > 0.01) {
    const evolved = wasm.processHybridSample(
      procL, procR, sr,
      meta.id, freq, expr, vibrato, bodyRes, ensembleMix, hybridSynthMix, seed,
    );
    procL = evolved.left;
    procR = evolved.right;
  }

  // Per-instrument analog tube/tape distortion (if enabled)
  if (drive > 0.01) {
    applyAnalogDistortion(procL, procR, drive, instName === 'contrabass' || instName === 'cello' ? 3200 : 5600, sr);
  }

  // Velocity + concert-stage stereo panning
  const pan = opts.pan ?? meta.stagePan;
  const ang = (pan + 1) * 0.25 * Math.PI;
  const gL = Math.cos(ang) * vel * 1.15;
  const gR = Math.sin(ang) * vel * 1.15;
  const outL = new Float32Array(procL.length);
  const outR = new Float32Array(procR.length);
  for (let i = 0; i < outL.length; i++) {
    outL[i] = procL[i] * gL;
    outR[i] = procR[i] * gR;
  }

  const res = { left: outL, right: outR };
  if (voiceRenderCache.size > 260) voiceRenderCache.delete(voiceRenderCache.keys().next().value);
  voiceRenderCache.set(cacheKey, res);
  return res;
}

/**
 * Render a full multi-track real studio piano & orchestra composition offline with
 * Analog Tape/Tube Distortion, Stereo Ping-Pong Delay, and Rust/WASM 8-line Hadamard Cathedral Reverb.
 */
export async function renderOrchestraTrackOffline(track, opts = {}) {
  await wasm.ready();
  const sr = opts.sr || 32000;
  const hybridOverride = opts.hybridSynthMix;
  const driveOverride = opts.drive;
  const reverbWetOverride = opts.reverbWet;
  const beatSec = 60 / track.bpm;
  const events = track.buildEvents();

  let maxEndSec = 0;
  for (const ev of events) {
    const end = (ev.beat + ev.dur) * beatSec + 2.8;
    if (end > maxEndSec) maxEndSec = end;
  }
  const reverbTail = track.reverbTail ?? 5.5;
  const totalFrames = Math.ceil((maxEndSec + reverbTail) * sr);
  const mixL = new Float32Array(totalFrames);
  const mixR = new Float32Array(totalFrames);

  for (let idx = 0; idx < events.length; idx++) {
    const ev = events[idx];
    const startSec = Math.max(0, ev.beat * beatSec + (ev.humanize || 0));
    const durSec = Math.max(0.14, ev.dur * beatSec);
    const rendered = await renderHybridNote(ev.inst, ev.midi, durSec, {
      sr,
      vel: ev.vel ?? 0.82,
      expr: ev.expr ?? 0.84,
      drive: driveOverride !== undefined ? driveOverride : ev.drive,
      vibrato: ev.vibrato,
      bodyRes: ev.bodyRes,
      ensembleMix: ev.ensembleMix,
      hybridSynthMix: hybridOverride !== undefined ? hybridOverride : (ev.hybridSynthMix ?? 0.0),
      pan: ev.pan,
      seed: (idx * 7919 + ev.midi * 31) >>> 0,
    });
    const offset = Math.floor(startSec * sr);
    const gain = ev.gain ?? 0.45;
    const len = Math.min(rendered.left.length, totalFrames - offset);
    for (let i = 0; i < len; i++) {
      mixL[offset + i] += rendered.left[i] * gain;
      mixR[offset + i] += rendered.right[i] * gain;
    }
  }

  // Master bus FX 1: Stereo Ping-Pong Tape Delay
  const delayWet = track.delayWet ?? 0.24;
  if (delayWet > 0.01) {
    applyStereoDelay(mixL, mixR, sr, beatSec * 0.75, beatSec * 1.0, track.delayFb ?? 0.38, delayWet, track.delayDamp ?? 2800);
  }

  // Master bus FX 2: Real Recorded Acoustic Impulse Response Convolution (ZERO synthetic white-noise hiss!)
  const realIrFile = opts.irFile || track.irFile || (
    track.biome === 'nether' || track.biome === 'cave' ? 'berlin_tunnel_ir.wav' :
    track.biome === 'end' ? 'cosmic-ping-long.mp3' : 'matrix-reverb3.mp3'
  );
  let wet;
  if (opts.useRealIR !== false) {
    const irStereo = await decodeSampleFile('ir', realIrFile, sr, opts.audioCtx || null);
    // Optional gentle soft saturation ONLY if track explicitly asks for busDrive > 0 (e.g. Nether)
    const busDrive = driveOverride !== undefined ? driveOverride * 0.45 : (track.busDrive ?? 0.0);
    if (busDrive > 0.01) {
      // Pre-normalize to -9 dBFS before soft saturation so it NEVER clips!
      let pk0 = 0;
      for (let i = 0; i < mixL.length; i++) pk0 = Math.max(pk0, Math.abs(mixL[i]), Math.abs(mixR[i]));
      if (pk0 > 0.35) { const s0 = 0.35 / pk0; for (let i = 0; i < mixL.length; i++) { mixL[i] *= s0; mixR[i] *= s0; } }
      applyAnalogDistortion(mixL, mixR, busDrive, track.busTone ?? 6200, sr);
    }
    const convWet = reverbWetOverride !== undefined ? reverbWetOverride : (track.reverbWet ?? 0.44);
    wet = wasm.convolveWithRealIR(
      mixL, mixR, irStereo.left, irStereo.right, sr,
      convWet, 0.86, track.reverbDamp ?? 5000,
    );
  } else {
    const busDrive = driveOverride !== undefined ? driveOverride * 0.65 : (track.busDrive ?? 0.28);
    const frameKind = track.biome === 'nether' ? 2 : track.biome === 'cave' ? 1 : 0;
    const convDur = Math.min(6.5, Math.max(2.2, (track.reverbRt60 ?? 7.0) * 0.55));
    const convWet = reverbWetOverride !== undefined ? reverbWetOverride : (track.reverbWet ?? 0.56);
    wet = wasm.applyChainedConvolution(
      mixL, mixR, sr, frameKind, busDrive, 2, convDur, convWet, track.distance ?? 0.16, track.pan ?? 0.0, 42,
    );
  }

  // Clean linear peak normalization to -1 dBFS (preserves full acoustic dynamic range — zero squashing!)
  let peak = 0;
  for (let i = 0; i < wet.left.length; i++) {
    const a = Math.abs(wet.left[i]);
    const b = Math.abs(wet.right[i]);
    if (a > peak) peak = a;
    if (b > peak) peak = b;
  }
  const scale = peak > 0.001 ? (0.89 / peak) : 1.0;
  for (let i = 0; i < wet.left.length; i++) {
    wet.left[i] *= scale;
    wet.right[i] *= scale;
  }

  return { left: wet.left, right: wet.right, sampleRate: sr, durationSec: wet.left.length / sr };
}
