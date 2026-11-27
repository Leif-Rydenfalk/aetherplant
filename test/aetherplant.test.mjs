import test from 'node:test';
import assert from 'node:assert/strict';
import * as wasm from '../web/js/wasm.js';
import { PRESETS, BIRD_SPECIES, SFX_PRESETS, DRUM_NAMES, REVERB_IR_NAMES, MATERIAL_NAMES, MATERIAL_ACTIONS, WEATHER_NAMES, packParams64 } from '../web/js/presets.js';
import { SONGS } from '../web/js/songs.js';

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
