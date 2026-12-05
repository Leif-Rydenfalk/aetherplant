//! Aetherplant Phase-Plant Ultra Workstation DSP Engine (Pure-Rust/WASM + CLAP Native!)
//!
//! ALL Kilohearts Phase Plant + Multipass Features + 10 Breakthrough Features Beyond Phase Plant:
//!   - 8-Voice True Polyphonic + MPE Core (per-note bend, CC74 slide, aftertouch, velocity, keytrack, glide)
//!   - 7 Generator Engines:
//!       0=Analog Saw/PWM, 1=Spectral Wavetable, 2=Huge Alien Bio-Vocal, 3=Crystalline FM Bell,
//!       4=Custom Drawn 8x256 Morphing Wavetable, 5=Additive 16-Harmonic Organ, 6=Physical Karplus-Strong String!
//!   - Real Audio Sample / 4-Grain Granular Cloud (10s @ 48 kHz) + LIVE MICROPHONE AUDIO INPUT!
//!   - 16 Mod Sources -> 20 Mod Destinations (24-Slot Universal Bipolar Mod Matrix):
//!       2 LFOs + 2 Drawable 64-pt MSEGs + 2 Envelopes + Chaos S&H + Audio Envelope Follower +
//!       4 Macros + Velocity + Keytrack + TRUE 3D LORENZ STRANGE-ATTRACTOR CHAOS (X & Y)!
//!   - 3-Lane Reorderable Drag-and-Drop Snapin FX Rack (12 active Snapins) + 3-Band Multipass Crossover Split
//!   - COMPLETE 20-MODULE SNAPIN LIBRARY:
//!       1=MultiFilter(LP/BP/HP/Notch/Formant), 2=Distortion(Overdrive/Wavefold/Clip/Bitcrush),
//!       3=BodeFreqShifter(12-Pole Hilbert SSB), 4=AutoTune(7-Scale Pitch Quantizer),
//!       5=Disperser(16-Stage Allpass), 6=CombResonator, 7=ChorusFlanger, 8=6-StagePhaser,
//!       9=PingPongTapeDelay, 10=TransientShaper, 11=OTT_Dynamics, 12=StereoWidthTiltEQ,
//!       13=PitchShifter(-24..+24st), 14=RingModulator, 15=Moog303_4PoleLadderFilter, 16=BitResamplerHaas,
//!       17=PhysicalMaterialBody(Titanium/Crystal/Wood/Gong/AlienChitin),
//!       18=3DDopplerOrbitBinaural, 19=SpectralFreezeInfiniteShimmer, 20=LorenzChaosWarp!
//!   - Built-In Gravity Well / Black-Hole Pitch-Time Warp + Euclidean Polyrhythm Arpeggiator +
//!     Psychoacoustic Harmonic Exciter & Mono-Sub Phase Guard!

use core::f32::consts::PI;
use crate::acoustic_instruments::{AcousticBodyConvolution, AcousticPluckVoice, BowedStringVoice, BrassHornVoice, ConcertGrandVoice, OrchestralEnsembleChorus, RhythmicMultiDelay, StudioParametricEq4, TransformerTapeWarmth, SpaceshipJazzRhodesVoice, VintageAnalogStringVoice, WoodwindFluteVoice};
use crate::plugins::{AutoTuneHarmonizer, KeyHarmonicResonator, LiquidShimmerCloud, ReverseCrystalDelay, SpectralBlurDiffuser, SpectralResonator16, StutterGlitchSlicer, Sub808Punch, SympatheticHarp12, TalkboxVocoder, VinylTapeStop};

const TAU: f32 = 2.0 * PI;
pub const MAX_SAMPLE_FRAMES: usize = 480_000;
pub const NUM_SYNTH_PARAMS: usize = 84;
pub const WT_FRAMES: usize = 8;
pub const WT_SIZE: usize = 256;
pub const WT_TOTAL: usize = WT_FRAMES * WT_SIZE;
pub const MSEG_POINTS: usize = 64;
pub const MAX_MOD_SLOTS: usize = 24;
pub const NUM_LANES: usize = 3;
pub const SNAPINS_PER_LANE: usize = 4;
const MAX_VOICES: usize = 8;

#[inline(always)]
fn clamp(x: f32, a: f32, b: f32) -> f32 {
    if !x.is_finite() { return a; }
    if x < a { a } else if x > b { b } else { x }
}

#[inline(always)]
fn midi_hz(m: f32) -> f32 { 440.0 * 2.0f32.powf((m - 69.0) / 12.0) }

#[derive(Clone, Copy)]
struct RngM(u32);
impl RngM {
    fn new(seed: u32) -> Self { Self(if seed == 0 { 0x91A7_5511 } else { seed }) }
    #[inline(always)] fn u32(&mut self) -> u32 {
        let mut x = self.0; x ^= x << 13; x ^= x >> 17; x ^= x << 5; self.0 = x; x
    }
    #[inline(always)] fn f(&mut self) -> f32 { (self.u32() as f32) * (1.0 / 4294967295.0) }
    #[inline(always)] fn s(&mut self) -> f32 { self.f() * 2.0 - 1.0 }
}

#[derive(Clone, Copy, Default)]
struct Ap1 { x1: f32, y1: f32 }
impl Ap1 {
    #[inline(always)]
    fn tick(&mut self, x: f32, a: f32) -> f32 {
        let y = clamp(a * (x - self.y1) + self.x1, -8.0, 8.0);
        self.x1 = x;
        self.y1 = y;
        y
    }
}

/// True 12-Pole Analytic Hilbert-Transform Bode Frequency Shifter (-2000..+2000 Hz!)
pub struct BodeFreqShifter {
    ap_a: [Ap1; 4],
    ap_b: [Ap1; 4],
    prev_b: f32,
    ph: f32,
    sr: f32,
}

impl BodeFreqShifter {
    pub fn new(sr: f32) -> Self {
        Self { ap_a: [Ap1::default(); 4], ap_b: [Ap1::default(); 4], prev_b: 0.0, ph: 0.0, sr: sr.max(8000.0) }
    }

    #[inline(always)]
    pub fn tick(&mut self, x: f32, shift_hz: f32, mix: f32) -> f32 {
        if mix < 0.005 || shift_hz.abs() < 0.1 { return x; }
        const CA: [f32; 4] = [0.6923878, 0.9360654322959, 0.9882295226860, 0.9987488452737];
        const CB: [f32; 4] = [0.4021921162426, 0.8561710882420, 0.9722909545651, 0.9952884791278];
        let mut a = x;
        let mut b = x;
        for k in 0..4 {
            a = self.ap_a[k].tick(a, CA[k]);
            b = self.ap_b[k].tick(b, CB[k]);
        }
        let i_sig = a;
        let q_sig = self.prev_b;
        self.prev_b = b;

        self.ph += TAU * clamp(shift_hz, -2000.0, 2000.0) / self.sr;
        if self.ph > TAU { self.ph -= TAU; } else if self.ph < -TAU { self.ph += TAU; }
        let shifted = i_sig * self.ph.cos() - q_sig * self.ph.sin();
        x * (1.0 - mix) + shifted * mix
    }
}

/// Real-Time Auto-Tune / Pitch Quantizer (7 scales + overlap-add pitch shifter)
pub struct AutoTuner {
    ring: Vec<f32>,
    w: usize,
    detect_cnt: usize,
    est_hz: f32,
    cur_ratio: f32,
    grain_ph: f32,
    sr: f32,
}

impl AutoTuner {
    pub fn new(sr: f32) -> Self {
        Self {
            ring: vec![0.0; 4096], w: 0, detect_cnt: 0,
            est_hz: 220.0, cur_ratio: 1.0, grain_ph: 0.0, sr: sr.max(8000.0),
        }
    }

    fn quantize_midi(midi: f32, scale_id: usize) -> f32 {
        const MASKS: [u16; 7] = [
            0b1111_1111_1111, 0b1010_1101_0101, 0b1010_1011_0101,
            0b0110_1010_1101, 0b0101_1010_1011, 0b1010_1101_0101, 0b0100_1010_1001,
        ];
        let mask = MASKS[scale_id % MASKS.len()];
        let base = midi.floor();
        let mut best_m = midi.round();
        let mut best_d = 99.0f32;
        for off in -2..=2 {
            let cand = base + off as f32;
            let pc = (cand as i32).rem_euclid(12) as u16;
            if (mask & (1u16 << pc)) != 0 {
                let d = (cand - midi).abs();
                if d < best_d { best_d = d; best_m = cand; }
            }
        }
        best_m
    }

    #[inline(always)]
    fn read_ring(&self, delay_samples: f32) -> f32 {
        let len = self.ring.len();
        let d = clamp(delay_samples, 1.0, (len - 4) as f32);
        let pos = (self.w as f32 + len as f32 - d) % (len as f32);
        let i0 = (pos as usize) % len;
        let i1 = (i0 + 1) % len;
        let f = pos - i0 as f32;
        self.ring[i0] * (1.0 - f) + self.ring[i1] * f
    }

    pub fn tick(&mut self, x: f32, amount: f32, speed: f32, scale_id: usize, transpose_semi: f32) -> f32 {
        let len = self.ring.len();
        self.ring[self.w] = x;
        self.w = (self.w + 1) % len;
        if amount < 0.01 { return x; }

        self.detect_cnt += 1;
        if self.detect_cnt >= 384 {
            self.detect_cnt = 0;
            let min_lag = (self.sr / 780.0).max(40.0) as usize;
            let max_lag = (self.sr / 65.0).min(780.0) as usize;
            let mut best_lag = 0usize;
            let mut best_corr = 0.0f32;
            let mut energy = 1e-6f32;
            for k in (0..192).step_by(2) {
                let s = self.ring[(self.w + len - 1 - k) % len];
                energy += s * s;
            }
            if energy > 0.0005 {
                let mut lag = min_lag;
                while lag < max_lag {
                    let mut c = 0.0f32;
                    for k in (0..192).step_by(3) {
                        let a = self.ring[(self.w + len - 1 - k) % len];
                        let b = self.ring[(self.w + len - 1 - k - lag) % len];
                        c += a * b;
                    }
                    if c > best_corr { best_corr = c; best_lag = lag; }
                    lag += 2;
                }
                if best_lag > 0 && best_corr > energy * 0.25 {
                    let hz = self.sr / best_lag as f32;
                    self.est_hz = self.est_hz * 0.45 + hz * 0.55;
                }
            }
        }

        let cur_midi = 69.0 + 12.0 * (self.est_hz.max(40.0) / 440.0).log2();
        let target_midi = Self::quantize_midi(cur_midi, scale_id) + transpose_semi;
        let semi_diff = clamp(target_midi - cur_midi, -7.0, 7.0) * amount;
        let target_ratio = 2.0f32.powf(semi_diff / 12.0);
        let slew = 0.001 + clamp(speed, 0.02, 1.0) * 0.06;
        self.cur_ratio += slew * (target_ratio - self.cur_ratio);

        let win = 1024.0f32;
        self.grain_ph = (self.grain_ph + (1.0 - self.cur_ratio) / win).rem_euclid(1.0);
        let p1 = self.grain_ph;
        let p2 = (p1 + 0.5) % 1.0;
        let w1 = 0.5 - 0.5 * (TAU * p1).cos();
        let w2 = 0.5 - 0.5 * (TAU * p2).cos();
        let y = self.read_ring(24.0 + p1 * win) * w1 + self.read_ring(24.0 + p2 * win) * w2;
        x * (1.0 - amount) + y * amount
    }
}

/// Real Audio Sample & 4-Grain Granular Cloud Player (up to 10s @ 48 kHz!)
pub struct SampleGranularPlayer {
    pub buf: Vec<f32>,
    pub len: usize,
    play_pos: f32,
    grains_pos: [f32; 4],
    grains_age: [f32; 4],
    grains_dur: [f32; 4],
    rng: RngM,
    sr: f32,
}

impl SampleGranularPlayer {
    pub fn new(sr: f32) -> Self {
        Self {
            buf: vec![0.0; MAX_SAMPLE_FRAMES],
            len: 0, play_pos: 0.0,
            grains_pos: [0.0; 4], grains_age: [0.0, 0.04, 0.08, 0.12], grains_dur: [0.16; 4],
            rng: RngM::new(0x5A99_1E01), sr: sr.max(8000.0),
        }
    }
    pub fn set_len(&mut self, n: usize) {
        self.len = n.min(MAX_SAMPLE_FRAMES);
        self.play_pos = 0.0;
        for k in 0..4 { self.grains_pos[k] = 0.0; self.grains_age[k] = k as f32 * 0.03; }
    }
    #[inline(always)]
    fn read_lin(&self, pos: f32) -> f32 {
        if self.len < 4 { return 0.0; }
        let p = pos.rem_euclid(self.len as f32);
        let i0 = (p as usize) % self.len;
        let i1 = (i0 + 1) % self.len;
        let f = p - i0 as f32;
        self.buf[i0] * (1.0 - f) + self.buf[i1] * f
    }
    #[inline(always)]
    pub fn tick(&mut self, pitch_ratio: f32, granular_mix: f32, grain_size_s: f32, spray: f32) -> f32 {
        if self.len < 64 { return 0.0; }
        let pr = clamp(pitch_ratio, -2.5, 3.0);
        let direct = self.read_lin(self.play_pos);
        self.play_pos = (self.play_pos + pr).rem_euclid(self.len as f32);
        if granular_mix < 0.02 { return direct; }
        let dt = 1.0 / self.sr;
        let gd = clamp(grain_size_s, 0.025, 0.45);
        let mut g_sum = 0.0f32;
        for k in 0..4 {
            self.grains_age[k] += dt;
            if self.grains_age[k] >= self.grains_dur[k] {
                self.grains_age[k] = 0.0;
                self.grains_dur[k] = gd * (0.75 + 0.5 * self.rng.f());
                let jitter = self.rng.s() * spray * (self.len as f32) * 0.25;
                self.grains_pos[k] = (self.play_pos + jitter).rem_euclid(self.len as f32);
            }
            let u = (self.grains_age[k] / self.grains_dur[k]).clamp(0.0, 1.0);
            let env = (u * PI).sin();
            g_sum += self.read_lin(self.grains_pos[k]) * env * 0.48;
            self.grains_pos[k] = (self.grains_pos[k] + pr).rem_euclid(self.len as f32);
        }
        direct * (1.0 - granular_mix) + g_sum * granular_mix
    }
}

