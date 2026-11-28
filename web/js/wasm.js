// Zero-dependency Rust/WASM loader for aetherplant_bg.wasm (works in Browser and Node.js).
let X = null;
let mem = null;
let loading = null;

async function loadBytes() {
  const url = new URL('../pkg/aetherplant_bg.wasm', import.meta.url);
  if (url.protocol === 'file:') {
    const fsName = 'node:fs/promises';
    const fs = await import(/* @vite-ignore */ fsName);
    return fs.readFile(url);
  }
  const r = await fetch(url);
  if (!r.ok) throw new Error('aetherplant_bg.wasm ' + r.status);
  return r.arrayBuffer();
}

export function ready() {
  if (!loading) {
    loading = (async () => {
      const { instance } = await WebAssembly.instantiate(await loadBytes(), {});
      X = instance.exports;
      mem = X.memory;
      return true;
    })();
  }
  return loading;
}

export const hasWasm = () => !!(X && X.synth_render_voice);

function copyStereo(n) {
  if (!n || !X) return null;
  const b = mem.buffer;
  return {
    left: new Float32Array(b, X.synth_out_left(), n).slice(),
    right: new Float32Array(b, X.synth_out_right(), n).slice(),
  };
}

export function renderVoice(params64, sr, freq, dur, vel = 0.85, seed = 1) {
  if (!hasWasm()) return null;
  const ptr = X.synth_params_ptr();
  new Float32Array(mem.buffer, ptr, 64).set(params64.subarray(0, 64));
  const n = X.synth_render_voice(sr, freq, dur, vel, seed >>> 0);
  return copyStereo(n);
}

export function renderDrum(sr, kind, pitch = 1.0, dur = 0.5, punch = 0.6, seed = 1) {
  if (!hasWasm()) return null;
  return copyStereo(X.synth_render_drum(sr, kind | 0, pitch, dur, punch, seed >>> 0));
}

export function renderBird(sr, baseFreq, sweep, contour, trillRate, trillDepth, syllables, spacing, sylDur, brightness, breath, seed = 1) {
  if (!hasWasm()) return null;
  return copyStereo(X.synth_render_bird(sr, baseFreq, sweep, contour | 0, trillRate, trillDepth, syllables | 0, spacing, sylDur, brightness, breath, seed >>> 0));
}

export function renderSfx(sr, kind, pitch, dur, resonance, grit, brightness, seed = 1) {
  if (!hasWasm()) return null;
  return copyStereo(X.synth_render_sfx(sr, kind | 0, pitch, dur, resonance, grit, brightness, seed >>> 0));
}

export function renderReverbIR(sr, preset, dur, damp, shimmer) {
  if (!hasWasm()) return null;
  return copyStereo(X.synth_render_reverb_ir(sr, preset | 0, dur, damp, shimmer));
}

export function renderMaterial(sr, material, action, intensity = 1.0, pitch = 1.0, seed = 1) {
  if (!hasWasm()) return null;
  return copyStereo(X.synth_render_material(sr, material | 0, action | 0, intensity, pitch, seed >>> 0));
}

export function renderWeather(sr, kind, dur = 4.5, intensity = 0.85, brightness = 0.5, seed = 1) {
  if (!hasWasm()) return null;
  return copyStereo(X.synth_render_weather(sr, kind | 0, dur, intensity, brightness, seed >>> 0));
}

export function applyLongHallReverb(left, right, sr = 44100, rt60 = 9.5, wet = 0.82, dampHz = 4200, modDepth = 0.75) {
  if (!hasWasm() || !X.synth_process_long_hall) return { left, right };
  const n = left.length;
  X.synth_alloc_stereo(n);
  const pL = X.synth_in_left(), pR = X.synth_in_right();
  new Float32Array(mem.buffer, pL, n).set(left);
  new Float32Array(mem.buffer, pR, n).set(right);
  X.synth_process_long_hall(n, sr, rt60, wet, dampHz, modDepth);
  return copyStereo(n);
}

export function renderDreadTrack(sr = 22050, seed = 42, durSec = 60, darkness = 0.82, danger = 0.85) {
  if (!hasWasm() || !X.synth_render_dread_track) return null;
  const n = X.synth_render_dread_track(sr, seed >>> 0, durSec, darkness, danger);
  return copyStereo(n);
}

export function renderDnbDread(sr = 22050, seed = 42, durSec = 50, darkness = 0.88, danger = 0.94) {
  if (!hasWasm() || !X.synth_render_dnb_dread) return null;
  const n = X.synth_render_dnb_dread(sr, seed >>> 0, durSec, darkness, danger);
  return copyStereo(n);
}

export function renderOrchestraVoice(
  sr = 44100, inst = 0, freq = 440, dur = 2.0, vel = 0.85, expr = 0.78, vibrato = 0.62, ensembleSize = 1, seed = 1,
) {
  if (!hasWasm() || !X.synth_render_orchestra_voice) return null;
  const n = X.synth_render_orchestra_voice(sr, inst | 0, freq, dur, vel, expr, vibrato, ensembleSize | 0, seed >>> 0);
  return copyStereo(n);
}

export function processHybridSample(
  left, right, sr = 44100, inst = 0, freq = 440, expr = 0.78, vibrato = 0.55,
  bodyRes = 0.62, ensembleMix = 0.45, hybridSynthMix = 0.30, seed = 1,
) {
  if (!hasWasm() || !X.synth_process_hybrid_sample) return { left, right };
  const n = left.length;
  X.synth_alloc_stereo(n);
  const pL = X.synth_in_left(), pR = X.synth_in_right();
  new Float32Array(mem.buffer, pL, n).set(left);
  new Float32Array(mem.buffer, pR, n).set(right);
  const outN = X.synth_process_hybrid_sample(
    n, sr, inst | 0, freq, expr, vibrato, bodyRes, ensembleMix, hybridSynthMix, seed >>> 0,
  );
  return copyStereo(outN);
}

