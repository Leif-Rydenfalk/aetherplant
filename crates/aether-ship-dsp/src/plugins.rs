//! Aetherplant General Audio Plugin System (`AetherPlugin` Trait + `PluginHost`) &
//! Key-Tracked Spectral / Harmonic Resonator Suite!
//!
//! Provides BOTH:
//!   1. A clean, extensible typed Rust Plugin SDK (`AetherPlugin`, `PluginParamSpec`, `PluginHost`,
//!      `create_builtin_plugin`) so humans, AI agents, and CLAP/WASM hosts can compose, hot-swap,
//!      reorder, serialize, and automate arbitrary audio processors.
//!   2. Five flagship real-time Spectral & Musical Key-Tracked Processors (also exposed as Snapins 21..25!):
//!      - `KeyHarmonicResonator` (12-band chord/scale modal bank — locks noise/rain/drums/vocals to any Key or live MIDI!)
//!      - `SpectralResonator16`  (16-band harmonic/inharmonic resonant filterbank with Stretch & Formant Tilt!)
//!      - `AutoTuneHarmonizer`   (Live pitch tracker + 4-voice scale-locked Intelligent Harmony Choir!)
//!      - `SpectralBlurDiffuser` (Multi-tap harmonic spectral smear & ethereal wash!)
//!      - `SympatheticHarp12`    (12 coupled Karplus-Strong sympathetic soundboard strings tuned to Key/Chord!)

use core::f32::consts::PI;

const TAU: f32 = 2.0 * PI;

#[inline(always)]
fn clamp(x: f32, a: f32, b: f32) -> f32 {
    if !x.is_finite() { return a; }
    if x < a { a } else if x > b { b } else { x }
}

#[inline(always)]
pub fn midi_to_hz(m: f32) -> f32 { 440.0 * 2.0f32.powf((m - 69.0) / 12.0) }

/// Musical chord / scale semitone intervals relative to Root Key (C=0..B=11)
pub const CHORD_INTERVALS: [[f32; 6]; 8] = [
    [0.0, 3.0, 7.0, 12.0, 15.0, 19.0], // 0: Minor Triad (2 octaves)
    [0.0, 4.0, 7.0, 12.0, 16.0, 19.0], // 1: Major Triad
    [0.0, 3.0, 7.0, 10.0, 14.0, 19.0], // 2: Minor 9th (cinematic!)
    [0.0, 4.0, 7.0, 11.0, 14.0, 19.0], // 3: Major 9th (lush!)
    [0.0, 2.0, 7.0, 12.0, 14.0, 19.0], // 4: Sus2 / Open Fifths (ambient!)
    [0.0, 1.0, 5.0, 7.0, 10.0, 13.0],  // 5: Dark Phrygian (sci-fi!)
    [0.0, 2.0, 4.0, 6.0, 8.0, 10.0],   // 6: Whole-Tone Alien Dream!
    [0.0, 3.0, 5.0, 7.0, 10.0, 12.0],  // 7: Minor Pentatonic
];

pub const SCALE_MASKS: [u16; 7] = [
    0b1111_1111_1111, // 0: Chromatic
    0b1010_1101_0101, // 1: Natural Minor (0,2,3,5,7,8,10)
    0b1010_1011_0101, // 2: Major (0,2,4,5,7,9,11)
    0b0110_1010_1101, // 3: Dorian
    0b0101_1010_1011, // 4: Phrygian
    0b1010_1101_0101, // 5: Lydian
    0b0100_1010_1001, // 6: Minor Pentatonic
];

/// Quantize a MIDI pitch to the nearest note in `(root_pc, scale_id)`!
pub fn quantize_to_key_scale(midi: f32, root_pc: i32, scale_id: usize) -> f32 {
    let mask = SCALE_MASKS[scale_id % SCALE_MASKS.len()];
    let base = midi.floor();
    let mut best_m = midi.round();
    let mut best_d = 99.0f32;
    for off in -2..=2 {
        let cand = base + off as f32;
        let pc = ((cand as i32) - root_pc).rem_euclid(12) as u16;
        if (mask & (1u16 << pc)) != 0 {
            let d = (cand - midi).abs();
            if d < best_d { best_d = d; best_m = cand; }
        }
    }
    best_m
}

/// Step diatonically `steps` scale degrees up/down from `midi` in `(root_pc, scale_id)`!
pub fn diatonic_step(midi: f32, steps: i32, root_pc: i32, scale_id: usize) -> f32 {
    let mask = SCALE_MASKS[scale_id % SCALE_MASKS.len()];
    let mut cur = quantize_to_key_scale(midi, root_pc, scale_id) as i32;
    let dir = if steps >= 0 { 1 } else { -1 };
    let mut rem = steps.abs();
    while rem > 0 {
        cur += dir;
        let pc = (cur - root_pc).rem_euclid(12) as u16;
        if (mask & (1u16 << pc)) != 0 { rem -= 1; }
    }
    cur as f32
}

// ---------------- General Modular Audio Plugin SDK ----------------
#[derive(Clone, Copy)]
pub struct PluginParamSpec {
    pub name: &'static str,
    pub min: f32,
    pub max: f32,
    pub default: f32,
    pub unit: &'static str,
}

pub trait AetherPlugin: Send {
    fn id(&self) -> &'static str;
    fn name(&self) -> &'static str;
    fn category(&self) -> &'static str;
    fn param_specs(&self) -> &'static [PluginParamSpec];
    fn set_param(&mut self, idx: usize, val: f32);
    fn get_param(&self, idx: usize) -> f32;
    fn set_key_context(&mut self, _root_pc: i32, _scale_id: usize, _live_midi: f32) {}
    fn process_stereo(&mut self, in_l: f32, in_r: f32) -> (f32, f32);
    fn reset(&mut self) {}
}

pub struct HostedSlot {
    pub plugin: Box<dyn AetherPlugin>,
    pub enabled: bool,
    pub mix: f32,
}

