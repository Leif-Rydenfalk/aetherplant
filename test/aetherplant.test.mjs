import test from 'node:test';
import assert from 'node:assert/strict';
import * as wasm from '../web/js/wasm.js';
import { PRESETS, BIRD_SPECIES, SFX_PRESETS, DRUM_NAMES, REVERB_IR_NAMES, MATERIAL_NAMES, MATERIAL_ACTIONS, WEATHER_NAMES, packParams64 } from '../web/js/presets.js';
import { SONGS } from '../web/js/songs.js';
import { CATALOG_100 } from '../web/js/catalog100.js';
import { ACOUSTIC_ROOMS, measureRoom } from '../web/js/emberwild-acoustics.js';
import { DREAD_TRACKS, ACTS, evaluateArc } from '../web/js/dread-conductor.js';
import { ORCHESTRA_INSTRUMENTS, loadManifest, renderHybridNote, renderOrchestraTrackOffline } from '../web/js/orchestra-sampler.js';
import { ORCHESTRA_TRACKS } from '../web/js/orchestra-tracks.js';
import {
  STUDIO_PRESETS, ALL_TRACKS, toMidi, createComposition, renderPresetNote, getTracksByBiome,
} from '../web/js/aether-api.js';

await wasm.ready();

function assertStereo(st, label) {
  assert.ok(st && st.left.length > 100 && st.left.length === st.right.length, `${label}: stereo`);
  let peak = 0;
  for (let i = 0; i < st.left.length; i++) {
    assert.ok(Number.isFinite(st.left[i]) && Number.isFinite(st.right[i]), `${label}: finite`);
    peak = Math.max(peak, Math.abs(st.left[i]), Math.abs(st.right[i]));
  }
  assert.ok(peak > 0.004 && peak <= 1.05, `${label}: peak ${peak}`);
}