/**
 * Convolve stereo audio with a REAL recorded stereo Impulse Response in Rust/WASM (exact Radix-2 FFT).
 */
export function convolveWithRealIR(left, right, irLeft, irRight, sr = 44100, wet = 0.42, dry = 0.85, dampHz = 5200) {
  if (!hasWasm() || !X.synth_convolve_real_ir) return { left, right };
  const nSig = left.length;
  const nIr = irLeft.length;
  X.synth_alloc_stereo(nSig);
  X.synth_alloc_ir(nIr);
  new Float32Array(mem.buffer, X.synth_in_left(), nSig).set(left);
  new Float32Array(mem.buffer, X.synth_in_right(), nSig).set(right);
  new Float32Array(mem.buffer, X.synth_ir_left(), nIr).set(irLeft);
  new Float32Array(mem.buffer, X.synth_ir_right(), nIr).set(irRight);
  const outN = X.synth_convolve_real_ir(nSig, nIr, sr, wet, dry, dampHz);
  return copyStereo(outN);
}

/**
 * True Rust/WASM FFT Partitioned Stereo Convolution + Chained Hybrid Frame Convolution
 * + Warm Psychoacoustic Eardrum/Room Distortion + Distance Air-Absorption + ITD Pan.
 */
export function applyChainedConvolution(
  left, right, sr = 44100, frameKind = 0, eardrumDrive = 0.35, chainStages = 2,
  reverbDur = 4.5, reverbWet = 0.52, distance = 0.18, pan = 0.0, seed = 42,
) {
  if (!hasWasm() || !X.synth_process_chained_convolution) return { left, right };
  const n = left.length;
  X.synth_alloc_stereo(n);
  const pL = X.synth_in_left(), pR = X.synth_in_right();
  new Float32Array(mem.buffer, pL, n).set(left);
  new Float32Array(mem.buffer, pR, n).set(right);
  const outN = X.synth_process_chained_convolution(
    n, sr, frameKind | 0, eardrumDrive, chainStages | 0, reverbDur, reverbWet, distance, pan, seed >>> 0,
  );
  return copyStereo(outN);
}

/**
 * Built-in Pitch-Tracking Auto-Tune (scales: 0=Chromatic, 1=Minor/Moll, 2=Phrygian, 3=Major, 4=HarmonicMinor, 5=Pentatonic).
 */
export function applyAutoTune(left, right, sr = 44100, rootPc = 2, scaleKind = 1, retuneSpeed = 0.85, mix = 1.0) {
  if (!hasWasm() || !X.synth_apply_autotune) return { left, right };
  const n = left.length;
  X.synth_alloc_stereo(n);
  const pL = X.synth_in_left(), pR = X.synth_in_right();
  new Float32Array(mem.buffer, pL, n).set(left);
  new Float32Array(mem.buffer, pR, n).set(right);
  const outN = X.synth_apply_autotune(n, sr, rootPc | 0, scaleKind | 0, retuneSpeed, mix);
  return copyStereo(outN);
}

/**
 * Render Human Voices & Bio-Acoustic Animal Sounds (0..9) with optional Auto-Tune snap.
 */
export function renderVocalAnimal(
  sr = 44100, kind = 0, baseFreq = 260, dur = 2.0, grit = 0.25, autotuneAmt = 0.5, rootPc = 2, scaleKind = 1, seed = 42,
) {
  if (!hasWasm() || !X.synth_render_vocal_animal) return null;
  const n = X.synth_render_vocal_animal(sr, kind | 0, baseFreq, dur, grit, autotuneAmt, rootPc | 0, scaleKind | 0, seed >>> 0);
  return copyStereo(n);
}

export function stereoToAudioBuffer(ctx, stereo, sr) {
  if (!ctx || !stereo || !stereo.left.length) return null;
  const buf = ctx.createBuffer(2, stereo.left.length, sr);
  buf.getChannelData(0).set(stereo.left);
  buf.getChannelData(1).set(stereo.right);
  return buf;
}

export function encodeWav(left, right, sampleRate = 44100) {
  const n = left.length, ch = right ? 2 : 1, dataSize = n * ch * 2;
  const buf = new ArrayBuffer(44 + dataSize), v = new DataView(buf);
  const s = (o, str) => { for (let i = 0; i < str.length; i++) v.setUint8(o + i, str.charCodeAt(i)); };
  s(0, 'RIFF'); v.setUint32(4, 36 + dataSize, true); s(8, 'WAVE');
  s(12, 'fmt '); v.setUint32(16, 16, true); v.setUint16(20, 1, true);
  v.setUint16(22, ch, true); v.setUint32(24, sampleRate, true);
  v.setUint32(28, sampleRate * ch * 2, true); v.setUint16(32, ch * 2, true);
  v.setUint16(34, 16, true); s(36, 'data'); v.setUint32(40, dataSize, true);
  let off = 44;
  for (let i = 0; i < n; i++) {
    const l = Math.max(-1, Math.min(1, left[i]));
    v.setInt16(off, l < 0 ? l * 0x8000 : l * 0x7fff, true); off += 2;
    if (right) {
      const r = Math.max(-1, Math.min(1, right[i]));
      v.setInt16(off, r < 0 ? r * 0x8000 : r * 0x7fff, true); off += 2;
    }
  }
  return new Blob([buf], { type: 'audio/wav' });
}