/// Extensible Multi-Slot Audio Plugin Host (serial chain with dry/wet, bypass, reorder & key sync!)
pub struct PluginHost {
    pub slots: Vec<HostedSlot>,
    pub root_pc: i32,
    pub scale_id: usize,
    pub live_midi: f32,
}

impl PluginHost {
    pub fn new() -> Self {
        Self { slots: Vec::new(), root_pc: 0, scale_id: 1, live_midi: 48.0 }
    }
    pub fn add(&mut self, plugin: Box<dyn AetherPlugin>, mix: f32) -> usize {
        let idx = self.slots.len();
        self.slots.push(HostedSlot { plugin, enabled: true, mix: clamp(mix, 0.0, 1.0) });
        idx
    }
    pub fn swap(&mut self, a: usize, b: usize) {
        if a < self.slots.len() && b < self.slots.len() { self.slots.swap(a, b); }
    }
    pub fn set_key_context(&mut self, root_pc: i32, scale_id: usize, live_midi: f32) {
        self.root_pc = root_pc.rem_euclid(12);
        self.scale_id = scale_id % SCALE_MASKS.len();
        self.live_midi = clamp(live_midi, 24.0, 96.0);
        for s in &mut self.slots {
            s.plugin.set_key_context(self.root_pc, self.scale_id, self.live_midi);
        }
    }
    #[inline(always)]
    pub fn process(&mut self, mut l: f32, mut r: f32) -> (f32, f32) {
        for s in &mut self.slots {
            if !s.enabled || s.mix < 0.005 { continue; }
            let (wl, wr) = s.plugin.process_stereo(l, r);
            let m = s.mix;
            l = l * (1.0 - m) + wl * m;
            r = r * (1.0 - m) + wr * m;
        }
        (l, r)
    }
}

// ---------------- 1. Key-Tracked 12-Band Harmonic Resonator Bank ----------------
pub struct KeyHarmonicResonator {
    y1: [f32; 12],
    y2: [f32; 12],
    p: [f32; 4], // 0: RootKey(-1=FollowMIDI, 0..11=C..B), 1: Decay(0.1..0.999), 2: Chord(0..7), 3: Octave(2..5)
    live_midi: f32,
    sr: f32,
}

static KEY_RES_SPECS: [PluginParamSpec; 4] = [
    PluginParamSpec { name: "Root Key (-1=MIDI)", min: -1.0, max: 11.0, default: -1.0, unit: "key" },
    PluginParamSpec { name: "Resonance Decay", min: 0.1, max: 0.998, default: 0.88, unit: "" },
    PluginParamSpec { name: "Chord / Scale", min: 0.0, max: 7.0, default: 2.0, unit: "id" },
    PluginParamSpec { name: "Base Octave", min: 2.0, max: 5.0, default: 3.0, unit: "oct" },
];

impl KeyHarmonicResonator {
    pub fn new(sr: f32) -> Self {
        Self { y1: [0.0; 12], y2: [0.0; 12], p: [-1.0, 0.88, 2.0, 3.0], live_midi: 48.0, sr: sr.max(8000.0) }
    }

    #[inline(always)]
    pub fn tick_inline(&mut self, in_l: f32, in_r: f32, root_key: f32, decay: f32, chord_id: u32, live_midi: f32, mix: f32) -> (f32, f32) {
        if mix < 0.005 { return (in_l, in_r); }
        let base_midi = if root_key < -0.5 {
            clamp(live_midi, 30.0, 78.0)
        } else {
            48.0 + (root_key.round().clamp(0.0, 11.0))
        };
        let ivs = &CHORD_INTERVALS[(chord_id as usize) % CHORD_INTERVALS.len()];
        let r_base = clamp(0.965 + clamp(decay, 0.0, 1.0) * 0.0342, 0.95, 0.9993);
        let x = 0.5 * (in_l + in_r) * 0.14;
        let mut ol = 0.0f32;
        let mut or = 0.0f32;
        for k in 0..12 {
            let oct_off = if k >= 6 { 12.0 } else { 0.0 };
            let hz = clamp(midi_to_hz(base_midi + ivs[k % 6] + oct_off), 40.0, self.sr * 0.42);
            let r = (r_base - (k as f32) * 0.00025).clamp(0.92, 0.9993);
            let a1 = 2.0 * r * (TAU * hz / self.sr).cos();
            let a2 = r * r;
            let y = clamp(x + a1 * self.y1[k] - a2 * self.y2[k], -4.5, 4.5);
            self.y2[k] = self.y1[k];
            self.y1[k] = y;
            let gain = if k < 6 { 0.34 } else { 0.20 };
            let pan = (k as f32 / 11.0) * 0.8 + 0.1;
            ol += y * gain * (1.0 - pan);
            or += y * gain * pan;
        }
        ol = (ol * 1.15).tanh();
        or = (or * 1.15).tanh();
        (in_l * (1.0 - mix) + ol * mix, in_r * (1.0 - mix) + or * mix)
    }
}

impl AetherPlugin for KeyHarmonicResonator {
    fn id(&self) -> &'static str { "aether.key_harmonic_resonator" }
    fn name(&self) -> &'static str { "Key-Tracked 12-Band Harmonic Resonator" }
    fn category(&self) -> &'static str { "Resonator" }
    fn param_specs(&self) -> &'static [PluginParamSpec] { &KEY_RES_SPECS }
    fn set_param(&mut self, idx: usize, val: f32) { if idx < 4 { self.p[idx] = val; } }
    fn get_param(&self, idx: usize) -> f32 { if idx < 4 { self.p[idx] } else { 0.0 } }
    fn set_key_context(&mut self, _root_pc: i32, _scale_id: usize, live_midi: f32) { self.live_midi = live_midi; }
    fn process_stereo(&mut self, in_l: f32, in_r: f32) -> (f32, f32) {
        self.tick_inline(in_l, in_r, self.p[0], self.p[1], self.p[2].round() as u32, self.live_midi, 1.0)
    }
    fn reset(&mut self) { self.y1 = [0.0; 12]; self.y2 = [0.0; 12]; }
}