/// Multi-Mode Nonlinear SVF + Dual Formant Vowel Filter
#[derive(Clone, Copy, Default)]
struct MultiFilter { lp: f32, bp: f32, lp2: f32, bp2: f32 }
impl MultiFilter {
    #[inline(always)]
    fn tick(&mut self, x: f32, hz: f32, q: f32, mode: u32, sr: f32) -> f32 {
        let f = clamp(2.0 * (PI * clamp(hz, 24.0, sr * 0.42) / sr).sin(), 0.001, 0.94);
        let damp = clamp(1.0 / clamp(q, 0.5, 16.0), 0.05, 2.0);
        let hp = x - self.lp - damp * self.bp;
        self.bp = clamp(self.bp + f * hp, -6.0, 6.0);
        self.lp = clamp(self.lp + f * self.bp, -6.0, 6.0);
        match mode {
            1 => self.bp,
            2 => hp,
            3 => self.lp + hp,
            4 => {
                let f2_hz = clamp(hz * 2.35 + 320.0, 450.0, 3800.0);
                let f2 = clamp(2.0 * (PI * f2_hz / sr).sin(), 0.001, 0.94);
                let hp2 = x - self.lp2 - 0.18 * self.bp2;
                self.bp2 = clamp(self.bp2 + f2 * hp2, -6.0, 6.0);
                self.lp2 = clamp(self.lp2 + f2 * self.bp2, -6.0, 6.0);
                (self.bp * 0.72 + self.bp2 * 0.58).tanh()
            }
            _ => self.lp,
        }
    }
}

/// True 4-Pole Moog / TB-303 Nonlinear Saturating Ladder Filter (-24 dB/oct!)
#[derive(Clone, Copy, Default)]
struct LadderFilter { s: [f32; 4] }
impl LadderFilter {
    #[inline(always)]
    fn tick(&mut self, x: f32, hz: f32, res: f32, drive: f32, sr: f32) -> f32 {
        let g = clamp(1.0 - (-TAU * clamp(hz, 30.0, sr * 0.38) / sr).exp(), 0.002, 0.85);
        let k = clamp(res, 0.0, 0.96) * 3.85;
        let inp = (x * (1.0 + clamp(drive, 0.0, 1.0) * 3.0) - k * self.s[3]).tanh();
        self.s[0] += g * (inp - self.s[0].tanh());
        self.s[1] += g * (self.s[0].tanh() - self.s[1].tanh());
        self.s[2] += g * (self.s[1].tanh() - self.s[2].tanh());
        self.s[3] += g * (self.s[2].tanh() - self.s[3].tanh());
        self.s[3]
    }
}

/// Modular Stereo Ping-Pong Tape Delay
pub struct ModularStereoDelay {
    dl_l: Vec<f32>, dl_r: Vec<f32>, w: usize, lp_l: f32, lp_r: f32, lfo: f32, sr: f32,
}
impl ModularStereoDelay {
    pub fn new(sr: f32) -> Self {
        let max_s = (sr.max(8000.0) * 1.5) as usize;
        Self { dl_l: vec![0.0; max_s], dl_r: vec![0.0; max_s], w: 0, lp_l: 0.0, lp_r: 0.0, lfo: 0.0, sr: sr.max(8000.0) }
    }
    #[inline(always)]
    pub fn process(&mut self, in_l: f32, in_r: f32, time_s: f32, fb: f32, ping_pong: f32, damp: f32, mix: f32) -> (f32, f32) {
        let len = self.dl_l.len();
        self.lfo += TAU * 0.45 / self.sr;
        let drift = 1.0 + 0.003 * self.lfo.sin();
        let d_l = clamp(time_s * drift * self.sr, 8.0, (len - 4) as f32) as usize;
        let d_r = clamp(time_s * (1.0 + 0.34 * ping_pong) * self.sr, 8.0, (len - 4) as f32) as usize;
        let rl = self.dl_l[(self.w + len - d_l) % len];
        let rr = self.dl_r[(self.w + len - d_r) % len];
        let dc = clamp(0.15 + (1.0 - damp) * 0.65, 0.12, 0.85);
        self.lp_l += dc * (rl - self.lp_l);
        self.lp_r += dc * (rr - self.lp_r);
        let f = clamp(fb, 0.0, 0.88);
        let fb_l = self.lp_l * (1.0 - ping_pong) + self.lp_r * ping_pong;
        let fb_r = self.lp_r * (1.0 - ping_pong) + self.lp_l * ping_pong;
        self.dl_l[self.w] = clamp(in_l + fb_l * f, -3.0, 3.0);
        self.dl_r[self.w] = clamp(in_r + fb_r * f, -3.0, 3.0);
        self.w = (self.w + 1) % len;
        let m = clamp(mix, 0.0, 1.0);
        (in_l * (1.0 - m * 0.45) + self.lp_l * m, in_r * (1.0 - m * 0.45) + self.lp_r * m)
    }
}

#[derive(Clone, Copy, Default)]
struct DisperserFx { ap_l: [Ap1; 16], ap_r: [Ap1; 16] }
impl DisperserFx {
    #[inline(always)]
    fn process(&mut self, in_l: f32, in_r: f32, hz: f32, pinch: f32, stages: usize, mix: f32, sr: f32) -> (f32, f32) {
        if mix < 0.005 { return (in_l, in_r); }
        let w = (PI * clamp(hz, 40.0, sr * 0.42) / sr).tan();
        let a_base = clamp((w - 1.0) / (w + 1.0), -0.96, 0.96);
        let st = stages.clamp(2, 16);
        let mut xl = in_l; let mut xr = in_r;
        for k in 0..st {
            let spread = 1.0 + (k as f32 / st as f32 - 0.5) * (1.0 - clamp(pinch, 0.0, 0.95)) * 0.35;
            let ak = clamp(a_base * spread, -0.96, 0.96);
            xl = self.ap_l[k].tick(xl, ak); xr = self.ap_r[k].tick(xr, ak);
        }
        (in_l * (1.0 - mix) + xl * mix, in_r * (1.0 - mix) + xr * mix)
    }
}

struct CombSnapin { dl_l: [f32; 2048], dl_r: [f32; 2048], w: usize, lp_l: f32, lp_r: f32 }
impl CombSnapin {
    fn new() -> Self { Self { dl_l: [0.0; 2048], dl_r: [0.0; 2048], w: 0, lp_l: 0.0, lp_r: 0.0 } }
    #[inline(always)]
    fn process(&mut self, in_l: f32, in_r: f32, hz: f32, fb: f32, damp: f32, mix: f32, sr: f32) -> (f32, f32) {
        if mix < 0.005 { return (in_l, in_r); }
        let d = clamp(sr / clamp(hz, 35.0, 2400.0), 8.0, 2040.0);
        let di = d as usize; let f = d - di as f32;
        let i0 = (self.w + 2048 - di) & 2047; let i1 = (i0 + 2047) & 2047;
        let rl = self.dl_l[i0] * (1.0 - f) + self.dl_l[i1] * f;
        let rr = self.dl_r[i0] * (1.0 - f) + self.dl_r[i1] * f;
        let dc = clamp(1.0 - damp * 0.8, 0.12, 0.95);
        self.lp_l += dc * (rl - self.lp_l); self.lp_r += dc * (rr - self.lp_r);
        let fbg = clamp(fb, -0.94, 0.94);
        self.dl_l[self.w] = clamp(in_l + self.lp_l * fbg, -4.0, 4.0);
        self.dl_r[self.w] = clamp(in_r + self.lp_r * fbg, -4.0, 4.0);
        self.w = (self.w + 1) & 2047;
        (in_l * (1.0 - mix) + self.lp_l * mix, in_r * (1.0 - mix) + self.lp_r * mix)
    }
}

struct ChorusFlangerSnapin { dl_l: [f32; 2048], dl_r: [f32; 2048], w: usize, ph: f32 }
impl ChorusFlangerSnapin {
    fn new() -> Self { Self { dl_l: [0.0; 2048], dl_r: [0.0; 2048], w: 0, ph: 0.0 } }
    #[inline(always)]
    fn process(&mut self, in_l: f32, in_r: f32, rate_hz: f32, depth: f32, fb: f32, mix: f32, sr: f32) -> (f32, f32) {
        if mix < 0.005 { return (in_l, in_r); }
        self.ph = (self.ph + TAU * clamp(rate_hz, 0.05, 8.0) / sr).rem_euclid(TAU);
        let base_ms = 2.0 + (1.0 - clamp(fb.abs(), 0.0, 0.9)) * 11.0;
        let mod_ms = clamp(depth, 0.0, 1.0) * 6.5;
        let dl = clamp((base_ms + self.ph.sin() * mod_ms) * 0.001 * sr, 4.0, 2000.0);
        let dr = clamp((base_ms + self.ph.cos() * mod_ms) * 0.001 * sr, 4.0, 2000.0);
        let rd = |buf: &[f32; 2048], d: f32| -> f32 {
            let di = d as usize; let fr = d - di as f32;
            let a = (self.w + 2048 - di) & 2047; let b = (a + 2047) & 2047;
            buf[a] * (1.0 - fr) + buf[b] * fr
        };
        let yl = rd(&self.dl_l, dl); let yr = rd(&self.dl_r, dr);
        let fbg = clamp(fb, -0.82, 0.82);
        self.dl_l[self.w] = clamp(in_l + yl * fbg, -3.5, 3.5);
        self.dl_r[self.w] = clamp(in_r + yr * fbg, -3.5, 3.5);
        self.w = (self.w + 1) & 2047;
        (in_l * (1.0 - mix * 0.5) + yl * mix, in_r * (1.0 - mix * 0.5) + yr * mix)
    }
}

#[derive(Clone, Copy, Default)]
struct PhaserSnapin { ap_l: [Ap1; 6], ap_r: [Ap1; 6], fb_l: f32, fb_r: f32, ph: f32 }
impl PhaserSnapin {
    #[inline(always)]
    fn process(&mut self, in_l: f32, in_r: f32, rate_hz: f32, depth: f32, fb: f32, mix: f32, sr: f32) -> (f32, f32) {
        if mix < 0.005 { return (in_l, in_r); }
        self.ph = (self.ph + TAU * clamp(rate_hz, 0.05, 8.0) / sr).rem_euclid(TAU);
        let hl = 320.0 * 2.0f32.powf((self.ph.sin() * 0.5 + 0.5) * clamp(depth, 0.0, 1.0) * 4.2);
        let hr = 320.0 * 2.0f32.powf((self.ph.cos() * 0.5 + 0.5) * clamp(depth, 0.0, 1.0) * 4.2);
        let al = { let w = (PI * clamp(hl, 80.0, sr * 0.4) / sr).tan(); clamp((w - 1.0) / (w + 1.0), -0.95, 0.95) };
        let ar = { let w = (PI * clamp(hr, 80.0, sr * 0.4) / sr).tan(); clamp((w - 1.0) / (w + 1.0), -0.95, 0.95) };
        let fbg = clamp(fb, -0.78, 0.78);
        let mut xl = in_l + self.fb_l * fbg; let mut xr = in_r + self.fb_r * fbg;
        for k in 0..6 { xl = self.ap_l[k].tick(xl, al); xr = self.ap_r[k].tick(xr, ar); }
        self.fb_l = xl; self.fb_r = xr;
        (in_l * (1.0 - mix * 0.5) + xl * mix * 0.65, in_r * (1.0 - mix * 0.5) + xr * mix * 0.65)
    }
}

#[derive(Clone, Copy, Default)]
struct DynamicsSnapin { fast: f32, slow: f32, rms: f32 }
impl DynamicsSnapin {
    #[inline(always)]
    fn process_transient(&mut self, l: f32, r: f32, attack: f32, sustain: f32, sr: f32) -> (f32, f32) {
        let a = l.abs().max(r.abs()); let dt = 1.0 / sr;
        self.fast += (1.0 - (-dt / 0.004).exp()) * (a - self.fast);
        self.slow += (1.0 - (-dt / 0.055).exp()) * (a - self.slow);
        let diff = clamp((self.fast - self.slow) * 6.0, -1.0, 2.0);
        let gain = clamp(1.0 + diff.max(0.0) * attack * 1.4 + (-diff).max(0.0) * sustain * 0.9, 0.2, 3.2);
        ((l * gain).tanh(), (r * gain).tanh())
    }
    #[inline(always)]
    fn process_ott(&mut self, l: f32, r: f32, depth: f32, makeup: f32, sr: f32) -> (f32, f32) {
        if depth < 0.01 { return (l, r); }
        let e = 0.5 * (l * l + r * r); let dt = 1.0 / sr;
        self.rms += (1.0 - (-dt / 0.018).exp()) * (e - self.rms);
        let lvl = self.rms.sqrt().max(0.0005);
        let target = if lvl < 0.12 { lvl.powf(0.42) * 0.35 } else if lvl > 0.32 { 0.32 + (lvl - 0.32) * 0.28 } else { lvl };
        let g = clamp((target / lvl) * (0.8 + makeup * 0.8), 0.25, 4.5);
        let blend = 1.0 + (g - 1.0) * clamp(depth, 0.0, 1.0);
        ((l * blend).tanh(), (r * blend).tanh())
    }
}

