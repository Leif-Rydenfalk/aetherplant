// Aetherplant Standalone Studio Controller — Zero External Dependencies
// Rust/WASM Universal Procedural Engine + Grand Cathedral Reverb + Infinite Delay + Endless Space

import * as wasm from './wasm.js';
import {
  PRESETS, WAVETABLE_NAMES, REVERB_IR_NAMES, DRUM_NAMES,
  MATERIAL_NAMES, MATERIAL_ACTIONS, WEATHER_NAMES,
  BIRD_SPECIES, BIRD_CONTOURS, SFX_PRESETS, packParams64,
} from './presets.js';
import { SONGS } from './songs.js';
import { CATALOG_100, CATALOG_CATEGORIES } from './catalog100.js';
import { ACOUSTIC_ROOMS, measureRoom } from './emberwild-acoustics.js';
import { DREAD_TRACKS, ACTS, DreadConductor } from './dread-conductor.js';
import { ORCHESTRA_INSTRUMENTS, renderHybridNote, renderOrchestraTrackOffline } from './orchestra-sampler.js';
import { ALL_TRACKS as ORCHESTRA_TRACKS } from './aether-api.js';

const $ = (id) => document.getElementById(id);
const midiToFreq = (m) => 440 * Math.pow(2, (m - 69) / 12);
const NUM_HARMONICS = 16;

// =========================================================================
// 1. STATE
// =========================================================================
const state = {
  ...structuredClone(PRESETS.feltPiano),
  masterVol: 0.84, macroBright: 0.50,
  eqLow: 2.0, eqMid: 0.0, eqHigh: -1.0,
  fxDistMode: 'tube', fxDistDrive: 0.12, fxDistMix: 0.10,
  fxMorph: 0.08, fxMorphFreq: 6200,
  chorusMix: 0.52, chorusRate: 0.42,
  delayMix: 0.38, delayFb: 0.52, delayTone: 2200, infDelay: false,
  verbIR: 0, verbDur: 13.0, verbShimmer: 0.48, verbPre: 48, reverbMix: 0.84, endlessSpace: true,
  loopFb: 0.0, loopTime: 680,
  hardBass: false,
};

const birdState = { ...BIRD_SPECIES.robin, key: 'robin' };
const sfxState = { ...SFX_PRESETS.enchantGlow, key: 'enchantGlow' };

let currentSongKey = 'swedenDream';
let songData = structuredClone(SONGS.swedenDream);
let visibleBar = 0, autoFollowBar = true;
const trackEnabled = { lead: true, piano: true, pad: true, bass: true, drums: true, birds: true };
const voiceCache = new Map();

// =========================================================================
// 2. WEB AUDIO MASTER & 7-MODULE GRAND ENDLESS SPACE FX RACK
// =========================================================================
let ctx = null;
let masterIn, chainIn, chainOut, sidechainGain, eqLowN, eqMidN, eqHighN, compressor, masterGain, analyser;
const drumCache = new Map();
let fxModules = {}, fxOrder = ['dist', 'morph', 'chorus', 'delay', 'hybridVerb'];
let distShaper, distWet, distDry;
let morphLP, morphBP, morphHP, morphGLP, morphGBP, morphGHP;
let chorusWet, chLfo;
let delayWet, delayL, delayR, delayFbL, delayFbR, delayToneF;
let convNode, verbPreN, verbWetGain, verbDryGain, spaceFbGains = [];
let fxLoopDelay, fxLoopFilter, fxLoopGain;

function makeDistCurve(amount, mode = 'tube') {
  const n = 1024, c = new Float32Array(n), d = Math.max(0, Math.min(1, amount));
  for (let i = 0; i < n; i++) {
    const x = (i * 2) / n - 1;
    if (d < 0.01) c[i] = x;
    else if (mode === 'fold') { const g = 1 + d * 10; c[i] = Math.sin(x * g) * 0.85 + Math.tanh(x * g * 0.5) * 0.25; }
    else if (mode === 'clip') c[i] = Math.max(-0.9, Math.min(0.9, x * (1 + d * 20)));
    else if (mode === 'crush') { const st = Math.max(2, Math.round(24 * (1 - d * 0.88))); c[i] = Math.round(x * st) / st; }
    else { const g = 1 + d * 6; c[i] = Math.tanh(x * g) / Math.tanh(g); }
  }
  return c;
}

function rebuildReverbIR() {
  if (!ctx || !convNode || !wasm.hasWasm()) return;
  const st = wasm.renderReverbIR(ctx.sampleRate, state.verbIR, state.verbDur, 0.72, state.verbShimmer);
  const buf = wasm.stereoToAudioBuffer(ctx, st, ctx.sampleRate);
  if (buf) convNode.buffer = buf;
}

function ensureAudio() {
  if (ctx) { if (ctx.state === 'suspended') ctx.resume(); return; }
  const AC = window.AudioContext || window.webkitAudioContext;
  ctx = new AC();

  masterIn = ctx.createGain(); masterIn.gain.value = 0.86;
  eqLowN = ctx.createBiquadFilter(); eqLowN.type = 'lowshelf'; eqLowN.frequency.value = 180;
  eqMidN = ctx.createBiquadFilter(); eqMidN.type = 'peaking'; eqMidN.frequency.value = 1100; eqMidN.Q.value = 0.9;
  eqHighN = ctx.createBiquadFilter(); eqHighN.type = 'highshelf'; eqHighN.frequency.value = 4800;
  chainIn = ctx.createGain(); chainOut = ctx.createGain();
  masterIn.connect(eqLowN).connect(eqMidN).connect(eqHighN).connect(chainIn);

  // FX 1: Distortion / Tape
  {
    const inp = ctx.createGain(), out = ctx.createGain();
    distDry = ctx.createGain(); distWet = ctx.createGain();
    distShaper = ctx.createWaveShaper(); distShaper.oversample = '2x';
    inp.connect(distDry).connect(out);
    inp.connect(distShaper).connect(distWet).connect(out);
    fxModules.dist = { id: 'dist', label: 'Tape/Dist', enabled: true, input: inp, output: out };
  }

  // FX 2: Morph Filter
  {
    const inp = ctx.createGain(), out = ctx.createGain();
    morphLP = ctx.createBiquadFilter(); morphLP.type = 'lowpass'; morphLP.Q.value = 1.1;
    morphBP = ctx.createBiquadFilter(); morphBP.type = 'bandpass'; morphBP.Q.value = 1.8;
    morphHP = ctx.createBiquadFilter(); morphHP.type = 'highpass'; morphHP.Q.value = 1.1;
    morphGLP = ctx.createGain(); morphGBP = ctx.createGain(); morphGHP = ctx.createGain();
    inp.connect(morphLP).connect(morphGLP).connect(out);
    inp.connect(morphBP).connect(morphGBP).connect(out);
    inp.connect(morphHP).connect(morphGHP).connect(out);
    fxModules.morph = { id: 'morph', label: 'Morph Filter', enabled: true, input: inp, output: out };
  }

  // FX 3: Stereo Chorus
  {
    const inp = ctx.createGain(), out = ctx.createGain();
    const dry = ctx.createGain(); dry.gain.value = 1;
    chorusWet = ctx.createGain();
    const dL = ctx.createDelay(0.1), dR = ctx.createDelay(0.1);
    dL.delayTime.value = 0.018; dR.delayTime.value = 0.025;
    chLfo = ctx.createOscillator(); chLfo.frequency.value = state.chorusRate;
    const depL = ctx.createGain(); depL.gain.value = 0.0042;
    const depR = ctx.createGain(); depR.gain.value = -0.0042;
    const pL = ctx.createStereoPanner(); pL.pan.value = -0.82;
    const pR = ctx.createStereoPanner(); pR.pan.value = 0.82;
    chLfo.connect(depL).connect(dL.delayTime);
    chLfo.connect(depR).connect(dR.delayTime);
    chLfo.start();
    inp.connect(dry).connect(out);
    inp.connect(dL).connect(pL).connect(chorusWet);
    inp.connect(dR).connect(pR).connect(chorusWet);
    chorusWet.connect(out);
    fxModules.chorus = { id: 'chorus', label: 'Chorus', enabled: true, input: inp, output: out };
  }

  // FX 4: Infinite Space Ping-Pong Delay (with safe soft-clipping infinite hold!)
  {
    const inp = ctx.createGain(), out = ctx.createGain();
    const dry = ctx.createGain(); dry.gain.value = 1;
    delayWet = ctx.createGain();
    delayL = ctx.createDelay(3.0); delayR = ctx.createDelay(3.0);
    delayFbL = ctx.createGain(); delayFbR = ctx.createGain();
    delayToneF = ctx.createBiquadFilter(); delayToneF.type = 'lowpass'; delayToneF.frequency.value = state.delayTone;
    const delaySoftClip = ctx.createWaveShaper(); delaySoftClip.curve = makeDistCurve(0.18, 'tube');
    const pL = ctx.createStereoPanner(); pL.pan.value = -0.82;
    const pR = ctx.createStereoPanner(); pR.pan.value = 0.82;
    inp.connect(dry).connect(out);
    inp.connect(delayToneF).connect(delayL);
    delayL.connect(pL).connect(delayWet);
    delayL.connect(delayFbL).connect(delaySoftClip).connect(delayR);
    delayR.connect(pR).connect(delayWet);
    delayR.connect(delayFbR).connect(delayL);
    delayWet.connect(out);
    fxModules.delay = { id: 'delay', label: 'Infinite Delay', enabled: true, input: inp, output: out };
  }

  // FX 5: Grand Cathedral & Endless Cosmic Space Hybrid Reverb (12s Rust IR + 6-Line Endless Tank)
  {
    const inp = ctx.createGain(), out = ctx.createGain();
    verbDryGain = ctx.createGain(); verbDryGain.gain.value = 1.0;
    verbWetGain = ctx.createGain();
    verbPreN = ctx.createDelay(0.25); verbPreN.delayTime.value = state.verbPre / 1000;
    convNode = ctx.createConvolver();
    const hp = ctx.createBiquadFilter(); hp.type = 'highpass'; hp.frequency.value = 110;
    inp.connect(verbDryGain).connect(out);
    inp.connect(verbPreN).connect(hp).connect(convNode).connect(verbWetGain).connect(out);

    // 6-Line Lush Endless Space Tank (independent strictly-decaying delay lines, mathematically stable)
    spaceFbGains = [];
    const tankOut = ctx.createGain(); tankOut.gain.value = 0.14;
    const primeTimes = [0.043, 0.067, 0.097, 0.131, 0.173, 0.227];
    const pans = [-0.9, 0.9, -0.6, 0.6, -0.3, 0.3];
    primeTimes.forEach((dt, i) => {
      const d = ctx.createDelay(0.4); d.delayTime.value = dt;
      const lp = ctx.createBiquadFilter(); lp.type = 'lowpass'; lp.frequency.value = 2600 - i * 220;
      const hpLine = ctx.createBiquadFilter(); hpLine.type = 'highpass'; hpLine.frequency.value = 110;
      const fb = ctx.createGain(); fb.gain.value = 0.0;
      const pan = ctx.createStereoPanner(); pan.pan.value = pans[i];
      verbPreN.connect(d);
      d.connect(lp).connect(hpLine).connect(fb).connect(d);
      d.connect(pan).connect(tankOut);
      spaceFbGains.push(fb);
    });
    tankOut.connect(verbWetGain);
    fxModules.hybridVerb = { id: 'hybridVerb', label: 'Grand Space Verb', enabled: true, input: inp, output: out };
  }

  // FX 6: Safe Parallel Shimmer Tap (NO feedback into chainIn — impossible to blow up!)
  fxLoopDelay = ctx.createDelay(2.5); fxLoopDelay.delayTime.value = state.loopTime / 1000;
  fxLoopFilter = ctx.createBiquadFilter(); fxLoopFilter.type = 'lowpass'; fxLoopFilter.frequency.value = 1500;
  fxLoopGain = ctx.createGain(); fxLoopGain.gain.value = 0.0;
  chainOut.connect(fxLoopDelay).connect(fxLoopFilter).connect(fxLoopGain);

  // Brickwall safety limiter + DC blocker before speakers (physically impossible to clip or earrape)
  const dcBlock = ctx.createBiquadFilter(); dcBlock.type = 'highpass'; dcBlock.frequency.value = 24;
  compressor = ctx.createDynamicsCompressor();
  compressor.threshold.value = -12; compressor.knee.value = 6; compressor.ratio.value = 12; compressor.attack.value = 0.003; compressor.release.value = 0.18;
  const safetyClip = ctx.createWaveShaper();
  {
    const n = 2048, curve = new Float32Array(n);
    for (let i = 0; i < n; i++) {
      const x = (i * 2) / n - 1;
      curve[i] = Math.tanh(x * 1.15) * 0.88;
    }
    safetyClip.curve = curve;
  }
  masterGain = ctx.createGain(); masterGain.gain.value = state.masterVol;
  sidechainGain = ctx.createGain(); sidechainGain.gain.value = 1.0;
  analyser = ctx.createAnalyser(); analyser.fftSize = 1024; analyser.smoothingTimeConstant = 0.84;
  chainOut.connect(dcBlock).connect(sidechainGain).connect(compressor).connect(safetyClip).connect(masterGain).connect(analyser).connect(ctx.destination);
  fxLoopGain.connect(dcBlock);

  rebuildFxChain();
  updateAllFx();
  rebuildReverbIR();
}