// ---------------- 2. 16-Band Real-Time Spectral Resonator (Ableton / Rings Style!) ----------------
pub struct SpectralResonator16 {
    y1: [f32; 16],
    y2: [f32; 16],
    p: [f32; 3], // 0: PitchHz/Stretch, 1: Decay, 2: Inharmonicity (-0.4..+0.4)
    live_midi: f32,
    sr: f32,
}

static SPEC_RES_SPECS: [PluginParamSpec; 3] = [
    PluginParamSpec { name: "Fundamental Hz (0=MIDI)", min: 0.0, max: 1200.0, default: 0.0, unit: "Hz" },
    PluginParamSpec { name: "Spectral Decay", min: 0.1, max: 0.998, default: 0.85, unit: "" },
    PluginParamSpec { name: "Harmonic Stretch", min: -0.45, max: 0.45, default: 0.0, unit: "" },
];

impl SpectralResonator16 {
    pub fn new(sr: f32) -> Self {
        Self { y1: [0.0; 16], y2: [0.0; 16], p: [0.0, 0.85, 0.0], live_midi: 48.0, sr: sr.max(8000.0) }
    }

    #[inline(always)]
    pub fn tick_inline(&mut self, in_l: f32, in_r: f32, fund_hz: f32, decay: f32, stretch: f32, live_midi: f32, mix: f32) -> (f32, f32) {
        if mix < 0.005 { return (in_l, in_r); }
        let f0 = if fund_hz < 20.0 { clamp(midi_to_hz(live_midi), 38.0, 880.0) } else { clamp(fund_hz, 38.0, 1200.0) };
        let r_base = clamp(0.955 + clamp(decay, 0.0, 1.0) * 0.044, 0.94, 0.9992);
        let st = clamp(stretch, -0.45, 0.45);
        let x = 0.5 * (in_l + in_r) * 0.12;
        let mut ol = 0.0f32;
        let mut or = 0.0f32;
        for k in 0..16 {
            let n = (k + 1) as f32;
            // Real acoustic inharmonicity formula: f_n = n * f0 * sqrt(1 + B*n^2) / n^stretch
            let ratio = n.powf(1.0 + st * 0.45);
            let hz = f0 * ratio;
            if hz > self.sr * 0.43 { continue; }
            let r = (r_base - (k as f32) * 0.0005).clamp(0.90, 0.9992);
            let a1 = 2.0 * r * (TAU * hz / self.sr).cos();
            let a2 = r * r;
            let y = clamp(x + a1 * self.y1[k] - a2 * self.y2[k], -4.5, 4.5);
            self.y2[k] = self.y1[k];
            self.y1[k] = y;
            let amp = 0.55 / n.powf(0.68);
            if (k & 1) == 0 { ol += y * amp; or += y * amp * 0.55; }
            else { or += y * amp; ol += y * amp * 0.55; }
        }
        ol = (ol * 1.1).tanh();
        or = (or * 1.1).tanh();
        (in_l * (1.0 - mix) + ol * mix, in_r * (1.0 - mix) + or * mix)
    }
}

impl AetherPlugin for SpectralResonator16 {
    fn id(&self) -> &'static str { "aether.spectral_resonator" }
    fn name(&self) -> &'static str { "16-Band Spectral Resonator" }
    fn category(&self) -> &'static str { "Spectral" }
    fn param_specs(&self) -> &'static [PluginParamSpec] { &SPEC_RES_SPECS }
    fn set_param(&mut self, idx: usize, val: f32) { if idx < 3 { self.p[idx] = val; } }
    fn get_param(&self, idx: usize) -> f32 { if idx < 3 { self.p[idx] } else { 0.0 } }
    fn set_key_context(&mut self, _root_pc: i32, _scale_id: usize, live_midi: f32) { self.live_midi = live_midi; }
    fn process_stereo(&mut self, in_l: f32, in_r: f32) -> (f32, f32) {
        self.tick_inline(in_l, in_r, self.p[0], self.p[1], self.p[2], self.live_midi, 1.0)
    }
    fn reset(&mut self) { self.y1 = [0.0; 16]; self.y2 = [0.0; 16]; }
}

// ---------------- 3. Auto-Tune 4-Voice Intelligent Key Harmonizer Choir! ----------------
pub struct AutoTuneHarmonizer {
    ring: Vec<f32>,
    w: usize,
    detect_cnt: usize,
    est_hz: f32,
    ratios: [f32; 4], // Root-tuned, +3rd, +5th, +Octave/-Octave
    g_ph: [f32; 4],
    p: [f32; 3], // 0: ChoirSpread/Voices(0..1), 1: RootKey(0..11), 2: Scale(0..6)
    sr: f32,
}

static HARM_SPECS: [PluginParamSpec; 3] = [
    PluginParamSpec { name: "Harmony Choir Blend", min: 0.0, max: 1.0, default: 0.72, unit: "" },
    PluginParamSpec { name: "Musical Root Key", min: 0.0, max: 11.0, default: 0.0, unit: "key" },
    PluginParamSpec { name: "Scale (0..6)", min: 0.0, max: 6.0, default: 1.0, unit: "scl" },
];

impl AutoTuneHarmonizer {
    pub fn new(sr: f32) -> Self {
        Self {
            ring: vec![0.0; 4096], w: 0, detect_cnt: 0, est_hz: 220.0,
            ratios: [1.0, 1.25, 1.5, 2.0], g_ph: [0.0, 0.25, 0.5, 0.75],
            p: [0.72, 0.0, 1.0], sr: sr.max(8000.0),
        }
    }

    #[inline(always)]
    fn rd(&self, d: f32) -> f32 {
        let len = self.ring.len();
        let dd = clamp(d, 2.0, (len - 4) as f32);
        let pos = (self.w as f32 + len as f32 - dd) % (len as f32);
        let i0 = (pos as usize) % len;
        let i1 = (i0 + 1) % len;
        let f = pos - i0 as f32;
        self.ring[i0] * (1.0 - f) + self.ring[i1] * f
    }