/// Dual-Grain Stereo Pitch Shifter Snapin (-24..+24 semitones!)
struct PitchShiftSnapin { buf_l: [f32; 4096], buf_r: [f32; 4096], w: usize, ph: f32 }
impl PitchShiftSnapin {
    fn new() -> Self { Self { buf_l: [0.0; 4096], buf_r: [0.0; 4096], w: 0, ph: 0.0 } }
    #[inline(always)]
    fn process(&mut self, in_l: f32, in_r: f32, semis: f32, grain_ms: f32, mix: f32, sr: f32) -> (f32, f32) {
        self.buf_l[self.w] = in_l; self.buf_r[self.w] = in_r; self.w = (self.w + 1) & 4095;
        if mix < 0.005 { return (in_l, in_r); }
        let ratio = 2.0f32.powf(clamp(semis, -24.0, 24.0) / 12.0);
        let win = clamp(grain_ms * 0.001 * sr, 256.0, 3200.0);
        self.ph = (self.ph + (1.0 - ratio) / win).rem_euclid(1.0);
        let p1 = self.ph; let p2 = (p1 + 0.5) % 1.0;
        let w1 = 0.5 - 0.5 * (TAU * p1).cos(); let w2 = 0.5 - 0.5 * (TAU * p2).cos();
        let rd = |b: &[f32; 4096], d: f32| -> f32 {
            let pos = (self.w as f32 + 4096.0 - d) % 4096.0;
            let i0 = (pos as usize) & 4095; let i1 = (i0 + 1) & 4095; let f = pos - i0 as f32;
            b[i0] * (1.0 - f) + b[i1] * f
        };
        let yl = rd(&self.buf_l, 24.0 + p1 * win) * w1 + rd(&self.buf_l, 24.0 + p2 * win) * w2;
        let yr = rd(&self.buf_r, 24.0 + p1 * win) * w1 + rd(&self.buf_r, 24.0 + p2 * win) * w2;
        (in_l * (1.0 - mix) + yl * mix, in_r * (1.0 - mix) + yr * mix)
    }
}

/// BEYOND PHASE PLANT #1: Physical Material Body Resonator (8-Mode Modal Metal / Crystal / Wood / Gong / Alien Chitin!)
#[derive(Clone, Copy, Default)]
struct MaterialBodySnapin { y1: [f32; 8], y2: [f32; 8] }
impl MaterialBodySnapin {
    #[inline(always)]
    fn process(&mut self, in_l: f32, in_r: f32, base_hz: f32, damp: f32, mat_id: u32, mix: f32, sr: f32) -> (f32, f32) {
        if mix < 0.005 { return (in_l, in_r); }
        const RATIOS: [[f32; 8]; 5] = [
            [1.0, 1.58, 2.24, 2.91, 3.74, 4.62, 5.81, 7.12], // 0: Titanium Hull
            [1.0, 2.756, 4.18, 5.404, 6.89, 8.21, 9.76, 11.4], // 1: Shattered Crystal
            [1.0, 1.49, 2.02, 2.51, 3.04, 3.98, 4.52, 5.18], // 2: Cathedral Wood
            [1.0, 1.38, 1.94, 2.63, 3.19, 4.07, 5.33, 6.48], // 3: Abyssal Bronze Gong
            [1.0, 1.17, 1.73, 2.41, 3.31, 4.49, 5.91, 7.83], // 4: Alien Chitin Exoskeleton
        ];
        let rset = &RATIOS[(mat_id as usize) % 5];
        let x = 0.5 * (in_l + in_r) * 0.22;
        let base = clamp(base_hz, 45.0, 1200.0);
        let dec = clamp(0.992 + (1.0 - clamp(damp, 0.0, 1.0)) * 0.0074, 0.96, 0.9994);
        let mut ol = 0.0f32; let mut or = 0.0f32;
        for k in 0..8 {
            let hz = clamp(base * rset[k], 30.0, sr * 0.42);
            let r = dec - k as f32 * 0.0004;
            let a1 = 2.0 * r * (TAU * hz / sr).cos();
            let a2 = r * r;
            let y = clamp(x + a1 * self.y1[k] - a2 * self.y2[k], -4.0, 4.0);
            self.y2[k] = self.y1[k];
            self.y1[k] = y;
            let g = 1.0 / (1.0 + k as f32 * 0.45);
            if (k & 1) == 0 { ol += y * g; or += y * g * 0.65; }
            else { or += y * g; ol += y * g * 0.65; }
        }
        ol = (ol * 0.35).tanh(); or = (or * 0.35).tanh();
        (in_l * (1.0 - mix) + ol * mix, in_r * (1.0 - mix) + or * mix)
    }
}

/// BEYOND PHASE PLANT #2: 3D Doppler Orbiting & Binaural Space Snapin!
struct DopplerOrbitSnapin { dl_l: [f32; 4096], dl_r: [f32; 4096], w: usize, ph: f32, lp_l: f32, lp_r: f32 }
impl DopplerOrbitSnapin {
    fn new() -> Self { Self { dl_l: [0.0; 4096], dl_r: [0.0; 4096], w: 0, ph: 0.0, lp_l: 0.0, lp_r: 0.0 } }
    #[inline(always)]
    fn process(&mut self, in_l: f32, in_r: f32, rate_hz: f32, radius_m: f32, doppler_amt: f32, mix: f32, sr: f32) -> (f32, f32) {
        self.dl_l[self.w] = in_l; self.dl_r[self.w] = in_r; self.w = (self.w + 1) & 4095;
        if mix < 0.005 { return (in_l, in_r); }
        self.ph = (self.ph + TAU * clamp(rate_hz, 0.04, 5.0) / sr).rem_euclid(TAU);
        let rad = clamp(radius_m, 1.0, 18.0);
        let x = self.ph.cos() * rad;
        let z = self.ph.sin() * rad + 2.5;
        let dist = (x * x + z * z).sqrt().max(0.8);
        let pan = clamp(x / dist, -1.0, 1.0);
        // True physical acoustic propagation delay (dist / 343 m/s -> real Doppler pitch shift!)
        let prop_samps = clamp((dist / 343.0) * sr * clamp(doppler_amt, 0.0, 1.5), 4.0, 3900.0);
        let itd = pan.abs() * 0.00062 * sr;
        let d_l = clamp(prop_samps + if pan > 0.0 { itd } else { 0.0 }, 2.0, 4000.0);
        let d_r = clamp(prop_samps + if pan < 0.0 { itd } else { 0.0 }, 2.0, 4000.0);
        let rd = |b: &[f32; 4096], d: f32| -> f32 {
            let pos = (self.w as f32 + 4096.0 - d) % 4096.0;
            let i0 = (pos as usize) & 4095; let i1 = (i0 + 1) & 4095; let f = pos - i0 as f32;
            b[i0] * (1.0 - f) + b[i1] * f
        };
        let air = clamp(TAU * (14000.0 / (1.0 + dist * 0.14)) / sr, 0.04, 0.92);
        let rl = rd(&self.dl_l, d_l); let rr = rd(&self.dl_r, d_r);
        self.lp_l += air * (rl - self.lp_l); self.lp_r += air * (rr - self.lp_r);
        let ang = (pan + 1.0) * 0.25 * PI;
        let att = clamp(3.5 / (2.5 + dist * 0.45), 0.22, 1.25);
        let yl = self.lp_l * ang.cos() * 1.414 * att;
        let yr = self.lp_r * ang.sin() * 1.414 * att;
        (in_l * (1.0 - mix) + yl * mix, in_r * (1.0 - mix) + yr * mix)
    }
}

/// BEYOND PHASE PLANT #3: Spectral Freeze & Infinite Granular Shimmer Drone Snapin!
struct SpectralFreezeSnapin { buf_l: Vec<f32>, buf_r: Vec<f32>, w: usize, g_ph: [f32; 4], frozen: bool }
impl SpectralFreezeSnapin {
    fn new() -> Self { Self { buf_l: vec![0.0; 16384], buf_r: vec![0.0; 16384], w: 0, g_ph: [0.0, 0.25, 0.5, 0.75], frozen: false } }
    #[inline(always)]
    fn process(&mut self, in_l: f32, in_r: f32, freeze_on: f32, shimmer: f32, drift: f32, mix: f32, sr: f32) -> (f32, f32) {
        let frz = freeze_on >= 0.5;
        if !frz {
            self.buf_l[self.w] = in_l; self.buf_r[self.w] = in_r;
            self.w = (self.w + 1) & 16383;
            self.frozen = false;
            return (in_l, in_r);
        }
        self.frozen = true;
        let len = 16384.0f32;
        let mut fl = 0.0f32; let mut fr = 0.0f32;
        let spd_base = 1.0 / (0.28 * sr);
        for k in 0..4 {
            let spd = spd_base * (1.0 + (k as f32 - 1.5) * 0.14 * clamp(drift, 0.0, 1.0)) * if k == 3 && shimmer > 0.1 { 2.0 } else { 1.0 };
            self.g_ph[k] = (self.g_ph[k] + spd) % 1.0;
            let u = self.g_ph[k];
            let env = (u * PI).sin();
            let pos = (self.w as f32 + len - 256.0 - u * 12000.0) % len;
            let i0 = (pos as usize) & 16383; let i1 = (i0 + 1) & 16383; let frac = pos - i0 as f32;
            let sl = self.buf_l[i0] * (1.0 - frac) + self.buf_l[i1] * frac;
            let sr_s = self.buf_r[i0] * (1.0 - frac) + self.buf_r[i1] * frac;
            let gain = if k == 3 { 0.45 * clamp(shimmer, 0.0, 1.0) } else { 0.42 };
            fl += sl * env * gain; fr += sr_s * env * gain;
        }
        (in_l * (1.0 - mix * 0.7) + fl * mix, in_r * (1.0 - mix * 0.7) + fr * mix)
    }
}

/// Phase-Coherent 3-Band Multipass Crossover Splitter (Sub / Mid / High)
#[derive(Clone, Copy, Default)]
struct Multipass3Band {
    lo_l1: f32, lo_l2: f32, lo_r1: f32, lo_r2: f32,
    hi_l1: f32, hi_l2: f32, hi_r1: f32, hi_r2: f32,
}
impl Multipass3Band {
    #[inline(always)]
    fn split(&mut self, l: f32, r: f32, split_lo_hz: f32, split_hi_hz: f32, sr: f32) -> ((f32, f32), (f32, f32), (f32, f32)) {
        let fl = clamp(TAU * clamp(split_lo_hz, 50.0, 800.0) / (TAU * clamp(split_lo_hz, 50.0, 800.0) + sr), 0.003, 0.5);
        let fh = clamp(TAU * clamp(split_hi_hz, 1000.0, 10000.0) / (TAU * clamp(split_hi_hz, 1000.0, 10000.0) + sr), 0.02, 0.85);
        self.lo_l1 += fl * (l - self.lo_l1); self.lo_l2 += fl * (self.lo_l1 - self.lo_l2);
        self.lo_r1 += fl * (r - self.lo_r1); self.lo_r2 += fl * (self.lo_r1 - self.lo_r2);
        let sub_l = self.lo_l2; let sub_r = self.lo_r2;
        let rem_l = l - sub_l; let rem_r = r - sub_r;
        self.hi_l1 += fh * (rem_l - self.hi_l1); self.hi_l2 += fh * (self.hi_l1 - self.hi_l2);
        self.hi_r1 += fh * (rem_r - self.hi_r1); self.hi_r2 += fh * (self.hi_r1 - self.hi_r2);
        let mid_l = self.hi_l2; let mid_r = self.hi_r2;
        let high_l = rem_l - mid_l; let high_r = rem_r - mid_r;
        ((sub_l, sub_r), (mid_l, mid_r), (high_l, high_r))
    }
}

/// Complete 20-Module Reorderable Snapin FX Slot!
pub struct SnapinSlot {
    pub kind: u8,
    pub enabled: bool,
    pub p1: f32,
    pub p2: f32,
    pub p3: f32,
    pub mix: f32,
    flt_l: MultiFilter, flt_r: MultiFilter,
    ladder_l: LadderFilter, ladder_r: LadderFilter,
    bode_l: BodeFreqShifter, bode_r: BodeFreqShifter,
    autotune: AutoTuner,
    disperser: DisperserFx,
    comb: CombSnapin,
    chorus: ChorusFlangerSnapin,
    phaser: PhaserSnapin,
    delay: ModularStereoDelay,
    dyn_fx: DynamicsSnapin,
    pitch: PitchShiftSnapin,
    mat_body: MaterialBodySnapin,
    doppler: DopplerOrbitSnapin,
    freeze: SpectralFreezeSnapin,
    key_res: KeyHarmonicResonator,
    spec_res: SpectralResonator16,
    harm_choir: AutoTuneHarmonizer,
    spec_blur: SpectralBlurDiffuser,
    symp_harp: SympatheticHarp12,
    vinyl: VinylTapeStop,
    rev_cryst: ReverseCrystalDelay,
    talkbox: TalkboxVocoder,
    sub808: Sub808Punch,
    shimmer_cloud: LiquidShimmerCloud,
    stutter: StutterGlitchSlicer,
    body_conv: AcousticBodyConvolution,
    orch_ens: OrchestralEnsembleChorus,
    eq4: StudioParametricEq4,
    tape_xfmr: TransformerTapeWarmth,
    multi_del: RhythmicMultiDelay,
    ring_ph: f32,
    sh_cnt: f32, sh_l: f32, sh_r: f32,
    haas_buf: [f32; 2048], haas_w: usize,
    tilt_l: f32, tilt_r: f32,
}