function rebuildFxChain() {
  if (!ctx || !chainIn) return;
  try { chainIn.disconnect(); } catch {}
  Object.values(fxModules).forEach(m => { try { m.output.disconnect(); } catch {} });
  let prev = chainIn;
  for (const id of fxOrder) {
    const m = fxModules[id];
    if (m && m.enabled) { prev.connect(m.input); prev = m.output; }
  }
  prev.connect(chainOut);
}

function updateAllFx() {
  if (!ctx || !distShaper) return;
  const now = ctx.currentTime;
  eqLowN.gain.setTargetAtTime(state.eqLow, now, 0.03);
  eqMidN.gain.setTargetAtTime(state.eqMid, now, 0.03);
  eqHighN.gain.setTargetAtTime(state.eqHigh, now, 0.03);

  distShaper.curve = makeDistCurve(state.fxDistDrive, state.fxDistMode);
  distWet.gain.setTargetAtTime(state.fxDistMix, now, 0.02);
  distDry.gain.setTargetAtTime(1 - state.fxDistMix * 0.55, now, 0.02);

  const fm = state.fxMorph;
  morphLP.frequency.setTargetAtTime(state.fxMorphFreq, now, 0.02);
  morphBP.frequency.setTargetAtTime(state.fxMorphFreq, now, 0.02);
  morphHP.frequency.setTargetAtTime(Math.max(80, state.fxMorphFreq * 0.5), now, 0.02);
  morphGLP.gain.setTargetAtTime(Math.max(0, 1 - fm * 2), now, 0.02);
  morphGBP.gain.setTargetAtTime((1 - Math.abs(fm - 0.5) * 2) * 1.25, now, 0.02);
  morphGHP.gain.setTargetAtTime(Math.max(0, (fm - 0.5) * 2), now, 0.02);

  chorusWet.gain.setTargetAtTime(state.chorusMix * 0.55, now, 0.02);
  chLfo.frequency.setTargetAtTime(state.chorusRate, now, 0.03);

  delayWet.gain.setTargetAtTime(state.delayMix * 0.48, now, 0.02);
  delayToneF.frequency.setTargetAtTime(state.delayTone, now, 0.03);
  const beat = 60 / (Number($('bpmInput').value) || 56);
  delayL.delayTime.setTargetAtTime(Math.min(2.4, beat * 0.75), now, 0.04);
  delayR.delayTime.setTargetAtTime(Math.min(2.4, beat * 1.0), now, 0.04);
  const dFb = Math.min(0.72, state.infDelay ? 0.72 : state.delayFb);
  delayFbL.gain.setTargetAtTime(dFb, now, 0.04);
  delayFbR.gain.setTargetAtTime(dFb * 0.94, now, 0.04);

  verbPreN.delayTime.setTargetAtTime(state.verbPre / 1000, now, 0.03);
  verbDryGain.gain.setTargetAtTime(Math.max(0.12, 1.0 - state.reverbMix * 0.85), now, 0.03);
  verbWetGain.gain.setTargetAtTime(Math.min(1.05, state.reverbMix * 1.05), now, 0.03);
  const spaceFb = state.endlessSpace ? 0.76 : 0.48;
  spaceFbGains.forEach(g => g.gain.setTargetAtTime(spaceFb, now, 0.06));

  fxLoopDelay.delayTime.setTargetAtTime(state.loopTime / 1000, now, 0.04);
  fxLoopGain.gain.setTargetAtTime(Math.min(0.22, state.loopFb * 0.22), now, 0.04);
  masterGain.gain.setTargetAtTime(state.masterVol, now, 0.02);
}

// =========================================================================
// 3. RUST/WASM VOICE, DRUM, BIRD & SFX PLAYBACK
// =========================================================================
function effectiveVoiceParams() {
  const bOff = (state.macroBright - 0.5) * 2;
  return {
    ...state,
    cutoff: Math.max(120, Math.min(17000, state.cutoff * Math.pow(2, bOff * 1.4))),
    harmTilt: Math.max(-1, Math.min(1, state.harmTilt + bOff * 0.35)),
  };
}

function getCachedVoiceBuffer(presetOrObj, freq, dur, vel, seed) {
  if (!ctx || !wasm.hasWasm()) return null;
  const preset = typeof presetOrObj === 'string' ? PRESETS[presetOrObj] : presetOrObj;
  if (!preset) return null;
  // Cache BOTH named presets AND live tweaked synth patches so playback never stutters or distorts!
  const p64 = packParams64(preset);
  let h = 2166136261;
  for (let i = 0; i < 32; i++) h = Math.imul(h ^ Math.round(p64[i] * 100), 16777619);
  const key = `${typeof presetOrObj === 'string' ? presetOrObj : h}:${Math.round(freq * 4)}:${Math.round(dur * 10)}`;
  if (voiceCache.has(key)) return voiceCache.get(key);
  // Render at 22050 Hz when live-playing for 2x faster zero-glitch real-time synthesis!
  const renderSr = isPlaying ? 22050 : ctx.sampleRate;
  const st = wasm.renderVoice(p64, renderSr, freq, dur, vel, seed);
  const buf = wasm.stereoToAudioBuffer(ctx, st, renderSr);
  if (buf) {
    if (voiceCache.size > 160) voiceCache.delete(voiceCache.keys().next().value);
    voiceCache.set(key, buf);
  }
  return buf;
}

function playPresetVoice(presetOrObj, midi, vel = 0.82, dur = 2.0, when = null, gainScale = 0.85) {
  ensureAudio();
  const t0 = when !== null ? when : ctx.currentTime;
  const buf = getCachedVoiceBuffer(presetOrObj, midiToFreq(midi), dur, vel, (midi * 97 + 13) | 0);
  if (!buf) return () => {};
  const src = ctx.createBufferSource(); src.buffer = buf;
  const g = ctx.createGain(); g.gain.setValueAtTime(gainScale, t0);
  src.connect(g).connect(masterIn);
  src.start(t0);
  return () => {
    const tr = ctx.currentTime;
    g.gain.cancelScheduledValues(tr);
    g.gain.setValueAtTime(Math.max(0.001, g.gain.value), tr);
    g.gain.exponentialRampToValueAtTime(0.0001, tr + Math.max(0.12, state.rel * 0.5));
    try { src.stop(tr + Math.max(0.15, state.rel * 0.55)); } catch {}
  };
}

function playDrum(kind, when = null, gainVal = 0.72) {
  ensureAudio();
  if (!wasm.hasWasm()) return;
  const st = wasm.renderDrum(ctx.sampleRate, kind, 1.0, kind === 6 || kind === 7 ? 1.8 : 0.45, 0.7, (Math.random() * 1e9) | 0);
  const buf = wasm.stereoToAudioBuffer(ctx, st, ctx.sampleRate);
  if (!buf) return;
  const src = ctx.createBufferSource(); src.buffer = buf;
  const g = ctx.createGain(); g.gain.value = gainVal;
  src.connect(g).connect(kind === 6 || kind === 7 ? masterIn : compressor);
  src.start(when !== null ? when : ctx.currentTime);
}

function playBird(spec = birdState, when = null, gainVal = 0.72) {
  ensureAudio();
  if (!wasm.hasWasm()) return;
  const st = wasm.renderBird(
    ctx.sampleRate, spec.baseFreq, spec.sweep, spec.contour,
    spec.trillRate, spec.trillDepth, spec.syllables, spec.spacing,
    spec.sylDur, spec.brightness, spec.breath, (Math.random() * 1e9) | 0,
  );
  const buf = wasm.stereoToAudioBuffer(ctx, st, ctx.sampleRate);
  if (!buf) return;
  const src = ctx.createBufferSource(); src.buffer = buf;
  const g = ctx.createGain(); g.gain.value = gainVal;
  src.connect(g).connect(masterIn);
  src.start(when !== null ? when : ctx.currentTime);
}

function playSfx(spec = sfxState, when = null) {
  ensureAudio();
  if (!wasm.hasWasm()) return;
  const st = wasm.renderSfx(
    ctx.sampleRate, spec.kind, spec.pitch, spec.dur,
    spec.resonance, spec.grit, spec.brightness, (Math.random() * 1e9) | 0,
  );
  const buf = wasm.stereoToAudioBuffer(ctx, st, ctx.sampleRate);
  if (!buf) return;
  const src = ctx.createBufferSource(); src.buffer = buf;
  const g = ctx.createGain(); g.gain.value = 0.88;
  src.connect(g).connect(masterIn);
  src.start(when !== null ? when : ctx.currentTime);
}

// =========================================================================
// 4. SLOW BREATHING SEQUENCER ENGINE
// =========================================================================
let isPlaying = false, currentStep = 0, nextNoteTime = 0, schedTimer = null;
const DRUM_MAP = { K: 0, HK: 1, S: 2, R: 3, H: 4, O: 5, T: 6, A: 7 };

function scheduleStep(stepIndex, time) {
  const bpm = Number($('bpmInput').value) || 56;
  const stepDur = (60 / bpm) / 4;
  const bar = Math.floor(stepIndex / 16);
  const step = stepIndex % 16;

  // 1. Symphonic Strings / Celestial Choir Pad Swell
  if (trackEnabled.pad && step === 0 && songData.chords[bar]) {
    const padInst = songData.padPreset || 'symphonyStrings';
    const ch = songData.chords[bar];
    [ch[0], ch[1], ch[ch.length - 1]].forEach((m, i) => {
      playPresetVoice(padInst, m, 0.68, stepDur * 15.5, time + i * 0.08, 0.30);
    });
  }

  // 2. Slow Breathing Felt Piano Broken Chords (every quarter note = step % 4 === 0)
  if (trackEnabled.piano && songData.pianoArp && step % 4 === 0 && songData.chords[bar]) {
    const k = (step / 4) % songData.pianoArp.length;
    const root = songData.chords[bar][0];
    playPresetVoice('feltPiano', root + songData.pianoArp[k], k === 0 ? 0.78 : 0.58, stepDur * 7.5, time + (Math.random() * 0.02), 0.44);
  }

  // 3. Live Parametric Lead / Felt Melody
  if (trackEnabled.lead) {
    const rows = songData.lead[bar][step];
    if (rows && rows.length) {
      const liveP = effectiveVoiceParams();
      rows.forEach(r => {
        const no = songData.rows[r];
        if (no) playPresetVoice(liveP, no.midi, step % 4 === 0 ? 0.85 : 0.68, stepDur * 4.2, time + (Math.random() * 0.018), 0.62);
      });
    }
  }

  // 4. Bass (Moog Bass by default on dark Alpha tracks!)
  if (trackEnabled.bass) {
    const bp = songData.bassPattern[step];
    if (bp) {
      const root = songData.bassRoots[bar];
      const bPreset = state.hardBass ? 'aetherBass' : (songData.bassPreset || 'moogBass');
      playPresetVoice(bPreset, root + (bp === 2 ? 12 : 0), 0.84, stepDur * 7.5, time, state.hardBass ? 0.55 : 0.54);
    }
  }

  // 5. Drums / Timpani
  if (trackEnabled.drums && songData.drums[step]) {
    songData.drums[step].forEach(h => { if (DRUM_MAP[h] !== undefined) playDrum(DRUM_MAP[h], time, 0.65); });
  }

  // 6. Distant Woodland Birdsong
  if (trackEnabled.birds && songData.birds?.length && step === 10 && Math.random() < 0.42) {
    const sp = songData.birds[(Math.random() * songData.birds.length) | 0];
    if (BIRD_SPECIES[sp]) playBird(BIRD_SPECIES[sp], time + 0.1, 0.36);
  }

  const ms = Math.max(0, (time - ctx.currentTime) * 1000);
  setTimeout(() => { if (isPlaying) highlightPlayhead(bar, step); }, ms);
}

function scheduler() {
  const bpm = Number($('bpmInput').value) || 56;
  const stepDur = (60 / bpm) / 4;
  while (nextNoteTime < ctx.currentTime + 0.16) {
    scheduleStep(currentStep, nextNoteTime);
    nextNoteTime += stepDur;
    currentStep = (currentStep + 1) % 64;
  }
}