    pub fn tick_inline(&mut self, in_l: f32, in_r: f32, choir_amt: f32, root_pc: i32, scale_id: usize, mix: f32) -> (f32, f32) {
        let x = 0.5 * (in_l + in_r);
        let len = self.ring.len();
        self.ring[self.w] = x;
        self.w = (self.w + 1) % len;
        if mix < 0.005 { return (in_l, in_r); }

        // Live autocorrelation pitch detector
        self.detect_cnt += 1;
        if self.detect_cnt >= 384 {
            self.detect_cnt = 0;
            let min_lag = (self.sr / 780.0).max(40.0) as usize;
            let max_lag = (self.sr / 65.0).min(780.0) as usize;
            let mut best_lag = 0usize;
            let mut best_c = 0.0f32;
            let mut e = 1e-6f32;
            for k in (0..180).step_by(2) {
                let s = self.ring[(self.w + len - 1 - k) % len];
                e += s * s;
            }
            if e > 0.0004 {
                let mut lag = min_lag;
                while lag < max_lag {
                    let mut c = 0.0f32;
                    for k in (0..180).step_by(3) {
                        c += self.ring[(self.w + len - 1 - k) % len] * self.ring[(self.w + len - 1 - k - lag) % len];
                    }
                    if c > best_c { best_c = c; best_lag = lag; }
                    lag += 2;
                }
                if best_lag > 0 && best_c > e * 0.25 {
                    self.est_hz = self.est_hz * 0.45 + (self.sr / best_lag as f32) * 0.55;
                }
            }
        }

        let cur_m = 69.0 + 12.0 * (self.est_hz.max(45.0) / 440.0).log2();
        let m0 = quantize_to_key_scale(cur_m, root_pc, scale_id);
        let m1 = diatonic_step(m0, 2, root_pc, scale_id);  // Intelligent Diatonic 3rd!
        let m2 = diatonic_step(m0, 4, root_pc, scale_id);  // Intelligent Diatonic 5th!
        let m3 = m0 - 12.0;                                // Deep Sub-Octave Choir anchor!
        let targets = [m0, m1, m2, m3];
        let win = 1024.0f32;
        let pans = [0.5, 0.2, 0.8, 0.5];
        let gains = [0.75, 0.52 * choir_amt, 0.52 * choir_amt, 0.42 * choir_amt];
        let mut ol = 0.0f32;
        let mut or = 0.0f32;

        for k in 0..4 {
            let tgt_r = 2.0f32.powf(clamp(targets[k] - cur_m, -14.0, 14.0) / 12.0);
            self.ratios[k] += 0.03 * (tgt_r - self.ratios[k]);
            self.g_ph[k] = (self.g_ph[k] + (1.0 - self.ratios[k]) / win).rem_euclid(1.0);
            let p1 = self.g_ph[k];
            let p2 = (p1 + 0.5) % 1.0;
            let w1 = 0.5 - 0.5 * (TAU * p1).cos();
            let w2 = 0.5 - 0.5 * (TAU * p2).cos();
            let y = self.rd(24.0 + p1 * win) * w1 + self.rd(24.0 + p2 * win) * w2;
            ol += y * gains[k] * (1.0 - pans[k]) * 1.4;
            or += y * gains[k] * pans[k] * 1.4;
        }
        (in_l * (1.0 - mix) + ol * mix, in_r * (1.0 - mix) + or * mix)
    }
}

impl AetherPlugin for AutoTuneHarmonizer {
    fn id(&self) -> &'static str { "aether.autotune_harmonizer" }
    fn name(&self) -> &'static str { "Auto-Tune 4-Voice Key Harmonizer" }
    fn category(&self) -> &'static str { "Pitch / Vocal" }
    fn param_specs(&self) -> &'static [PluginParamSpec] { &HARM_SPECS }
    fn set_param(&mut self, idx: usize, val: f32) { if idx < 3 { self.p[idx] = val; } }
    fn get_param(&self, idx: usize) -> f32 { if idx < 3 { self.p[idx] } else { 0.0 } }
    fn set_key_context(&mut self, root_pc: i32, scale_id: usize, _live_midi: f32) {
        self.p[1] = root_pc as f32; self.p[2] = scale_id as f32;
    }
    fn process_stereo(&mut self, in_l: f32, in_r: f32) -> (f32, f32) {
        self.tick_inline(in_l, in_r, self.p[0], self.p[1].round() as i32, self.p[2].round() as usize, 1.0)
    }
    fn reset(&mut self) { self.ring.fill(0.0); }
}

// ---------------- 4. Spectral Pitch-Blur & Harmonic Diffuser ----------------
pub struct SpectralBlurDiffuser {
    buf_l: [f32; 4096],
    buf_r: [f32; 4096],
    w: usize,
    lp_l: f32,
    lp_r: f32,
    ph: f32,
    p: [f32; 3],
    sr: f32,
}

static BLUR_SPECS: [PluginParamSpec; 3] = [
    PluginParamSpec { name: "Blur Time", min: 0.05, max: 1.0, default: 0.55, unit: "" },
    PluginParamSpec { name: "Feedback Wash", min: 0.0, max: 0.92, default: 0.68, unit: "" },
    PluginParamSpec { name: "Shimmer Mod", min: 0.0, max: 1.0, default: 0.40, unit: "" },
];