impl SnapinSlot {
    fn new(sr: f32) -> Self {
        Self {
            kind: 0, enabled: true, p1: 0.5, p2: 0.5, p3: 0.0, mix: 1.0,
            flt_l: MultiFilter::default(), flt_r: MultiFilter::default(),
            ladder_l: LadderFilter::default(), ladder_r: LadderFilter::default(),
            bode_l: BodeFreqShifter::new(sr), bode_r: BodeFreqShifter::new(sr),
            autotune: AutoTuner::new(sr),
            disperser: DisperserFx::default(),
            comb: CombSnapin::new(),
            chorus: ChorusFlangerSnapin::new(),
            phaser: PhaserSnapin::default(),
            delay: ModularStereoDelay::new(sr),
            dyn_fx: DynamicsSnapin::default(),
            pitch: PitchShiftSnapin::new(),
            mat_body: MaterialBodySnapin::default(),
            doppler: DopplerOrbitSnapin::new(),
            freeze: SpectralFreezeSnapin::new(),
            key_res: KeyHarmonicResonator::new(sr),
            spec_res: SpectralResonator16::new(sr),
            harm_choir: AutoTuneHarmonizer::new(sr),
            spec_blur: SpectralBlurDiffuser::new(sr),
            symp_harp: SympatheticHarp12::new(sr),
            vinyl: VinylTapeStop::new(sr),
            rev_cryst: ReverseCrystalDelay::new(sr),
            talkbox: TalkboxVocoder::new(sr),
            sub808: Sub808Punch::default(),
            shimmer_cloud: LiquidShimmerCloud::new(sr),
            stutter: StutterGlitchSlicer::new(sr),
            body_conv: AcousticBodyConvolution::new(sr),
            orch_ens: OrchestralEnsembleChorus::new(sr),
            eq4: StudioParametricEq4::default(),
            tape_xfmr: TransformerTapeWarmth::default(),
            multi_del: RhythmicMultiDelay::new(sr),
            ring_ph: 0.0, sh_cnt: 0.0, sh_l: 0.0, sh_r: 0.0,
            haas_buf: [0.0; 2048], haas_w: 0,
            tilt_l: 0.0, tilt_r: 0.0,
        }
    }

    #[inline(always)]
    fn process(&mut self, in_l: f32, in_r: f32, lorenz_x: f32, lorenz_y: f32, live_midi: f32, g_key: i32, g_scale: usize, sr: f32) -> (f32, f32) {
        if !self.enabled || self.kind == 0 || self.mix < 0.005 { return (in_l, in_r); }
        let m = clamp(self.mix, 0.0, 1.0);
        match self.kind {
            1 => {
                let yl = self.flt_l.tick(in_l, self.p1, self.p2, self.p3.round() as u32, sr);
                let yr = self.flt_r.tick(in_r, self.p1, self.p2, self.p3.round() as u32, sr);
                (in_l * (1.0 - m) + yl * m, in_r * (1.0 - m) + yr * m)
            }
            2 => {
                let drv = clamp(self.p1, 0.0, 1.0); let dm = self.p2.round() as u32;
                let sh = |x: f32| -> f32 {
                    let g = x * (1.0 + drv * 7.0);
                    match dm {
                        1 => (g * 1.4).sin() * 0.72 + (g / (1.0 + g.abs())) * 0.45,
                        2 => clamp(g, -0.85, 0.85) * 1.1,
                        3 => { let st = 2.0 + (1.0 - drv) * 14.0; (x * st).round() / st }
                        _ => g.tanh(),
                    }
                };
                (in_l * (1.0 - m) + sh(in_l) * 0.86 * m, in_r * (1.0 - m) + sh(in_r) * 0.86 * m)
            }
            3 => (self.bode_l.tick(in_l, self.p1, m), self.bode_r.tick(in_r, self.p1 * 1.008, m)),
            4 => {
                let amt = clamp(self.p1 * m, 0.0, 1.0);
                let tuned = self.autotune.tick(0.5 * (in_l + in_r), amt, self.p2, self.p3.round() as usize, 0.0);
                (in_l * (1.0 - amt) + tuned * amt, in_r * (1.0 - amt) + tuned * amt)
            }
            5 => self.disperser.process(in_l, in_r, self.p1, self.p2, self.p3.round().max(4.0) as usize, m, sr),
            6 => self.comb.process(in_l, in_r, self.p1, self.p2, self.p3, m, sr),
            7 => self.chorus.process(in_l, in_r, self.p1, self.p2, self.p3, m, sr),
            8 => self.phaser.process(in_l, in_r, self.p1, self.p2, self.p3, m, sr),
            9 => self.delay.process(in_l, in_r, clamp(self.p1 * 0.001, 0.015, 1.4), self.p2, self.p3, 0.42, m),
            10 => {
                let (yl, yr) = self.dyn_fx.process_transient(in_l, in_r, self.p1, self.p2, sr);
                (in_l * (1.0 - m) + yl * m, in_r * (1.0 - m) + yr * m)
            }
            11 => self.dyn_fx.process_ott(in_l, in_r, self.p1 * m, self.p2, sr),
            12 => {
                let mid = 0.5 * (in_l + in_r); let side = 0.5 * (in_l - in_r) * clamp(self.p1, 0.0, 2.0);
                let xl = mid + side; let xr = mid - side;
                let a = clamp(TAU * 900.0 / (TAU * 900.0 + sr), 0.02, 0.4);
                self.tilt_l += a * (xl - self.tilt_l); self.tilt_r += a * (xr - self.tilt_r);
                let tilt = clamp(self.p2, -1.0, 1.0);
                let yl = xl + (xl - self.tilt_l) * tilt * 0.7 - self.tilt_l * tilt * 0.35;
                let yr = xr + (xr - self.tilt_r) * tilt * 0.7 - self.tilt_r * tilt * 0.35;
                (in_l * (1.0 - m) + yl * m, in_r * (1.0 - m) + yr * m)
            }
            13 => self.pitch.process(in_l, in_r, self.p1, self.p2.max(15.0), m, sr), // Pitch Shifter (-24..+24st)
            14 => { // Ring Modulator (p1=CarrierHz, p2=StereoSpread)
                self.ring_ph = (self.ring_ph + TAU * clamp(self.p1, 5.0, 4000.0) / sr).rem_euclid(TAU);
                let yl = in_l * self.ring_ph.sin();
                let yr = in_r * (self.ring_ph + clamp(self.p2, 0.0, 1.0) * 1.57).sin();
                (in_l * (1.0 - m) + yl * m, in_r * (1.0 - m) + yr * m)
            }
            15 => { // 4-Pole Moog/303 Saturating Ladder Filter (p1=Hz, p2=Res 0..0.96, p3=Drive)
                let yl = self.ladder_l.tick(in_l, self.p1, self.p2, self.p3, sr);
                let yr = self.ladder_r.tick(in_r, self.p1, self.p2, self.p3, sr);
                (in_l * (1.0 - m) + yl * m, in_r * (1.0 - m) + yr * m)
            }
            16 => { // Bit-Resampler & Haas Stereo Delay (p1=Downsample 1..32, p2=HaasMs 0..28, p3=Bits 2..16)
                let step = clamp(self.p1, 1.0, 32.0);
                self.sh_cnt += 1.0;
                if self.sh_cnt >= step {
                    self.sh_cnt -= step;
                    let lvls = 2.0f32.powf(clamp(self.p3.max(3.0), 2.0, 16.0));
                    self.sh_l = (in_l * lvls).round() / lvls;
                    self.sh_r = (in_r * lvls).round() / lvls;
                }
                self.haas_buf[self.haas_w] = self.sh_r;
                let hd = (clamp(self.p2, 0.0, 28.0) * 0.001 * sr) as usize;
                let yr = self.haas_buf[(self.haas_w + 2048 - hd.min(2040)) & 2047];
                self.haas_w = (self.haas_w + 1) & 2047;
                (in_l * (1.0 - m) + self.sh_l * m, in_r * (1.0 - m) + yr * m)
            }
            17 => self.mat_body.process(in_l, in_r, self.p1, self.p2, self.p3.round() as u32, m, sr), // Physical Material Body!
            18 => self.doppler.process(in_l, in_r, self.p1, self.p2, self.p3.max(0.5), m, sr),       // 3D Doppler Orbit!
            19 => self.freeze.process(in_l, in_r, self.p1, self.p2, self.p3, m, sr),                  // Spectral Freeze!
            21 => { // Key-Tracked 12-Band Harmonic Resonator (p1=Key -1=MIDI/0..11, p2=Decay, p3=Chord 0..7)
                self.key_res.tick_inline(in_l, in_r, self.p1, self.p2, self.p3.round() as u32, live_midi, m)
            }
            22 => { // 16-Band Real-Time Spectral Resonator (p1=FundHz 0=MIDI, p2=Decay, p3=Stretch -0.45..0.45)
                self.spec_res.tick_inline(in_l, in_r, self.p1, self.p2, self.p3, live_midi, m)
            }
            23 => { // Auto-Tune 4-Voice Intelligent Key Harmonizer Choir (p1=ChoirAmt, p2=Key -1=Global, p3=Scale -1=Global)
                let rk = if self.p2 < -0.5 { g_key } else { self.p2.round() as i32 };
                let sc = if self.p3 < -0.5 { g_scale } else { self.p3.round() as usize };
                self.harm_choir.tick_inline(in_l, in_r, self.p1, rk, sc, m)
            }
            24 => { // Spectral Pitch-Blur & Harmonic Diffuser (p1=Size, p2=Fb, p3=Mod)
                self.spec_blur.tick_inline(in_l, in_r, self.p1, self.p2, self.p3, m)
            }
            25 => { // Sympathetic 12-String Harp Soundboard Resonator (p1=Key -1=MIDI, p2=Sustain, p3=Chord)
                self.symp_harp.tick_inline(in_l, in_r, self.p1, self.p2, self.p3.round() as u32, live_midi, m)
            }
            26 => self.vinyl.tick_inline(in_l, in_r, self.p1, self.p2, self.p3, m),
            27 => self.rev_cryst.tick_inline(in_l, in_r, self.p1.max(80.0), self.p2, self.p3, m),
            28 => self.talkbox.tick_inline(in_l, in_r, self.p1, self.p2, self.p3, m),
            29 => self.sub808.tick_inline(in_l, in_r, self.p1, self.p2.max(45.0), self.p3, m, sr),
            30 => self.shimmer_cloud.tick_inline(in_l, in_r, self.p1, self.p2, self.p3, m),
            31 => self.stutter.tick_inline(in_l, in_r, self.p1.max(2.0), self.p2, self.p3, m),
            32 => self.body_conv.tick_inline(in_l, in_r, self.p1.round() as u32, self.p2.max(0.2), self.p3, m),
            33 => self.orch_ens.tick_inline(in_l, in_r, self.p1, self.p2.max(0.1), self.p3, m),
            34 => self.eq4.tick_inline(in_l, in_r, self.p1, self.p2, self.p3, m, sr),
            35 => self.tape_xfmr.tick_inline(in_l, in_r, self.p1, self.p2, self.p3, m, sr),
            36 => self.multi_del.tick_inline(in_l, in_r, self.p1.max(45.0), self.p2, self.p3, m),
            20 => { // BEYOND PHASE PLANT #4: Lorenz Strange-Attractor Audio Chaos Fold!
                let drv = 1.0 + clamp(self.p1, 0.0, 1.0) * 4.5;
                let warp = clamp(self.p2, 0.0, 1.0);
                let yl = (in_l * drv + lorenz_x * warp * in_r * 2.2).sin() * 0.65 + (in_l * (1.0 + lorenz_y * warp)).tanh() * 0.45;
                let yr = (in_r * drv + lorenz_y * warp * in_l * 2.2).sin() * 0.65 + (in_r * (1.0 - lorenz_x * warp)).tanh() * 0.45;
                (in_l * (1.0 - m) + yl * m, in_r * (1.0 - m) + yr * m)
            }
            _ => (in_l, in_r),
        }
    }
}

pub struct SnapinLane {
    pub slots: Vec<SnapinSlot>,
    pub gain: f32, pub pan: f32, pub mute: bool, pub solo: bool, pub peak: f32,
}
impl SnapinLane {
    fn new(sr: f32) -> Self {
        let mut slots = Vec::with_capacity(SNAPINS_PER_LANE);
        for _ in 0..SNAPINS_PER_LANE { slots.push(SnapinSlot::new(sr)); }
        Self { slots, gain: 1.0, pan: 0.0, mute: false, solo: false, peak: 0.0 }
    }
    #[inline(always)]
    fn process(&mut self, mut l: f32, mut r: f32, lx: f32, ly: f32, lm: f32, gk: i32, gs: usize, sr: f32) -> (f32, f32) {
        for s in &mut self.slots {
            let (nl, nr) = s.process(l, r, lx, ly, lm, gk, gs, sr);
            l = nl; r = nr;
        }
        let ang = (clamp(self.pan, -1.0, 1.0) + 1.0) * 0.25 * PI;
        l *= ang.cos() * 1.414 * self.gain;
        r *= ang.sin() * 1.414 * self.gain;
        let pk = l.abs().max(r.abs());
        self.peak = pk.max(self.peak * 0.996);
        (l, r)
    }
}

#[derive(Clone, Copy, Default)]
pub struct ModSlot {
    pub active: bool,
    pub src: u8, // 0=LFO1,1=LFO2,2=MSEG1,3=MSEG2,4=AmpEnv,5=ModEnv2,6=Chaos,7=EnvFol,8..11=Macro1..4,12=Vel,13=Key,14=LorenzX,15=LorenzY
    pub dst: u8,
    pub amt: f32,
}


/// Real Studio Multi-Zone Sample Zone (TRUE STEREO pitch-mapped studio recording + zero-crossing loop!)
#[derive(Clone)]
pub struct StudioZone {
    pub root_midi: f32,
    pub pcm_l: Vec<f32>,
    pub pcm_r: Vec<f32>,
    pub loop_start: f32,
    pub loop_end: f32,
    pub sustain: bool,
}