async function togglePlay() {
  ensureAudio();
  if (ctx && ctx.state === 'suspended') await ctx.resume();
  await wasm.ready();
  if (!convNode.buffer) rebuildReverbIR();
  const btn = $('playSongBtn');
  if (isPlaying) {
    isPlaying = false; clearInterval(schedTimer);
    btn.textContent = '▶ PLAY MUSIC'; btn.classList.remove('active');
    clearPlayhead();
  } else {
    isPlaying = true; currentStep = 0; nextNoteTime = ctx.currentTime + 0.06;
    schedTimer = setInterval(scheduler, 25);
    btn.textContent = '■ STOP'; btn.classList.add('active');
  }
}

// =========================================================================
// 5. WAV EXPORT
// =========================================================================
function downloadWav(st, sr, name) {
  if (!st) return;
  const url = URL.createObjectURL(wasm.encodeWav(st.left, st.right, sr));
  const a = document.createElement('a'); a.href = url; a.download = name; a.click();
  setTimeout(() => URL.revokeObjectURL(url), 4000);
}

$('exportNoteWavBtn').addEventListener('click', () => {
  if (!wasm.hasWasm()) return;
  const sr = 44100, p64 = packParams64(effectiveVoiceParams()), notes = [50, 57, 62, 66, 69];
  const outL = new Float32Array(sr * 10), outR = new Float32Array(sr * 10);
  notes.forEach((m, idx) => {
    const off = Math.floor(idx * 0.16 * sr);
    const st = wasm.renderVoice(p64, sr, midiToFreq(m), 3.4, 0.72, idx + 1);
    if (!st) return;
    for (let i = 0; i < st.left.length && i + off < outL.length; i++) { outL[i + off] += st.left[i] * 0.42; outR[i + off] += st.right[i] * 0.42; }
  });
  const wet = wasm.applyLongHallReverb(outL, outR, sr, state.verbDur, state.reverbMix, 4400, 0.8);
  downloadWav(wet, sr, 'aetherplant-long-hall-chord.wav');
});
$('exportBirdWavBtn').addEventListener('click', () => {
  if (!wasm.hasWasm()) return;
  const st = wasm.renderBird(44100, birdState.baseFreq, birdState.sweep, birdState.contour, birdState.trillRate, birdState.trillDepth, birdState.syllables, birdState.spacing, birdState.sylDur, birdState.brightness, birdState.breath, (Math.random() * 1e9) | 0);
  downloadWav(st, 44100, `aetherplant-bird-${birdState.key}.wav`);
});
$('exportSfxWavBtn').addEventListener('click', () => {
  if (!wasm.hasWasm()) return;
  const st = wasm.renderSfx(44100, sfxState.kind, sfxState.pitch, sfxState.dur, sfxState.resonance, sfxState.grit, sfxState.brightness, (Math.random() * 1e9) | 0);
  downloadWav(st, 44100, `aetherplant-sfx-${sfxState.key}.wav`);
});

// =========================================================================
// 6. UI BINDINGS
// =========================================================================
document.querySelectorAll('.tab-btn').forEach(btn => btn.addEventListener('click', () => {
  const tab = btn.dataset.tab;
  document.querySelectorAll('.tab-btn').forEach(b => b.classList.toggle('active', b === btn));
  document.querySelectorAll('.tab-panel').forEach(p => p.classList.toggle('active', p.dataset.panel === tab));
}));

Object.entries(SONGS).forEach(([k, s]) => { const o = document.createElement('option'); o.value = k; o.textContent = `[${s.category}] ${s.name}`; $('songSelect').appendChild(o); });
Object.entries(PRESETS).forEach(([k, p]) => { const o = document.createElement('option'); o.value = k; o.textContent = `[${p.cat}] ${p.name}`; $('presetSelect').appendChild(o); });
WAVETABLE_NAMES.forEach((n, i) => {
  const o1 = document.createElement('option'); o1.value = i; o1.textContent = `A: ${n}`; $('wtA').appendChild(o1);
  const o2 = document.createElement('option'); o2.value = i; o2.textContent = `B: ${n}`; $('wtB').appendChild(o2);
});
REVERB_IR_NAMES.forEach((n, i) => { const o = document.createElement('option'); o.value = i; o.textContent = n; $('verbIR').appendChild(o); });
BIRD_CONTOURS.forEach((n, i) => { const o = document.createElement('option'); o.value = i; o.textContent = n; $('b_contour').appendChild(o); });

const FMTS = {
  masterVol: v => `${Math.round(v * 100)}%`, drive: v => `${Math.round(v * 100)}%`, unison: v => `${v}`, detune: v => `${v} ct`,
  shimmer: v => `${Math.round(v * 100)}%`, pianoHammer: v => `${Math.round(v * 100)}%`, macroBright: v => `${Math.round(v * 100)}%`,
  reverbMix: v => `${Math.round(v * 100)}%`, wtMorph: v => `${Math.round(v * 100)}%`, width: v => `${Math.round(v * 100)}%`,
  harmLevel: v => `${Math.round(v * 100)}%`, harmTilt: v => v.toFixed(2), harmOct: v => v > 0 ? `+${v}` : `${v}`,
  wtLevel: v => `${Math.round(v * 100)}%`, lfo2Morph: v => `${Math.round(v * 100)}%`,
  fmDepth: v => `${Math.round(v)} Hz`, fmRatio: v => `${v.toFixed(1)}x`, fmDecay: v => `${v.toFixed(2)}s`,
  subLevel: v => `${Math.round(v * 100)}%`, noiseLevel: v => `${Math.round(v * 100)}%`,
  cutoff: v => `${Math.round(v)} Hz`, reso: v => v.toFixed(1), filterEnv: v => `${Math.round(v)} Hz`,
  atk: v => `${v.toFixed(2)}s`, dec: v => `${v.toFixed(2)}s`, sus: v => `${Math.round(v * 100)}%`, rel: v => `${v.toFixed(2)}s`,
  lfo1Rate: v => `${v.toFixed(2)} Hz`, lfo1Cut: v => `${Math.round(v * 100)}%`, lfo1Vib: v => `${Math.round(v * 100)}%`,
  eqLow: v => `${v > 0 ? '+' : ''}${v.toFixed(1)} dB`, eqMid: v => `${v > 0 ? '+' : ''}${v.toFixed(1)} dB`, eqHigh: v => `${v > 0 ? '+' : ''}${v.toFixed(1)} dB`,
  fxDistDrive: v => `${Math.round(v * 100)}%`, fxDistMix: v => `${Math.round(v * 100)}%`,
  fxMorph: v => `${Math.round(v * 100)}%`, fxMorphFreq: v => `${Math.round(v)} Hz`,
  chorusMix: v => `${Math.round(v * 100)}%`, chorusRate: v => `${v.toFixed(2)} Hz`,
  delayMix: v => `${Math.round(v * 100)}%`, delayFb: v => `${Math.round(v * 100)}%`, delayTone: v => `${Math.round(v)} Hz`,
  verbDur: v => `${v.toFixed(1)}s`, verbShimmer: v => `${Math.round(v * 100)}%`, verbPre: v => `${Math.round(v)} ms`,
  loopFb: v => `${Math.round(v * 100)}%`, loopTime: v => `${Math.round(v)} ms`,
};

for (const [k, fmt] of Object.entries(FMTS)) {
  const el = $(k); if (!el) continue;
  el.addEventListener('input', () => {
    state[k] = parseFloat(el.value);
    const v = $('val_' + k); if (v) v.textContent = fmt(state[k]);
    if (k === 'harmTilt') drawHarmonicBars();
    if (k === 'wtMorph') drawWtPreview();
    if (k === 'verbShimmer' || k === 'verbDur') rebuildReverbIR();
    updateAllFx();
  });
}

function syncUI() {
  for (const [k, fmt] of Object.entries(FMTS)) {
    const el = $(k); if (el && state[k] !== undefined) { el.value = state[k]; const v = $('val_' + k); if (v) v.textContent = fmt(state[k]); }
  }
  $('wtA').value = state.wtA; $('wtB').value = state.wtB; $('filterMode').value = state.filterMode;
  $('distMode').value = state.distMode; $('verbIR').value = state.verbIR; $('fxDistMode').value = state.fxDistMode;
  $('hardBassBtn').classList.toggle('hard-on', state.hardBass);
  $('hardBassBtn').textContent = state.hardBass ? '🔥 Hard Bass: ON' : 'Hard Bass: Clean';
  $('infDelayBtn').classList.toggle('space-on', state.infDelay);
  $('infDelayBtn').textContent = state.infDelay ? '∞ INFINITE DELAY: ON' : '∞ Infinite Delay';
  $('verbFreezeBtn').classList.toggle('space-on', state.endlessSpace);
  $('verbFreezeBtn').textContent = state.endlessSpace ? '∞ Endless Space: ON' : '∞ Endless Space: OFF';
  $('endlessSpaceQuickBtn').classList.toggle('space-on', state.endlessSpace);
  drawHarmonicBars(); drawWtPreview(); updateAllFx();
}

function applyPreset(key) {
  const p = PRESETS[key]; if (!p) return;
  Object.assign(state, structuredClone(p));
  $('presetSelect').value = key;
  syncUI();
}

function loadSong(key) {
  currentSongKey = key; songData = structuredClone(SONGS[key]);
  $('songSelect').value = key; $('bpmInput').value = songData.bpm;
  applyPreset(songData.preset);
  state.hardBass = !!songData.hardBass;
  if (songData.reverbIR !== undefined) state.verbIR = songData.reverbIR;
  if (songData.reverbMix !== undefined) state.reverbMix = songData.reverbMix;
  if (songData.reverbDur !== undefined) state.verbDur = songData.reverbDur;
  visibleBar = 0; syncUI(); rebuildReverbIR(); updateBarTabs(); renderSeqGrid();
}

$('wtA').addEventListener('change', e => { state.wtA = Number(e.target.value); drawWtPreview(); });
$('wtB').addEventListener('change', e => { state.wtB = Number(e.target.value); drawWtPreview(); });
$('filterMode').addEventListener('change', e => { state.filterMode = Number(e.target.value); });
$('distMode').addEventListener('change', e => { state.distMode = Number(e.target.value); $('val_distMode').textContent = state.distMode ? 'Wavefold' : 'Tube'; });
$('fxDistMode').addEventListener('change', e => { state.fxDistMode = e.target.value; updateAllFx(); });
$('verbIR').addEventListener('change', e => { state.verbIR = Number(e.target.value); rebuildReverbIR(); });
$('infDelayBtn').addEventListener('click', () => { ensureAudio(); state.infDelay = !state.infDelay; syncUI(); });
$('verbFreezeBtn').addEventListener('click', () => { ensureAudio(); state.endlessSpace = !state.endlessSpace; syncUI(); });
$('endlessSpaceQuickBtn').addEventListener('click', () => {
  ensureAudio();
  state.endlessSpace = !state.endlessSpace;
  state.infDelay = state.endlessSpace;
  if (state.endlessSpace) { state.verbIR = 0; state.verbDur = 11.0; state.reverbMix = 0.86; state.delayMix = 0.44; state.loopFb = 0.34; rebuildReverbIR(); }
  syncUI();
});
$('hardBassBtn').addEventListener('click', () => { state.hardBass = !state.hardBass; syncUI(); });
$('playSongBtn').addEventListener('click', togglePlay);
$('songSelect').addEventListener('change', e => loadSong(e.target.value));
$('presetSelect').addEventListener('change', e => applyPreset(e.target.value));
$('bpmInput').addEventListener('change', updateAllFx);
$('resetMacrosBtn').addEventListener('click', () => { Object.assign(state, { shimmer: 0.25, pianoHammer: 0.8, macroBright: 0.5, reverbMix: 0.72, wtMorph: 0.25, width: 0.8 }); syncUI(); });
$('chordPreviewBtn').addEventListener('click', () => {
  ensureAudio();
  const liveP = effectiveVoiceParams();
  [50, 57, 62, 66, 69, 74].forEach((m, i) => playPresetVoice(liveP, m, 0.75, 3.2, ctx.currentTime + i * 0.12, 0.46));
});