impl SpectralBlurDiffuser {
    pub fn new(sr: f32) -> Self {
        Self { buf_l: [0.0; 4096], buf_r: [0.0; 4096], w: 0, lp_l: 0.0, lp_r: 0.0, ph: 0.0, p: [0.55, 0.68, 0.40], sr: sr.max(8000.0) }
    }
    #[inline(always)]
    pub fn tick_inline(&mut self, in_l: f32, in_r: f32, size: f32, fb: f32, mod_amt: f32, mix: f32) -> (f32, f32) {
        if mix < 0.005 { return (in_l, in_r); }
        self.ph = (self.ph + TAU * 0.65 / self.sr).rem_euclid(TAU);
        let sc = clamp(size, 0.05, 1.0);
        const TAPS: [f32; 6] = [211.0, 467.0, 823.0, 1361.0, 2137.0, 3191.0];
        let mut sl = 0.0f32;
        let mut sr_s = 0.0f32;
        for (k, &t) in TAPS.iter().enumerate() {
            let m = (self.ph + k as f32 * 1.1).sin() * 18.0 * clamp(mod_amt, 0.0, 1.0);
            let d = clamp(t * sc + m, 8.0, 4080.0) as usize;
            let sgn = if (k & 1) == 0 { 1.0 } else { -1.0 };
            sl += self.buf_l[(self.w + 4096 - d) & 4095] * 0.24 * sgn;
            sr_s += self.buf_r[(self.w + 4096 - ((d + 137) & 4095)) & 4095] * 0.24;
        }
        self.lp_l += 0.28 * (sl - self.lp_l);
        self.lp_r += 0.28 * (sr_s - self.lp_r);
        let f = clamp(fb, 0.0, 0.90);
        self.buf_l[self.w] = clamp(in_l + self.lp_r * f, -3.5, 3.5);
        self.buf_r[self.w] = clamp(in_r + self.lp_l * f, -3.5, 3.5);
        self.w = (self.w + 1) & 4095;
        (in_l * (1.0 - mix * 0.5) + self.lp_l * mix, in_r * (1.0 - mix * 0.5) + self.lp_r * mix)
    }
}

impl AetherPlugin for SpectralBlurDiffuser {
    fn id(&self) -> &'static str { "aether.spectral_blur" }
    fn name(&self) -> &'static str { "Spectral Pitch-Blur Diffuser" }
    fn category(&self) -> &'static str { "Spectral" }
    fn param_specs(&self) -> &'static [PluginParamSpec] { &BLUR_SPECS }
    fn set_param(&mut self, idx: usize, val: f32) { if idx < 3 { self.p[idx] = val; } }
    fn get_param(&self, idx: usize) -> f32 { if idx < 3 { self.p[idx] } else { 0.0 } }
    fn process_stereo(&mut self, in_l: f32, in_r: f32) -> (f32, f32) {
        self.tick_inline(in_l, in_r, self.p[0], self.p[1], self.p[2], 1.0)
    }
    fn reset(&mut self) { self.buf_l = [0.0; 4096]; self.buf_r = [0.0; 4096]; }
}

// ---------------- 5. Sympathetic 12-String Harp / Soundboard Resonator ----------------
pub struct SympatheticHarp12 {
    strings: Vec<[f32; 512]>,
    w: [usize; 12],
    p: [f32; 3], // 0: RootKey(-1=MIDI,0..11), 1: Sustain(0..1), 2: Chord(0..7)
    live_midi: f32,
    sr: f32,
}

static HARP_SPECS: [PluginParamSpec; 3] = [
    PluginParamSpec { name: "Root Key (-1=MIDI)", min: -1.0, max: 11.0, default: -1.0, unit: "key" },
    PluginParamSpec { name: "String Sustain", min: 0.0, max: 1.0, default: 0.82, unit: "" },
    PluginParamSpec { name: "Chord Tuning", min: 0.0, max: 7.0, default: 4.0, unit: "id" },
];

impl SympatheticHarp12 {
    pub fn new(sr: f32) -> Self {
        Self { strings: vec![[0.0; 512]; 12], w: [0; 12], p: [-1.0, 0.82, 4.0], live_midi: 48.0, sr: sr.max(8000.0) }
    }

    #[inline(always)]
    pub fn tick_inline(&mut self, in_l: f32, in_r: f32, root_key: f32, sustain: f32, chord_id: u32, live_midi: f32, mix: f32) -> (f32, f32) {
        if mix < 0.005 { return (in_l, in_r); }
        let base_m = if root_key < -0.5 { clamp(live_midi, 42.0, 74.0) } else { 54.0 + root_key.round().clamp(0.0, 11.0) };
        let ivs = &CHORD_INTERVALS[(chord_id as usize) % CHORD_INTERVALS.len()];
        let damp = 0.962 + clamp(sustain, 0.0, 1.0) * 0.0355;
        let exc = 0.5 * (in_l + in_r) * 0.16;
        let mut ol = 0.0f32;
        let mut or = 0.0f32;
        for k in 0..12 {
            let hz = clamp(midi_to_hz(base_m + ivs[k % 6] + if k >= 6 { 12.0 } else { 0.0 }), 96.0, 2400.0);
            let d = clamp(self.sr / hz, 6.0, 505.0) as usize;
            let w = self.w[k];
            let s1 = self.strings[k][(w + 512 - d) & 511];
            let s2 = self.strings[k][(w + 511 - d) & 511];
            let y = clamp(exc + 0.5 * (s1 + s2) * damp, -3.5, 3.5);
            self.strings[k][w] = y;
            self.w[k] = (w + 1) & 511;
            let pan = (k as f32 / 11.0) * 0.85 + 0.075;
            ol += y * 0.24 * (1.0 - pan);
            or += y * 0.24 * pan;
        }
        (in_l * (1.0 - mix) + ol.tanh() * mix, in_r * (1.0 - mix) + or.tanh() * mix)
    }
}

impl AetherPlugin for SympatheticHarp12 {
    fn id(&self) -> &'static str { "aether.sympathetic_harp" }
    fn name(&self) -> &'static str { "Sympathetic 12-String Harp Resonator" }
    fn category(&self) -> &'static str { "Resonator" }
    fn param_specs(&self) -> &'static [PluginParamSpec] { &HARP_SPECS }
    fn set_param(&mut self, idx: usize, val: f32) { if idx < 3 { self.p[idx] = val; } }
    fn get_param(&self, idx: usize) -> f32 { if idx < 3 { self.p[idx] } else { 0.0 } }
    fn set_key_context(&mut self, _root_pc: i32, _scale_id: usize, live_midi: f32) { self.live_midi = live_midi; }
    fn process_stereo(&mut self, in_l: f32, in_r: f32) -> (f32, f32) {
        self.tick_inline(in_l, in_r, self.p[0], self.p[1], self.p[2].round() as u32, self.live_midi, 1.0)
    }
    fn reset(&mut self) { for s in &mut self.strings { s.fill(0.0); } }
}