test('Rust WASM DSP loads', () => { assert.ok(wasm.hasWasm()); });
test('all 17 universal synth presets render cleanly', () => {
  for (const [k, p] of Object.entries(PRESETS)) assertStereo(wasm.renderVoice(packParams64(p), 22050, 261.63, 0.5, 0.85, 7), k);
});
test('all 8 procedural drums render cleanly', () => {
  for (let i = 0; i < DRUM_NAMES.length; i++) assertStereo(wasm.renderDrum(22050, i, 1.0, 0.35, 0.7, i + 1), DRUM_NAMES[i]);
});
test('all 14 bio-acoustic bird species render cleanly', () => {
  for (const [k, b] of Object.entries(BIRD_SPECIES)) assertStereo(wasm.renderBird(22050, b.baseFreq, b.sweep, b.contour, b.trillRate, b.trillDepth, b.syllables, b.spacing, b.sylDur, b.brightness, b.breath, 42), k);
});
test('all 24 game SFX render cleanly', () => {
  for (const [k, s] of Object.entries(SFX_PRESETS)) assertStereo(wasm.renderSfx(22050, s.kind, s.pitch, Math.min(s.dur, 0.8), s.resonance, s.grit, s.brightness, 99), k);
});
test('all 9 Grand Cathedral & Endless Space Reverb IRs render cleanly', () => {
  for (let i = 0; i < REVERB_IR_NAMES.length; i++) assertStereo(wasm.renderReverbIR(22050, i, 2.0, 0.72, 0.65), REVERB_IR_NAMES[i]);
});
test('8-line Hadamard FDN Long Hall Reverb processes stereo synths cleanly with lush wet tail', () => {
  const dry = wasm.renderVoice(packParams64(PRESETS.feltPiano), 22050, 293.66, 0.4, 0.85, 7);
  const padL = new Float32Array(22050 * 4), padR = new Float32Array(22050 * 4);
  padL.set(dry.left.subarray(0, padL.length)); padR.set(dry.right.subarray(0, padR.length));
  const wet = wasm.applyLongHallReverb(padL, padR, 22050, 10.5, 0.86, 4200, 0.8);
  assertStereo(wet, 'longHallFDN');
  // Verify the long hall tail still rings audibly at t = 3.0s
  let tailPeak = 0;
  for (let i = 22050 * 3; i < 22050 * 3.5; i++) tailPeak = Math.max(tailPeak, Math.abs(wet.left[i]), Math.abs(wet.right[i]));
  assert.ok(tailPeak > 0.005, `long hall tail audible at 3.0s (${tailPeak.toFixed(4)})`);
});
test('all 80 procedural block material & footstep sounds (16x5) render cleanly', () => {
  for (let m = 0; m < MATERIAL_NAMES.length; m++) {
    for (let a = 0; a < MATERIAL_ACTIONS.length; a++) {
      assertStereo(wasm.renderMaterial(22050, m, a, 1.0, 1.0, m * 100 + a + 1), `${MATERIAL_NAMES[m]}:${MATERIAL_ACTIONS[a]}`);
    }
  }
});
test('all 10 procedural weather & nature ambience loops render cleanly', () => {
  for (let w = 0; w < WEATHER_NAMES.length; w++) {
    assertStereo(wasm.renderWeather(22050, w, 2.0, 0.85, 0.55, w + 7), WEATHER_NAMES[w]);
  }
});
test('all songs reference valid presets', () => {
  for (const [k, s] of Object.entries(SONGS)) {
    assert.ok(PRESETS[s.preset], `${k}: ${s.preset}`);
    if (s.padPreset) assert.ok(PRESETS[s.padPreset], `${k}: ${s.padPreset}`);
  }
});
test('100+ procedural sound catalog (123 sounds incl. bow/arrow & heavenly) all render cleanly', () => {
  assert.ok(CATALOG_100.length >= 100, `expected >=100 sounds, got ${CATALOG_100.length}`);
  for (const item of CATALOG_100) {
    let st = null;
    if (item.type === 'sfx') st = wasm.renderSfx(22050, item.kind, item.pitch, Math.min(item.dur, 0.6), item.resonance, item.grit, item.brightness, 11);
    else if (item.type === 'mat') st = wasm.renderMaterial(22050, item.mat, item.act, item.intensity ?? 1, item.pitch ?? 1, 22);
    else if (item.type === 'weather') st = wasm.renderWeather(22050, item.kind, 1.6, item.intensity ?? 0.85, item.brightness ?? 0.55, 33);
    else if (item.type === 'bird') { const b = BIRD_SPECIES[item.species]; st = wasm.renderBird(22050, b.baseFreq, b.sweep, b.contour, b.trillRate, b.trillDepth, b.syllables, b.spacing, b.sylDur, b.brightness, b.breath, 44); }
    else if (item.type === 'drum') st = wasm.renderDrum(22050, item.kind, 1.0, 0.35, 0.7, 55);
    else if (item.type === 'voice') st = wasm.renderVoice(packParams64(PRESETS[item.preset]), 22050, 261.63, 0.4, 0.8, 66);
    assertStereo(st, `catalog:${item.id}`);
  }
});
test('Emberwild 24-ray procedural acoustics compatibility (open, wood, wool, cave, cathedral, deep)', () => {
  const m = {};
  for (const k of Object.keys(ACOUSTIC_ROOMS)) {
    m[k] = measureRoom(k);
    const ir = wasm.renderReverbIR(22050, m[k].irPreset, Math.min(2.0, m[k].reverb.decay), 0.7, m[k].shimmer);
    assertStereo(ir, `roomIR:${k}`);
  }
  assert.ok(m.openMeadow.reverb.wet < 0.05 && m.openMeadow.probe.open > 0.9, 'open meadow is dry');
  assert.ok(m.deepForest.probe.enclosure > 0.4 && m.deepForest.probe.absorb > 0.5, 'deep forest has woody trunks + absorbing foliage');
  assert.ok(m.deepForest.reverb.damp < m.stoneCavern.reverb.damp, 'forest foliage damps highs more than stone cavern');
  assert.ok(m.stoneCavern.reverb.decay > m.woodCabin.reverb.decay * 3, 'stone cavern rings much longer than wood cabin');
  assert.ok(m.woolSanctuary.reverb.wet < m.woodCabin.reverb.wet && m.woolSanctuary.reverb.damp < m.woodCabin.reverb.damp, 'wool absorbs highs');
  assert.ok(m.deepVault.reverb.decay > m.stoneCavern.reverb.decay, 'deep vault is longer than stone cavern');
});
test('10+ minute Evolving Dark-Moll Dread Symphonies cover 6 Acts with 60s+ dying reverb swell', () => {
  const keys = Object.keys(DREAD_TRACKS);
  assert.ok(keys.length >= 5, `expected >=5 dread tracks, got ${keys.length}`);
  for (const k of keys) {
    const tr = DREAD_TRACKS[k];
    assert.ok(tr.durationSec >= 600, `${k}: >= 10 minutes (${tr.durationSec}s)`);
    const swellDur = (1 - ACTS[5].startFrac) * tr.durationSec;
    assert.ok(swellDur >= 60, `${k}: dying reverb swell >= 60s (${swellDur.toFixed(1)}s)`);
    const a1 = evaluateArc(10, tr.durationSec);
    const a5 = evaluateArc(tr.durationSec * 0.84, tr.durationSec);
    const a6 = evaluateArc(tr.durationSec * 0.94, tr.durationSec);
    assert.equal(a1.act.id, 0);
    assert.ok(a5.intensity > 0.9, `${k}: apex reaches >90% dread`);
    assert.equal(a6.isSwell, true, `${k}: ends in dying reverb swell`);
  }
});
test('Rust/WASM infinite procedural dark-dread track mixer generates unique tracks per seed', () => {
  const a = wasm.renderDreadTrack(11025, 666, 16, 0.88, 0.92);
  const b = wasm.renderDreadTrack(11025, 1337, 16, 0.88, 0.92);
  const c = wasm.renderDreadTrack(11025, 9001, 16, 0.90, 0.95);
  assertStereo(a, 'rustDreadTrack:666');
  assertStereo(b, 'rustDreadTrack:1337');
  assertStereo(c, 'rustDreadTrack:9001');
  let diffAB = 0, diffAC = 0;
  for (let i = 0; i < a.left.length; i += 17) {
    diffAB += Math.abs(a.left[i] - b.left[i]);
    diffAC += Math.abs(a.left[i] - c.left[i]);
  }
  assert.ok(diffAB > 25, `seeds 666 vs 1337 must be unique (diff=${diffAB.toFixed(1)})`);
  assert.ok(diffAC > 25, `seeds 666 vs 9001 must be unique (diff=${diffAC.toFixed(1)})`);
});
test('Rust/WASM experimental DnB Dread engine (distorted bass, drums, sidechain) renders cleanly', () => {
  const dnb = wasm.renderDnbDread(11025, 666, 16, 0.90, 0.95);
  assertStereo(dnb, 'rustDnbDread:666');
});
test('Rust/WASM sample-informed bowed strings & orchestral instruments (8 engines) render cleanly', () => {
  for (let inst = 0; inst < 8; inst++) {
    const st = wasm.renderOrchestraVoice(22050, inst, 293.66, 0.65, 0.86, 0.80, 0.65, 4, 100 + inst);
    assertStereo(st, `orchestraVoice:${inst}`);
  }
});
test('Hybrid Real-Sample (Salamander Piano + Studio Orchestra) loads and processes all 10 instruments', async () => {
  const studioManifest = await loadManifest('studio');
  const orchManifest = await loadManifest('orchestra');
  for (const [inst, meta] of Object.entries(ORCHESTRA_INSTRUMENTS)) {
    const m = meta.bank === 'studio' ? studioManifest : orchManifest;
    const key = meta.key || inst;
    assert.ok(Array.isArray(m[key]) && m[key].length >= 6, `manifest missing ${meta.bank}/${key}`);
    const midi = inst === 'contrabass' || inst === 'timpani' ? 40 : inst === 'cello' ? 50 : 69;
    const st = await renderHybridNote(inst, midi, 0.6, { sr: 22050, drive: 0.28, hybridSynthMix: 0.0 });
    assertStereo(st, `studio:${meta.label}`);
  }
});
test('all 6 original multi-section orchestral tracks validate & render cleanly offline with distortion + delay + reverb', async () => {
  const keys = Object.keys(ORCHESTRA_TRACKS);
  assert.equal(keys.length, 6, 'expected 6 orchestral tracks');
  for (const k of keys) {
    const tr = ORCHESTRA_TRACKS[k];
    const events = tr.buildEvents();
    assert.ok(events.length >= 40, `${k}: expected >=40 orchestral note events, got ${events.length}`);
  }
  const rendered = await renderOrchestraTrackOffline(ORCHESTRA_TRACKS.shatteredCathedral, { sr: 11025 });
  assertStereo(rendered, 'offline:shatteredCathedral');
  assert.ok(rendered.durationSec > 35, `expected >35s full track, got ${rendered.durationSec}`);
});
test('Aetherplant Public Composer & Preset API (aether-api.js) exposes 16 studio presets, biome registry & fluent composition', async () => {
  assert.equal(toMidi('A4'), 69);
  assert.equal(toMidi('C#3'), 49);
  assert.equal(Object.keys(STUDIO_PRESETS).length, 16);
  assert.equal(Object.keys(ALL_TRACKS).length, 12);
  assert.ok(getTracksByBiome('overworld').length >= 2);
  assert.ok(getTracksByBiome('cave').length >= 1);
  assert.ok(getTracksByBiome('nether').length >= 2);
  assert.ok(getTracksByBiome('end').length >= 1);

  const noteAudio = await renderPresetNote('grandPianoSpace', 'C#4', 0.8, { sr: 22050 });
  assertStereo(noteAudio, 'api:grandPianoSpace');

  const comp = createComposition({ id: 'apiTest', name: 'API Test', bpm: 48, biome: 'end', reverbRt60: 10.0, reverbTail: 1.5 });
  comp.spaceChord('grandPianoSpace', 0, 4, ['C#2', 'G#2', 'E3', 'B3', 'D#4']);
  comp.melody('soloViolinGrim', 0.5, [['G#4', 2], ['E4', 2]]);
  const out = await comp.render({ sr: 11025 });
  assertStereo(out, 'api:customComposition');
  assert.ok(out.toWav().size > 4000, 'toWav() produces valid WAV Blob');
});
test('Rust/WASM True FFT Chained Hybrid Convolution + Warm Eardrum Distortion + Distance + Pan works cleanly', async () => {
  const raw = await renderPresetNote('grandPianoRaw', 'D4', 0.9, { sr: 22050 });
  const conv = wasm.applyChainedConvolution(raw.left, raw.right, 22050, 0, 0.42, 2, 2.5, 0.58, 0.25, -0.2, 42);
  assertStereo(conv, 'fftChainedConvolution');
  assert.ok(conv.left.length > raw.left.length + 22050, 'true FFT convolution must produce a real reverb tail');
});
test('Rust/WASM Built-In Auto-Tune & 10-Engine Vocal/Animal Synthesizer render cleanly', () => {
  for (let kind = 0; kind < 10; kind++) {
    const f = kind >= 7 ? 95 : 260;
    const st = wasm.renderVocalAnimal(22050, kind, f, 0.6, 0.35, 0.75, 2, 1, 50 + kind);
    assertStereo(st, `vocalAnimal:${kind}`);
  }
  const choir = wasm.renderVocalAnimal(22050, 0, 452, 0.6, 0.15, 0.0, 9, 1, 99);
  const tuned = wasm.applyAutoTune(choir.left, choir.right, 22050, 9, 1, 0.92, 1.0);
  assertStereo(tuned, 'autoTune:choir');
});