// FX Presets
$('fxPresetEndless').addEventListener('click', () => {
  ensureAudio(); fxOrder = ['dist', 'morph', 'chorus', 'delay', 'hybridVerb'];
  Object.assign(state, { verbIR: 0, verbDur: 11.5, verbShimmer: 0.78, reverbMix: 0.88, endlessSpace: true, infDelay: true, delayMix: 0.45, delayTone: 2400, loopFb: 0.36, loopTime: 780 });
  syncUI(); rebuildFxChain(); rebuildReverbIR(); renderFxChainBar();
});
$('fxPresetCathedral').addEventListener('click', () => {
  ensureAudio(); fxOrder = ['dist', 'morph', 'chorus', 'delay', 'hybridVerb'];
  Object.assign(state, { verbIR: 1, verbDur: 8.5, verbShimmer: 0.52, reverbMix: 0.78, endlessSpace: true, infDelay: false, delayMix: 0.30, delayFb: 0.52, loopFb: 0.16 });
  syncUI(); rebuildFxChain(); rebuildReverbIR(); renderFxChainBar();
});
$('fxPresetMinecraft').addEventListener('click', () => {
  ensureAudio(); fxOrder = ['dist', 'morph', 'chorus', 'delay', 'hybridVerb'];
  Object.assign(state, { verbIR: 3, verbDur: 5.2, verbShimmer: 0.22, reverbMix: 0.64, endlessSpace: false, infDelay: false, delayMix: 0.26, delayFb: 0.42, delayTone: 2000, loopFb: 0.08 });
  syncUI(); rebuildFxChain(); rebuildReverbIR(); renderFxChainBar();
});
$('fxPresetDestroy').addEventListener('click', () => {
  ensureAudio(); fxOrder = ['chorus', 'hybridVerb', 'dist', 'morph', 'delay'];
  Object.assign(state, { fxDistMode: 'fold', fxDistDrive: 0.78, fxDistMix: 0.62, verbIR: 6, verbDur: 4.5, reverbMix: 0.52, endlessSpace: false, infDelay: false, loopFb: 0.22 });
  syncUI(); rebuildFxChain(); rebuildReverbIR(); renderFxChainBar();
});

function renderFxChainBar() {
  const bar = $('fxChainFlow'); bar.innerHTML = '<span style="color:var(--emerald);font-weight:800;">RUST SYNTH</span><span class="fx-arrow">→</span>';
  const labels = { dist: 'Tape/Dist', morph: 'Morph Filter', chorus: 'Chorus', delay: 'Infinite Delay', hybridVerb: 'Grand Space Verb' };
  fxOrder.forEach((id, idx) => {
    const en = fxModules[id] ? fxModules[id].enabled : true;
    const chip = document.createElement('div'); chip.className = 'fx-chip' + (en ? '' : ' off');
    chip.innerHTML = `<button data-act="toggle" data-id="${id}">${en ? 'ON' : 'OFF'}</button><span>${labels[id]}</span>`
      + (idx > 0 ? `<button data-act="left" data-i="${idx}">◀</button>` : '')
      + (idx < fxOrder.length - 1 ? `<button data-act="right" data-i="${idx}">▶</button>` : '');
    bar.appendChild(chip);
    if (idx < fxOrder.length - 1) bar.insertAdjacentHTML('beforeend', '<span class="fx-arrow">→</span>');
    document.querySelector(`[data-fxcard="${id}"]`)?.classList.toggle('disabled', !en);
  });
  bar.querySelectorAll('button').forEach(b => b.addEventListener('click', () => {
    ensureAudio(); const act = b.dataset.act;
    if (act === 'toggle') fxModules[b.dataset.id].enabled = !fxModules[b.dataset.id].enabled;
    else if (act === 'left') { const i = Number(b.dataset.i); [fxOrder[i - 1], fxOrder[i]] = [fxOrder[i], fxOrder[i - 1]]; }
    else if (act === 'right') { const i = Number(b.dataset.i); [fxOrder[i + 1], fxOrder[i]] = [fxOrder[i], fxOrder[i + 1]]; }
    rebuildFxChain(); renderFxChainBar();
  }));
}

// Harmonic Editor & WT Preview
const harmCanvas = $('harmonicCanvas'), hctx = harmCanvas.getContext('2d');
let drawingHarm = false;
function drawHarmonicBars() {
  const w = harmCanvas.width, h = harmCanvas.height, bw = w / NUM_HARMONICS;
  hctx.clearRect(0, 0, w, h);
  for (let i = 0; i < NUM_HARMONICS; i++) {
    const val = state.harmonics[i] || 0;
    const bh = Math.min(1, val * Math.pow(i + 1, state.harmTilt * 0.4)) * (h - 20);
    const x = i * bw + 3, y = h - 14 - bh;
    const g = hctx.createLinearGradient(0, y, 0, h - 14); g.addColorStop(0, '#22d3ee'); g.addColorStop(1, '#6366f1');
    hctx.fillStyle = g; hctx.fillRect(x, y, bw - 6, bh);
    hctx.fillStyle = '#fff'; hctx.fillRect(x, y - 2, bw - 6, 2);
    hctx.fillStyle = '#7c8bb5'; hctx.font = '10px Inter, sans-serif'; hctx.textAlign = 'center';
    hctx.fillText(`${i + 1}x`, i * bw + bw / 2, h - 3);
  }
}
function editHarm(e) {
  const r = harmCanvas.getBoundingClientRect();
  const idx = Math.max(0, Math.min(NUM_HARMONICS - 1, Math.floor(((e.clientX - r.left) / r.width) * NUM_HARMONICS)));
  state.harmonics[idx] = Math.max(0, Math.min(1, 1 - (e.clientY - r.top) / (r.height - 12)));
  drawHarmonicBars();
}
harmCanvas.addEventListener('pointerdown', e => { drawingHarm = true; harmCanvas.setPointerCapture(e.pointerId); editHarm(e); });
harmCanvas.addEventListener('pointermove', e => { if (drawingHarm) editHarm(e); });
harmCanvas.addEventListener('pointerup', () => { drawingHarm = false; });
document.querySelectorAll('[data-hshape]').forEach(btn => btn.addEventListener('click', () => {
  const s = btn.dataset.hshape;
  if (s === 'felt') state.harmonics = [1, 0.44, 0.22, 0.12, 0.07, 0.04, 0.025, 0.015, 0.01, 0.006, 0.004, 0.003, 0.002, 0.001, 0.001, 0];
  else if (s === 'saw') state.harmonics = Array.from({ length: 16 }, (_, i) => +(1 / (i + 1)).toFixed(3));
  else if (s === 'bell') state.harmonics = [1, 0.1, 0.74, 0.06, 0.14, 0.52, 0.05, 0.1, 0.34, 0.04, 0.06, 0.22, 0.02, 0.03, 0.14, 0.02];
  else if (s === 'organ') state.harmonics = [1, 0.85, 0.7, 0.82, 0.12, 0.48, 0.06, 0.56, 0.05, 0.04, 0.03, 0.22, 0.02, 0.02, 0.03, 0.16];
  else state.harmonics = Array.from({ length: 16 }, (_, i) => i === 0 ? 1 : +(Math.random() / (0.7 + i * 0.35)).toFixed(3));
  drawHarmonicBars();
}));

const wtCanvas = $('wtCanvas'), wctx = wtCanvas.getContext('2d');
function drawWtPreview() {
  const w = wtCanvas.width, h = wtCanvas.height;
  wctx.clearRect(0, 0, w, h);
  wctx.strokeStyle = 'rgba(132,146,184,0.16)'; wctx.beginPath(); wctx.moveTo(0, h / 2); wctx.lineTo(w, h / 2); wctx.stroke();
  const m = state.wtMorph, g = wctx.createLinearGradient(0, 0, w, 0); g.addColorStop(0, '#22d3ee'); g.addColorStop(1, '#a855f7');
  wctx.strokeStyle = g; wctx.lineWidth = 2; wctx.beginPath();
  for (let x = 0; x < w; x++) {
    const ph = (x / w) * Math.PI * 4;
    const yA = Math.sin(ph) * 0.65 + Math.sin(ph * (state.wtA + 2)) * 0.24;
    const yB = Math.sin(ph) * 0.55 + Math.sin(ph * (state.wtB + 2)) * 0.32;
    const y = h / 2 - (yA * (1 - m) + yB * m) * (h * 0.42);
    if (x === 0) wctx.moveTo(x, y); else wctx.lineTo(x, y);
  }
  wctx.stroke();
}

// Bird, Drum & SFX Labs
function buildBirdLab() {
  const g = $('birdPadGrid'); g.innerHTML = '';
  Object.entries(BIRD_SPECIES).forEach(([k, b]) => {
    const btn = document.createElement('button'); btn.className = 'pad-btn' + (birdState.key === k ? ' selected' : '');
    btn.innerHTML = `<span class="pad-name">🐦 ${b.name}</span><span class="pad-meta">${b.baseFreq} Hz • ${BIRD_CONTOURS[b.contour]}</span>`;
    btn.addEventListener('click', () => {
      Object.assign(birdState, b, { key: k }); syncBirdUI(); playBird(birdState);
      g.querySelectorAll('.pad-btn').forEach(e => e.classList.remove('selected')); btn.classList.add('selected');
    });
    g.appendChild(btn);
  });
}
const BFMTS = { baseFreq: v => `${Math.round(v)} Hz`, sweep: v => `${v.toFixed(2)}x`, trillRate: v => `${Math.round(v)} Hz`, trillDepth: v => `${Math.round(v * 100)}%`, syllables: v => `${v}`, spacing: v => `${v.toFixed(2)}s`, sylDur: v => `${v.toFixed(2)}s`, brightness: v => `${Math.round(v * 100)}%`, breath: v => `${Math.round(v * 100)}%` };
for (const [k, f] of Object.entries(BFMTS)) { const el = $('b_' + k); if (el) el.addEventListener('input', () => { birdState[k] = parseFloat(el.value); $('val_b_' + k).textContent = f(birdState[k]); }); }
$('b_contour').addEventListener('change', e => { birdState.contour = Number(e.target.value); });
function syncBirdUI() { for (const [k, f] of Object.entries(BFMTS)) { const el = $('b_' + k); if (el) { el.value = birdState[k]; $('val_b_' + k).textContent = f(birdState[k]); } } $('b_contour').value = birdState.contour; }
$('triggerBirdBtn').addEventListener('click', () => playBird(birdState));
let flockTimer = null;
$('flockToggleBtn').addEventListener('click', () => {
  ensureAudio(); const btn = $('flockToggleBtn');
  if (flockTimer) { clearInterval(flockTimer); flockTimer = null; btn.textContent = '🌲 Live Dawn Chorus: OFF'; btn.classList.remove('active-toggle'); }
  else {
    const keys = Object.keys(BIRD_SPECIES);
    const go = () => { const sp = BIRD_SPECIES[keys[(Math.random() * keys.length) | 0]]; playBird({ ...sp, baseFreq: sp.baseFreq * (0.9 + Math.random() * 0.2) }, null, 0.55); };
    go(); flockTimer = setInterval(go, 1750);
    btn.textContent = '🌲 Live Dawn Chorus: ON'; btn.classList.add('active-toggle');
  }
});

function buildDrumAndSfxLabs() {
  const dg = $('drumPadGrid'); dg.innerHTML = '';
  DRUM_NAMES.forEach((name, idx) => {
    const btn = document.createElement('button'); btn.className = 'pad-btn';
    btn.innerHTML = `<span class="pad-name">🥁 ${name}</span><span class="pad-meta">Rust Procedural Percussion</span>`;
    btn.addEventListener('click', () => playDrum(idx, null, 0.85));
    dg.appendChild(btn);
  });
  const sg = $('sfxPadGrid'); sg.innerHTML = '';
  Object.entries(SFX_PRESETS).forEach(([k, s]) => {
    const btn = document.createElement('button'); btn.className = 'pad-btn' + (sfxState.key === k ? ' selected' : '');
    btn.innerHTML = `<span class="pad-name">⚡ ${s.name}</span><span class="pad-meta">${s.cat} • ${s.dur.toFixed(2)}s</span>`;
    btn.addEventListener('click', () => {
      Object.assign(sfxState, s, { key: k }); syncSfxUI(); playSfx(sfxState);
      sg.querySelectorAll('.pad-btn').forEach(e => e.classList.remove('selected')); btn.classList.add('selected');
    });
    sg.appendChild(btn);
  });
}
const SFMTS = { pitch: v => `${v.toFixed(2)}x`, dur: v => `${v.toFixed(2)}s`, resonance: v => `${Math.round(v * 100)}%`, grit: v => `${Math.round(v * 100)}%`, brightness: v => `${Math.round(v * 100)}%` };
for (const [k, f] of Object.entries(SFMTS)) { const el = $('s_' + k); if (el) el.addEventListener('input', () => { sfxState[k] = parseFloat(el.value); $('val_s_' + k).textContent = f(sfxState[k]); }); }
function syncSfxUI() { for (const [k, f] of Object.entries(SFMTS)) { const el = $('s_' + k); if (el) { el.value = sfxState[k]; $('val_s_' + k).textContent = f(sfxState[k]); } } }
$('triggerSfxBtn').addEventListener('click', () => playSfx(sfxState));
$('randomSfxBtn').addEventListener('click', () => { sfxState.pitch = +(0.65 + Math.random() * 0.8).toFixed(2); syncSfxUI(); playSfx(sfxState); });