/// Built-in Plugin Registry Factory (usable by Rust hosts, CLAP plugins & AI agents!)
pub fn create_builtin_plugin(id: &str, sr: f32) -> Option<Box<dyn AetherPlugin>> {
    match id {
        "aether.key_harmonic_resonator" => Some(Box::new(KeyHarmonicResonator::new(sr))),
        "aether.spectral_resonator" => Some(Box::new(SpectralResonator16::new(sr))),
        "aether.autotune_harmonizer" => Some(Box::new(AutoTuneHarmonizer::new(sr))),
        "aether.spectral_blur" => Some(Box::new(SpectralBlurDiffuser::new(sr))),
        "aether.sympathetic_harp" => Some(Box::new(SympatheticHarp12::new(sr))),
        _ => None,
    }
}

// ---------------- 6. Snapin 26: Vinyl Lo-Fi, Tape Wow-Flutter & Tape-Stop Brake ----------------
pub struct VinylTapeStop {
    buf_l: Vec<f32>, buf_r: Vec<f32>, w: usize,
    wow_ph: f32, flt_ph: f32,
    stop_pos: f32, stop_rate: f32,
    lp_l: f32, lp_r: f32, hp_l: f32, hp_r: f32,
    rng: u32,
    sr: f32,
}
impl VinylTapeStop {
    pub fn new(sr: f32) -> Self {
        Self {
            buf_l: vec![0.0; 16384], buf_r: vec![0.0; 16384], w: 0,
            wow_ph: 0.0, flt_ph: 0.0, stop_pos: 0.0, stop_rate: 1.0,
            lp_l: 0.0, lp_r: 0.0, hp_l: 0.0, hp_r: 0.0, rng: 0x7141_9901, sr: sr.max(8000.0),
        }
    }
    #[inline(always)]
    fn noise(&mut self) -> f32 {
        let mut x = self.rng; x ^= x << 13; x ^= x >> 17; x ^= x << 5; self.rng = x;
        (x as f32) * (2.0 / 4294967295.0) - 1.0
    }
    #[inline(always)]
    pub fn tick_inline(&mut self, in_l: f32, in_r: f32, warble: f32, dust_age: f32, brake: f32, mix: f32) -> (f32, f32) {
        self.buf_l[self.w] = in_l; self.buf_r[self.w] = in_r;
        self.w = (self.w + 1) & 16383;
        if mix < 0.005 { return (in_l, in_r); }

        self.wow_ph = (self.wow_ph + TAU * 0.55 / self.sr).rem_euclid(TAU);
        self.flt_ph = (self.flt_ph + TAU * 6.4 / self.sr).rem_euclid(TAU);
        let wobble_samps = (self.wow_ph.sin() * 0.72 + self.flt_ph.sin() * 0.28) * clamp(warble, 0.0, 1.0) * 140.0;

        // Smooth Tape-Stop pitch brake when brake > 0.5!
        let target_rate = if brake >= 0.5 { 0.0 } else { 1.0 };
        self.stop_rate += (1.0 - (-1.0 / (0.28 * self.sr)).exp()) * (target_rate - self.stop_rate);
        if brake >= 0.5 {
            self.stop_pos = (self.stop_pos + (1.0 - self.stop_rate)).min(15500.0);
        } else {
            self.stop_pos *= 0.996;
        }

        let d = clamp(180.0 + wobble_samps + self.stop_pos, 4.0, 16000.0);
        let pos = (self.w as f32 + 16384.0 - d) % 16384.0;
        let i0 = (pos as usize) & 16383; let i1 = (i0 + 1) & 16383; let f = pos - i0 as f32;
        let mut yl = self.buf_l[i0] * (1.0 - f) + self.buf_l[i1] * f;
        let mut yr = self.buf_r[i0] * (1.0 - f) + self.buf_r[i1] * f;

        // Vinyl age bandpass + subtle warm dust crackle!
        let age = clamp(dust_age, 0.0, 1.0);
        let lp_a = clamp(TAU * (11500.0 - age * 7800.0) / self.sr, 0.05, 0.85);
        self.lp_l += lp_a * (yl - self.lp_l); self.lp_r += lp_a * (yr - self.lp_r);
        self.hp_l += 0.015 * (self.lp_l - self.hp_l); self.hp_r += 0.015 * (self.lp_r - self.hp_r);
        yl = (self.lp_l - self.hp_l * age * 0.85) * (1.0 + age * 0.35);
        yr = (self.lp_r - self.hp_r * age * 0.85) * (1.0 + age * 0.35);
        let n = self.noise();
        let pop = if n.abs() > (0.9992 - age * 0.0022) { n * 0.28 * age } else { 0.0 };
        let hiss = n * 0.006 * age;
        yl = (yl + pop + hiss).tanh() * (0.15 + 0.85 * self.stop_rate);
        yr = (yr - pop * 0.6 + hiss).tanh() * (0.15 + 0.85 * self.stop_rate);
        (in_l * (1.0 - mix) + yl * mix, in_r * (1.0 - mix) + yr * mix)
    }
}