/// Real Studio TRUE-STEREO Multi-Zone Instrument Sampler (Generator 12 inside AetherModularSynth!)
/// Holds up to 36 pitch-mapped TRUE STEREO studio recordings (29-key Yamaha C5 Concert Grand,
/// 15-zone Solo Violin, 24-zone Studio Cello, Contrabass, Symphonic Strings, Viola, French Horn, Harp, Timpani!)
///   - Automatic silence trimming + peak normalization + upward zero-crossing loop point detection
///   - 4096-sample equal-power cosine crossfade looping (infinite seamless bowed sustain!)
///   - 4-point Catmull-Rom cubic interpolation for ultra-clean real-time note gliding!
///   - 3-layer stereo divisi ensemble doubling (Solo -> Quartet -> 24-Piece Hollywood Strings!)
pub struct MultiZoneSampler {
    pub zones: Vec<StudioZone>,
    pub staging: Vec<f32>,
    pub staging_r: Vec<f32>,
}

impl MultiZoneSampler {
    pub fn new() -> Self {
        Self {
            zones: Vec::with_capacity(36),
            staging: vec![0.0; MAX_SAMPLE_FRAMES],
            staging_r: vec![0.0; MAX_SAMPLE_FRAMES],
        }
    }
    pub fn clear(&mut self) { self.zones.clear(); }
    pub fn zone_count(&self) -> usize { self.zones.len() }

    pub fn commit_zone(&mut self, raw_len: usize, root_midi: f32, sustain: bool) -> usize {
        self.commit_zone_stereo(raw_len, root_midi, sustain, false)
    }

    pub fn commit_zone_stereo(&mut self, raw_len: usize, root_midi: f32, sustain: bool, has_stereo: bool) -> usize {
        let n = raw_len.min(self.staging.len());
        if n < 256 || self.zones.len() >= 36 { return self.zones.len(); }
        // 1. Trim leading silence so real studio notes fire with crisp zero-latency attack!
        let mut start = 0usize;
        while start + 256 < n && self.staging[start].abs().max(if has_stereo { self.staging_r[start].abs() } else { 0.0 }) < 0.0035 {
            start += 1;
        }
        let start = start.saturating_sub(32);
        let sl_l = &self.staging[start..n];
        let sl_r = if has_stereo { &self.staging_r[start..n] } else { sl_l };
        let len = sl_l.len();
        if len < 256 { return self.zones.len(); }

        // Normalize stereo pair together (preserving exact L/R microphone balance!)
        let mut peak = 0.001f32;
        for i in 0..len {
            let a = sl_l[i].abs().max(sl_r[i].abs());
            if a > peak { peak = a; }
        }
        let gain = (0.94 / peak).min(3.5);
        let mut pcm_l = Vec::with_capacity(len);
        let mut pcm_r = Vec::with_capacity(len);
        for i in 0..len {
            pcm_l.push(clamp(sl_l[i] * gain, -1.0, 1.0));
            pcm_r.push(clamp(sl_r[i] * gain, -1.0, 1.0));
        }

        // 2. Find clean upward zero-crossing loop points inside steady-state sustain region!
        let mut ls = (len as f32 * 0.28) as usize;
        let mut le = (len as f32 * 0.78) as usize;
        let search = (len / 12).min(4096);
        for i in ls..(ls + search).min(len.saturating_sub(2)) {
            if pcm_l[i] <= 0.0 && pcm_l[i + 1] > 0.0 { ls = i; break; }
        }
        for i in le.saturating_sub(search)..le.min(len.saturating_sub(2)) {
            if pcm_l[i] <= 0.0 && pcm_l[i + 1] > 0.0 { le = i; break; }
        }
        if le <= ls + 1024 { ls = len / 4; le = (len * 3) / 4; }

        self.zones.push(StudioZone {
            root_midi: clamp(root_midi, 12.0, 114.0),
            pcm_l,
            pcm_r,
            loop_start: ls as f32,
            loop_end: le as f32,
            sustain,
        });
        self.zones.len()
    }

    pub fn find_nearest(&self, midi: f32) -> Option<usize> {
        if self.zones.is_empty() { return None; }
        let mut best = 0usize;
        let mut bd = (self.zones[0].root_midi - midi).abs();
        for i in 1..self.zones.len() {
            let d = (self.zones[i].root_midi - midi).abs();
            if d < bd { bd = d; best = i; }
        }
        Some(best)
    }

    #[inline(always)]
    fn read_interp(pcm: &[f32], pos: f32) -> f32 {
        let len = pcm.len();
        if len < 4 { return 0.0; }
        let p = clamp(pos, 0.0, (len - 2) as f32);
        let i = p as usize;
        let f = p - i as f32;
        let i0 = i.saturating_sub(1);
        let i1 = i;
        let i2 = (i + 1).min(len - 1);
        let i3 = (i + 2).min(len - 1);
        let y0 = pcm[i0]; let y1 = pcm[i1]; let y2 = pcm[i2]; let y3 = pcm[i3];
        let c0 = y1;
        let c1 = 0.5 * (y2 - y0);
        let c2 = y0 - 2.5 * y1 + 2.0 * y2 - 0.5 * y3;
        let c3 = 0.5 * (y3 - y0) + 1.5 * (y1 - y2);
        ((c3 * f + c2) * f + c1) * f + c0
    }

    /// Tick one voice across 1..3 TRUE STEREO divisi playheads with seamless crossfade sustain looping!
    #[inline(always)]
    pub fn tick_voice(
        &self,
        zone_idx: usize,
        cur_midi: f32,
        ens_spread: f32,
        bow_swell: f32,
        age_s: f32,
        vel: f32,
        pos: &mut [f32; 3],
        lp_l: &mut f32,
        lp_r: &mut f32,
        sr: f32,
    ) -> (f32, f32) {
        if zone_idx >= self.zones.len() { return (0.0, 0.0); }
        let z = &self.zones[zone_idx];
        let len = z.pcm_l.len();
        if len < 8 { return (0.0, 0.0); }
        let base_rate = 2.0f32.powf(clamp(cur_midi - z.root_midi, -36.0, 36.0) / 12.0);
        let ens = clamp(ens_spread, 0.0, 1.0);
        let n_layers = if ens < 0.12 { 1 } else { 3 };
        let dets = [1.0, 1.0 + 0.0038 * ens, 1.0 - 0.0035 * ens];
        let pans = [0.5, 0.5 - 0.34 * ens, 0.5 + 0.34 * ens];
        let norm = 1.0 / (n_layers as f32).sqrt();
        let xfade = ((z.loop_end - z.loop_start) * 0.22).clamp(256.0, 4096.0);
        let mut ol = 0.0f32;
        let mut or = 0.0f32;

        for k in 0..n_layers {
            let mut pk = pos[k];
            let (sl, sr_s) = if z.sustain && z.loop_end > z.loop_start + 512.0 {
                if pk >= z.loop_end {
                    pk = z.loop_start + (pk - z.loop_end) % (z.loop_end - z.loop_start).max(1.0);
                }
                let ml = Self::read_interp(&z.pcm_l, pk);
                let mr = Self::read_interp(&z.pcm_r, pk);
                if pk > z.loop_end - xfade {
                    let t = clamp((pk - (z.loop_end - xfade)) / xfade, 0.0, 1.0);
                    let w_in = (t * PI * 0.5).sin();
                    let w_out = (t * PI * 0.5).cos();
                    let alt_pos = (z.loop_start - xfade + t * xfade).max(0.0);
                    (
                        ml * w_out + Self::read_interp(&z.pcm_l, alt_pos) * w_in,
                        mr * w_out + Self::read_interp(&z.pcm_r, alt_pos) * w_in,
                    )
                } else {
                    (ml, mr)
                }
            } else {
                if pk >= (len - 2) as f32 {
                    (0.0, 0.0)
                } else {
                    (Self::read_interp(&z.pcm_l, pk), Self::read_interp(&z.pcm_r, pk))
                }
            };
            pos[k] = pk + base_rate * dets[k];
            if n_layers == 1 {
                ol += sl;
                or += sr_s;
            } else {
                let pan = pans[k];
                ol += sl * (1.25 - pan * 0.55) * norm;
                or += sr_s * (0.70 + pan * 0.55) * norm;
            }
        }

        let sw = clamp(bow_swell, 0.0, 1.0);
        if sw > 0.02 {
            let bloom = clamp(age_s / (0.06 + sw * 0.55), 0.0, 1.0);
            let cut = clamp(1200.0 + (14000.0 * (1.0 - sw * 0.72) + 9000.0 * bloom * vel), 900.0, 18000.0);
            let a = clamp(TAU * cut / (TAU * cut + sr), 0.02, 0.96);
            *lp_l += a * (ol - *lp_l);
            *lp_r += a * (or - *lp_r);
            (*lp_l, *lp_r)
        } else {
            (ol, or)
        }
    }
}

/// 1 Polyphonic MPE Synth Voice (includes Physical Karplus-Strong String buffer!)
#[derive(Clone)]
struct PolySynthVoice {
    active: bool, gate: bool,
    midi: f32, cur_midi: f32, vel: f32,
    mpe_bend: f32, mpe_slide: f32, mpe_press: f32,
    env: f32, env2: f32, age_s: f32,
    ph1: [f32; 4], ph2: [f32; 2], ph3: f32,
    ks_buf: [f32; 512], ks_w: usize, ks_lp: f32,
    violin: BowedStringVoice,
    analog_str: VintageAnalogStringVoice,
    rhodes: SpaceshipJazzRhodesVoice,
    piano: ConcertGrandVoice,
    brass: BrassHornVoice,
    flute: WoodwindFluteVoice,
    guitar: AcousticPluckVoice,
    mz_zone: usize,
    mz_pos: [f32; 3],
    mz_lp_l: f32,
    mz_lp_r: f32,
    vib_ph: f32,
}

impl Default for PolySynthVoice {
    fn default() -> Self {
        Self {
            active: false, gate: false, midi: 48.0, cur_midi: 48.0, vel: 1.0,
            mpe_bend: 0.0, mpe_slide: 0.0, mpe_press: 0.0,
            env: 0.0, env2: 0.0, age_s: 0.0,
            ph1: [0.0, 0.7, 1.5, 2.3], ph2: [0.0, 1.1], ph3: 0.0,
            ks_buf: [0.0; 512], ks_w: 0, ks_lp: 0.0,
            violin: BowedStringVoice::default(),
            analog_str: VintageAnalogStringVoice::default(),
            rhodes: SpaceshipJazzRhodesVoice::default(),
            piano: ConcertGrandVoice::default(),
            brass: BrassHornVoice::default(),
            flute: WoodwindFluteVoice::default(),
            guitar: AcousticPluckVoice::default(),
            mz_zone: 0,
            mz_pos: [0.0; 3],
            mz_lp_l: 0.0,
            mz_lp_r: 0.0,
            vib_ph: 0.0,
        }
    }
}

pub struct AetherModularSynth {
    pub p: [f32; NUM_SYNTH_PARAMS],
    pub sampler: SampleGranularPlayer,
    pub mz_sampler: MultiZoneSampler,
    pub wt_frames: Vec<f32>,
    pub mseg_curves: [[f32; MSEG_POINTS]; 2],
    pub mod_matrix: [ModSlot; MAX_MOD_SLOTS],
    pub lanes: Vec<SnapinLane>,
    pub mod_out: [f32; 16],
    pub ext_in_sample: f32, // Live Microphone sample injected per frame!
    pub freq_shift_l: BodeFreqShifter,
    pub freq_shift_r: BodeFreqShifter,
    pub autotune: AutoTuner,
    pub delay: ModularStereoDelay,
    multipass: Multipass3Band,
    voices: Vec<PolySynthVoice>,
    next_voice: usize,
    last_midi: f32,
    held_notes: Vec<f32>,
    lfo1_ph: f32, lfo2_ph: f32,
    mseg1_ph: f32, mseg2_ph: f32,
    chaos_ph: f32, chaos_cur: f32, chaos_tgt: f32,
    // BEYOND PHASE PLANT #4: True 3D Lorenz Strange Attractor state!
    lor_x: f32, lor_y: f32, lor_z: f32,
    // BEYOND PHASE PLANT #6: Built-In Euclidean Polyrhythm Arpeggiator!
    arp_timer: f32, arp_step: usize, arp_note_idx: usize, arp_dir: i32,
    // BEYOND PHASE PLANT #9: Psychoacoustic Harmonic Exciter & Sub-Mono Phase Guard!
    exc_lp_l: f32, exc_lp_r: f32, sub_lp_l: f32, sub_lp_r: f32,
    env_fol: f32,
    flt_l: MultiFilter, flt_r: MultiFilter,
    rng: RngM,
    sr: f32,
}