// Sequencer Grid & Keyboard & Visualizer
function updateBarTabs() { document.querySelectorAll('.bar-tab').forEach(t => t.classList.toggle('active', Number(t.dataset.bar) === visibleBar)); }
function renderSeqGrid() {
  const grid = $('seqGrid'); grid.innerHTML = '';
  const corner = document.createElement('div'); corner.className = 'seq-step-hdr'; corner.textContent = `BAR ${visibleBar + 1}`; grid.appendChild(corner);
  for (let s = 0; s < 16; s++) { const h = document.createElement('div'); h.className = 'seq-step-hdr'; h.dataset.stepHdr = s; h.textContent = s % 4 === 0 ? `${Math.floor(s / 4) + 1}` : '·'; grid.appendChild(h); }
  songData.rows.forEach((rowObj, rIdx) => {
    const lbl = document.createElement('div'); lbl.className = 'seq-note-lbl'; lbl.textContent = rowObj.name; grid.appendChild(lbl);
    for (let s = 0; s < 16; s++) {
      const cell = document.createElement('div'); cell.className = 'seq-cell' + (s % 4 === 0 ? ' beat' : '');
      cell.dataset.r = rIdx; cell.dataset.s = s;
      if (songData.lead[visibleBar][s].includes(rIdx)) cell.classList.add('active');
      cell.addEventListener('click', () => {
        ensureAudio(); const arr = songData.lead[visibleBar][s], pos = arr.indexOf(rIdx);
        if (pos >= 0) { arr.splice(pos, 1); cell.classList.remove('active'); }
        else { arr.push(rIdx); cell.classList.add('active'); playPresetVoice(effectiveVoiceParams(), rowObj.midi, 0.8, 1.8); }
      });
      grid.appendChild(cell);
    }
  });
}
function clearPlayhead() { document.querySelectorAll('.playhead').forEach(el => el.classList.remove('playhead')); document.querySelectorAll('.bar-tab.playing').forEach(el => el.classList.remove('playing')); }
function highlightPlayhead(bar, step) {
  document.querySelectorAll('.bar-tab').forEach(t => t.classList.toggle('playing', Number(t.dataset.bar) === bar));
  if (autoFollowBar && visibleBar !== bar) { visibleBar = bar; updateBarTabs(); renderSeqGrid(); }
  clearPlayhead();
  if (visibleBar === bar) document.querySelectorAll(`[data-s="${step}"], [data-step-hdr="${step}"]`).forEach(el => el.classList.add('playhead'));
}
document.querySelectorAll('.bar-tab').forEach(b => b.addEventListener('click', () => { visibleBar = Number(b.dataset.bar); updateBarTabs(); renderSeqGrid(); }));
$('followBarBtn').addEventListener('click', e => { autoFollowBar = !autoFollowBar; e.target.classList.toggle('active-toggle', autoFollowBar); });
document.querySelectorAll('.track-pill').forEach(p => p.addEventListener('click', () => { const tr = p.dataset.track; trackEnabled[tr] = !trackEnabled[tr]; p.classList.toggle('on', trackEnabled[tr]); }));
$('clearBarBtn').addEventListener('click', () => { songData.lead[visibleBar] = Array.from({ length: 16 }, () => []); renderSeqGrid(); });
$('mutateBarBtn').addEventListener('click', () => {
  let cur = Math.floor(songData.rows.length * 0.5);
  songData.lead[visibleBar] = Array.from({ length: 16 }, (_, s) => {
    if (s % 4 === 0 && Math.random() < 0.78) { cur = Math.max(0, Math.min(songData.rows.length - 1, cur + [-2, -1, 0, 1, 2][(Math.random() * 5) | 0])); return [cur]; }
    return [];
  });
  renderSeqGrid();
});

let baseOctave = 4; const activeVoices = new Map();
const WHITE_OFFSETS = [0, 2, 4, 5, 7, 9, 11, 12, 14, 16, 17, 19, 21, 23, 24];
const BLACK_MAP = [{ off: 1, pos: 0.72, k: 'W' }, { off: 3, pos: 1.72, k: 'E' }, { off: 6, pos: 3.72, k: 'T' }, { off: 8, pos: 4.72, k: 'Y' }, { off: 10, pos: 5.72, k: 'U' }, { off: 13, pos: 7.72, k: 'O' }, { off: 15, pos: 8.72, k: 'P' }, { off: 18, pos: 10.72, k: '' }, { off: 20, pos: 11.72, k: '' }, { off: 22, pos: 12.72, k: '' }];
const WHITE_LABELS = ['A', 'S', 'D', 'F', 'G', 'H', 'J', 'K', 'L', ';', '', '', '', '', ''];
const KEY_MAP = { a: 0, w: 1, s: 2, e: 3, d: 4, f: 5, t: 6, g: 7, y: 8, h: 9, u: 10, j: 11, k: 12, o: 13, l: 14, p: 15 };
function noteOn(m, vel = 0.85) { if (activeVoices.has(m)) return; activeVoices.set(m, playPresetVoice(effectiveVoiceParams(), m, vel, 3.6, null, 0.72)); document.querySelector(`[data-midi="${m}"]`)?.classList.add('active'); }
function noteOff(m) { const fn = activeVoices.get(m); if (fn) { fn(); activeVoices.delete(m); } document.querySelector(`[data-midi="${m}"]`)?.classList.remove('active'); }
function buildKeyboard() {
  const wrap = $('keyboard'); wrap.innerHTML = ''; const baseMidi = (baseOctave + 1) * 12;
  WHITE_OFFSETS.forEach((off, i) => { const m = baseMidi + off, el = document.createElement('div'); el.className = 'key-white'; el.dataset.midi = m; el.textContent = WHITE_LABELS[i] || ''; el.addEventListener('pointerdown', () => noteOn(m)); el.addEventListener('pointerup', () => noteOff(m)); el.addEventListener('pointerleave', () => noteOff(m)); wrap.appendChild(el); });
  BLACK_MAP.forEach(b => { const m = baseMidi + b.off, el = document.createElement('div'); el.className = 'key-black'; el.dataset.midi = m; el.textContent = b.k; el.style.left = `calc(${(b.pos / WHITE_OFFSETS.length) * 100}% - 10px)`; el.addEventListener('pointerdown', e => { e.stopPropagation(); noteOn(m); }); el.addEventListener('pointerup', e => { e.stopPropagation(); noteOff(m); }); el.addEventListener('pointerleave', () => noteOff(m)); wrap.appendChild(el); });
  $('octDisplay').textContent = `Octave ${baseOctave}`;
}
$('octDown').addEventListener('click', () => { baseOctave = Math.max(2, baseOctave - 1); buildKeyboard(); });
$('octUp').addEventListener('click', () => { baseOctave = Math.min(6, baseOctave + 1); buildKeyboard(); });
window.addEventListener('keydown', e => { if (e.repeat || e.target.tagName === 'INPUT' || e.target.tagName === 'SELECT') return; if (e.code === 'Space') { e.preventDefault(); togglePlay(); return; } const off = KEY_MAP[e.key.toLowerCase()]; if (off !== undefined) noteOn((baseOctave + 1) * 12 + off); });
window.addEventListener('keyup', e => { const off = KEY_MAP[e.key.toLowerCase()]; if (off !== undefined) noteOff((baseOctave + 1) * 12 + off); });
if (navigator.requestMIDIAccess) { navigator.requestMIDIAccess().then(midi => { for (const inp of midi.inputs.values()) inp.onmidimessage = msg => { const [st, n, v] = msg.data; if ((st & 0xf0) === 0x90 && v > 0) noteOn(n, v / 127); else if ((st & 0xf0) === 0x80 || ((st & 0xf0) === 0x90 && v === 0)) noteOff(n); }; }).catch(() => {}); }

$('savePatchBtn').addEventListener('click', () => { const a = document.createElement('a'); a.href = URL.createObjectURL(new Blob([JSON.stringify({ state, birdState, sfxState }, null, 2)], { type: 'application/json' })); a.download = 'aetherplant-patch.json'; a.click(); });
$('loadPatchInput').addEventListener('change', async e => { const f = e.target.files[0]; if (!f) return; try { const j = JSON.parse(await f.text()); if (j.state) Object.assign(state, j.state); if (j.birdState) Object.assign(birdState, j.birdState); if (j.sfxState) Object.assign(sfxState, j.sfxState); voiceCache.clear(); syncUI(); syncBirdUI(); syncSfxUI(); rebuildReverbIR(); } catch {} });

const scopeCanvas = $('scopeCanvas'), vctx = scopeCanvas.getContext('2d');
function renderVisualizer() {
  requestAnimationFrame(renderVisualizer);
  const w = scopeCanvas.width, h = scopeCanvas.height;
  vctx.fillStyle = 'rgba(6,9,17,0.34)'; vctx.fillRect(0, 0, w, h);
  if (!analyser) {
    const t = performance.now() * 0.0016; vctx.strokeStyle = 'rgba(34,211,238,0.4)'; vctx.lineWidth = 2; vctx.beginPath();
    for (let x = 0; x < w; x++) { const y = h / 2 + Math.sin(x * 0.022 + t) * 10 * Math.sin(x * 0.005 - t * 0.5); if (x === 0) vctx.moveTo(x, y); else vctx.lineTo(x, y); }
    vctx.stroke(); return;
  }
  const freq = new Uint8Array(analyser.frequencyBinCount), time = new Uint8Array(analyser.fftSize);
  analyser.getByteFrequencyData(freq); analyser.getByteTimeDomainData(time);
  const bars = 64, bw = w / bars;
  for (let i = 0; i < bars; i++) { const bh = (freq[i * 3] / 255) * (h * 0.86); const g = vctx.createLinearGradient(0, h - bh, 0, h); g.addColorStop(0, 'rgba(168,85,247,0.72)'); g.addColorStop(1, 'rgba(34,211,238,0.14)'); vctx.fillStyle = g; vctx.fillRect(i * bw + 1, h - bh, bw - 2, bh); }
  vctx.lineWidth = 2.2; const lg = vctx.createLinearGradient(0, 0, w, 0); lg.addColorStop(0, '#22d3ee'); lg.addColorStop(0.5, '#fbbf24'); lg.addColorStop(1, '#a855f7');
  vctx.strokeStyle = lg; vctx.beginPath(); const sl = w / time.length;
  for (let i = 0; i < time.length; i++) { const y = h / 2 + ((time[i] - 128) / 128) * (h * 0.44); if (i === 0) vctx.moveTo(0, y); else vctx.lineTo(i * sl, y); }
  vctx.stroke();
}

// Bootstrap
const matState = { material: 0, action: 2, intensity: 1.0, pitch: 1.0 };
const weatherState = { selected: 2, intensity: 0.85, brightness: 0.55 };
const activeWeatherLoops = new Map();
let walkTimer = null;

function playMaterial(mat = matState.material, act = matState.action) {
  ensureAudio();
  if (!wasm.hasWasm()) return;
  const st = wasm.renderMaterial(ctx.sampleRate, mat, act, matState.intensity, matState.pitch * (0.94 + Math.random() * 0.12), (Math.random() * 1e9) | 0);
  const buf = wasm.stereoToAudioBuffer(ctx, st, ctx.sampleRate);
  if (!buf) return;
  const src = ctx.createBufferSource(); src.buffer = buf;
  const g = ctx.createGain(); g.gain.value = 0.92;
  src.connect(g).connect(masterIn);
  src.start();
}

function toggleWeatherLoop(kind, btnEl) {
  ensureAudio();
  weatherState.selected = kind;
  if (activeWeatherLoops.has(kind)) {
    const { src, gain } = activeWeatherLoops.get(kind);
    gain.gain.setTargetAtTime(0.0001, ctx.currentTime, 0.25);
    setTimeout(() => { try { src.stop(); } catch {} }, 600);
    activeWeatherLoops.delete(kind);
    btnEl.classList.remove('selected');
    return;
  }
  if (!wasm.hasWasm()) return;
  const st = wasm.renderWeather(ctx.sampleRate, kind, 5.0, weatherState.intensity, weatherState.brightness, (Math.random() * 1e9) | 0);
  const buf = wasm.stereoToAudioBuffer(ctx, st, ctx.sampleRate);
  if (!buf) return;
  const src = ctx.createBufferSource(); src.buffer = buf; src.loop = true;
  const gain = ctx.createGain(); gain.gain.setValueAtTime(0.001, ctx.currentTime);
  gain.gain.linearRampToValueAtTime(0.55, ctx.currentTime + 0.6);
  src.connect(gain).connect(masterIn);
  src.start();
  activeWeatherLoops.set(kind, { src, gain, btn: btnEl });
  btnEl.classList.add('selected');
}