// ---------------- 7. Snapin 27: Reverse Granular Crystal Shimmer Echo ----------------
pub struct ReverseCrystalDelay {
    buf_l: Vec<f32>, buf_r: Vec<f32>, w: usize,
    g_ph: [f32; 2],
    sr: f32,
}
impl ReverseCrystalDelay {
    pub fn new(sr: f32) -> Self {
        Self { buf_l: vec![0.0; 32768], buf_r: vec![0.0; 32768], w: 0, g_ph: [0.0, 0.5], sr: sr.max(8000.0) }
    }
    #[inline(always)]
    pub fn tick_inline(&mut self, in_l: f32, in_r: f32, grain_ms: f32, pitch_semi: f32, fb: f32, mix: f32) -> (f32, f32) {
        if mix < 0.005 {
            self.buf_l[self.w] = in_l; self.buf_r[self.w] = in_r; self.w = (self.w + 1) & 32767;
            return (in_l, in_r);
        }
        let g_samps = clamp(grain_ms * 0.001 * self.sr, 1200.0, 24000.0);
        let ratio = 2.0f32.powf(clamp(pitch_semi, -12.0, 12.0) / 12.0);
        let inc = (1.0 + ratio) / g_samps;
        let mut ol = 0.0f32; let mut or = 0.0f32;
        for k in 0..2 {
            self.g_ph[k] = (self.g_ph[k] + inc) % 1.0;
            let u = self.g_ph[k];
            let env = (u * PI).sin();
            // Read BACKWARDS through the circular buffer!
            let d = clamp(64.0 + u * g_samps, 8.0, 32000.0);
            let pos = (self.w as f32 + 32768.0 - d) % 32768.0;
            let i0 = (pos as usize) & 32767; let i1 = (i0 + 1) & 32767; let f = pos - i0 as f32;
            let sl = self.buf_l[i0] * (1.0 - f) + self.buf_l[i1] * f;
            let sr_s = self.buf_r[i0] * (1.0 - f) + self.buf_r[i1] * f;
            if k == 0 { ol += sr_s * env; or += sl * env; }
            else { ol += sl * env; or += sr_s * env; }
        }
        let fbg = clamp(fb, 0.0, 0.82);
        self.buf_l[self.w] = clamp(in_l + or * fbg * 0.55, -3.0, 3.0);
        self.buf_r[self.w] = clamp(in_r + ol * fbg * 0.55, -3.0, 3.0);
        self.w = (self.w + 1) & 32767;
        (in_l * (1.0 - mix * 0.45) + ol * mix * 0.72, in_r * (1.0 - mix * 0.45) + or * mix * 0.72)
    }
}

// ---------------- 8. Snapin 28: 16-Band Talkbox / Robot Vocoder Formant Morph ----------------
pub struct TalkboxVocoder {
    bp1: [f32; 4], lp1: [f32; 4],
    bp2: [f32; 4], lp2: [f32; 4],
    lfo: f32,
    sr: f32,
}
impl TalkboxVocoder {
    pub fn new(sr: f32) -> Self {
        Self { bp1: [0.0; 4], lp1: [0.0; 4], bp2: [0.0; 4], lp2: [0.0; 4], lfo: 0.0, sr: sr.max(8000.0) }
    }
    #[inline(always)]
    pub fn tick_inline(&mut self, in_l: f32, in_r: f32, vowel: f32, auto_rate: f32, robot_q: f32, mix: f32) -> (f32, f32) {
        if mix < 0.005 { return (in_l, in_r); }
        self.lfo = (self.lfo + TAU * clamp(auto_rate, 0.0, 8.0) / self.sr).rem_euclid(TAU);
        let vpos = clamp(vowel + if auto_rate > 0.05 { (self.lfo.sin() * 0.5 + 0.5) * 0.75 } else { 0.0 }, 0.0, 1.0) * 4.0;
        // 5 classic sung vowels (A, E, I, O, U) x 4 formant peaks!
        const VOWELS: [[f32; 4]; 5] = [
            [730.0, 1090.0, 2440.0, 3400.0], // A
            [530.0, 1840.0, 2480.0, 3520.0], // E
            [270.0, 2290.0, 3010.0, 3680.0], // I
            [570.0,  840.0, 2410.0, 3300.0], // O
            [300.0,  870.0, 2240.0, 3200.0], // U
        ];
        let i0 = (vpos as usize).min(3); let i1 = i0 + 1; let frac = vpos - i0 as f32;
        let damp = clamp(1.0 / (3.0 + clamp(robot_q, 0.0, 1.0) * 11.0), 0.06, 0.35);
        let mut ol = 0.0f32; let mut or = 0.0f32;
        let gains = [0.95, 0.72, 0.45, 0.28];
        for k in 0..4 {
            let hz = VOWELS[i0][k] * (1.0 - frac) + VOWELS[i1][k] * frac;
            let f = clamp(2.0 * (PI * clamp(hz, 120.0, self.sr * 0.4) / self.sr).sin(), 0.01, 0.9);
            let hpl = in_l - self.lp1[k] - damp * self.bp1[k];
            self.bp1[k] = clamp(self.bp1[k] + f * hpl, -6.0, 6.0);
            self.lp1[k] = clamp(self.lp1[k] + f * self.bp1[k], -6.0, 6.0);
            let hpr = in_r - self.lp2[k] - damp * self.bp2[k];
            self.bp2[k] = clamp(self.bp2[k] + f * hpr, -6.0, 6.0);
            self.lp2[k] = clamp(self.lp2[k] + f * self.bp2[k], -6.0, 6.0);
            ol += self.bp1[k] * gains[k];
            or += self.bp2[k] * gains[k];
        }
        ol = (ol * 0.9).tanh(); or = (or * 0.9).tanh();
        (in_l * (1.0 - mix) + ol * mix, in_r * (1.0 - mix) + or * mix)
    }
}