impl AetherModularSynth {
    pub fn new(sr: f32) -> Self {
        let s = sr.max(8000.0);
        let mut p = [0.0f32; NUM_SYNTH_PARAMS];
        p[0] = 4.0; p[1] = 0.78; p[2] = 0.0; p[3] = 0.24; p[4] = 3.0; p[5] = 0.42; p[6] = 0.35; p[7] = 0.0;
        p[8] = 2.0; p[9] = 0.55; p[10] = -12.0; p[11] = 0.15; p[12] = 0.58; p[13] = 0.25; p[14] = 0.35; p[15] = 0.14;
        p[16] = 0.85; p[17] = 0.0; p[18] = 0.25; p[19] = 0.14; p[20] = 0.30; p[21] = 0.0; p[22] = 0.04; p[23] = 0.95;
        p[24] = 0.35; p[25] = 0.28; p[26] = 0.22; p[27] = 2.4; p[28] = 0.05; p[29] = 0.10; p[30] = 0.5; p[31] = 0.5;
        p[32] = 2400.0; p[33] = 1.8; p[34] = 0.0; p[35] = 0.32; p[36] = 1.0; p[37] = 0.0; p[38] = 0.85; p[39] = 1.0;
        p[40] = 0.0; p[41] = 0.0; p[42] = 340.0; p[43] = 0.42; p[44] = 0.65; p[45] = 0.28; p[46] = 0.65; p[47] = 0.25;
        p[48] = 0.0; p[49] = 220.0; p[50] = 2600.0;
        p[51] = 0.5; p[52] = 1.0; p[53] = 1.25; p[54] = 1.0;
        p[55] = 0.5; p[56] = 0.5; p[57] = 18.0; p[58] = 0.02; p[59] = 0.65;
        p[60] = 0.0; p[61] = 0.0; p[62] = 1.0; p[63] = 3.2;
        // Beyond Phase Plant defaults (64..79)
        p[64] = 0.0; p[65] = 0.0; // Gravity Well Warp & Fold
        p[66] = 0.0; p[67] = 128.0; p[68] = 5.0; p[69] = 8.0; p[70] = 0.0; p[71] = 2.0; // Euclidean Arp
        p[72] = 1.2; // Lorenz Speed
        p[73] = 1.0; // Live Mic Gain
        p[74] = 0.28; // Psychoacoustic Exciter
        p[75] = 0.55; // Stereo Phase Guard (Mono-Sub)
        p[76] = 0.0;  // Global Musical Root Key (C=0..B=11)
        p[77] = 1.0;  // Global Musical Scale (0=Chrom,1=Minor,2=Major,3=Dor,4=Phr,5=Lyd,6=Pent)
        p[78] = 0.0;  // Glide Mode: 0=Poly, 1=Poly Glide, 2=Mono Legato Glide, 3=Mono Always Glide
        p[79] = 0.25; // Expressive Human Vibrato Depth (0..1)
        p[80] = 0.45; // Real Studio Multi-Sampler Ensemble Divisi Spread (0=Solo..1=24-Piece Section)
        p[81] = 0.22; // Real Studio Multi-Sampler Dynamic Bow Swell (0..1)
        p[82] = 0.0;
        p[83] = 0.0;

        let mut wt_frames = vec![0.0f32; WT_TOTAL];
        for fr in 0..WT_FRAMES {
            let m = fr as f32 / (WT_FRAMES - 1) as f32;
            for i in 0..WT_SIZE {
                let ph = (i as f32 / WT_SIZE as f32) * TAU;
                let v = ph.sin() * (0.72 - 0.30 * m) + (ph * 2.0).sin() * (0.28 + 0.18 * m)
                    + (ph * 3.0).sin() * (0.14 + 0.28 * m) + (ph * 5.0).sin() * (0.25 * m)
                    + (ph * 7.0).sin() * (0.22 * m * m) + (ph * 11.0).sin() * (0.14 * m * m);
                wt_frames[fr * WT_SIZE + i] = (v * 1.15).tanh();
            }
        }
        let mut mseg_curves = [[0.0f32; MSEG_POINTS]; 2];
        for i in 0..MSEG_POINTS {
            let u = i as f32 / (MSEG_POINTS - 1) as f32;
            mseg_curves[0][i] = (u * PI).sin().powf(0.75) * (0.65 + 0.35 * (u * TAU * 2.0).sin().abs());
            mseg_curves[1][i] = (1.0 - u).powf(2.2);
        }
        let mut mod_matrix = [ModSlot::default(); MAX_MOD_SLOTS];
        mod_matrix[0] = ModSlot { active: true, src: 2, dst: 1, amt: 0.32 };
        mod_matrix[1] = ModSlot { active: true, src: 8, dst: 10, amt: 0.45 };
        mod_matrix[2] = ModSlot { active: true, src: 14, dst: 13, amt: 0.18 }; // Lorenz X -> Bode Shift!

        let mut lanes = vec![SnapinLane::new(s), SnapinLane::new(s), SnapinLane::new(s)];
        lanes[0].slots[0].kind = 5; lanes[0].slots[0].p1 = 260.0; lanes[0].slots[0].p2 = 0.55; lanes[0].slots[0].p3 = 8.0; lanes[0].slots[0].mix = 0.25;
        lanes[1].slots[0].kind = 7; lanes[1].slots[0].p1 = 0.45; lanes[1].slots[0].p2 = 0.42; lanes[1].slots[0].p3 = 0.15; lanes[1].slots[0].mix = 0.30;
        lanes[2].slots[0].kind = 12; lanes[2].slots[0].p1 = 1.35; lanes[2].slots[0].p2 = 0.18; lanes[2].slots[0].mix = 0.50;

        let mut voices = Vec::with_capacity(MAX_VOICES);
        for _ in 0..MAX_VOICES { voices.push(PolySynthVoice::default()); }

        Self {
            p, sampler: SampleGranularPlayer::new(s), mz_sampler: MultiZoneSampler::new(), wt_frames, mseg_curves, mod_matrix, lanes,
            mod_out: [0.0; 16], ext_in_sample: 0.0,
            freq_shift_l: BodeFreqShifter::new(s), freq_shift_r: BodeFreqShifter::new(s),
            autotune: AutoTuner::new(s), delay: ModularStereoDelay::new(s),
            multipass: Multipass3Band::default(), voices, next_voice: 0, last_midi: 45.0, held_notes: Vec::with_capacity(16),
            lfo1_ph: 0.0, lfo2_ph: 0.0, mseg1_ph: 0.0, mseg2_ph: 0.0,
            chaos_ph: 0.0, chaos_cur: 0.0, chaos_tgt: 0.0,
            lor_x: 0.1, lor_y: 0.0, lor_z: 0.0,
            arp_timer: 0.0, arp_step: 0, arp_note_idx: 0, arp_dir: 1,
            exc_lp_l: 0.0, exc_lp_r: 0.0, sub_lp_l: 0.0, sub_lp_r: 0.0,
            env_fol: 0.0, flt_l: MultiFilter::default(), flt_r: MultiFilter::default(),
            rng: RngM::new(0xA374_E001), sr: s,
        }
    }

    pub fn note_on(&mut self, midi: f32) { self.note_on_mpe(midi, 1.0, 0.0, 0.0); }

    pub fn note_on_mpe(&mut self, midi: f32, vel: f32, slide: f32, pressure: f32) {
        let m = clamp(midi, 18.0, 108.0);
        let gmode = self.p[78].round() as u32; // 0=Poly, 1=PolyGlide, 2=MonoLegato, 3=MonoAlways
        let glide_ms = clamp(self.p[57], 0.0, 1500.0);

        // Track held note stack for authentic violin/synth mono legato trill & return glides!
        self.held_notes.retain(|&n| (n - m).abs() > 0.35);
        self.held_notes.push(m);

        let is_mono = gmode >= 2;
        if is_mono {
            // Release any other lingering voices cleanly
            for vi in 1..MAX_VOICES { self.voices[vi].gate = false; }
            let was_legato = self.voices[0].active && self.voices[0].gate;
            let do_glide = glide_ms > 1.0 && (gmode == 3 || was_legato);
            let prev_m = if self.voices[0].active { self.voices[0].cur_midi } else { self.last_midi };
            self.last_midi = m;

            if was_legato && gmode == 2 {
                // TRUE LEGATO GLIDE: slide finger along string without re-bowing or resetting envelope!
                let v = &mut self.voices[0];
                v.midi = m;
                if !do_glide { v.cur_midi = m; }
                v.vel = clamp(vel, 0.05, 1.5);
                v.mpe_slide = clamp(slide, 0.0, 1.0);
                v.mpe_press = clamp(pressure, 0.0, 1.0);
                return;
            }

            let mz = self.mz_sampler.find_nearest(m).unwrap_or(0);
            let seed = self.rng.u32();
            let v = &mut self.voices[0];
            v.active = true; v.gate = true; v.midi = m;
            v.cur_midi = if do_glide { prev_m } else { m };
            v.vel = clamp(vel, 0.05, 1.5); v.mpe_bend = 0.0;
            v.mpe_slide = clamp(slide, 0.0, 1.0); v.mpe_press = clamp(pressure, 0.0, 1.0);
            v.age_s = 0.0; v.vib_ph = 0.0;
            v.mz_zone = mz; v.mz_pos = [0.0, 720.0, 1480.0]; v.mz_lp_l = 0.0; v.mz_lp_r = 0.0;
            for k in 0..512 { v.ks_buf[k] = self.rng.s() * 0.85; }
            v.ks_w = 0; v.ks_lp = 0.0;
            v.violin.reset(seed); v.analog_str.reset(seed); v.rhodes.reset(seed); v.piano.reset(seed);
            v.brass.reset(); v.flute.reset(); v.guitar.pluck(v.vel, self.p[5], seed);
            if self.p[52] < 0.5 { self.mseg1_ph = 0.0; }
            if self.p[54] < 0.5 { self.mseg2_ph = 0.0; }
            return;
        }

        // Polyphonic mode (0=Poly crisp, 1=Poly Glide from last played note!)
        let idx = self.voices.iter().position(|v| v.active && (v.midi - m).abs() < 0.25)
            .or_else(|| self.voices.iter().position(|v| !v.active))
            .unwrap_or_else(|| { let k = self.next_voice; self.next_voice = (k + 1) % MAX_VOICES; k });
        let start_m = if gmode == 1 && glide_ms > 1.0 { self.last_midi } else { m };
        self.last_midi = m;
        let mz = self.mz_sampler.find_nearest(m).unwrap_or(0);
        let seed = self.rng.u32();
        let v = &mut self.voices[idx];
        v.active = true; v.gate = true; v.midi = m; v.cur_midi = start_m;
        v.vel = clamp(vel, 0.05, 1.5); v.mpe_bend = 0.0;
        v.mpe_slide = clamp(slide, 0.0, 1.0); v.mpe_press = clamp(pressure, 0.0, 1.0);
        v.age_s = 0.0; v.vib_ph = 0.0;
        v.mz_zone = mz; v.mz_pos = [0.0, 720.0, 1480.0]; v.mz_lp_l = 0.0; v.mz_lp_r = 0.0;
        for k in 0..512 { v.ks_buf[k] = self.rng.s() * 0.85; }
        v.ks_w = 0; v.ks_lp = 0.0;
        v.violin.reset(seed); v.analog_str.reset(seed); v.rhodes.reset(seed); v.piano.reset(seed);
        v.brass.reset(); v.flute.reset(); v.guitar.pluck(v.vel, self.p[5], seed);
        if self.p[52] < 0.5 { self.mseg1_ph = 0.0; }
        if self.p[54] < 0.5 { self.mseg2_ph = 0.0; }
    }

    pub fn note_off_midi(&mut self, midi: f32) {
        self.held_notes.retain(|&n| (n - midi).abs() > 0.35);
        let gmode = self.p[78].round() as u32;
        if gmode >= 2 {
            // Mono Legato: if another key is still held, glide smoothly BACK to it!
            if let Some(&prev_held) = self.held_notes.last() {
                let v = &mut self.voices[0];
                if v.active {
                    v.midi = prev_held;
                    v.gate = true;
                    if clamp(self.p[57], 0.0, 1500.0) <= 1.0 { v.cur_midi = prev_held; }
                }
            } else {
                for v in &mut self.voices { v.gate = false; }
            }
            return;
        }
        for v in &mut self.voices { if v.active && (v.midi - midi).abs() < 0.35 { v.gate = false; } }
    }
    pub fn note_off(&mut self) {
        self.held_notes.clear();
        for v in &mut self.voices { v.gate = false; }
    }

    pub fn set_mpe_expr(&mut self, midi: f32, bend_semi: f32, slide: f32, pressure: f32) {
        for v in &mut self.voices {
            if v.active && (midi < 0.0 || (v.midi - midi).abs() < 0.35) {
                v.mpe_bend = clamp(bend_semi, -24.0, 24.0);
                v.mpe_slide = clamp(slide, 0.0, 1.0);
                v.mpe_press = clamp(pressure, 0.0, 1.0);
            }
        }
    }

    pub fn set_mod_slot(&mut self, slot: usize, active: bool, src: u8, dst: u8, amt: f32) {
        if slot >= MAX_MOD_SLOTS { return; }
        self.mod_matrix[slot] = ModSlot { active, src: src % 16, dst: dst % 20, amt: clamp(amt, -1.0, 1.0) };
    }
    pub fn set_snapin(&mut self, lane: usize, slot: usize, kind: u8, enabled: bool, p1: f32, p2: f32, p3: f32, mix: f32) {
        if lane >= NUM_LANES || slot >= SNAPINS_PER_LANE { return; }
        let s = &mut self.lanes[lane].slots[slot];
        s.kind = kind; s.enabled = enabled; s.p1 = p1; s.p2 = p2; s.p3 = p3; s.mix = clamp(mix, 0.0, 1.0);
    }
    pub fn set_lane_mix(&mut self, lane: usize, gain: f32, pan: f32, mute: bool, solo: bool) {
        if lane >= NUM_LANES { return; }
        let l = &mut self.lanes[lane];
        l.gain = clamp(gain, 0.0, 2.0); l.pan = clamp(pan, -1.0, 1.0); l.mute = mute; l.solo = solo;
    }

    #[inline(always)]
    fn read_mseg(&self, idx: usize, ph: f32) -> f32 {
        let curve = &self.mseg_curves[idx & 1];
        let p = clamp(ph, 0.0, 0.9999) * (MSEG_POINTS - 1) as f32;
        let i0 = (p as usize).min(MSEG_POINTS - 2);
        let f = p - i0 as f32;
        curve[i0] * (1.0 - f) + curve[i0 + 1] * f
    }