function buildWorldLab() {
  const abar = $('matActionBar'); abar.innerHTML = '';
  MATERIAL_ACTIONS.forEach((actName, aIdx) => {
    const b = document.createElement('button');
    b.className = 'btn sm' + (matState.action === aIdx ? ' active-toggle' : '');
    b.textContent = actName;
    b.addEventListener('click', () => {
      matState.action = aIdx;
      abar.querySelectorAll('button').forEach((el, i) => el.classList.toggle('active-toggle', i === aIdx));
      playMaterial(matState.material, matState.action);
    });
    abar.appendChild(b);
  });

  const mg = $('materialPadGrid'); mg.innerHTML = '';
  MATERIAL_NAMES.forEach((name, mIdx) => {
    const btn = document.createElement('button');
    btn.className = 'pad-btn' + (matState.material === mIdx ? ' selected' : '');
    btn.innerHTML = `<span class="pad-name">🧱 ${name}</span><span class="pad-meta">Step • Dig • Break • Place • Land</span>`;
    btn.addEventListener('click', () => {
      matState.material = mIdx;
      mg.querySelectorAll('.pad-btn').forEach(e => e.classList.remove('selected'));
      btn.classList.add('selected');
      playMaterial(mIdx, matState.action);
    });
    mg.appendChild(btn);
  });

  const wg = $('weatherPadGrid'); wg.innerHTML = '';
  WEATHER_NAMES.forEach((name, wIdx) => {
    const btn = document.createElement('button');
    btn.className = 'pad-btn';
    btn.innerHTML = `<span class="pad-name">🌦 ${name}</span><span class="pad-meta">Click to Layer Seamless Loop</span>`;
    btn.addEventListener('click', () => toggleWeatherLoop(wIdx, btn));
    wg.appendChild(btn);
  });

  $('m_intensity').addEventListener('input', e => { matState.intensity = parseFloat(e.target.value); $('val_m_intensity').textContent = `${Math.round(matState.intensity * 100)}%`; });
  $('m_pitch').addEventListener('input', e => { matState.pitch = parseFloat(e.target.value); $('val_m_pitch').textContent = `${matState.pitch.toFixed(2)}x`; });
  $('w_intensity').addEventListener('input', e => { weatherState.intensity = parseFloat(e.target.value); $('val_w_intensity').textContent = `${Math.round(weatherState.intensity * 100)}%`; });
  $('w_brightness').addEventListener('input', e => { weatherState.brightness = parseFloat(e.target.value); $('val_w_brightness').textContent = `${Math.round(weatherState.brightness * 100)}%`; });
  $('breakBlockBtn').addEventListener('click', () => playMaterial(matState.material, 2));
  $('walkLoopBtn').addEventListener('click', () => {
    ensureAudio(); const btn = $('walkLoopBtn');
    if (walkTimer) { clearInterval(walkTimer); walkTimer = null; btn.textContent = '👣 Walk Footsteps: OFF'; btn.classList.remove('active-toggle'); }
    else { playMaterial(matState.material, 0); walkTimer = setInterval(() => playMaterial(matState.material, 0), 460); btn.textContent = '👣 Walk Footsteps: ON'; btn.classList.add('active-toggle'); }
  });
  $('stopWeatherBtn').addEventListener('click', () => {
    for (const [k, obj] of activeWeatherLoops.entries()) {
      obj.gain.gain.setTargetAtTime(0.0001, ctx.currentTime, 0.2);
      setTimeout(() => { try { obj.src.stop(); } catch {} }, 500);
      obj.btn.classList.remove('selected');
    }
    activeWeatherLoops.clear();
  });
  $('exportMatWavBtn').addEventListener('click', () => {
    if (!wasm.hasWasm()) return;
    const st = wasm.renderMaterial(44100, matState.material, matState.action, matState.intensity, matState.pitch, (Math.random() * 1e9) | 0);
    downloadWav(st, 44100, `aetherplant-mat-${matState.material}-act-${matState.action}.wav`);
  });
  $('exportWeatherWavBtn').addEventListener('click', () => {
    if (!wasm.hasWasm()) return;
    const st = wasm.renderWeather(44100, weatherState.selected, 6.0, weatherState.intensity, weatherState.brightness, (Math.random() * 1e9) | 0);
    downloadWav(st, 44100, `aetherplant-weather-${weatherState.selected}.wav`);
  });
}

// =========================================================================
// 7. 123-SOUND ATLAS & EMBERWILD 24-RAY RAYTRACED ACOUSTICS SIMULATOR
// =========================================================================
let currentAtlasCat = 'All';
let currentRoomKey = 'deepForest';
let forestActive = false;
let forestNodes = [];
let forestBirdTimer = null;

function toggleForestImmersion() {
  ensureAudio();
  const btn = $('forestImmersionBtn');
  if (forestActive) {
    forestActive = false;
    clearInterval(forestBirdTimer); forestBirdTimer = null;
    forestNodes.forEach(({ src, gain }) => {
      try { gain.gain.setTargetAtTime(0.0001, ctx.currentTime, 0.35); setTimeout(() => { try { src.stop(); } catch {} }, 800); } catch {}
    });
    forestNodes = [];
    btn.textContent = '🌲 Forest Immersion: OFF';
    btn.classList.remove('active-toggle');
    return;
  }
  forestActive = true;
  applyRaytracedRoom('deepForest');
  // Layer 1: Deep Northern Forest Canopy Breeze & Leaves (preset 1)
  const breezeSt = wasm.renderWeather(ctx.sampleRate, 1, 7.0, 0.78, 0.52, 501);
  const breezeBuf = wasm.stereoToAudioBuffer(ctx, breezeSt, ctx.sampleRate);
  if (breezeBuf) {
    const src = ctx.createBufferSource(); src.buffer = breezeBuf; src.loop = true;
    const gain = ctx.createGain(); gain.gain.setValueAtTime(0.001, ctx.currentTime);
    gain.gain.linearRampToValueAtTime(0.48, ctx.currentTime + 1.2);
    src.connect(gain).connect(masterIn); src.start();
    forestNodes.push({ src, gain });
  }
  // Layer 2: Distant Woodland Brook (preset 4, gently panned right & air-damped)
  const brookSt = wasm.renderWeather(ctx.sampleRate, 4, 6.0, 0.55, 0.38, 502);
  const brookBuf = wasm.stereoToAudioBuffer(ctx, brookSt, ctx.sampleRate);
  if (brookBuf) {
    const src = ctx.createBufferSource(); src.buffer = brookBuf; src.loop = true;
    const lp = ctx.createBiquadFilter(); lp.type = 'lowpass'; lp.frequency.value = 1800;
    const pan = ctx.createStereoPanner(); pan.pan.value = 0.42;
    const gain = ctx.createGain(); gain.gain.setValueAtTime(0.001, ctx.currentTime);
    gain.gain.linearRampToValueAtTime(0.18, ctx.currentTime + 1.6);
    src.connect(lp).connect(pan).connect(gain).connect(masterIn); src.start();
    forestNodes.push({ src, gain });
  }
  // Layer 3: Spatialized Multi-Distance Woodland Birdsong (near, mid, far air-absorbed)
  const forestSpecies = ['robin', 'thrush', 'warbler', 'dove', 'finch', 'woodpecker', 'nightingale'];
  const spawnForestBird = () => {
    if (!forestActive || !ctx) return;
    const key = forestSpecies[(Math.random() * forestSpecies.length) | 0];
    const sp = BIRD_SPECIES[key];
    const dist = 0.25 + Math.random() * 0.75; // 0.25 = near, 1.0 = distant canopy
    const st = wasm.renderBird(ctx.sampleRate, sp.baseFreq * (0.94 + Math.random() * 0.12), sp.sweep, sp.contour, sp.trillRate, sp.trillDepth, sp.syllables, sp.spacing, sp.sylDur, sp.brightness, sp.breath, (Math.random() * 1e9) | 0);
    const buf = wasm.stereoToAudioBuffer(ctx, st, ctx.sampleRate);
    if (!buf) return;
    const src = ctx.createBufferSource(); src.buffer = buf;
    const airLp = ctx.createBiquadFilter(); airLp.type = 'lowpass';
    airLp.frequency.value = 2200 + (1 - dist) * 6800; // real distance air absorption!
    const pan = ctx.createStereoPanner(); pan.pan.value = (Math.random() * 2 - 1) * 0.85;
    const gain = ctx.createGain(); gain.gain.value = (1.15 - dist * 0.72) * 0.42;
    src.connect(airLp).connect(pan).connect(gain).connect(masterIn);
    src.start();
  };
  setTimeout(spawnForestBird, 400);
  forestBirdTimer = setInterval(() => { if (Math.random() < 0.72) spawnForestBird(); }, 2600);
  btn.textContent = '🌲 Forest Immersion: ON';
  btn.classList.add('active-toggle');
}
  $('forestImmersionBtn').addEventListener('click', toggleForestImmersion);

let dryBypassMode = false;
$('dryModeBtn').addEventListener('click', () => {
  ensureAudio();
  dryBypassMode = !dryBypassMode;
  if (fxModules.hybridVerb) fxModules.hybridVerb.enabled = !dryBypassMode;
  if (fxModules.delay) fxModules.delay.enabled = !dryBypassMode;
  if (fxModules.chorus) fxModules.chorus.enabled = !dryBypassMode;
  rebuildFxChain();
  renderFxChainBar();
  const btn = $('dryModeBtn');
  if (dryBypassMode) {
    btn.textContent = '🔇 DRY MODE (Reverb OFF)';
    btn.classList.remove('space-on');
    btn.classList.add('hard-on');
  } else {
    btn.textContent = '🏛 Reverb: HUGE HALL';
    btn.classList.remove('hard-on');
    btn.classList.add('space-on');
  }
});

function applyRaytracedRoom(roomKey) {
  ensureAudio();
  currentRoomKey = roomKey;
  const m = measureRoom(roomKey);
  state.verbIR = m.irPreset;
  state.verbDur = Math.max(1.2, Math.min(12.0, m.reverb.decay * (roomKey === 'deepForest' ? 1.8 : 1.35)));
  state.reverbMix = Math.max(0.06, Math.min(0.95, roomKey === 'deepForest' ? 0.56 : m.reverb.wet * 1.15));
  state.verbPre = Math.round(m.reverb.predelay * 1000);
  state.verbShimmer = m.shimmer;
  state.endlessSpace = roomKey === 'deepVault' || roomKey === 'grandCathedral';
  state.infDelay = roomKey === 'deepVault';
  state.delayMix = roomKey === 'deepForest' ? 0.14 : state.delayMix;
  state.loopFb = roomKey === 'deepForest' ? 0.0 : state.loopFb;
  syncUI();
  rebuildReverbIR();
  $('rayMetrics').textContent =
    `24-Ray Probe → enc ${(m.probe.enclosure * 100).toFixed(0)}% • free ${m.probe.free.toFixed(1)}m • sky ${(m.probe.open * 100).toFixed(0)}% • abs ${(m.probe.absorb * 100).toFixed(0)}%  |  decay ${m.reverb.decay.toFixed(2)}s • wet ${(m.reverb.wet * 100).toFixed(0)}% • pre ${Math.round(m.reverb.predelay * 1000)}ms • damp ${Math.round(m.reverb.damp)}Hz`;
  document.querySelectorAll('#roomPadGrid .pad-btn').forEach(b => b.classList.toggle('selected', b.dataset.room === roomKey));
}

function playCatalogItem(item, when = null) {
  ensureAudio();
  const t0 = when !== null ? when : ctx.currentTime;
  if (item.type === 'sfx') {
    const st = wasm.renderSfx(ctx.sampleRate, item.kind, item.pitch, item.dur, item.resonance, item.grit, item.brightness, (Math.random() * 1e9) | 0);
    const buf = wasm.stereoToAudioBuffer(ctx, st, ctx.sampleRate);
    if (buf) { const s = ctx.createBufferSource(); s.buffer = buf; const g = ctx.createGain(); g.gain.value = 0.88; s.connect(g).connect(masterIn); s.start(t0); }
  } else if (item.type === 'mat') {
    const st = wasm.renderMaterial(ctx.sampleRate, item.mat, item.act, item.intensity ?? 1.0, item.pitch ?? 1.0, (Math.random() * 1e9) | 0);
    const buf = wasm.stereoToAudioBuffer(ctx, st, ctx.sampleRate);
    if (buf) { const s = ctx.createBufferSource(); s.buffer = buf; const g = ctx.createGain(); g.gain.value = 0.90; s.connect(g).connect(masterIn); s.start(t0); }
  } else if (item.type === 'weather') {
    const st = wasm.renderWeather(ctx.sampleRate, item.kind, item.dur ?? 3.5, item.intensity ?? 0.85, item.brightness ?? 0.55, (Math.random() * 1e9) | 0);
    const buf = wasm.stereoToAudioBuffer(ctx, st, ctx.sampleRate);
    if (buf) { const s = ctx.createBufferSource(); s.buffer = buf; const g = ctx.createGain(); g.gain.value = 0.65; s.connect(g).connect(masterIn); s.start(t0); }
  } else if (item.type === 'bird') {
    const sp = BIRD_SPECIES[item.species];
    if (sp) playBird(sp, t0, 0.72);
  } else if (item.type === 'drum') {
    playDrum(item.kind, t0, 0.82);
  } else if (item.type === 'voice') {
    const notes = item.chord || [item.midi || 60];
    notes.forEach((m, i) => playPresetVoice(item.preset, m, 0.78, item.dur || 2.6, t0 + i * 0.08, 0.45));
  }
}