// ---------------- 9. Snapin 29: 808 Psychoacoustic Sub-Bass Harmonic Punch ----------------
#[derive(Clone, Copy, Default)]
pub struct Sub808Punch { sub_lp: f32, sub_lp2: f32, dc: f32 }
impl Sub808Punch {
    #[inline(always)]
    pub fn tick_inline(&mut self, in_l: f32, in_r: f32, punch: f32, sub_hz: f32, grit: f32, mix: f32, sr: f32) -> (f32, f32) {
        if mix < 0.005 { return (in_l, in_r); }
        let mono = 0.5 * (in_l + in_r);
        let a = clamp(TAU * clamp(sub_hz, 45.0, 180.0) / (TAU * clamp(sub_hz, 45.0, 180.0) + sr), 0.004, 0.12);
        self.sub_lp += a * (mono - self.sub_lp);
        self.sub_lp2 += a * (self.sub_lp - self.sub_lp2);
        let s = self.sub_lp2;
        // Synthesize phase-locked 2nd + 3rd harmonics (full-wave + soft-cube) -> huge bass on any speaker!
        let h2 = s * s * 2.4;
        self.dc += 0.003 * (h2 - self.dc);
        let h2_ac = h2 - self.dc;
        let h3 = (s * (1.5 + clamp(grit, 0.0, 1.0) * 4.5)).tanh() - s;
        let add = (h2_ac * 0.85 + h3 * 0.72 + s * 0.45) * clamp(punch, 0.0, 1.5);
        ((in_l + add * mix).tanh(), (in_r + add * mix).tanh())
    }
}

// ---------------- 10. Snapin 30: Shimmering Liquid Cloud Micro-Reverb ----------------
pub struct LiquidShimmerCloud {
    d: [Vec<f32>; 4], w: [usize; 4], lp: [f32; 4], ph: f32, sr: f32,
}
impl LiquidShimmerCloud {
    pub fn new(sr: f32) -> Self {
        Self {
            d: [vec![0.0; 1789], vec![0.0; 2297], vec![0.0; 2963], vec![0.0; 3671]],
            w: [0; 4], lp: [0.0; 4], ph: 0.0, sr: sr.max(8000.0),
        }
    }
    #[inline(always)]
    pub fn tick_inline(&mut self, in_l: f32, in_r: f32, decay: f32, shimmer: f32, damp: f32, mix: f32) -> (f32, f32) {
        if mix < 0.005 { return (in_l, in_r); }
        self.ph = (self.ph + TAU * 0.35 / self.sr).rem_euclid(TAU);
        let mut r = [0.0f32; 4];
        for k in 0..4 {
            let len = self.d[k].len();
            let mod_off = ((self.ph + k as f32 * 1.5).sin() * 6.0) as isize;
            let idx = ((self.w[k] as isize + len as isize - 12 + mod_off) as usize) % len;
            let raw = self.d[k][idx];
            self.lp[k] += clamp(1.0 - damp * 0.82, 0.12, 0.92) * (raw - self.lp[k]);
            r[k] = self.lp[k];
        }
        // Hadamard 4x4 orthogonal feedback matrix + octave-up shimmer injection!
        let fb = clamp(0.45 + clamp(decay, 0.0, 1.0) * 0.48, 0.35, 0.94);
        let shim = ((r[0] + r[2]).abs() - 0.12) * clamp(shimmer, 0.0, 1.0) * 0.35;
        let h = [
            0.5 * (r[0] + r[1] + r[2] + r[3]),
            0.5 * (r[0] - r[1] + r[2] - r[3]),
            0.5 * (r[0] + r[1] - r[2] - r[3]),
            0.5 * (r[0] - r[1] - r[2] + r[3]),
        ];
        let ins = [in_l + shim, in_r - shim, in_l * 0.7, in_r * 0.7];
        for k in 0..4 {
            let len = self.d[k].len();
            self.d[k][self.w[k]] = clamp(ins[k] + h[k] * fb, -3.5, 3.5);
            self.w[k] = (self.w[k] + 1) % len;
        }
        let ol = (r[0] + r[2]) * 0.65;
        let or = (r[1] + r[3]) * 0.65;
        (in_l * (1.0 - mix * 0.45) + ol * mix, in_r * (1.0 - mix * 0.45) + or * mix)
    }
}

// ---------------- 11. Snapin 31: Stutter / Beat-Repeat Glitch Slicer ----------------
pub struct StutterGlitchSlicer {
    buf_l: Vec<f32>, buf_r: Vec<f32>, w: usize, r_pos: f32, active_cnt: usize, sr: f32,
}
impl StutterGlitchSlicer {
    pub fn new(sr: f32) -> Self {
        Self { buf_l: vec![0.0; 24000], buf_r: vec![0.0; 24000], w: 0, r_pos: 0.0, active_cnt: 0, sr: sr.max(8000.0) }
    }
    #[inline(always)]
    pub fn tick_inline(&mut self, in_l: f32, in_r: f32, rate_hz: f32, pitch_ramp: f32, reverse: f32, mix: f32) -> (f32, f32) {
        let slice_len = clamp(self.sr / clamp(rate_hz, 2.0, 32.0), 400.0, 22000.0);
        if mix < 0.005 {
            self.buf_l[self.w] = in_l; self.buf_r[self.w] = in_r; self.w = (self.w + 1) % 24000;
            self.active_cnt = 0;
            return (in_l, in_r);
        }
        // Capture first slice, then loop/glitch-repeat it rhythmically!
        let cycle = (slice_len as usize) * 4;
        if self.active_cnt < slice_len as usize {
            self.buf_l[self.active_cnt] = in_l;
            self.buf_r[self.active_cnt] = in_r;
        }
        let u = (self.r_pos / slice_len).clamp(0.0, 1.0);
        let speed = (1.0 + clamp(pitch_ramp, -0.5, 1.2) * (self.active_cnt as f32 / cycle as f32)) * if reverse >= 0.5 { -1.0 } else { 1.0 };
        let idx = (self.r_pos.rem_euclid(slice_len) as usize).min(23999);
        let win = if u < 0.06 { u / 0.06 } else if u > 0.94 { (1.0 - u) / 0.06 } else { 1.0 };
        let yl = self.buf_l[idx] * win;
        let yr = self.buf_r[idx] * win;
        self.r_pos = (self.r_pos + speed).rem_euclid(slice_len);
        self.active_cnt = (self.active_cnt + 1) % cycle.max(800);
        (in_l * (1.0 - mix) + yl * mix, in_r * (1.0 - mix) + yr * mix)
    }
}