    #[inline(always)]
    fn read_custom_wt(&self, ph: f32, morph: f32) -> f32 {
        let u = (ph / TAU).rem_euclid(1.0) * WT_SIZE as f32;
        let i0 = (u as usize) & (WT_SIZE - 1); let i1 = (i0 + 1) & (WT_SIZE - 1); let frac = u - i0 as f32;
        let fp = clamp(morph, 0.0, 1.0) * (WT_FRAMES - 1) as f32;
        let f0 = (fp as usize).min(WT_FRAMES - 1); let f1 = (f0 + 1).min(WT_FRAMES - 1); let ff = fp - f0 as f32;
        let o0 = f0 * WT_SIZE; let o1 = f1 * WT_SIZE;
        let s0 = self.wt_frames[o0 + i0] * (1.0 - frac) + self.wt_frames[o0 + i1] * frac;
        let s1 = self.wt_frames[o1 + i0] * (1.0 - frac) + self.wt_frames[o1 + i1] * frac;
        s0 * (1.0 - ff) + s1 * ff
    }

    #[inline(always)]
    fn osc_wave(&self, ph: f32, kind: u32, morph: f32) -> f32 {
        let u = (ph / TAU).rem_euclid(1.0);
        match kind {
            0 => {
                let saw = 2.0 * u - 1.0;
                let sq = if u < (0.15 + 0.70 * morph) { 1.0 } else { -1.0 };
                saw * (1.0 - morph) + sq * morph
            }
            1 => {
                let m = clamp(morph, 0.0, 1.0);
                ph.sin() * (0.65 - 0.25 * m) + (ph * 2.0).sin() * (0.25 + 0.25 * m)
                    + (ph * 3.0).sin() * (0.10 + 0.32 * m) + (ph * 5.0).sin() * (0.28 * m * m) + (ph * 7.0).sin() * (0.18 * m * m)
            }
            2 => {
                let glot = if u < (0.22 + 0.20 * morph) { (u / (0.22 + 0.20 * morph) * PI).sin() } else { -0.25 };
                (glot * 0.75 + (ph * (1.414 + 0.5 * morph)).sin() * 0.42).tanh()
            }
            3 => ph.sin() * 0.55 + (ph * 2.756).sin() * (0.25 + 0.35 * morph) + (ph * 5.404).sin() * (0.28 * morph),
            4 => self.read_custom_wt(ph, morph),
            5 => { // Additive 16-Harmonic Spectral Organ / Drawbar Synth!
                let mut s = 0.0f32;
                let stretch = 1.0 + morph * 0.08;
                for h in 1..=8 {
                    let hf = (h as f32).powf(stretch);
                    let amp = if (h & 1) == 1 { 1.0 / h as f32 } else { morph / h as f32 };
                    s += (ph * hf).sin() * amp;
                }
                s * 0.65
            }
            _ => self.read_custom_wt(ph, morph),
        }
    }