function renderAtlasGrid() {
  const q = ($('atlasSearch').value || '').trim().toLowerCase();
  const grid = $('atlasPadGrid'); grid.innerHTML = '';
  const items = CATALOG_100.filter(it =>
    (currentAtlasCat === 'All' || it.cat === currentAtlasCat) &&
    (!q || it.name.toLowerCase().includes(q) || it.cat.toLowerCase().includes(q))
  );
  items.forEach(item => {
    const btn = document.createElement('button');
    btn.className = 'pad-btn';
    btn.innerHTML = `<span class="pad-name">${item.name}</span><span class="pad-meta">${item.cat} • Rust/WASM</span>`;
    btn.addEventListener('click', () => playCatalogItem(item));
    grid.appendChild(btn);
  });
}

function buildAtlasAndRooms() {
  const rg = $('roomPadGrid'); rg.innerHTML = '';
  Object.entries(ACOUSTIC_ROOMS).forEach(([key, room]) => {
    const btn = document.createElement('button');
    btn.className = 'pad-btn' + (key === currentRoomKey ? ' selected' : '');
    btn.dataset.room = key;
    btn.innerHTML = `<span class="pad-name">🏛 ${room.name}</span><span class="pad-meta">${room.desc}</span>`;
    btn.addEventListener('click', () => {
      applyRaytracedRoom(key);
      // Audition a felt piano note + arrow click in the newly raytraced room!
      playPresetVoice('feltPiano', 62, 0.82, 2.2, ctx.currentTime, 0.65);
    });
    rg.appendChild(btn);
  });

  const cbar = $('atlasCatBar'); cbar.innerHTML = '';
  CATALOG_CATEGORIES.forEach(cat => {
    const b = document.createElement('button');
    b.className = 'btn sm' + (cat === currentAtlasCat ? ' active-toggle' : '');
    const count = cat === 'All' ? CATALOG_100.length : CATALOG_100.filter(x => x.cat === cat).length;
    b.textContent = `${cat} (${count})`;
    b.addEventListener('click', () => {
      currentAtlasCat = cat;
      cbar.querySelectorAll('button').forEach(el => el.classList.toggle('active-toggle', el === b));
      renderAtlasGrid();
    });
    cbar.appendChild(b);
  });

  $('atlasSearch').addEventListener('input', renderAtlasGrid);
  $('bowComboBtn').addEventListener('click', () => {
    ensureAudio();
    const t = ctx.currentTime;
    const byId = (id) => CATALOG_100.find(x => x.id === id);
    playCatalogItem(byId('bow_draw'), t);
    playCatalogItem(byId('bow_twang'), t + 0.42);
    playCatalogItem(byId('arrow_whoosh'), t + 0.48);
    playCatalogItem(byId('arrow_wood'), t + 0.78);
  });
  $('crossbowComboBtn').addEventListener('click', () => {
    ensureAudio();
    const t = ctx.currentTime;
    const byId = (id) => CATALOG_100.find(x => x.id === id);
    playCatalogItem(byId('crossbow_crank'), t);
    playCatalogItem(byId('crossbow_heavy'), t + 0.96);
    playCatalogItem(byId('arrow_whoosh'), t + 1.02);
    playCatalogItem(byId('arrow_wood'), t + 1.28);
  });
  $('playShowcaseBtn').addEventListener('click', () => {
    ensureAudio();
    const t = ctx.currentTime;
    const byId = (id) => CATALOG_100.find(x => x.id === id);
    playCatalogItem(byId('amb_2'), t);              // Soft Rain
    playCatalogItem(byId('heav_felt_c418'), t + 0.1);
    playCatalogItem(byId('bird_robin'), t + 1.0);
    playCatalogItem(byId('heav_harp_up'), t + 1.8);
    playCatalogItem(byId('bow_twang'), t + 2.8);
    playCatalogItem(byId('arrow_whoosh'), t + 2.9);
    playCatalogItem(byId('heav_528'), t + 3.4);
  });

  renderAtlasGrid();
}

// =========================================================================
// 8. 10+ MINUTE EVOLVING DARK-MOLL DREAD CONDUCTOR UI
// =========================================================================
const dreadConductor = new DreadConductor({
  playVoice: (preset, midi, vel, dur, offsetSec, gain) => {
    ensureAudio();
    playPresetVoice(preset, midi, vel, dur, ctx.currentTime + offsetSec, gain);
  },
  playDrum: (kind, offsetSec, gain) => {
    ensureAudio();
    playDrum(kind, ctx.currentTime + offsetSec, gain);
  },
  playDnbDrum: (kind, offsetSec, gain) => {
    ensureAudio();
    if (!wasm.hasWasm()) return;
    let buf = drumCache.get(kind);
    if (!buf) {
      const pitch = kind === 1 ? 0.88 : kind === 2 ? 1.12 : 1.18;
      const dur = kind === 1 ? 0.34 : kind === 2 ? 0.24 : 0.08;
      const st = wasm.renderDrum(ctx.sampleRate, kind, pitch, dur, 0.92, 42 + kind);
      buf = wasm.stereoToAudioBuffer(ctx, st, ctx.sampleRate);
      if (buf) drumCache.set(kind, buf);
    }
    if (!buf) return;
    const src = ctx.createBufferSource(); src.buffer = buf;
    const g = ctx.createGain(); g.gain.value = gain;
    // Punch directly into compressor AFTER sidechainGain so drums cut cleanly through the pumping Dread mix!
    src.connect(g).connect(compressor);
    src.start(ctx.currentTime + offsetSec);
  },
  triggerSidechain: (offsetSec, depth = 0.72) => {
    if (!ctx || !sidechainGain) return;
    const t = ctx.currentTime + offsetSec;
    const floor = Math.max(0.18, 1.0 - depth);
    sidechainGain.gain.setValueAtTime(1.0, t);
    sidechainGain.gain.linearRampToValueAtTime(floor, t + 0.008);
    sidechainGain.gain.exponentialRampToValueAtTime(1.0, t + 0.165);
  },
  playBell: (offsetSec, gain) => {
    ensureAudio();
    const st = wasm.renderSfx(ctx.sampleRate, 3, 0.36, 3.8, 0.96, 0.05, 0.32, (Math.random() * 1e9) | 0);
    const buf = wasm.stereoToAudioBuffer(ctx, st, ctx.sampleRate);
    if (buf) {
      const s = ctx.createBufferSource(); s.buffer = buf;
      const g = ctx.createGain(); g.gain.value = gain;
      s.connect(g).connect(masterIn); s.start(ctx.currentTime + offsetSec);
    }
  },
  setSwell: (isSwell, wetness) => {
    state.reverbMix = Math.min(0.95, wetness);
    state.endlessSpace = true;
    state.infDelay = isSwell;
    if (ctx && spaceFbGains.length) {
      const fb = isSwell ? 0.80 : 0.72;
      spaceFbGains.forEach(g => g.gain.setTargetAtTime(fb, ctx.currentTime, 0.4));
      verbWetGain.gain.setTargetAtTime(Math.min(1.05, wetness * 1.05), ctx.currentTime, 0.3);
      verbDryGain.gain.setTargetAtTime(isSwell ? 0.05 : Math.max(0.12, 1 - wetness * 0.85), ctx.currentTime, 0.3);
    }
  },
  onUpdate: ({ track, elapsed, frac, act, intensity }) => {
    const fmt = (s) => `${Math.floor(s / 60)}:${String(Math.floor(s % 60)).padStart(2, '0')}`;
    $('dreadProgressBar').style.width = `${(frac * 100).toFixed(1)}%`;
    $('dreadStatus').textContent = `${act.name} • ${fmt(elapsed)} / ${fmt(track.durationSec)} • Dread ${Math.round(intensity * 100)}% • Layers: ${act.layers.join(', ')}`;
    document.querySelectorAll('#dreadActBtns button').forEach((b, i) => b.classList.toggle('active-toggle', i === act.id));
  },
});

function buildDreadUI() {
  const sel = $('dreadTrackSelect');
  Object.entries(DREAD_TRACKS).forEach(([k, t]) => {
    const o = document.createElement('option'); o.value = k; o.textContent = t.name; sel.appendChild(o);
  });
  const ab = $('dreadActBtns');
  ACTS.forEach((a, idx) => {
    const b = document.createElement('button'); b.className = 'btn sm'; b.textContent = a.name;
    b.addEventListener('click', () => {
      ensureAudio();
      dreadConductor.trackKey = sel.value;
      dreadConductor.jumpToAct(idx);
      $('dreadPlayBtn').textContent = '■ Stop Dread Symphony';
      $('dreadPlayBtn').classList.add('active');
    });
    ab.appendChild(b);
  });
  $('dreadDnbToggleBtn').addEventListener('click', () => {
    dreadConductor.dnbSidechain = !dreadConductor.dnbSidechain;
    const b = $('dreadDnbToggleBtn');
    b.textContent = dreadConductor.dnbSidechain ? '🥁 DnB + Sidechain: ON' : '🥁 DnB + Sidechain: OFF';
    b.classList.toggle('active-toggle', dreadConductor.dnbSidechain);
    if (!dreadConductor.dnbSidechain && ctx && sidechainGain) {
      sidechainGain.gain.cancelScheduledValues(ctx.currentTime);
      sidechainGain.gain.setTargetAtTime(1.0, ctx.currentTime, 0.04);
    }
  });
  $('dreadPlayBtn').addEventListener('click', async () => {
    ensureAudio();
    if (ctx && ctx.state === 'suspended') await ctx.resume();
    await wasm.ready();
    if (!convNode.buffer) rebuildReverbIR();
    const btn = $('dreadPlayBtn');
    if (dreadConductor.running) {
      dreadConductor.stop();
      btn.textContent = '🌑 Start 11m Evolving Dread';
      btn.classList.remove('active');
    } else {
      dreadConductor.start(sel.value, 0);
      btn.textContent = '■ Stop Dread Symphony';
      btn.classList.add('active');
    }
  });
}

// =========================================================================
// 9. RUST/WASM INFINITE PROCEDURAL DARK & DANGEROUS TRACK MIXER UI
// =========================================================================
const GOTHIC_NOUNS = ['Elegy', 'Ashes', 'Requiem', 'Catacomb', 'Oath', 'Shroud', 'Throne', 'Abyss', 'Vigil', 'Tomb', 'Dirge', 'Eclipse', 'Hollow', 'Crypt', 'Covenant', 'Lament'];
const GOTHIC_ADJ = ['Dead King', 'Black Spire', 'Sunken Vault', 'Dying Sun', 'Pale Warden', 'Iron Crown', 'Silent Forest', 'Forgotten Bell', 'Blood Moon', 'Frozen Altar', 'Endless Pit', 'Cursed Hall', 'Last Ember', 'Weeping Stone', 'Obsidian Gate', 'Shadowed Deep'];
const DARK_SCALES = ['Phrygian', 'Harmonic Minor', 'Locrian', 'Hungarian Minor', 'Natural Minor'];
const DARK_KEYS = ['C', 'C#', 'D', 'Eb', 'E', 'F', 'F#', 'G', 'Ab', 'A', 'Bb', 'B'];
const CURATED_DARK_SEEDS = [
  { seed: 666, tag: '☠ #666 Abyssal Descent' },
  { seed: 1337, tag: '🌑 #1337 Shadowed Crypt' },
  { seed: 4096, tag: '🔔 #4096 Funeral Spire' },
  { seed: 7777, tag: '🕯 #7777 Dead King Vigil' },
  { seed: 9001, tag: '⚔ #9001 Dread Cathedral' },
  { seed: 31415, tag: '🌫 #31415 Black Mist' },
  { seed: 88888, tag: '💀 #88888 Sunken Tomb' },
  { seed: 99999, tag: '🔥 #99999 Last Ember' },
];

function rustTrackTitle(seed) {
  const s = (Math.abs(seed | 0) || 1) >>> 0;
  const n = GOTHIC_NOUNS[s % GOTHIC_NOUNS.length];
  const a = GOTHIC_ADJ[((s * 2654435761) >>> 24) % GOTHIC_ADJ.length];
  const k = DARK_KEYS[s % 12];
  const sc = DARK_SCALES[((s >>> 4) ^ (s * 7)) % DARK_SCALES.length];
  return `${n} of the ${a} (#${s} • ${k} ${sc})`;
}

let rustTrackSrc = null, rustTrackTimer = null, rustTrackStart = 0, rustTrackDur = 0, lastRustStereo = null, lastRustSr = 22050, lastRustSeed = 666, lastRustBlobUrl = null;

function stopRustTrack() {
  if (rustTrackSrc) { try { rustTrackSrc.stop(); } catch {} rustTrackSrc = null; }
  const aEl = $('rustAudioEl');
  if (aEl && !aEl.paused) { try { aEl.pause(); aEl.currentTime = 0; } catch {} }
  if (rustTrackTimer) { clearInterval(rustTrackTimer); rustTrackTimer = null; }
  $('rustPlayTrackBtn').textContent = '▶ Play Complete Rust Track';
  $('rustPlayTrackBtn').classList.remove('active');
}

async function generateAndPlayRustTrack(seedOverride = null) {
  ensureAudio();
  if (ctx && ctx.state === 'suspended') await ctx.resume();
  await wasm.ready();
  if (!wasm.hasWasm()) return;
  stopRustTrack();
  if (dreadConductor.running) { dreadConductor.stop(); $('dreadPlayBtn').textContent = '🌑 Start 11m Evolving Dread'; $('dreadPlayBtn').classList.remove('active'); }

  const seed = seedOverride !== null ? seedOverride : (parseInt($('rustSeedInput').value, 10) || 666);
  $('rustSeedInput').value = seed;
  const durSec = parseFloat($('rustDurSelect').value) || 50;
  const darkness = parseFloat($('rustDarkness').value) || 0.88;
  const danger = parseFloat($('rustDanger').value) || 0.92;
  const sr = 22050;
  const title = rustTrackTitle(seed);

  $('rustTrackStatus').textContent = `🦀 Mixing ${title} (${durSec}s) in Rust/WASM (~3s)…`;
  document.querySelectorAll('#rustSeedGallery button').forEach(b => b.classList.toggle('active-toggle', Number(b.dataset.seed) === seed));
  // Instant subtle dark bell cue so audio starts within 50ms while Rust renders the full track!
  try {
    const cue = wasm.renderSfx(ctx.sampleRate, 3, 0.35, 2.2, 0.94, 0.04, 0.28, seed);
    const cbuf = wasm.stereoToAudioBuffer(ctx, cue, ctx.sampleRate);
    if (cbuf) { const cs = ctx.createBufferSource(); cs.buffer = cbuf; const cg = ctx.createGain(); cg.gain.value = 0.28; cs.connect(cg).connect(compressor); cs.start(); }
  } catch {}

  await new Promise(r => setTimeout(r, 30));
  const t0 = performance.now();
  const st = wasm.renderDreadTrack(sr, seed, durSec, darkness, danger);
  const ms = Math.round(performance.now() - t0);
  if (!st) { $('rustTrackStatus').textContent = 'Rust/WASM render failed'; return; }
  lastRustStereo = st; lastRustSr = sr; lastRustSeed = seed;
  // Play via native HTML5 <audio controls> (100% reliable in Chrome + live scrubber + volume!)
  const aEl = $('rustAudioEl');
  if (lastRustBlobUrl) URL.revokeObjectURL(lastRustBlobUrl);
  lastRustBlobUrl = URL.createObjectURL(wasm.encodeWav(st.left, st.right, sr));
  aEl.src = lastRustBlobUrl;
  aEl.volume = Math.max(0.2, state.masterVol);
  aEl.onended = () => stopRustTrack();
  await aEl.play().catch(() => {});
  rustTrackStart = performance.now() / 1000;
  rustTrackDur = durSec;
  $('rustPlayTrackBtn').textContent = '■ Stop Rust Track';
  $('rustPlayTrackBtn').classList.add('active');
  $('rustTrackStatus').textContent = `▶ Playing: ${title} • Mixed in Rust in ${ms}ms (${durSec}s stereo + 18s double-hall swell)`;
  rustTrackTimer = setInterval(() => {
    if (!aEl || aEl.paused) return;
    const pct = (aEl.currentTime / Math.max(1, aEl.duration || durSec)) * 100;
    $('rustTrackProgress').style.width = `${pct.toFixed(1)}%`;
  }, 150);
}

function buildRustInfiniteUI() {
  const gal = $('rustSeedGallery');
  CURATED_DARK_SEEDS.forEach(({ seed, tag }) => {
    const b = document.createElement('button');
    b.className = 'btn sm';
    b.dataset.seed = String(seed);
    b.textContent = tag;
    b.addEventListener('click', () => generateAndPlayRustTrack(seed));
    gal.appendChild(b);
  });
  $('rustDarkness').addEventListener('input', e => { $('val_rustDarkness').textContent = `${Math.round(parseFloat(e.target.value) * 100)}%`; });
  $('rustDanger').addEventListener('input', e => { $('val_rustDanger').textContent = `${Math.round(parseFloat(e.target.value) * 100)}%`; });
  $('rustRandomTrackBtn').addEventListener('click', () => {
    const nextSeed = 100 + Math.floor(Math.random() * 999899);
    generateAndPlayRustTrack(nextSeed);
  });
  $('rustPlayTrackBtn').addEventListener('click', () => {
    const aEl = $('rustAudioEl');
    if (rustTrackSrc || (aEl && !aEl.paused)) stopRustTrack();
    else generateAndPlayRustTrack(null);
  });
  $('rustExportTrackBtn').addEventListener('click', () => {
    if (!wasm.hasWasm()) return;
    const seed = parseInt($('rustSeedInput').value, 10) || 666;
    const durSec = parseFloat($('rustDurSelect').value) || 75;
    const darkness = parseFloat($('rustDarkness').value) || 0.88;
    const danger = parseFloat($('rustDanger').value) || 0.92;
    const st = (lastRustStereo && lastRustSeed === seed) ? lastRustStereo : wasm.renderDreadTrack(44100, seed, durSec, darkness, danger);
    const sr = (lastRustStereo && lastRustSeed === seed) ? lastRustSr : 44100;
    downloadWav(st, sr, `aetherplant-dark-dread-seed-${seed}.wav`);
  });
}

// =========================================================================
// 10. HYBRID SYMPHONY ORCHESTRA & REAL-SAMPLE STRING LAB UI
// =========================================================================
let lastOrchStereo = null, lastOrchSr = 22050, lastOrchKey = 'northernElegy', lastOrchBlobUrl = null;

function buildOrchestraUI() {
  const sel = $('orchTrackSelect');
  const pads = $('orchInstPads');
  if (!sel || !pads) return;

  Object.values(ORCHESTRA_TRACKS).forEach((t) => {
    const o = document.createElement('option');
    o.value = t.id;
    o.textContent = `${t.name} [${t.genre}]`;
    sel.appendChild(o);
  });

  const auditionNotes = {
    piano: [50, 57, 62, 65, 69],     // Dm9 Salamander Grand
    violin: [69, 72, 76],            // A4-C5-E5
    viola: [60, 64, 67],             // C4-E4-G4
    cello: [45, 52, 57],             // A2-E3-A3
    contrabass: [38, 45],            // D2-A2
    string_ensemble_1: [50, 57, 62, 65], // Dm chord
    pizzicato_strings: [57, 60, 64], // Am pizz
    french_horn: [57, 62, 64],       // A3-D4-E4
    orchestral_harp: [62, 66, 69, 74], // Dmaj arp
    timpani: [38, 45],               // D2-A2
  };

  Object.entries(ORCHESTRA_INSTRUMENTS).forEach(([instKey, meta]) => {
    const b = document.createElement('button');
    b.className = 'btn sm';
    b.textContent = `${instKey === 'piano' ? '🎹' : '🎻'} ${meta.label}`;
    b.addEventListener('click', async () => {
      ensureAudio();
      if (ctx && ctx.state === 'suspended') await ctx.resume();
      await wasm.ready();
      const hybridMix = parseFloat($('orchHybrid').value) || 0.0;
      const drive = parseFloat($('orchDrive').value) || 0.28;
      $('orchStatus').textContent = `Auditioning ${meta.label} (Real Studio Sample • Drive ${Math.round(drive * 100)}% • Synth ${Math.round(hybridMix * 100)}%)…`;
      const notes = auditionNotes[instKey] || [69];
      const baseT = ctx.currentTime + 0.03;
      for (let i = 0; i < notes.length; i++) {
        const st = await renderHybridNote(instKey, notes[i], instKey === 'pizzicato_strings' ? 0.6 : 2.3, {
          sr: 44100, audioCtx: ctx, hybridSynthMix: hybridMix, drive, vel: 0.86,
        });
        const buf = wasm.stereoToAudioBuffer(ctx, st, 44100);
        if (buf) {
          const src = ctx.createBufferSource(); src.buffer = buf;
          const g = ctx.createGain(); g.gain.value = 0.72;
          src.connect(g).connect(masterIn);
          src.start(baseT + i * (instKey === 'orchestral_harp' || instKey === 'piano' ? 0.14 : 0.24));
        }
      }
    });
    pads.appendChild(b);
  });

  $('orchDrive').addEventListener('input', e => { $('val_orchDrive').textContent = `${Math.round(parseFloat(e.target.value) * 100)}%`; });
  $('orchReverb').addEventListener('input', e => { $('val_orchReverb').textContent = `${Math.round(parseFloat(e.target.value) * 100)}%`; });
  $('orchHybrid').addEventListener('input', e => { $('val_orchHybrid').textContent = `${Math.round(parseFloat(e.target.value) * 100)}%`; });

  $('orchPlayTrackBtn').addEventListener('click', async () => {
    ensureAudio();
    if (ctx && ctx.state === 'suspended') await ctx.resume();
    await wasm.ready();
    const key = sel.value;
    const track = ORCHESTRA_TRACKS[key];
    if (!track) return;
    const hybridMix = parseFloat($('orchHybrid').value) || 0.0;
    const drive = parseFloat($('orchDrive').value) || 0.28;
    const reverbWet = parseFloat($('orchReverb').value) || 0.58;
    const btn = $('orchPlayTrackBtn');
    const aEl = $('orchAudioEl');
    if (aEl && !aEl.paused && lastOrchKey === key) {
      aEl.pause(); aEl.currentTime = 0;
      btn.textContent = '🎻 Render & Play Orchestra Track';
      btn.classList.remove('active');
      return;
    }
    $('orchStatus').textContent = `🎻 Rendering ${track.name} with Real Studio Samples + Distortion + Delay + Cathedral Reverb…`;
    await new Promise(r => setTimeout(r, 25));
    const t0 = performance.now();
    const res = await renderOrchestraTrackOffline(track, { sr: 32000, hybridSynthMix: hybridMix, drive, reverbWet });
    const ms = Math.round(performance.now() - t0);
    lastOrchStereo = { left: res.left, right: res.right };
    lastOrchSr = res.sampleRate;
    lastOrchKey = key;
    if (lastOrchBlobUrl) URL.revokeObjectURL(lastOrchBlobUrl);
    lastOrchBlobUrl = URL.createObjectURL(wasm.encodeWav(res.left, res.right, res.sampleRate));
    aEl.src = lastOrchBlobUrl;
    aEl.volume = Math.max(0.2, state.masterVol);
    aEl.onended = () => { btn.textContent = '🎻 Render & Play Orchestra Track'; btn.classList.remove('active'); };
    await aEl.play().catch(() => {});
    btn.textContent = '■ Stop Orchestra Track';
    btn.classList.add('active');
    $('orchStatus').textContent = `▶ Playing: ${track.name} (${res.durationSec.toFixed(1)}s • Rendered in ${ms}ms • Drive ${Math.round(drive * 100)}% • Verb ${Math.round(reverbWet * 100)}%)`;
  });

  $('orchExportTrackBtn').addEventListener('click', async () => {
    const key = sel.value;
    const track = ORCHESTRA_TRACKS[key];
    if (!track) return;
    if (lastOrchStereo && lastOrchKey === key) {
      downloadWav(lastOrchStereo, lastOrchSr, track.exportFile);
    } else {
      const hybridMix = parseFloat($('orchHybrid').value) || 0.0;
      const drive = parseFloat($('orchDrive').value) || 0.28;
      const reverbWet = parseFloat($('orchReverb').value) || 0.58;
      $('orchStatus').textContent = `Rendering ${track.name} for WAV export…`;
      const res = await renderOrchestraTrackOffline(track, { sr: 32000, hybridSynthMix: hybridMix, drive, reverbWet });
      downloadWav({ left: res.left, right: res.right }, res.sampleRate, track.exportFile);
      $('orchStatus').textContent = `Exported ${track.exportFile}`;
    }
  });
}

buildKeyboard(); buildBirdLab(); buildDrumAndSfxLabs(); buildWorldLab(); buildAtlasAndRooms(); buildDreadUI(); buildRustInfiniteUI(); buildOrchestraUI(); syncBirdUI(); syncSfxUI();
loadSong('elegyOfDeath'); renderFxChainBar(); renderVisualizer();
wasm.ready().then(() => {
  const b = $('wasmBadge');
  b.textContent = '🦀 Rust/WASM DSP • Hybrid Orchestra v4';
  b.classList.remove('warn');
}).catch(err => {
  $('wasmBadge').textContent = 'WASM Error: ' + err.message;
});