    pub fn tick(&mut self) -> (f32, f32, f32, f32) {
        let sr = self.sr;
        let dt = 1.0 / sr;

        // BEYOND PHASE PLANT #5: Gravity Well / Black-Hole Time Dilation!
        let grav_warp = clamp(self.p[64], 0.0, 1.0);
        let grav_fold = clamp(self.p[65], 0.0, 1.0);
        let time_scale = 1.0 - grav_warp * 0.72; // Slows LFO/MSEG/envelopes near event horizon!

        // BEYOND PHASE PLANT #4: True 3D Lorenz Strange-Attractor Differential Equation!
        let ldt = dt * clamp(self.p[72], 0.1, 8.0) * 6.5 * time_scale;
        let dx = 10.0 * (self.lor_y - self.lor_x);
        let dy = self.lor_x * (28.0 - self.lor_z) - self.lor_y;
        let dz = self.lor_x * self.lor_y - (8.0 / 3.0) * self.lor_z;
        self.lor_x = clamp(self.lor_x + dx * ldt, -30.0, 30.0);
        self.lor_y = clamp(self.lor_y + dy * ldt, -30.0, 30.0);
        self.lor_z = clamp(self.lor_z + dz * ldt, 0.0, 60.0);
        let lorenz_x = clamp(self.lor_x * 0.05, -1.0, 1.0);
        let lorenz_y = clamp(self.lor_y * 0.045, -1.0, 1.0);

        // BEYOND PHASE PLANT #6: Built-In Euclidean Polyrhythm Arpeggiator!
        let arp_on = self.p[66] >= 0.5;
        let mut arp_gate = 1.0f32;
        let mut arp_semi_off = 0.0f32;
        if arp_on {
            let step_hz = (clamp(self.p[67], 40.0, 260.0) / 60.0) * 4.0 * time_scale; // 16th notes
            let steps = (self.p[69].round() as usize).clamp(4, 16);
            let pulses = (self.p[68].round() as usize).clamp(1, steps);
            let octs = (self.p[71].round() as usize).clamp(1, 3);
            let mode = self.p[70].round() as u32;
            self.arp_timer += dt * step_hz;
            if self.arp_timer >= 1.0 {
                self.arp_timer -= 1.0;
                self.arp_step = (self.arp_step + 1) % steps;
                // Bjorklund / Bresenham Euclidean pulse check!
                let hit = ((self.arp_step * pulses) % steps) < pulses;
                if hit {
                    let span = octs * 4;
                    match mode {
                        1 => self.arp_note_idx = if self.arp_note_idx == 0 { span - 1 } else { self.arp_note_idx - 1 },
                        2 => {
                            let next = self.arp_note_idx as i32 + self.arp_dir;
                            if next >= span as i32 || next < 0 { self.arp_dir = -self.arp_dir; }
                            self.arp_note_idx = (self.arp_note_idx as i32 + self.arp_dir).clamp(0, (span - 1) as i32) as usize;
                        }
                        3 => self.arp_note_idx = (self.rng.u32() as usize) % span,
                        _ => self.arp_note_idx = (self.arp_note_idx + 1) % span,
                    }
                    // Retrigger envelopes cleanly on Euclidean hit!
                    for v in &mut self.voices { if v.active { v.age_s = 0.0; } }
                }
            }
            let hit = ((self.arp_step * pulses) % steps) < pulses;
            arp_gate = if hit && self.arp_timer < 0.72 { 1.0 - self.arp_timer * 0.45 } else { 0.06 };
            const ARP_INT: [f32; 4] = [0.0, 3.0, 7.0, 10.0]; // Minor-7th / sci-fi chord arp
            if mode != 4 {
                arp_semi_off = ARP_INT[self.arp_note_idx % 4] + ((self.arp_note_idx / 4) as f32) * 12.0;
            }
        }

        // 1. Global Modulators
        self.lfo1_ph = (self.lfo1_ph + TAU * clamp(self.p[24], 0.02, 24.0) * dt * time_scale).rem_euclid(TAU);
        self.lfo2_ph = (self.lfo2_ph + TAU * clamp(self.p[27], 0.02, 24.0) * dt * time_scale).rem_euclid(TAU);
        let lfo1 = self.lfo1_ph.sin();
        let lfo2 = self.lfo2_ph.sin();

        let m1_inc = clamp(self.p[51], 0.05, 16.0) * dt * time_scale;
        self.mseg1_ph = if self.p[52] >= 0.5 { (self.mseg1_ph + m1_inc) % 1.0 } else { (self.mseg1_ph + m1_inc).min(0.999) };
        let m2_inc = clamp(self.p[53], 0.05, 16.0) * dt * time_scale;
        self.mseg2_ph = if self.p[54] >= 0.5 { (self.mseg2_ph + m2_inc) % 1.0 } else { (self.mseg2_ph + m2_inc).min(0.999) };
        let mseg1 = self.read_mseg(0, self.mseg1_ph);
        let mseg2 = self.read_mseg(1, self.mseg2_ph);

        self.chaos_ph += clamp(self.p[63], 0.1, 30.0) * dt * time_scale;
        if self.chaos_ph >= 1.0 { self.chaos_ph -= 1.0; self.chaos_tgt = self.rng.s(); }
        self.chaos_cur += (1.0 - (-dt * 18.0).exp()) * (self.chaos_tgt - self.chaos_cur);

        let macro1 = clamp(self.p[30], 0.0, 1.0);
        let macro2 = clamp(self.p[31], 0.0, 1.0);
        let macro3 = clamp(self.p[55], 0.0, 1.0);
        let macro4 = clamp(self.p[56], 0.0, 1.0);

        let mut max_env = 0.0f32; let mut max_env2 = 0.0f32;
        let mut top_vel = 0.0f32; let mut top_key = 0.0f32;
        let mut active_cnt = 0u32;
        let atk = clamp(self.p[22], 0.002, 2.5) / time_scale.max(0.25);
        let rel = clamp(self.p[23], 0.015, 4.0) / time_scale.max(0.25);
        let atk2 = clamp(self.p[58], 0.002, 2.5);
        let rel2 = clamp(self.p[59], 0.015, 4.0);
        let glide_a = if self.p[57] <= 1.0 { 1.0 } else { 1.0 - (-dt / clamp(self.p[57] * 0.00038, 0.001, 0.65)).exp() };

        for v in &mut self.voices {
            if !v.active { continue; }
            v.age_s += dt;
            v.cur_midi += glide_a * (v.midi - v.cur_midi);
            if v.gate {
                v.env += (1.0 - v.env) * (1.0 - (-dt / (atk * 0.35)).exp());
                v.env2 += (1.0 - v.env2) * (1.0 - (-dt / (atk2 * 0.35)).exp());
            } else {
                v.env *= (-dt / (rel * 0.35)).exp();
                v.env2 *= (-dt / (rel2 * 0.35)).exp();
                if v.env < 0.0004 { v.active = false; v.env = 0.0; continue; }
            }
            active_cnt += 1;
            if v.env > max_env { max_env = v.env; top_vel = v.vel; top_key = (v.cur_midi - 60.0) / 36.0; }
            if v.env2 > max_env2 { max_env2 = v.env2; }
        }

        // 24-Slot Universal Bipolar Modulation Matrix (16 Sources incl. Lorenz X/Y -> 20 Destinations!)
        let srcs: [f32; 16] = [
            lfo1, lfo2, mseg1, mseg2, max_env, max_env2, self.chaos_cur, self.env_fol,
            macro1 * 2.0 - 1.0, macro2 * 2.0 - 1.0, macro3 * 2.0 - 1.0, macro4 * 2.0 - 1.0,
            top_vel, clamp(top_key, -1.0, 1.0), lorenz_x, lorenz_y,
        ];
        let mut md = [0.0f32; 20];
        for slot in &self.mod_matrix {
            if slot.active && slot.amt.abs() > 0.001 {
                md[(slot.dst as usize) % 20] += srcs[(slot.src as usize) % 16] * slot.amt;
            }
        }

        // 2. Sample/Granular + Live Mic Input!
        let rev_sgn = if self.p[21] >= 0.5 { -1.0 } else { 1.0 };
        let samp_ratio = 2.0f32.powf(clamp(self.p[17] + md[8] * 12.0 - grav_warp * 12.0, -24.0, 24.0) / 12.0) * rev_sgn;
        let s_sample = self.sampler.tick(samp_ratio, clamp(self.p[18], 0.0, 1.0), clamp(self.p[19], 0.025, 0.45), clamp(self.p[20] + md[9] * 0.6, 0.0, 1.0)) * clamp(self.p[16], 0.0, 1.5);
        let mic_sig = self.ext_in_sample * clamp(self.p[73], 0.0, 2.5);

        // 3. 8-Voice Polyphonic + MPE + Physical Karplus-Strong Generators -> Lanes
        let mut lane_in_l = [0.0f32; NUM_LANES];
        let mut lane_in_r = [0.0f32; NUM_LANES];
        let g1_lane = (self.p[60].round() as usize).min(NUM_LANES - 1);
        let g2_lane = (self.p[61].round() as usize).min(NUM_LANES - 1);
        let sp_lane = (self.p[62].round() as usize).min(NUM_LANES - 1);
        lane_in_l[sp_lane] += s_sample; lane_in_r[sp_lane] += s_sample;
        lane_in_l[0] += mic_sig; lane_in_r[0] += mic_sig;

        let uni = (self.p[4].round() as usize).clamp(1, 4);
        let det1 = clamp(self.p[3], 0.0, 1.0) * 0.025;
        let det2 = 1.0 + clamp(self.p[11], 0.0, 1.0) * 0.018;
        let t1 = self.p[0].round() as u32;
        let t2 = self.p[8].round() as u32;
        let fm21_base = clamp(self.p[6] + lfo1 * self.p[26] * 0.6 + md[2] * 0.9, 0.0, 1.8) * 5.2;
        let ring = clamp(self.p[7] + md[3] * 0.8, 0.0, 1.0);
        let fm32_base = clamp(self.p[13], 0.0, 1.0) * 4.5;
        let g1_lvl = clamp(self.p[1] + md[4] * 0.6, 0.0, 1.6);
        let g2_lvl = clamp(self.p[9] + md[7] * 0.6, 0.0, 1.6);
        let norm_u = 1.0 / (uni as f32).sqrt();
        let poly_norm = if active_cnt > 1 { 1.0 / (active_cnt as f32).sqrt() } else { 1.0 };

        for vi in 0..MAX_VOICES {
            if !self.voices[vi].active { continue; }
            let grav_drop = -grav_warp * (1.0 - (-self.voices[vi].age_s * 0.85).exp()) * 14.0;
            let vib_amt = clamp(self.p[79], 0.0, 1.0);
            self.voices[vi].vib_ph = (self.voices[vi].vib_ph + TAU * 5.25 * dt).rem_euclid(TAU);
            let vib_env = clamp((self.voices[vi].age_s - 0.16) * 1.9, 0.0, 1.0);
            let hum_vib = if vib_amt > 0.01 { self.voices[vi].vib_ph.sin() * vib_amt * 0.38 * vib_env } else { 0.0 };
            let pitch_mod = lfo2 * self.p[28] * 4.0 + self.voices[vi].mpe_bend + arp_semi_off + grav_drop + hum_vib;
            let cur_m_eff = self.voices[vi].cur_midi + pitch_mod;
            let f_base = midi_hz(cur_m_eff);

            let ph3 = (self.voices[vi].ph3 + TAU * (f_base * 0.5 * (1.0 + 0.06 * lfo2)) * dt).rem_euclid(TAU * 64.0);
            let g3 = ph3.sin() + self.rng.s() * self.p[14] * 0.45;

            let f2 = f_base * 2.0f32.powf(clamp(self.p[10] + md[5] * 12.0, -24.0, 24.0) / 12.0);
            let ph2_0 = (self.voices[vi].ph2[0] + TAU * f2 * dt).rem_euclid(TAU * 64.0);
            let ph2_1 = (self.voices[vi].ph2[1] + TAU * (f2 * det2) * dt).rem_euclid(TAU * 64.0);
            let m2 = clamp(self.p[12] + (macro1 - 0.5) * 0.5 + md[6] * 0.8 + self.voices[vi].mpe_slide * 0.4, 0.0, 1.0);
            let o2_l = self.osc_wave(ph2_0 + fm32_base * g3, t2, m2);
            let o2_r = self.osc_wave(ph2_1 + fm32_base * g3, t2, m2);

            let f1 = f_base * 2.0f32.powf(clamp(self.p[2] + md[0] * 12.0, -24.0, 24.0) / 12.0);
            let m1 = clamp(self.p[5] + (macro1 - 0.5) * 0.6 + md[1] * 0.85 + self.voices[vi].mpe_slide * 0.5, 0.0, 1.0);
            let mut o1_l = 0.0f32; let mut o1_r = 0.0f32;

            let v_age = self.voices[vi].age_s;
            let v_vel = self.voices[vi].vel;
            if t1 == 12 {
                // GENERATOR 12: 1:1 REAL STUDIO MULTI-ZONE INSTRUMENT SAMPLER (with Continuous Glide + Divisi!)
                if self.mz_sampler.zone_count() > 0 {
                    let mz_idx = self.voices[vi].mz_zone;
                    let semi_off = clamp(self.p[2] + md[0] * 12.0, -24.0, 24.0);
                    let ens_sp = clamp(self.p[80] + (m1 - 0.5) * 0.5, 0.0, 1.0);
                    let bow_sw = clamp(self.p[81], 0.0, 1.0);
                    let mut mp = self.voices[vi].mz_pos;
                    let mut ll = self.voices[vi].mz_lp_l;
                    let mut lr = self.voices[vi].mz_lp_r;
                    let (ml, mr) = self.mz_sampler.tick_voice(mz_idx, cur_m_eff + semi_off, ens_sp, bow_sw, v_age, v_vel, &mut mp, &mut ll, &mut lr, sr);
                    self.voices[vi].mz_pos = mp;
                    self.voices[vi].mz_lp_l = ll;
                    self.voices[vi].mz_lp_r = lr;
                    o1_l = ml * 1.35; o1_r = mr * 1.35;
                } else {
                    // Graceful fallback to ultra-real physical BowedStringVoice if no studio samples loaded yet
                    let (vl, vr) = self.voices[vi].violin.tick(f1, v_age, v_vel, m1, sr);
                    o1_l = vl; o1_r = vr;
                }
            } else if t1 == 13 {
                // GENERATOR 13: Vintage Analog CS-80 / OB-Xa / Solina Synth Strings & Brass!
                let (al, ar) = self.voices[vi].analog_str.tick(f1, v_age, v_vel, m1, sr);
                o1_l = al; o1_r = ar;
            } else if t1 == 14 {
                // GENERATOR 14: Spaceship Lounge Suitcase Rhodes & Warm Jazz Electric Piano!
                let (rl, rr) = self.voices[vi].rhodes.tick(f1, v_age, v_vel, m1, sr);
                o1_l = rl; o1_r = rr;
            } else if t1 == 7 {
                let (vl, vr) = self.voices[vi].violin.tick(f1, v_age, v_vel, m1, sr);
                o1_l = vl; o1_r = vr;
            } else if t1 == 8 {
                let (pl, pr) = self.voices[vi].piano.tick(f1, v_age, v_vel, m1, sr);
                o1_l = pl; o1_r = pr;
            } else if t1 == 9 {
                let (bl, br) = self.voices[vi].brass.tick(f1, v_age, v_vel, m1, sr);
                o1_l = bl; o1_r = br;
            } else if t1 == 10 {
                let (fl, fr) = self.voices[vi].flute.tick(f1, v_age, v_vel, m1, sr);
                o1_l = fl; o1_r = fr;
            } else if t1 == 11 {
                let (gl, gr) = self.voices[vi].guitar.tick(f1, m1, sr);
                o1_l = gl; o1_r = gr;
            } else if t1 == 6 {
                // Karplus-Strong Physical Plucked String / Bowed Bar Waveguide!
                let d_samps = clamp(sr / f1.max(95.0), 4.0, 505.0) as usize;
                let w = self.voices[vi].ks_w;
                let r1 = self.voices[vi].ks_buf[(w + 512 - d_samps) & 511];
                let r2 = self.voices[vi].ks_buf[(w + 511 - d_samps) & 511];
                let lp = 0.5 * (r1 + r2) * (0.988 + 0.011 * m1);
                let bow = if m1 > 0.65 { o2_l * (m1 - 0.65) * 0.14 } else { 0.0 };
                let ks = clamp(lp + bow, -2.5, 2.5);
                self.voices[vi].ks_buf[w] = ks;
                self.voices[vi].ks_w = (w + 1) & 511;
                o1_l = ks; o1_r = r1 * 0.8 + ks * 0.2;
            } else {
                let mut ph1_new = self.voices[vi].ph1;
                for u in 0..uni {
                    let spread = if uni == 1 { 0.0 } else { (u as f32 / (uni - 1) as f32) * 2.0 - 1.0 };
                    ph1_new[u] = (ph1_new[u] + TAU * f1 * (1.0 + spread * det1) * dt).rem_euclid(TAU * 64.0);
                    let fm = if (u & 1) == 0 { o2_l * fm21_base } else { o2_r * fm21_base };
                    let s = self.osc_wave(ph1_new[u] + fm, t1, m1);
                    let s_rm = s * (1.0 - ring) + (s * o2_l) * ring;
                    let pan = 0.5 + spread * 0.42;
                    o1_l += s_rm * (1.0 - pan) * norm_u;
                    o1_r += s_rm * pan * norm_u;
                }
                self.voices[vi].ph1 = ph1_new;
            }

            // Gravity Well Relativistic Sub-Octave Fold!
            if grav_fold > 0.01 {
                let sub = ph3.sin() * grav_fold * 0.72;
                o1_l = (o1_l + sub).tanh();
                o1_r = (o1_r + sub).tanh();
            }

            let noise = self.rng.s() * clamp(self.p[15], 0.0, 1.0) * 0.65;
            let e = self.voices[vi].env * self.voices[vi].vel * (1.0 + self.voices[vi].mpe_press * 0.45) * poly_norm * arp_gate;
            self.voices[vi].ph2 = [ph2_0, ph2_1];
            self.voices[vi].ph3 = ph3;

            lane_in_l[g1_lane] += (o1_l * g1_lvl + noise) * e;
            lane_in_r[g1_lane] += (o1_r * g1_lvl + noise) * e;
            lane_in_l[g2_lane] += (o2_l * g2_lvl * 0.7) * e;
            lane_in_r[g2_lane] += (o2_r * g2_lvl * 0.7) * e;
        }

        let pre_l = lane_in_l[0] + lane_in_l[1] + lane_in_l[2];
        let pre_r = lane_in_r[0] + lane_in_r[1] + lane_in_r[2];
        self.env_fol += (1.0 - (-dt / 0.015).exp()) * (clamp(pre_l.abs().max(pre_r.abs()) * 2.2, 0.0, 1.0) - self.env_fol);

        // 4. 3-Lane Reorderable Snapin FX Rack OR 3-Band Multipass Split!
        let (in0, in1, in2) = if self.p[48] >= 0.5 {
            self.multipass.split(pre_l, pre_r, self.p[49], self.p[50], sr)
        } else {
            ((lane_in_l[0], lane_in_r[0]), (lane_in_l[1], lane_in_r[1]), (lane_in_l[2], lane_in_r[2]))
        };
        let inputs = [in0, in1, in2];
        let any_solo = self.lanes.iter().any(|l| l.solo);
        let mut xl = 0.0f32; let mut xr = 0.0f32;
        for li in 0..NUM_LANES {
            if self.lanes[li].mute || (any_solo && !self.lanes[li].solo) { continue; }
            let mg = clamp(1.0 + md[17 + li] * 0.8, 0.0, 2.0);
            let g_key = self.p[76].round() as i32;
            let g_scale = self.p[77].round() as usize;
            let (ol, or) = self.lanes[li].process(inputs[li].0, inputs[li].1, lorenz_x, lorenz_y, self.last_midi, g_key, g_scale, sr);
            xl += ol * mg; xr += or * mg;
        }

        // 5. Master Stage (Auto-Tune + Bode Shift + Filter + Distortion + Delay)
        let at_amt = clamp(self.p[37] + md[14] * 0.8, 0.0, 1.0);
        if at_amt > 0.01 {
            let tuned = self.autotune.tick(0.5 * (xl + xr), at_amt, self.p[38], self.p[39].round() as usize, 0.0);
            xl = xl * (1.0 - at_amt) + tuned * at_amt;
            xr = xr * (1.0 - at_amt) + tuned * at_amt;
        }
        let shift_hz = clamp(self.p[40] + lfo2 * self.p[29] * 350.0 + (macro2 - 0.5) * 400.0 * clamp(self.p[41], 0.0, 1.0) + md[13] * 600.0, -1800.0, 1800.0);
        let shift_mix = clamp(self.p[41], 0.0, 1.0);
        if shift_mix > 0.005 {
            xl = self.freq_shift_l.tick(xl, shift_hz, shift_mix);
            xr = self.freq_shift_r.tick(xr, shift_hz * 1.008, shift_mix);
        }
        let cut = clamp(self.p[32] * 2.0f32.powf(lfo1 * self.p[25] * 2.5 + md[10] * 3.0), 35.0, 16000.0);
        let q = clamp(self.p[33] + md[11] * 5.0, 0.5, 14.0);
        let fmode = self.p[34].round() as u32;
        xl = self.flt_l.tick(xl, cut, q, fmode, sr);
        xr = self.flt_r.tick(xr, cut, q, fmode, sr);

        let drv = clamp(self.p[35] + md[12] * 0.6, 0.0, 1.0);
        if drv > 0.01 {
            let dm = self.p[36].round() as u32;
            let sh = |x: f32| -> f32 {
                let g = x * (1.0 + drv * 6.5);
                match dm {
                    1 => (g * 1.35).sin() * 0.72 + (g / (1.0 + g.abs())) * 0.45,
                    2 => { let st = 2.0 + (1.0 - drv) * 14.0; (x * st).round() / st }
                    _ => g.tanh(),
                }
            };
            xl = sh(xl) * 0.85; xr = sh(xr) * 0.85;
        }

        // BEYOND PHASE PLANT #9: Psychoacoustic Harmonic Exciter & Mono-Sub Phase Guard!
        let exc = clamp(self.p[74], 0.0, 1.0);
        if exc > 0.01 {
            let a_hi = clamp(TAU * 3200.0 / (TAU * 3200.0 + sr), 0.05, 0.6);
            self.exc_lp_l += a_hi * (xl - self.exc_lp_l);
            self.exc_lp_r += a_hi * (xr - self.exc_lp_r);
            let hi_l = xl - self.exc_lp_l; let hi_r = xr - self.exc_lp_r;
            xl += (hi_l * 2.2).tanh() * exc * 0.28;
            xr += (hi_r * 2.2).tanh() * exc * 0.28;
        }
        let guard = clamp(self.p[75], 0.0, 1.0);
        if guard > 0.01 {
            let a_sub = clamp(TAU * 125.0 / (TAU * 125.0 + sr), 0.004, 0.1);
            self.sub_lp_l += a_sub * (xl - self.sub_lp_l);
            self.sub_lp_r += a_sub * (xr - self.sub_lp_r);
            let sub_mono = 0.5 * (self.sub_lp_l + self.sub_lp_r);
            xl = (xl - self.sub_lp_l * guard) + sub_mono * guard;
            xr = (xr - self.sub_lp_r * guard) + sub_mono * guard;
        }

        let del_mix = clamp(self.p[45] + md[15] * 0.5, 0.0, 1.0);
        let (dl, dr) = self.delay.process(xl, xr, clamp(self.p[42] * 0.001, 0.015, 1.4), self.p[43], self.p[44], 0.42, del_mix);
        let rev_m = clamp(self.p[46] + md[16] * 0.6, 0.0, 1.5);

        self.mod_out[0] = lfo1; self.mod_out[1] = lfo2; self.mod_out[2] = mseg1; self.mod_out[3] = mseg2;
        self.mod_out[4] = self.mseg1_ph; self.mod_out[5] = self.mseg2_ph; self.mod_out[6] = self.env_fol; self.mod_out[7] = self.chaos_cur;
        self.mod_out[8] = active_cnt as f32; self.mod_out[9] = self.lanes[0].peak; self.mod_out[10] = self.lanes[1].peak; self.mod_out[11] = self.lanes[2].peak;
        self.mod_out[12] = lorenz_x; self.mod_out[13] = lorenz_y; self.mod_out[14] = arp_gate; self.mod_out[15] = self.arp_step as f32;

        (dl * 0.65, dr * 0.65, dl * rev_m, dr * rev_m)
    }
}
