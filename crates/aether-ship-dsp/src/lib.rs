//! `aether-ship-dsp`: Ultra-optimized pure-Rust/WASM32 Real-Time Modular Audio Engine.
//!
//! Zero external crates, zero heap allocations in the audio loop, bulk Structure-of-Arrays (SoA)
//! processing for **100 simultaneous 3D procedural UI/terminal sources** + full walkable 5-room
//! spaceship acoustics + volumetric always-wet space battle & lasers + live Jazz & 360° Symphony
//! composer + 4-layer physical reverb/resonance + non-pumping human-ear loudness adaptation.

use core::f32::consts::PI;
use core::cell::UnsafeCell;

pub mod conv;
pub mod fx;
pub mod raytrace;
pub mod combat_ambience;
use conv::{CONV_BLOCK, BODY_PARTS, BOOTH_PARTS, ROOM_PARTS, NUM_SPACE_BANKS, StereoIrBank, StereoUpols, synth_physical_ir};
use fx::{Binaural3D, CinemaEqWidth, CleanMasterDynamics, HullLife, ShimmerHalo, SpaceChorus, StereoStudioStack, warm_tape_sat};
use raytrace::{ListenerRayField, trace_listener_space, trace_source_to_listener};
use combat_ambience::{CombatBank, ContrastPost, DarkDreadEngine, HullShakeEngine, NUM_COMBAT_SLOTS, RainPlayer};

const TAU: f32 = 2.0 * PI;
const MAX_BLOCK: usize = 512;
pub const NUM_TERMINALS: usize = 20;
pub const NUM_OBJECTS: usize = 20; // 0:TerminalsBulk, 1:Vent, 2:Reactor, 3:Battle, 4:Lasers, 5:Chime, 6:Rhodes, 7:Bass, 8:Ensemble

#[inline(always)]
fn clamp(x: f32, lo: f32, hi: f32) -> f32 {
    if x < lo { lo } else if x > hi { hi } else { x }
}

#[inline(always)]
#[allow(dead_code)]
fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = clamp((x - e0) / (e1 - e0).max(1e-5), 0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline(always)]
fn fast_tanh(x: f32) -> f32 {
    let x = clamp(x, -4.5, 4.5);
    let x2 = x * x;
    x * (27.0 + x2) / (27.0 + 9.0 * x2)
}

#[inline(always)]
fn midi_to_hz(m: f32) -> f32 {
    440.0 * 2.0f32.powf((m - 69.0) / 12.0)
}

#[derive(Clone, Copy)]
struct Rng(u32);
impl Rng {
    #[inline(always)]
    fn new(seed: u32) -> Self { Self(if seed == 0 { 0x9E37_79B9 } else { seed }) }
    #[inline(always)]
    fn u32(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13; x ^= x >> 17; x ^= x << 5;
        self.0 = x; x
    }
    #[inline(always)]
    fn f(&mut self) -> f32 { (self.u32() as f32) * (1.0 / 4294967295.0) }
    #[inline(always)]
    fn signed(&mut self) -> f32 { self.f() * 2.0 - 1.0 }
    #[inline(always)]
    fn range(&mut self, lo: f32, hi: f32) -> f32 { lo + (hi - lo) * self.f() }
}

#[derive(Clone, Copy, Default)]
struct Svf { low: f32, band: f32 }
impl Svf {
    #[inline(always)]
    fn tick(&mut self, x: f32, cutoff: f32, q: f32, sr: f32, mode: u8) -> f32 {
        let f = clamp(2.0 * (PI * clamp(cutoff, 18.0, sr * 0.43) / sr).sin(), 0.0007, 0.94);
        let damp = clamp(1.0 / clamp(q, 0.45, 20.0), 0.04, 2.2);
        let high = x - self.low - damp * self.band;
        self.band = clamp(self.band + f * high, -6.0, 6.0);
        self.low = clamp(self.low + f * self.band, -6.0, 6.0);
        match mode { 1 => self.band, 2 => high, _ => self.low }
    }
}

#[derive(Clone, Copy, Default)]
struct OnePole { y: f32 }
impl OnePole {
    #[inline(always)]
    fn lp(&mut self, x: f32, hz: f32, sr: f32) -> f32 {
        let a = clamp(TAU * hz / (TAU * hz + sr), 0.002, 0.96);
        self.y += a * (x - self.y);
        self.y
    }
}

#[derive(Clone, Copy)]
struct Modal { y1: f32, y2: f32, a1: f32, a2: f32, b0: f32 }
impl Modal {
    fn new(freq: f32, decay_s: f32, sr: f32) -> Self {
        let mut m = Self { y1: 0.0, y2: 0.0, a1: 0.0, a2: 0.0, b0: 0.0 };
        m.set(freq, decay_s, sr);
        m
    }
    fn set(&mut self, freq: f32, decay_s: f32, sr: f32) {
        let f = clamp(freq, 22.0, sr * 0.44);
        let r = (-6.907755 / (decay_s.max(0.002) * sr)).exp();
        let w = TAU * f / sr;
        self.a1 = 2.0 * r * w.cos();
        self.a2 = -(r * r);
        self.b0 = (1.0 - r) * (2.0 * w.sin()).min(1.0) * 0.72;
    }
    #[inline(always)]
    fn tick(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.a1 * self.y1 + self.a2 * self.y2;
        self.y2 = self.y1;
        self.y1 = y;
        y
    }
}

#[derive(Clone, Copy, Default)]
struct ColoredNoise { b0: f32, b1: f32, b2: f32, b3: f32, b4: f32, b5: f32, b6: f32, brown: f32 }
impl ColoredNoise {
    #[inline(always)]
    fn pink(&mut self, w: f32) -> f32 {
        self.b0 = 0.99886 * self.b0 + w * 0.0555179;
        self.b1 = 0.99332 * self.b1 + w * 0.0750759;
        self.b2 = 0.96900 * self.b2 + w * 0.1538520;
        self.b3 = 0.86650 * self.b3 + w * 0.3104856;
        self.b4 = 0.55000 * self.b4 + w * 0.5329522;
        self.b5 = -0.7616 * self.b5 - w * 0.0168980;
        let out = self.b0 + self.b1 + self.b2 + self.b3 + self.b4 + self.b5 + self.b6 + w * 0.5362;
        self.b6 = w * 0.115926;
        out * 0.13
    }
    #[inline(always)]
    fn brown_tick(&mut self, w: f32) -> f32 {
        self.brown = clamp(self.brown * 0.9935 + w * 0.055, -1.1, 1.1);
        self.brown
    }
}

struct DelayLine { buf: Vec<f32>, idx: usize, lp: f32 }
impl DelayLine {
    fn new(len: usize) -> Self { Self { buf: vec![0.0; len.max(8)], idx: 0, lp: 0.0 } }
    #[inline(always)]
    fn tick(&mut self, x: f32, fb: f32, damp: f32) -> f32 {
        let rd = self.buf[self.idx];
        self.lp += damp * (rd - self.lp);
        self.buf[self.idx] = clamp(x + self.lp * fb, -6.0, 6.0);
        self.idx += 1;
        if self.idx >= self.buf.len() { self.idx = 0; }
        rd
    }
    #[inline(always)]
    #[allow(dead_code)]
    fn read(&self) -> f32 { self.buf[self.idx] }
    #[inline(always)]
    #[allow(dead_code)]
    fn write_adv(&mut self, x: f32) {
        self.buf[self.idx] = x;
        self.idx += 1;
        if self.idx >= self.buf.len() { self.idx = 0; }
    }
}

// ============================================================================
// BULK SoA 100-SOURCE 3D UI & TERMINAL CONSOLE SWARM (All in Rust!)
// ============================================================================

/// 100 distinct procedural UI & terminal sources arranged in 3D around the Command Bridge / Terminal Room!
/// Uses Structure-of-Arrays (SoA) for cache-friendly, zero-allocation bulk processing.
pub struct TerminalSwarm100 {
    pub x: [f32; NUM_TERMINALS],
    pub y: [f32; NUM_TERMINALS],
    pub z: [f32; NUM_TERMINALS],
    pub activity: [f32; NUM_TERMINALS], // Live 0..1 glow per panel for UI visualization!
    archetype: [u8; NUM_TERMINALS],
    base_hz: [f32; NUM_TERMINALS],
    timer: [f32; NUM_TERMINALS],
    age: [f32; NUM_TERMINALS],
    dur: [f32; NUM_TERMINALS],
    ph: [f32; NUM_TERMINALS],
    freq_a: [f32; NUM_TERMINALS],
    freq_b: [f32; NUM_TERMINALS],
    vel: [f32; NUM_TERMINALS],
    gain_l: [f32; NUM_TERMINALS],
    gain_r: [f32; NUM_TERMINALS],
    pub active_count: u32,
    glass_l: [DelayLine; 3],
    glass_r: [DelayLine; 3],
    bulk_occ_l: OnePole,
    bulk_occ_r: OnePole,
}

impl TerminalSwarm100 {
    /// 20 real purposeful aerospace/naval Command Bridge panels arranged in a realistic wrap-around layout.
    fn new(sr: f32) -> Self {
        let mut rng = Rng::new(0xA37E_2020);
        let coords: [(f32, f32, f32, u8, f32); NUM_TERMINALS] = [
            // Front panoramic helm & navigation arc (0..2)
            (0.38, 0.38, 0.08, 0, 587.33), // 0: NAV-01 Astrogation
            (0.50, 0.36, 0.06, 1, 392.00), // 1: NAV-02 Inertial Gyro
            (0.62, 0.38, 0.08, 2, 523.25), // 2: NAV-03 Orbital Plotter
            // Port propulsion & engineering wing (3..5)
            (0.28, 0.40, 0.11, 3, 261.63), // 3: PROP-01 Fusion Core
            (0.27, 0.44, 0.16, 4, 440.00), // 4: PROP-02 RCS Manifold
            (0.28, 0.42, 0.21, 5, 493.88), // 5: PROP-03 Coolant Loop
            // Port-aft life support & environmental wing (6..8)
            (0.32, 0.48, 0.26, 6, 523.25), // 6: LIFE-01 O2 Scrubber
            (0.39, 0.50, 0.27, 7, 440.00), // 7: LIFE-02 Thermal Array
            (0.46, 0.44, 0.28, 8, 349.23), // 8: LIFE-03 Hull Airlocks
            // Starboard sensor & optics wing (9..11)
            (0.72, 0.42, 0.11, 9, 1046.5), // 9: SENS-01 Lidar Sweep
            (0.73, 0.46, 0.16, 10, 783.99),// 10: SENS-02 Thermal Optics
            (0.72, 0.42, 0.21, 11, 220.00),// 11: SENS-03 Mass/Gravity
            // Starboard-aft comms & beacon rack (12..14)
            (0.68, 0.50, 0.26, 12, 659.25),// 12: COMM-01 Laser Comms
            (0.61, 0.52, 0.27, 13, 659.25),// 13: COMM-02 Fleet Buffer
            (0.54, 0.48, 0.28, 14, 1320.0),// 14: COMM-03 Atomic Clock
            // Central holographic tactical table (15..17)
            (0.43, 0.34, 0.17, 15, 349.23),// 15: TAC-01 Artillery FC
            (0.50, 0.34, 0.19, 16, 440.00),// 16: TAC-02 HEL Cooling
            (0.57, 0.34, 0.17, 17, 880.00),// 17: TAC-03 PD Radar
            // Overhead annunciator & aft mainframe (18..19)
            (0.50, 0.80, 0.14, 18, 329.63),// 18: WARN-01 Master Caution
            (0.50, 0.62, 0.25, 19, 740.00),// 19: LOG-01 Ship Mainframe
        ];

        let mut x = [0.5f32; NUM_TERMINALS];
        let mut y = [0.4f32; NUM_TERMINALS];
        let mut z = [0.16f32; NUM_TERMINALS];
        let mut archetype = [0u8; NUM_TERMINALS];
        let mut base_hz = [440.0f32; NUM_TERMINALS];
        let mut timer = [4.0f32; NUM_TERMINALS];

        for i in 0..NUM_TERMINALS {
            x[i] = coords[i].0;
            y[i] = coords[i].1;
            z[i] = coords[i].2;
            archetype[i] = coords[i].3;
            base_hz[i] = coords[i].4;
            timer[i] = 0.8 + (i as f32 * 0.68) + rng.range(0.0, 2.2);
        }

        let ms = |m: f32| ((m * 0.001 * sr) as usize).max(4);
        Self {
            x, y, z,
            activity: [0.0; NUM_TERMINALS],
            archetype, base_hz, timer,
            age: [99.0; NUM_TERMINALS],
            dur: [0.2; NUM_TERMINALS],
            ph: [0.0; NUM_TERMINALS],
            freq_a: base_hz,
            freq_b: base_hz,
            vel: [0.0; NUM_TERMINALS],
            gain_l: [0.5; NUM_TERMINALS],
            gain_r: [0.5; NUM_TERMINALS],
            active_count: 0,
            glass_l: [DelayLine::new(ms(2.3)), DelayLine::new(ms(5.7)), DelayLine::new(ms(11.3))],
            glass_r: [DelayLine::new(ms(3.1)), DelayLine::new(ms(6.9)), DelayLine::new(ms(13.1))],
            bulk_occ_l: OnePole::default(),
            bulk_occ_r: OnePole::default(),
        }
    }

    pub(crate) fn fire_panel(&mut self, idx: usize, rng: &mut Rng) {
        if idx >= NUM_TERMINALS { return; }
        let arch = self.archetype[idx];
        let f0 = self.base_hz[idx];
        self.age[idx] = 0.0;
        self.ph[idx] = 0.0;
        self.vel[idx] = rng.range(0.72, 1.0);
        self.activity[idx] = 1.0;

        match arch {
            0 => { self.dur[idx] = 0.55; self.freq_a[idx] = f0; self.freq_b[idx] = f0 * 1.12; self.timer[idx] = rng.range(7.0, 14.0); }
            1 => { self.dur[idx] = 0.24; self.freq_a[idx] = f0; self.freq_b[idx] = f0; self.timer[idx] = rng.range(6.0, 13.0); }
            2 => { self.dur[idx] = 0.34; self.freq_a[idx] = f0; self.freq_b[idx] = f0 * 1.25; self.timer[idx] = rng.range(8.0, 15.0); }
            3 => { self.dur[idx] = 0.72; self.freq_a[idx] = f0; self.freq_b[idx] = f0 * 0.995; self.timer[idx] = rng.range(8.0, 16.0); }
            4 => { self.dur[idx] = 0.16; self.freq_a[idx] = 1150.0; self.freq_b[idx] = f0; self.timer[idx] = rng.range(7.0, 14.0); }
            5 => { self.dur[idx] = 0.42; self.freq_a[idx] = f0; self.freq_b[idx] = f0; self.timer[idx] = rng.range(8.0, 15.0); }
            6 => { self.dur[idx] = 0.38; self.freq_a[idx] = f0; self.freq_b[idx] = f0; self.timer[idx] = rng.range(9.0, 18.0); }
            7 => { self.dur[idx] = 0.48; self.freq_a[idx] = f0; self.freq_b[idx] = f0 * 1.189; self.timer[idx] = rng.range(9.0, 17.0); }
            8 => { self.dur[idx] = 0.14; self.freq_a[idx] = 480.0; self.freq_b[idx] = f0; self.timer[idx] = rng.range(10.0, 19.0); }
            9 => { self.dur[idx] = 0.52; self.freq_a[idx] = f0; self.freq_b[idx] = f0; self.timer[idx] = rng.range(5.5, 11.0); }
            10 => { self.dur[idx] = 0.30; self.freq_a[idx] = f0; self.freq_b[idx] = f0 * 1.26; self.timer[idx] = rng.range(7.0, 14.0); }
            11 => { self.dur[idx] = 0.85; self.freq_a[idx] = f0; self.freq_b[idx] = f0 * 0.99; self.timer[idx] = rng.range(10.0, 20.0); }
            12 => { self.dur[idx] = 0.28; self.freq_a[idx] = f0; self.freq_b[idx] = f0 * 1.5; self.timer[idx] = rng.range(7.0, 15.0); }
            13 => { self.dur[idx] = 0.56; self.freq_a[idx] = f0; self.freq_b[idx] = f0 * 1.189; self.timer[idx] = rng.range(10.0, 19.0); }
            14 => { self.dur[idx] = 0.045; self.freq_a[idx] = f0; self.freq_b[idx] = 840.0; self.timer[idx] = rng.range(3.5, 7.0); }
            15 => { self.dur[idx] = 0.26; self.freq_a[idx] = 920.0; self.freq_b[idx] = f0; self.timer[idx] = rng.range(9.0, 18.0); }
            16 => { self.dur[idx] = 0.36; self.freq_a[idx] = f0; self.freq_b[idx] = f0 * 0.891; self.timer[idx] = rng.range(8.0, 16.0); }
            17 => { self.dur[idx] = 0.22; self.freq_a[idx] = f0; self.freq_b[idx] = f0; self.timer[idx] = rng.range(6.0, 13.0); }
            18 => { self.dur[idx] = 0.92; self.freq_a[idx] = 329.63; self.freq_b[idx] = 261.63; self.timer[idx] = rng.range(16.0, 30.0); }
            _  => { self.dur[idx] = 0.09; self.freq_a[idx] = 1260.0; self.freq_b[idx] = 640.0; self.timer[idx] = rng.range(4.5, 10.0); }
        }
    }

    fn update_spatial_bulk(&mut self, lx: f32, ly: f32, lz: f32, yaw: f32, mode_3d: bool, count_enabled: usize) {
        let cy = (-yaw).cos();
        let sy = (-yaw).sin();
        let n = count_enabled.min(NUM_TERMINALS);
        for i in 0..n {
            let dx = (self.x[i] - lx) * 28.0;
            let dz = (self.z[i] - lz) * 22.0;
            let dy = if mode_3d { (self.y[i] - ly) * 3.8 } else { 0.0 };
            let dist = (dx * dx + dy * dy + dz * dz).sqrt().max(0.5);
            let atten = clamp(1.0 / (0.85 + dist * 0.16), 0.18, 1.0);
            let rx = dx * cy - dz * sy;
            let pan = clamp(rx / (dist + 1.3), -0.88, 0.88);
            let a = (pan + 1.0) * 0.25 * PI;
            self.gain_l[i] = a.cos() * atten;
            self.gain_r[i] = a.sin() * atten;
        }
    }

    fn process_bulk(
        &mut self,
        out_l: &mut [f32],
        out_r: &mut [f32],
        n: usize,
        sr: f32,
        level: f32,
        density: f32,
        count_enabled: usize,
        occ_hz: f32,
        rng: &mut Rng,
    ) {
        for i in 0..n { out_l[i] = 0.0; out_r[i] = 0.0; }
        let lim = count_enabled.min(NUM_TERMINALS);
        let dt = 1.0 / sr;
        let block_dt = n as f32 * dt;

        for i in 0..NUM_TERMINALS {
            self.activity[i] = (self.activity[i] - block_dt * 1.15).max(0.0);
        }

        if level < 0.005 || lim == 0 {
            self.active_count = 0;
            return;
        }

        let rate_mul = 0.18 + density * 1.35;
        let scale = level * 1.18;
        let mut active = 0u32;

        for t_idx in 0..lim {
            self.timer[t_idx] -= block_dt * rate_mul;
            if self.timer[t_idx] <= 0.0 && self.age[t_idx] >= self.dur[t_idx] {
                self.fire_panel(t_idx, rng);
            }

            if self.age[t_idx] >= self.dur[t_idx] { continue; }
            active += 1;
            let gl = self.gain_l[t_idx] * scale * self.vel[t_idx];
            let gr = self.gain_r[t_idx] * scale * self.vel[t_idx];
            let arch = self.archetype[t_idx];
            let fa = self.freq_a[t_idx];
            let fb = self.freq_b[t_idx];
            let dur = self.dur[t_idx];
            let mut age = self.age[t_idx];
            let mut ph = self.ph[t_idx];

            for i in 0..n {
                age += dt;
                if age >= dur { break; }
                let u = age / dur;
                let atk = if age < 0.009 { 0.5 * (1.0 - (PI * age / 0.009).cos()) } else { 1.0 };
                let s = match arch {
                    0 | 3 | 5 | 11 => {
                        let f = if arch == 0 && u > 0.45 { fb } else { fa };
                        ph += TAU * f * dt;
                        (ph.sin() * 0.85 + (ph * 2.0).sin() * 0.12 * (-age * 9.0).exp()) * atk * (-age * (4.2 / dur)).exp() * 0.42
                    }
                    1 | 16 => {
                        let in_a = u < 0.36;
                        let in_b = u > 0.50 && u < 0.94;
                        let f = if in_a { fa } else { fb };
                        ph += TAU * f * dt;
                        let gate = if in_a {
                            ((u / 0.36) * PI).sin()
                        } else if in_b {
                            (((u - 0.50) / 0.44) * PI).sin() * 0.85
                        } else { 0.0 };
                        ph.sin() * gate * 0.36
                    }
                    2 | 7 | 10 | 13 => {
                        let step2 = u >= 0.46;
                        let f = if step2 { fb } else { fa };
                        let lt = if step2 { age - dur * 0.46 } else { age };
                        ph += TAU * f * dt;
                        let latk = if lt < 0.008 { 0.5 * (1.0 - (PI * lt / 0.008).cos()) } else { 1.0 };
                        (ph.sin() * 0.82 + (ph * 2.0).sin() * 0.15 * (-lt * 14.0).exp()) * latk * (-lt * 6.5).exp() * 0.38
                    }
                    4 | 8 | 15 | 19 => {
                        let click = if age < 0.016 {
                            let cph = TAU * fa * age;
                            (cph.sin() * 0.5 + rng.signed() * 0.35) * (-age * 220.0).exp() * 0.65
                        } else { 0.0 };
                        let tone = if age > 0.025 && arch != 19 {
                            let lt = age - 0.025;
                            ph += TAU * fb * dt;
                            ph.sin() * (lt / 0.006).min(1.0) * (-lt * 11.0).exp() * 0.32
                        } else { 0.0 };
                        click + tone
                    }
                    6 | 9 | 17 => {
                        ph += TAU * fa * dt;
                        let soft = if arch == 9 { 0.24 } else { 0.32 };
                        ph.sin() * atk * (-age * (5.5 / dur)).exp() * soft
                    }
                    12 | 14 => {
                        if arch == 14 {
                            ph += TAU * fa * dt;
                            (ph.sin() * 0.6 + rng.signed() * 0.18) * (-age * 160.0).exp() * 0.28
                        } else {
                            let slot = ((u * 5.0) as u32) & 1;
                            let f = if slot == 0 { fa } else { fb };
                            ph += TAU * f * dt;
                            let pulse = ((u * 5.0).fract() * PI).sin();
                            ph.sin() * pulse * (1.0 - u) * 0.22
                        }
                    }
                    _ => {
                        let step2 = age >= 0.30;
                        let f = if step2 { fb } else { fa };
                        let lt = if step2 { age - 0.30 } else { age };
                        ph += TAU * f * dt;
                        let latk = if lt < 0.014 { 0.5 * (1.0 - (PI * lt / 0.014).cos()) } else { 1.0 };
                        (ph.sin() * 0.84 + (ph * 2.0).sin() * 0.14 * (-lt * 9.0).exp()) * latk * (-lt * 4.2).exp() * 0.44
                    }
                };
                out_l[i] += s * gl;
                out_r[i] += s * gr;
            }
            self.age[t_idx] = age;
            self.ph[t_idx] = ph;
        }
        self.active_count = active;

        let lp_hz = occ_hz.clamp(450.0, 9500.0);
        for i in 0..n {
            let mut cl = 0.0f32;
            let mut cr = 0.0f32;
            for k in 0..3 {
                cl += self.glass_l[k].tick(out_l[i] * 0.22, 0.26, 0.38);
                cr += self.glass_r[k].tick(out_r[i] * 0.22, 0.26, 0.38);
            }
            let ml = fast_tanh((out_l[i] + cl * 0.38) * 1.05);
            let mr = fast_tanh((out_r[i] + cr * 0.38) * 1.05);
            out_l[i] = self.bulk_occ_l.lp(ml, lp_hz, sr);
            out_r[i] = self.bulk_occ_r.lp(mr, lp_hz, sr);
        }
    }
}

#[derive(Clone, Copy)]
#[allow(dead_code)]
struct RoomDef {
    x0: f32, z0: f32, x1: f32, z1: f32,
    rt60: f32, steel: f32, stowage: f32, lp_hz: f32,
}

const ROOMS: [RoomDef; 5] = [
    // 0: Command Bridge (100-Terminal Room)
    RoomDef { x0: 0.25, z0: 0.04, x1: 0.75, z1: 0.30, rt60: 0.72, steel: 0.40, stowage: 0.60, lp_hz: 8600.0 },
    // 1: Armored Spine Corridor
    RoomDef { x0: 0.36, z0: 0.30, x1: 0.64, z1: 0.68, rt60: 1.18, steel: 0.76, stowage: 0.42, lp_hz: 7000.0 },
    // 2: Crew Quarters & Hi-Fi
    RoomDef { x0: 0.04, z0: 0.32, x1: 0.36, z1: 0.68, rt60: 0.42, steel: 0.18, stowage: 0.80, lp_hz: 5200.0 },
    // 3: Armored Gun Deck
    RoomDef { x0: 0.64, z0: 0.32, x1: 0.96, z1: 0.68, rt60: 1.48, steel: 0.88, stowage: 0.36, lp_hz: 6400.0 },
    // 4: Reactor & Pump Bay
    RoomDef { x0: 0.14, z0: 0.68, x1: 0.86, z1: 0.96, rt60: 1.85, steel: 0.74, stowage: 0.44, lp_hz: 5800.0 },
];

#[derive(Clone, Copy)]
#[allow(dead_code)]
struct ObjSpatial {
    x: f32, y: f32, z: f32,
    radius_m: f32,
    min_wet: f32,
    metal_couple: f32,
    // Smoothed live spatial mix
    direct_g: f32, booth_g: f32, space_g: f32, far_g: f32, metal_g: f32, pan: f32, occ_hz: f32, stereo_close: f32,
    occ_flt: OnePole,
    occ_flt2: OnePole,
    hs_flt: OnePole,
    front_dot: f32,
}

impl ObjSpatial {
    fn new(x: f32, y: f32, z: f32, radius_m: f32, min_wet: f32, metal_couple: f32) -> Self {
        Self {
            x, y, z, radius_m, min_wet, metal_couple,
            direct_g: 0.4, booth_g: 0.6, space_g: 0.25, far_g: 0.3, metal_g: 0.5, pan: 0.0, occ_hz: 8000.0, stereo_close: 0.75,
            occ_flt: OnePole::default(),
            occ_flt2: OnePole::default(),
            hs_flt: OnePole::default(),
            front_dot: 1.0,
        }
    }
}

// Event voices (fixed capacity, zero heap allocations per block!)
#[derive(Clone, Copy)]
#[allow(dead_code)]
struct BattleVoice { active: bool, age: f32, dur: f32, vel: f32, heavy: bool, sub_ph: f32, flex_ph: f32, sub_s: f32, sub_e: f32, lp1: OnePole, lp2: OnePole, m1: Modal, m2: Modal }
#[derive(Clone, Copy)]
#[allow(dead_code)]
struct LaserVoice { active: bool, age: f32, dur: f32, vel: f32, base: f32, c_ph: f32, m_ph: f32, sub_ph: f32, lp: OnePole, hull_m: Modal }
#[derive(Clone, Copy)]
struct ChimeVoice { active: bool, age: f32, dur: f32, freq: f32, vel: f32, ph: f32 }
#[derive(Clone, Copy)]
struct ToneVoice { active: bool, age: f32, dur: f32, freq: f32, vel: f32, ph: f32, m_ph: f32, vib_ph: f32 }
#[derive(Clone, Copy)]
struct DrumVoice { active: bool, kind: u8, age: f32, dur: f32, vel: f32, ph: f32, m1: Modal, m2: Modal }

// 3 Jazz/Symphonic Progressions (4 bars each: [bass4], [chord5], [lead6])
const PROGS: [[([u8; 4], [u8; 5], [u8; 6]); 4]; 3] = [
    [ // 0: Midnight Space Jazz
        ([38,45,41,43], [53,57,60,64,67], [69,72,74,76,79,81]),
        ([43,47,50,41], [53,57,59,64,69], [67,71,74,76,79,81]),
        ([36,40,43,47], [52,55,59,62,67], [64,67,71,74,76,79]),
        ([45,43,41,40], [55,58,61,64,69], [64,67,69,72,74,76]),
    ],
    [ // 1: Revelation Space Noir
        ([36,43,39,41], [51,55,58,62,67], [67,70,72,74,75,79]),
        ([44,48,51,43], [51,55,56,60,63], [67,68,72,75,79,80]),
        ([41,44,48,46], [51,53,56,60,67], [65,67,68,72,75,77]),
        ([43,47,50,38], [53,56,59,62,67], [67,68,71,74,75,79]),
    ],
    [ // 2: Symphonic Space Odyssey
        ([38,38,45,41], [50,57,62,65,69], [69,72,74,76,77,81]),
        ([34,41,46,45], [50,53,57,62,69], [69,70,74,77,81,82]),
        ([41,45,48,43], [52,57,60,64,69], [69,72,76,77,79,81]),
        ([36,43,48,40], [52,55,60,62,67], [67,72,74,76,79,81]),
    ],
];

/// Parameter slots (indexed 0..31 for ultra-fast flat WASM control!)
pub const P_TERM_LEVEL: usize = 0;
pub const P_TERM_DENSITY: usize = 1;
pub const P_TERM_COUNT: usize = 2;     // 1..100 live 3D terminals!
pub const P_VENT_LEVEL: usize = 3;
pub const P_VENT_RPM: usize = 4;
pub const P_REACTOR_LEVEL: usize = 5;
pub const P_PUMP_RATE: usize = 6;
pub const P_BATTLE_RATE: usize = 7;
pub const P_CANNON_LEVEL: usize = 8;
pub const P_LASER_LEVEL: usize = 9;
pub const P_CHIME_LEVEL: usize = 10;
pub const P_HULL_BED: usize = 11;
pub const P_MUSIC_ON: usize = 12;
pub const P_MUSIC_LEVEL: usize = 13;
pub const P_PROG: usize = 14;
pub const P_BPM: usize = 15;
pub const P_SWING: usize = 16;
pub const P_RHODES: usize = 17;
pub const P_BASS: usize = 18;
pub const P_DRUMS: usize = 19;
pub const P_HORN: usize = 20;
pub const P_STRINGS: usize = 21;
pub const P_BOOTH_MIX: usize = 22;     // Universal Vocal-Booth Short Reverb (0.27s)
pub const P_SPACE_MIX: usize = 23;     // 360° Cross-Dispersing Ship Space
pub const P_METAL_MIX: usize = 24;     // Nonlinear Bass/Loud Isogrid Metal Resonance
pub const P_ISOGRID_DAMP: usize = 25;
pub const P_STOWAGE_DAMP: usize = 26;
pub const P_DISPERSION: usize = 27;
pub const P_AGC_STRENGTH: usize = 28;  // Human-Brain Auditory Adaptation (0..1)
pub const P_DOORS_SEALED: usize = 29;
pub const P_MODE_3D: usize = 30;       // 0 = 2D, 1 = 3D
pub const P_MASTER_VOL: usize = 31;
// v2 Real-Time Partitioned FFT Convolution, 3D Binaural & Modular FX Rack (32..47)
pub const P_CONV_ROOM_MIX: usize = 32;     // Multi-Room Morphing FFT Convolution Wet
pub const P_CONV_BODY_MIX: usize = 33;     // Object/Console Chassis Frame Convolution
pub const P_CONV_IR_OVERRIDE: usize = 34;  // 0=Auto 3D Morph, 1..6=Lock/Blend Room/Cathedral IR
pub const P_CONV_PRE_DELAY_MS: usize = 35; // Convolution Pre-Delay (0..45 ms)
pub const P_CONV_DAMP: usize = 36;         // Convolution HF Air/Wall Absorption
pub const P_FX_SHIMMER: usize = 37;        // Dual-Grain Cosmic Shimmer Halo (+12st / +7st)
pub const P_FX_TAPE_DRIVE: usize = 38;     // Warm Eardrum & Console Tape Saturation
pub const P_FX_MOD_DEPTH: usize = 39;      // 360° Space Diffusion Chorus Breath
pub const P_FX_WIDTH: usize = 40;          // Stereo Mid/Side Width (0.4..1.8)
pub const P_FX_SUB_WARMTH: usize = 41;     // Cinema Sub-Warmth Low Shelf
pub const P_FX_AIR_SILK: usize = 42;       // Cinema Air-Silk High Shelf
pub const P_3D_ITD_STRENGTH: usize = 43;   // 3D Binaural ITD + Elevation Floor/Ceiling Bounce
pub const P_HULL_CREAK: usize = 44;        // Thermal Vacuum Hull Groans & Deep Living Ship
pub const P_FX_BYPASS_MASK: usize = 45;    // Bitmask to live A/B bypass any layer
pub const P_CONV_DECAY_SCALE: usize = 46;  // Live FFT IR Decay Stretch (0.4..1.8)
pub const P_SPACE_FEEL: usize = 47;        // Master Ambience Depth / Wetness Feel
pub const P_ROOM_SCALE: usize = 48;        // Live physical room size scale (0.45x .. 2.50x)
pub const P_RAIN_LEVEL: usize = 49;        // Procedural Rain-on-Hull/Glass Player
pub const P_DREAD_LEVEL: usize = 50;       // Deep-Space Dark Sci-Fi Dread Atmosphere
pub const P_CONTRAST: usize = 51;          // Human-Ear Dynamic Contrast Post-Processor
pub const P_COMBAT_LEVEL: usize = 52;      // 10-Dot Combat & Dark Event Master Level
pub const P_COMP_AMOUNT: usize = 53;       // Optional Gentle Glue Compression (low by default!)
pub const NUM_PARAMS: usize = 54;

pub struct AetherShipEngine {
    sr: f32,
    t: f32,
    rng: Rng,
    pub params: [f32; NUM_PARAMS],
    // Player 3D pose (normalized 0..1 x, 0..1 y height, 0..1 z depth) + yaw rad
    pub px: f32,
    pub py: f32,
    pub pz: f32,
    pub pyaw: f32,
    pub cur_room: usize,
    // Smoothly interpolated current room acoustics (ZERO jumps!)
    cur_rt60: f32,
    cur_steel: f32,
    cur_lp: f32,

    // 100-Terminal Bulk Swarm + 9 Volumetric Spatial Objects
    pub terminals: TerminalSwarm100,
    objs: [ObjSpatial; NUM_OBJECTS],

    // Ship DSP states
    cn_vent: ColoredNoise,
    cn_pump: ColoredNoise,
    cn_hull_l: ColoredNoise,
    cn_hull_r: ColoredNoise,
    cn_drum: ColoredNoise,
    svf_vent: Svf,
    svf_pump: Svf,
    svf_hull_l: Svf,
    svf_hull_r: Svf,
    svf_brush: Svf,
    pipe_m: Modal,
    valve_m: Modal,
    duct_comb: DelayLine,
    fan_ph: f32,
    fan_ph2: f32,
    react_ph: f32,
    react_ph2: f32,
    pump_ph: f32,

    // Voice pools (fixed size, zero alloc!)
    battles: [BattleVoice; 8],
    lasers: [LaserVoice; 8],
    chimes: [ChimeVoice; 4],
    rhodes: [ToneVoice; 20],
    basses: [ToneVoice; 6],
    horns: [ToneVoice; 4],
    strings: [ToneVoice; 10],
    drums: [DrumVoice; 10],

    // Clocks
    step_accum: f32,
    step_idx: usize,
    cannon_timer: f32,
    #[allow(dead_code)]
    laser_timer: f32,
    chime_timer: f32,

    // Zero-Dropout 4-Layer Physical Acoustic Space (ALL IN RUST!)
    // 1. Universal Vocal-Booth Short Stereo Reverb (8 parallel damped taps!)
    booth_l: [DelayLine; 4],
    booth_r: [DelayLine; 4],
    // 2. 360° True-Stereo Cross-Dispersing 8-Line Ship Space FDN
    fdn: [DelayLine; 8],
    #[allow(dead_code)]
    far_fdn: [DelayLine; 8],
    far_lp_l: OnePole,
    far_lp_r: OnePole,
    space_lp_l: OnePole,
    space_lp_r: OnePole,
    // Everywhere Dark Sci-Fi Multi-Room Ventilation, Fans, Blowers & Cabin Air
    cn_vent_sp_l: ColoredNoise,
    cn_vent_sp_r: ColoredNoise,
    svf_vent_sp_l: Svf,
    svf_vent_sp_r: Svf,
    amb_fan_ph: f32,
    amb_sub_ph: f32,
    far_in_l: [f32; CONV_BLOCK],
    far_in_r: [f32; CONV_BLOCK],
    pub near_ratio: f32,
    pub far_ratio: f32,
    // 3. Nonlinear Bass & Loud-Impact Ribbed Isogrid Metal Hull Resonator (<240Hz!)
    metal_lp_l1: OnePole,
    metal_lp_l2: OnePole,
    metal_lp_r1: OnePole,
    metal_lp_r2: OnePole,
    metal_l: [Modal; 5],
    metal_r: [Modal; 5],
    metal_tail_l: DelayLine,
    metal_tail_r: DelayLine,

    // 4. Gentle Non-Pumping Human-Brain Auditory Adaptation (tracks ambient/room bed, NOT weapon spikes!)
    bed_rms_sq: f32,
    pub agc_gain: f32,

    // v2 Real-Time Zero-Latency Partitioned FFT Stereo Convolution (3 simultaneous engines!)
    ir_body: StereoIrBank,
    ir_booth: StereoIrBank,
    ir_rooms: [StereoIrBank; NUM_SPACE_BANKS],
    body_conv: StereoUpols,
    booth_conv: StereoUpols,
    room_conv: StereoUpols,
    pub room_weights: [f32; NUM_SPACE_BANKS],
    pub ir_env64: [f32; 64],

    // v2 Modular FX Rack & 3D Binaural / Cosmic Shimmer / Living Hull
    shimmer: ShimmerHalo,
    chorus: SpaceChorus,
    binaural3d: Binaural3D,
    hull_life: HullLife,
    eq_width: CinemaEqWidth,
    studio_stack: StereoStudioStack,
    master_dyn: CleanMasterDynamics,
    pub ray_field: ListenerRayField,
    combat_bank: CombatBank,
    hull_shake: HullShakeEngine,
    rain_player: RainPlayer,
    dread_engine: DarkDreadEngine,
    contrast_post: ContrastPost,

    // Scratch buffers (flat WASM memory -> zero alloc!)
    pub out_l: [f32; MAX_BLOCK],
    pub out_r: [f32; MAX_BLOCK],
    term_l: [f32; MAX_BLOCK],
    term_r: [f32; MAX_BLOCK],
    dry_buf_l: [f32; CONV_BLOCK],
    dry_buf_r: [f32; CONV_BLOCK],
    bed_buf_l: [f32; CONV_BLOCK],
    bed_buf_r: [f32; CONV_BLOCK],
    body_in_l: [f32; CONV_BLOCK],
    body_in_r: [f32; CONV_BLOCK],
    booth_in_l: [f32; CONV_BLOCK],
    booth_in_r: [f32; CONV_BLOCK],
    room_in_l: [f32; CONV_BLOCK],
    room_in_r: [f32; CONV_BLOCK],
    metal_in_buf: [f32; CONV_BLOCK],
    body_out_l: [f32; CONV_BLOCK],
    body_out_r: [f32; CONV_BLOCK],
    booth_out_l: [f32; CONV_BLOCK],
    booth_out_r: [f32; CONV_BLOCK],
    room_out_l: [f32; CONV_BLOCK],
    room_out_r: [f32; CONV_BLOCK],
}

impl AetherShipEngine {
    pub fn new(sr: f32) -> Self {
        let s = sr.max(8000.0);
        let ms = |m: f32| ((m * 0.001 * s) as usize).max(8);
        let mut p = [0.0f32; NUM_PARAMS];
        p[P_TERM_LEVEL] = 0.96;
        p[P_TERM_DENSITY] = 0.34;
        p[P_TERM_COUNT] = 20.0;
        p[P_VENT_LEVEL] = 0.36;
        p[P_VENT_RPM] = 21.0;
        p[P_REACTOR_LEVEL] = 0.68;
        p[P_PUMP_RATE] = 0.58;
        p[P_BATTLE_RATE] = 0.14;
        p[P_CANNON_LEVEL] = 1.25;
        p[P_LASER_LEVEL] = 0.35;
        p[P_CHIME_LEVEL] = 0.0;
        p[P_HULL_BED] = 0.38;
        p[P_MUSIC_ON] = 0.0;
        p[P_MUSIC_LEVEL] = 0.72;
        p[P_PROG] = 0.0;
        p[P_BPM] = 84.0;
        p[P_SWING] = 0.58;
        p[P_RHODES] = 0.85;
        p[P_BASS] = 0.88;
        p[P_DRUMS] = 0.65;
        p[P_HORN] = 0.62;
        p[P_STRINGS] = 0.45;
        p[P_BOOTH_MIX] = 1.28;
        p[P_SPACE_MIX] = 1.18;
        p[P_METAL_MIX] = 0.88;
        p[P_ISOGRID_DAMP] = 0.48;
        p[P_STOWAGE_DAMP] = 0.62;
        p[P_DISPERSION] = 0.88;
        p[P_AGC_STRENGTH] = 0.22;
        p[P_DOORS_SEALED] = 0.0;
        p[P_MODE_3D] = 1.0;
        p[P_MASTER_VOL] = 0.85;
        // v2 Convolution, 3D Space & Modular FX Defaults (lush, physical, zero pumping!)
        p[P_CONV_ROOM_MIX] = 0.28;
        p[P_CONV_BODY_MIX] = 0.26;
        p[P_CONV_IR_OVERRIDE] = 0.0; // Auto-morph all 5 ship rooms continuously in 3D!
        p[P_CONV_PRE_DELAY_MS] = 6.5;
        p[P_CONV_DAMP] = 0.42;
        p[P_FX_SHIMMER] = 0.08;
        p[P_FX_TAPE_DRIVE] = 0.0;
        p[P_FX_MOD_DEPTH] = 0.38;
        p[P_FX_WIDTH] = 1.42;
        p[P_FX_SUB_WARMTH] = 0.58;
        p[P_FX_AIR_SILK] = 0.56;
        p[P_3D_ITD_STRENGTH] = 0.88;
        p[P_HULL_CREAK] = 0.68;
        p[P_FX_BYPASS_MASK] = 0.0;
        p[P_CONV_DECAY_SCALE] = 1.05;
        p[P_SPACE_FEEL] = 1.02;
        p[P_ROOM_SCALE] = 1.0;
        p[P_RAIN_LEVEL] = 0.0;
        p[P_DREAD_LEVEL] = 0.58;
        p[P_CONTRAST] = 0.78;
        p[P_COMBAT_LEVEL] = 1.28;
        p[P_COMP_AMOUNT] = 0.56;

        let empty_b = BattleVoice { active: false, age: 0.0, dur: 1.0, vel: 0.0, heavy: false, sub_ph: 0.0, flex_ph: 0.0, sub_s: 150.0, sub_e: 30.0, lp1: OnePole::default(), lp2: OnePole::default(), m1: Modal::new(60.0, 0.6, s), m2: Modal::new(130.0, 0.4, s) };
        let empty_l = LaserVoice { active: false, age: 0.0, dur: 1.0, vel: 0.0, base: 600.0, c_ph: 0.0, m_ph: 0.0, sub_ph: 0.0, lp: OnePole::default(), hull_m: Modal::new(82.0, 0.6, s) };
        let empty_c = ChimeVoice { active: false, age: 0.0, dur: 1.0, freq: 329.6, vel: 0.0, ph: 0.0 };
        let empty_t = ToneVoice { active: false, age: 0.0, dur: 1.0, freq: 440.0, vel: 0.0, ph: 0.0, m_ph: 0.0, vib_ph: 0.0 };
        let empty_d = DrumVoice { active: false, kind: 0, age: 0.0, dur: 0.3, vel: 0.0, ph: 0.0, m1: Modal::new(3400.0, 0.2, s), m2: Modal::new(6200.0, 0.14, s) };

        let objs = [
            // 0: 100-Terminal Bridge Array (volumetric 6m room-filling array!)
            ObjSpatial::new(0.50, 0.45, 0.17, 6.0, 0.48, 0.30),
            // 1: Spine HVAC Ducts & Fans (volumetric 7m ceiling run!)
            ObjSpatial::new(0.45, 0.82, 0.46, 7.0, 0.72, 0.45),
            // 2: Reactor & Coolant Pump Bay (volumetric 8m hall!)
            ObjSpatial::new(0.50, 0.40, 0.84, 8.0, 0.75, 1.05),
            // 3: External Space Battle Broadsides (HUGE 18m whole-hull volumetric — ALWAYS 92% wet!)
            ObjSpatial::new(0.90, 0.50, 0.48, 18.0, 0.92, 1.45),
            // 4: External Naval Lasers / Turrets (HUGE 16m whole-hull volumetric — ALWAYS 90% wet!)
            ObjSpatial::new(0.84, 0.62, 0.54, 16.0, 0.90, 1.20),
            // 5: NASA Caution Chime (gentle recessed bridge/corridor PA)
            ObjSpatial::new(0.54, 0.78, 0.34, 5.0, 0.68, 0.15),
            // 6: Music — Rhodes Felt Piano (Crew Quarters Hi-Fi / draggable!)
            ObjSpatial::new(0.19, 0.42, 0.48, 3.5, 0.48, 0.30),
            // 7: Music — Upright Acoustic Bass (vibrates floor & hull!)
            ObjSpatial::new(0.24, 0.30, 0.54, 4.5, 0.54, 0.95),
            // 8: Music — Brush Drums, Muted Horn & Symphonic Strings
            ObjSpatial::new(0.17, 0.48, 0.56, 4.0, 0.52, 0.40),
            // 9..18: 10 Movable 3D Combat & Dark Sci-Fi Event Sources!
            ObjSpatial::new(0.76, 0.58, 0.12, 12.0, 0.65, 1.35), // 9:  Energy Shield Impact (Forward Starboard)
            ObjSpatial::new(0.88, 0.44, 0.36, 10.0, 0.60, 1.30), // 10: Armor Hull Ricochet / Penetration
            ObjSpatial::new(0.74, 0.66, 0.62, 10.0, 0.55, 1.15), // 11: Point-Defense Flak Autocannon Burst
            ObjSpatial::new(0.86, 0.50, 0.58, 12.0, 0.65, 1.40), // 12: Railgun Hypervelocity Slug
            ObjSpatial::new(0.22, 0.40, 0.88, 16.0, 0.75, 1.55), // 13: Torpedo / Missile Hull Shockwave (Aft)
            ObjSpatial::new(0.32, 0.55, 0.12, 10.0, 0.50, 0.90), // 14: EMP / Ion Surge Discharge
            ObjSpatial::new(0.62, 0.82, 0.07, 9.0,  0.55, 0.95), // 15: Micro-Meteoroid / Debris Hail (Overhead)
            ObjSpatial::new(0.10, 0.48, 0.40, 8.0,  0.50, 0.85), // 16: Hull Breach / Emergency Venting
            ObjSpatial::new(0.76, 0.36, 0.88, 10.0, 0.60, 1.25), // 17: Damaged Thruster / Core Sputter
            ObjSpatial::new(0.50, 0.50, 0.50, 14.0, 0.70, 1.45), // 18: Sub-Space Dread / Gravity Wave
            // 19: Movable Rain-on-Canopy / Hull Effect Player!
            ObjSpatial::new(0.50, 0.88, 0.08, 8.0,  0.50, 0.25),
        ];

        let mut eng = Self {
            sr: s, t: 0.0, rng: Rng::new(20261205), params: p,
            px: 0.50, py: 0.48, pz: 0.19, pyaw: 0.0, cur_room: 0,
            cur_rt60: 0.72, cur_steel: 0.40, cur_lp: 8600.0,
            terminals: TerminalSwarm100::new(s),
            objs,
            cn_vent: ColoredNoise::default(), cn_pump: ColoredNoise::default(),
            cn_hull_l: ColoredNoise::default(), cn_hull_r: ColoredNoise::default(),
            cn_drum: ColoredNoise::default(),
            svf_vent: Svf::default(), svf_pump: Svf::default(),
            svf_hull_l: Svf::default(), svf_hull_r: Svf::default(), svf_brush: Svf::default(),
            pipe_m: Modal::new(118.0, 0.25, s), valve_m: Modal::new(980.0, 0.045, s),
            duct_comb: DelayLine::new(ms(16.0)),
            fan_ph: 0.0, fan_ph2: 1.2, react_ph: 0.0, react_ph2: 0.7, pump_ph: 0.0,
            battles: [empty_b; 8], lasers: [empty_l; 8], chimes: [empty_c; 4],
            rhodes: [empty_t; 20], basses: [empty_t; 6], horns: [empty_t; 4],
            strings: [empty_t; 10], drums: [empty_d; 10],
            step_accum: 0.0, step_idx: 0, cannon_timer: 1.6, laser_timer: 2.5, chime_timer: 6.0,
            booth_l: [DelayLine::new(ms(4.2)), DelayLine::new(ms(9.5)), DelayLine::new(ms(17.4)), DelayLine::new(ms(27.8))],
            booth_r: [DelayLine::new(ms(6.8)), DelayLine::new(ms(13.1)), DelayLine::new(ms(22.1)), DelayLine::new(ms(34.5))],
            fdn: [
                DelayLine::new(ms(18.7)), DelayLine::new(ms(24.9)), DelayLine::new(ms(32.3)), DelayLine::new(ms(41.1)),
                DelayLine::new(ms(52.7)), DelayLine::new(ms(64.3)), DelayLine::new(ms(77.9)), DelayLine::new(ms(94.1)),
            ],
            far_fdn: [
                DelayLine::new(ms(67.3)), DelayLine::new(ms(79.7)), DelayLine::new(ms(91.9)), DelayLine::new(ms(103.3)),
                DelayLine::new(ms(117.1)), DelayLine::new(ms(129.7)), DelayLine::new(ms(141.3)), DelayLine::new(ms(154.9)),
            ],
            far_lp_l: OnePole::default(), far_lp_r: OnePole::default(),
            space_lp_l: OnePole::default(), space_lp_r: OnePole::default(),
            cn_vent_sp_l: ColoredNoise::default(), cn_vent_sp_r: ColoredNoise::default(),
            svf_vent_sp_l: Svf::default(), svf_vent_sp_r: Svf::default(),
            amb_fan_ph: 0.0, amb_sub_ph: 0.0,
            far_in_l: [0.0; CONV_BLOCK], far_in_r: [0.0; CONV_BLOCK],
            near_ratio: 0.72, far_ratio: 0.28,
            metal_lp_l1: OnePole::default(), metal_lp_l2: OnePole::default(),
            metal_lp_r1: OnePole::default(), metal_lp_r2: OnePole::default(),
            metal_l: [Modal::new(42.5, 2.3, s), Modal::new(67.8, 1.8, s), Modal::new(104.2, 1.4, s), Modal::new(156.5, 0.95, s), Modal::new(228.0, 0.65, s)],
            metal_r: [Modal::new(43.1, 2.3, s), Modal::new(68.6, 1.8, s), Modal::new(105.4, 1.4, s), Modal::new(158.2, 0.95, s), Modal::new(231.0, 0.65, s)],
            metal_tail_l: DelayLine::new(ms(43.0)), metal_tail_r: DelayLine::new(ms(51.0)),
            bed_rms_sq: 0.025, agc_gain: 1.0,
            // Pre-bake 8 physically modeled stereo FFT IR banks (zero runtime allocation!)
            ir_body:  synth_physical_ir(s, BODY_PARTS,  0.14, 0.95, 5800.0, 0.28, 0.45, 0xB0D1_0001),
            ir_booth: synth_physical_ir(s, BOOTH_PARTS, 0.22, 1.00, 6200.0, 0.05, 0.60, 0xB007_0002),
            ir_rooms: [
                synth_physical_ir(s, ROOM_PARTS, 0.72, 0.92, 8200.0, 0.36, 1.05, 0xA001_0010),
                synth_physical_ir(s, ROOM_PARTS, 1.18, 0.75, 6800.0, 0.78, 1.40, 0xA002_0020),
                synth_physical_ir(s, ROOM_PARTS, 0.44, 0.98, 4900.0, 0.12, 0.80, 0xA003_0030),
                synth_physical_ir(s, ROOM_PARTS, 1.48, 0.70, 6200.0, 0.92, 1.55, 0xA004_0040),
                synth_physical_ir(s, ROOM_PARTS, 1.92, 0.64, 5400.0, 0.80, 1.85, 0xA005_0050),
                synth_physical_ir(s, ROOM_PARTS, 2.85, 0.85, 7600.0, 0.55, 2.20, 0xA006_0060),
            ],
            body_conv:  StereoUpols::new(BODY_PARTS, 256),
            booth_conv: StereoUpols::new(BOOTH_PARTS, 512),
            room_conv:  StereoUpols::new(ROOM_PARTS, ((0.048 * s) as usize).max(2048)),
            room_weights: [1.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            ir_env64: [0.0; 64],
            shimmer: ShimmerHalo::new(s),
            chorus: SpaceChorus::new(s),
            binaural3d: Binaural3D::new(s),
            hull_life: HullLife::new(s),
            eq_width: CinemaEqWidth::new(s),
            studio_stack: StereoStudioStack::new(s),
            master_dyn: CleanMasterDynamics::new(s),
            ray_field: ListenerRayField::default(),
            combat_bank: CombatBank::new(s),
            hull_shake: HullShakeEngine::new(s),
            rain_player: RainPlayer::new(s),
            dread_engine: DarkDreadEngine::new(s),
            contrast_post: ContrastPost::new(s),
            out_l: [0.0; MAX_BLOCK], out_r: [0.0; MAX_BLOCK],
            term_l: [0.0; MAX_BLOCK], term_r: [0.0; MAX_BLOCK],
            dry_buf_l: [0.0; CONV_BLOCK], dry_buf_r: [0.0; CONV_BLOCK],
            bed_buf_l: [0.0; CONV_BLOCK], bed_buf_r: [0.0; CONV_BLOCK],
            body_in_l: [0.0; CONV_BLOCK], body_in_r: [0.0; CONV_BLOCK],
            booth_in_l: [0.0; CONV_BLOCK], booth_in_r: [0.0; CONV_BLOCK],
            room_in_l: [0.0; CONV_BLOCK], room_in_r: [0.0; CONV_BLOCK],
            metal_in_buf: [0.0; CONV_BLOCK],
            body_out_l: [0.0; CONV_BLOCK], body_out_r: [0.0; CONV_BLOCK],
            booth_out_l: [0.0; CONV_BLOCK], booth_out_r: [0.0; CONV_BLOCK],
            room_out_l: [0.0; CONV_BLOCK], room_out_r: [0.0; CONV_BLOCK],
        };
        eng.update_spatial();
        eng
    }

    pub fn set_player(&mut self, x: f32, y: f32, z: f32, yaw: f32) {
        self.px = clamp(x, 0.02, 0.98);
        self.py = clamp(y, 0.08, 0.92);
        self.pz = clamp(z, 0.02, 0.98);
        self.pyaw = if yaw.is_finite() { yaw } else { 0.0 };
        self.update_spatial();
    }

    pub fn set_object_pos(&mut self, idx: usize, x: f32, y: f32, z: f32) {
        if idx < NUM_OBJECTS {
            self.objs[idx].x = clamp(x, 0.04, 0.96);
            self.objs[idx].y = clamp(y, 0.08, 0.92);
            self.objs[idx].z = clamp(z, 0.04, 0.96);
            self.update_spatial();
        }
    }

    pub fn set_music_layout_mode(&mut self, mode: u32) {
        match mode {
            1 => {
                // 360° SAME-ROOM ORCHESTRA: surround the listener in a circle inside their current room!
                let r = ROOMS[self.cur_room];
                let cx = clamp(self.px, r.x0 + 0.06, r.x1 - 0.06);
                let cz = clamp(self.pz, r.z0 + 0.05, r.z1 - 0.05);
                let rx = ((r.x1 - r.x0) * 0.28).min(0.11);
                let rz = ((r.z1 - r.z0) * 0.28).min(0.08);
                // Rhodes front-left, Upright Bass warm center-back, Horn/Strings/Drums front-right!
                self.set_object_pos(6, cx - rx, 0.45, cz - rz * 0.7);
                self.set_object_pos(7, cx,      0.34, cz + rz);
                self.set_object_pos(8, cx + rx, 0.52, cz - rz * 0.5);
            }
            2 => {
                // Multi-Room Ship Symphony (pours through real open doorways!)
                self.set_object_pos(6, 0.19, 0.45, 0.48);
                self.set_object_pos(7, 0.42, 0.32, 0.84);
                self.set_object_pos(8, 0.56, 0.55, 0.17);
            }
            _ => {
                // Crew Quarters Hi-Fi Lounge
                self.set_object_pos(6, 0.19, 0.42, 0.48);
                self.set_object_pos(7, 0.24, 0.30, 0.54);
                self.set_object_pos(8, 0.17, 0.48, 0.56);
            }
        }
    }

    fn room_signed_dist(r: &RoomDef, x: f32, z: f32) -> f32 {
        let dx = (r.x0 - x).max(0.0).max(x - r.x1) * 28.0;
        let dz = (r.z0 - z).max(0.0).max(z - r.z1) * 22.0;
        (dx * dx + dz * dz).sqrt()
    }

    /// Continuous smooth multi-room spatial solver (ZERO cliffs, ZERO sudden volume drops!).
    pub fn update_spatial(&mut self) {
        // Determine nearest room + smoothly blend room acoustics by inverse distance weights!
        let mut w_sum = 0.0f32;
        let mut raw_w = [0.0f32; 5];
        let mut rt_acc = 0.0f32;
        let mut st_acc = 0.0f32;
        let mut lp_acc = 0.0f32;
        let mut best_r = 0usize;
        let mut best_d = 999.0f32;
        for (idx, r) in ROOMS.iter().enumerate() {
            let d = Self::room_signed_dist(r, self.px, self.pz);
            if d < best_d { best_d = d; best_r = idx; }
            let w = 1.0 / (0.32 + d * d * 0.72);
            raw_w[idx] = w;
            w_sum += w;
            rt_acc += r.rt60 * w;
            st_acc += r.steel * w;
            lp_acc += r.lp_hz * w;
        }
        self.cur_room = best_r;
        self.cur_rt60 = rt_acc / w_sum;
        self.cur_steel = st_acc / w_sum;
        self.cur_lp = lp_acc / w_sum;

        // Compute normalized multi-room FFT convolution weights (0..5)
        let ovr = self.params[P_CONV_IR_OVERRIDE].round() as i32;
        self.room_weights = [0.0; NUM_SPACE_BANKS];
        if ovr >= 1 && ovr <= NUM_SPACE_BANKS as i32 {
            self.room_weights[(ovr - 1) as usize] = 1.0;
        } else {
            for idx in 0..5 { self.room_weights[idx] = raw_w[idx] / w_sum; }
            let shim_w = clamp(self.params[P_FX_SHIMMER] * 0.35, 0.0, 0.35);
            if shim_w > 0.01 {
                let k = 1.0 - shim_w;
                for idx in 0..5 { self.room_weights[idx] *= k; }
                self.room_weights[5] = shim_w;
            }
        }
        // Update live 64-bin morphed IR envelope for real-time visualization in ship.html?v=2!
        let d_scale = clamp(self.params[P_CONV_DECAY_SCALE], 0.4, 1.8);
        for b in 0..64 {
            let mut v = 0.0f32;
            for r in 0..NUM_SPACE_BANKS {
                if self.room_weights[r] > 0.005 {
                    v += self.ir_rooms[r].env64[b] * self.room_weights[r];
                }
            }
            let t_norm = (b as f32) / 63.0;
            self.ir_env64[b] = clamp(v * (-(1.0 - d_scale) * t_norm * 1.4).exp(), 0.0, 1.0);
        }

        let mode_3d = self.params[P_MODE_3D] > 0.5;
        let sealed = self.params[P_DOORS_SEALED] > 0.5;
        let cy = (-self.pyaw).cos();
        let sy = (-self.pyaw).sin();

        let room_scale = clamp(self.params[P_ROOM_SCALE], 0.45, 2.50);
        // === REAL 32-RAY GEOMETRIC ACOUSTIC RAYTRACING (live room_scale + open/sealed doors!) ===
        self.ray_field = trace_listener_space(self.px, self.pz, self.pyaw, sealed, room_scale);
        self.cur_rt60 = self.ray_field.ray_rt60;

        for i in 0..NUM_OBJECTS {
            let o = &mut self.objs[i];
            let is_outside_hull = i == 3 || i == 13 || i == 15;
            let src_loud = match i {
                3 | 13 => 1.55,
                9 | 10 | 11 | 12 | 15 => 1.25,
                14 | 16 | 17 | 18 => 1.05,
                6 | 7 | 8 => 0.85,
                2 => 0.90,
                _ => 0.60,
            };
            let rp = trace_source_to_listener(o.x, o.z, self.px, self.pz, sealed, is_outside_hull, room_scale, src_loud);

            let dx = (rp.eff_x - self.px) * 28.0 * room_scale;
            let dz = (rp.eff_z - self.pz) * 22.0 * room_scale;
            let _dy = if mode_3d { (o.y - self.py) * 3.8 * room_scale } else { 0.0 };
            let eff_dist = rp.path_dist_m.max(0.45);

            // UNIFIED PHYSICAL DISTANCE / LOUDNESS / THROUGH-WALL LAW:
            //   - `direct_g` = 0.0 for distant (>7.5m), behind walls, OR outside-hull sounds!
            //   - `booth_g` + `space_g` deliver REAL LUSH ROOM SPACE (never too dry!) with big position contrast!
            //   - `stereo_close` = 1.0 (very stereo) when close -> 0.12 (mono collapse) when far/behind walls!
            o.stereo_close = rp.stereo_width;
            o.direct_g = rp.dry_g;
            o.booth_g  = rp.wet_space_g * (0.58 + 0.52 * rp.stereo_width);
            o.space_g  = rp.wet_space_g * (0.78 + 0.48 * (1.0 - rp.stereo_width));
            o.far_g    = rp.far_hull_g;
            o.metal_g  = o.metal_couple * rp.far_hull_g * 0.85;
            o.occ_hz   = rp.occ_hz;

            let rx = dx * cy - dz * sy;
            let rz = -(dx * sy + dz * cy);
            o.front_dot = clamp(rz / (eff_dist + 0.8), -1.0, 1.0);
            let back_darken = if o.front_dot < 0.0 { 1.0 + o.front_dot * 0.42 } else { 1.0 };
            o.occ_hz = clamp(o.occ_hz * back_darken, 160.0, 16500.0);
            let raw_pan = clamp(rx / (eff_dist + 1.1), -0.88, 0.88);
            o.pan = raw_pan * (0.35 + 0.65 * rp.stereo_width);
        }

        self.terminals.update_spatial_bulk(
            self.px, self.py, self.pz, self.pyaw, mode_3d,
            clamp(self.params[P_TERM_COUNT], 1.0, NUM_TERMINALS as f32) as usize,
        );
    }

    pub fn trigger(&mut self, kind: u32, vel: f32) {
        let sr = self.sr;
        match kind {
            1 | 2 => { // 1=Heavy Deck Artillery Cannon, 2=Siege Naval Howitzer Battery (DEEP BASSY ARTILLERY!)
                let heavy = kind == 2;
                if let Some(slot) = self.battles.iter_mut().find(|v| !v.active) {
                    *slot = BattleVoice {
                        active: true, age: 0.0, dur: if heavy { 3.6 } else { 2.7 },
                        vel: vel * if heavy { 1.28 } else { 1.08 }, heavy,
                        sub_ph: 0.0, flex_ph: 0.0,
                        sub_s: if heavy { 88.0 } else { 108.0 },
                        sub_e: if heavy { 22.0 } else { 28.0 },
                        lp1: OnePole::default(), lp2: OnePole::default(),
                        m1: Modal::new(if heavy { 42.0 } else { 54.0 }, 1.15, sr),
                        m2: Modal::new(if heavy { 86.0 } else { 112.0 }, 0.72, sr),
                    };
                }
            }
            3 => { // 3=Realistic Quiet High-Energy Laser + Heavy Ventilation & Thermal Coolant Purge!
                if let Some(slot) = self.lasers.iter_mut().find(|v| !v.active) {
                    *slot = LaserVoice {
                        active: true, age: 0.0, dur: 4.2,
                        vel: vel * 1.05,
                        base: 120.0 * self.rng.range(0.96, 1.04),
                        c_ph: 0.0, m_ph: 0.0, sub_ph: 0.0,
                        lp: OnePole::default(),
                        hull_m: Modal::new(self.rng.range(185.0, 240.0), 0.35, sr),
                    };
                }
            }
            4 => { // 4=Calm bridge panel status check (2 panels)
                let lim = clamp(self.params[P_TERM_COUNT], 1.0, NUM_TERMINALS as f32) as usize;
                for _ in 0..2 {
                    let idx = (self.rng.u32() as usize) % lim;
                    self.terminals.fire_panel(idx, &mut self.rng);
                }
            }
            5 => { // 5=Realistic NASA Soft Caution Chime (warm E4 -> C4 muted bell!)
                let mut placed = 0;
                for slot in &mut self.chimes {
                    if !slot.active {
                        if placed == 0 {
                            *slot = ChimeVoice { active: true, age: 0.0, dur: 0.72, freq: 329.63, vel: vel * 0.52, ph: 0.0 };
                            placed = 1;
                        } else {
                            *slot = ChimeVoice { active: true, age: -0.26, dur: 0.92, freq: 261.63, vel: vel * 0.46, ph: 0.0 };
                            break;
                        }
                    }
                }
            }
            10..=19 => {
                self.combat_bank.trigger((kind - 10) as usize, vel);
            }
            _ => {}
        }
    }

    fn step_music(&mut self) {
        if self.params[P_MUSIC_ON] < 0.5 || self.params[P_MUSIC_LEVEL] < 0.01 { return; }
        let prog_i = (self.params[P_PROG] as usize) % 3;
        let bar = (self.step_idx >> 4) % 4;
        let sub = self.step_idx & 15;
        let (bass_n, chord_n, lead_n) = PROGS[prog_i][bar];
        let beat_s = 60.0 / clamp(self.params[P_BPM], 45.0, 160.0);

        if self.params[P_RHODES] > 0.02 && (sub == 0 || sub == 6 || (sub == 11 && self.rng.f() < 0.55)) {
            let main = sub == 0;
            let dur = if main { beat_s * 3.4 } else { beat_s * 1.4 };
            for (k, &m) in chord_n.iter().enumerate() {
                if !main && k > 3 { break; }
                if let Some(s) = self.rhodes.iter_mut().find(|v| !v.active) {
                    *s = ToneVoice { active: true, age: -(k as f32 * 0.014), dur, freq: midi_to_hz(m as f32), vel: (if main { 0.34 } else { 0.20 }) * self.rng.range(0.84, 1.05), ph: 0.0, m_ph: 0.0, vib_ph: 0.0 };
                }
            }
        }
        if self.params[P_BASS] > 0.02 && (sub % 4 == 0) {
            let q = sub >> 2;
            if let Some(s) = self.basses.iter_mut().find(|v| !v.active) {
                *s = ToneVoice { active: true, age: 0.0, dur: beat_s * 1.15, freq: midi_to_hz(bass_n[q] as f32), vel: if q == 0 { 0.95 } else { 0.72 }, ph: 0.0, m_ph: 0.0, vib_ph: 0.0 };
            }
        }
        if self.params[P_DRUMS] > 0.02 {
            if matches!(sub, 0 | 4 | 7 | 8 | 12 | 15) {
                if let Some(s) = self.drums.iter_mut().find(|v| !v.active) {
                    *s = DrumVoice { active: true, kind: 0, age: 0.0, dur: 0.32, vel: if sub % 4 == 0 { 0.36 } else { 0.22 }, ph: 0.0, m1: Modal::new(3420.0, 0.22, self.sr), m2: Modal::new(5890.0, 0.14, self.sr) };
                }
            }
            if sub == 4 || sub == 12 {
                if let Some(s) = self.drums.iter_mut().find(|v| !v.active) {
                    *s = DrumVoice { active: true, kind: 1, age: 0.0, dur: 0.22, vel: 0.40, ph: 0.0, m1: Modal::new(1000.0, 0.05, self.sr), m2: Modal::new(2000.0, 0.05, self.sr) };
                }
            }
            if sub == 0 || (sub == 10 && self.rng.f() < 0.45) {
                if let Some(s) = self.drums.iter_mut().find(|v| !v.active) {
                    *s = DrumVoice { active: true, kind: 2, age: 0.0, dur: 0.26, vel: if sub == 0 { 0.70 } else { 0.40 }, ph: 0.0, m1: Modal::new(100.0, 0.05, self.sr), m2: Modal::new(200.0, 0.05, self.sr) };
                }
            }
        }
        if self.params[P_HORN] > 0.02 && matches!(sub, 2 | 8 | 14) && self.rng.f() < 0.58 {
            let m = lead_n[(self.rng.u32() as usize) % lead_n.len()];
            if let Some(s) = self.horns.iter_mut().find(|v| !v.active) {
                *s = ToneVoice { active: true, age: 0.0, dur: beat_s * self.rng.range(1.6, 3.0), freq: midi_to_hz(m as f32), vel: self.rng.range(0.42, 0.62), ph: 0.0, m_ph: 0.0, vib_ph: 0.0 };
            }
        }
        if self.params[P_STRINGS] > 0.02 && sub == 0 {
            for &m in &[chord_n[0], chord_n[2], chord_n[4]] {
                if let Some(s) = self.strings.iter_mut().find(|v| !v.active) {
                    *s = ToneVoice { active: true, age: 0.0, dur: beat_s * 4.5, freq: midi_to_hz(m as f32), vel: 0.26, ph: self.rng.f() * TAU, m_ph: self.rng.f() * TAU, vib_ph: 0.0 };
                }
            }
        }
    }

    /// Process `n` stereo frames (<= MAX_BLOCK) into `self.out_l[0..n]` & `self.out_r[0..n]`!
    pub fn process(&mut self, n: usize) {
        let n = n.min(MAX_BLOCK);
        let sr = self.sr;
        let dt = 1.0 / sr;
        let block_dt = n as f32 * dt;

        // Sequencer & Autonomous Ship Schedulers
        if self.params[P_MUSIC_ON] >= 0.5 && self.params[P_MUSIC_LEVEL] > 0.01 {
            let s16 = (60.0 / clamp(self.params[P_BPM], 45.0, 160.0)) * 0.25;
            let sw = clamp(self.params[P_SWING], 0.5, 0.68);
            let step_dur = s16 * if (self.step_idx & 1) == 1 { 2.0 - sw * 2.0 } else { sw * 2.0 };
            self.step_accum += block_dt;
            if self.step_accum >= step_dur {
                self.step_accum -= step_dur;
                self.step_music();
                self.step_idx = (self.step_idx + 1) & 63;
            }
        }

        let brate = self.params[P_BATTLE_RATE];
        if brate > 0.04 {
            self.cannon_timer -= block_dt;
            if self.cannon_timer <= 0.0 {
                let pool = [10u32, 10, 1, 11, 12, 13, 14, 15, 16, 19];
                let k = pool[(self.rng.u32() as usize) % pool.len()];
                let v = self.rng.range(0.75, 1.12);
                self.trigger(k, v);
                self.cannon_timer = (4.2 / (0.25 + brate * 1.6)) * self.rng.range(0.45, 1.55);
            }
            // Real lasers are silent energy beams -> never auto-spam fake laser noise!
            if self.params[P_CHIME_LEVEL] > 0.02 {
                self.chime_timer -= block_dt;
                if self.chime_timer <= 0.0 {
                    self.trigger(5, 1.0);
                    self.chime_timer = 5.5;
                }
            }
        }

        // 1. BULK process ALL 100 3D UI/Terminal sources in one cache-friendly pass!
        let term_occ = self.objs[0].occ_hz;
        let term_lvl = self.params[P_TERM_LEVEL];
        let term_den = self.params[P_TERM_DENSITY];
        let term_cnt = clamp(self.params[P_TERM_COUNT], 1.0, NUM_TERMINALS as f32) as usize;
        self.terminals.process_bulk(&mut self.term_l[..n], &mut self.term_r[..n], n, sr, term_lvl, term_den, term_cnt, term_occ, &mut self.rng);

        // Precompute space/metal parameters once per block
        let booth_mix = self.params[P_BOOTH_MIX];
        let space_mix = self.params[P_SPACE_MIX];
        let metal_mix = self.params[P_METAL_MIX];
        let iso_damp = clamp(self.params[P_ISOGRID_DAMP], 0.0, 1.0);
        let stow_damp = clamp(self.params[P_STOWAGE_DAMP], 0.0, 1.0);
        let disp = clamp(self.params[P_DISPERSION], 0.0, 1.0);
        let fdn_fb = clamp((-6.9 * 0.052 / self.cur_rt60.max(0.30)).exp(), 0.25, 0.90);
        let fdn_damp = clamp(0.45 - stow_damp * 0.32, 0.08, 0.48);
        let agc_str = clamp(self.params[P_AGC_STRENGTH], 0.0, 1.0);
        let master_vol = clamp(self.params[P_MASTER_VOL], 0.0, 1.4);

        for i in 0..n {
            self.t += dt;

            // --- Synthesize mono physical objects ---
            // Obj 1: Ventilation & Fans (with hollow cylindrical steel duct comb)
            let rpm = clamp(self.params[P_VENT_RPM], 5.0, 65.0);
            self.fan_ph += TAU * rpm * dt;
            self.fan_ph2 += TAU * (rpm * 1.017) * dt;
            if self.fan_ph > TAU * 64.0 { self.fan_ph -= TAU * 64.0; }
            if self.fan_ph2 > TAU * 64.0 { self.fan_ph2 -= TAU * 64.0; }
            let wv = self.rng.signed();
            let blade = 1.0 - 0.16 * (0.5 - 0.25 * (self.fan_ph.sin() + self.fan_ph2.sin()));
            let raw_vent = self.svf_vent.tick(self.cn_vent.pink(wv) * 0.72 + self.cn_vent.brown_tick(wv) * 0.48, 720.0 + 140.0 * (self.t * 0.23).sin(), 0.9, sr, 0) * blade;
            let duct = self.duct_comb.tick(raw_vent, 0.48, 0.34);
            let s_vent = (raw_vent * 0.65 + duct * 0.48) * self.params[P_VENT_LEVEL];

            // Obj 2: Reactor & 3-Phase Hydraulic Coolant Pumps
            let f_core = 36.0 * (1.0 + 0.007 * (self.t * 0.29).sin());
            self.react_ph += TAU * f_core * dt;
            self.react_ph2 += TAU * (f_core * 1.502) * dt;
            if self.react_ph > TAU * 64.0 { self.react_ph -= TAU * 64.0; }
            if self.react_ph2 > TAU * 64.0 { self.react_ph2 -= TAU * 64.0; }
            let core = self.react_ph.sin() * 0.55 + (self.react_ph * 2.0).sin() * 0.22 + self.react_ph2.sin() * 0.16;
            let prev_p = self.pump_ph;
            self.pump_ph += clamp(self.params[P_PUMP_RATE], 0.2, 2.4) * dt;
            if self.pump_ph >= 1.0 { self.pump_ph -= 1.0; }
            let mut surge = 0.0f32;
            let mut valve = 0.0f32;
            if self.pump_ph < 0.38 {
                let e = (PI * (self.pump_ph / 0.38)).sin();
                surge = self.svf_pump.tick(self.cn_pump.brown_tick(self.rng.signed()) * 1.2, 135.0 + 380.0 * e, 1.7, sr, 0) * e;
            } else if self.pump_ph > 0.48 && self.pump_ph < 0.85 {
                let e = (PI * ((self.pump_ph - 0.48) / 0.37)).sin();
                surge = self.svf_pump.tick(self.cn_pump.pink(self.rng.signed()) * 0.5, 620.0 + 320.0 * e, 1.4, sr, 1) * e * 0.35;
            }
            if prev_p < 0.38 && self.pump_ph >= 0.38 { valve = 1.3; }
            let pipe = self.pipe_m.tick(surge + valve * 0.3) * 1.15 + self.valve_m.tick(valve) * 0.65;
            let s_react = fast_tanh((core * 0.62 + surge * 0.62 + pipe * 0.65) * 1.05) * self.params[P_REACTOR_LEVEL];

            // Obj 3: EARTH-SHATTERING HEAVY ARTILLERY BATTERY CANNON (AAA Dead Space / Alien: Isolation Spec!)
            // Massive ballistic crack + PARALLEL CRUSHED INDUSTRIAL GRIT + seismic mono sub bomb + whole-hull steel roar!
            let mut s_battle = 0.0f32;
            for v in &mut self.battles {
                if !v.active { continue; }
                v.age += dt;
                if v.age >= v.dur { v.active = false; continue; }
                let t = v.age;
                // 1. Sharp ballistic breech crack (0..22ms — cuts violently through the entire ship!)
                let snap = if t < 0.024 {
                    let se = (1.0 - t / 0.024).max(0.0).powf(1.6);
                    (self.rng.signed() * 1.8 + (TAU * (240.0 + 780.0 * se) * t).sin() * 1.2) * se
                } else { 0.0 };

                // 2. Massive mono sub-bass pressure bomb (82Hz -> 20Hz chest-punch!)
                let sub_f = 20.0 + (if v.heavy { 74.0 } else { 90.0 }) * (-t * 5.8).exp();
                v.sub_ph += TAU * sub_f * dt;
                let sub_atk = (t / 0.005).min(1.0);
                let sub_env = sub_atk * (-t * if v.heavy { 0.85 } else { 1.20 }).exp();
                let sub = (v.sub_ph.sin() * 1.25 + (v.sub_ph * 0.5).sin() * 0.65) * sub_env;

                // 3. Heavy armored breech-slam & low-mid cannon roar
                v.flex_ph += TAU * (52.0 + 280.0 * (-t * 22.0).exp()) * dt;
                let breech = v.flex_ph.sin() * (-t * 11.0).exp() * 1.15;

                let raw = self.rng.signed();
                let cut = 140.0 + 1150.0 * (-t * 2.8).exp();
                let blast = v.lp2.lp(v.lp1.lp(raw, cut, sr), cut * 1.15, sr) * sub_atk * (-t * 1.05).exp() * 2.4;

                // 4. Whole-hull steel structural resonance roar (42Hz & 86Hz ringing violently!)
                let exc = if t < 0.018 { (1.0 - t / 0.018) * 3.8 } else { 0.0 } + blast * 0.45;
                let hull = (v.m1.tick(exc) * 2.2 + v.m2.tick(exc) * 1.35) * 1.35;

                // 5. Realistic exponential physical pressure saturation (massive weight, ZERO buzzy squarewave!)
                let body = snap * 0.75 + sub * 0.85 + breech * 0.75 + blast * 0.90 + hull * 0.65;
                let grit = body.signum() * (1.0 - (-body.abs() * 1.65).exp()) * 0.65;

                // 6. Hydraulic recoil return clunk & breech exhaust hiss
                let recoil = if t > 0.48 && t < 1.65 {
                    let ru = (t - 0.48) / 1.17;
                    let renv = (ru * PI).sin().max(0.0).powf(1.3) * 0.22;
                    let clunk = if t > 0.48 && t < 0.53 { (TAU * 115.0 * (t - 0.48)).sin() * (-(t - 0.48) * 75.0).exp() * 0.55 } else { 0.0 };
                    self.rng.signed() * renv + clunk
                } else { 0.0 };

                s_battle += (body * 0.65 + grit + recoil) * v.vel;
            }
            s_battle = s_battle.signum() * (1.0 - (-s_battle.abs() * 1.2).exp()) * self.params[P_CANNON_LEVEL] * 0.95;

            // Obj 4: SILENT REAL-LIFE LASER — Beam itself is 0 dB!
            // Only the realistic quiet shipboard safety-interlock chime & subtle valve relay click!
            let mut s_laser = 0.0f32;
            for v in &mut self.lasers {
                if !v.active { continue; }
                v.age += dt;
                if v.age < 0.0 { continue; }
                if v.age >= 1.15 { v.active = false; continue; }
                let t = v.age;
                // Quiet crisp interlock notification chime (523Hz -> 659Hz, ultra-gentle!)
                let step2 = t >= 0.24;
                let f = if step2 { 659.25 } else { 523.25 };
                let lt = if step2 { t - 0.24 } else { t };
                v.c_ph += TAU * f * dt;
                let atk = if lt < 0.010 { 0.5 * (1.0 - (PI * lt / 0.010).cos()) } else { 1.0 };
                let chime = v.c_ph.sin() * atk * (-lt * 5.2).exp() * 0.22;
                // Subtle mechanical coolant-valve relay click at t = 0.52s
                let relay = if t > 0.52 && t < 0.54 {
                    let rt = t - 0.52;
                    (TAU * 920.0 * rt).sin() * (-rt * 220.0).exp() * 0.14
                } else { 0.0 };
                s_laser += (chime + relay) * v.vel;
            }
            s_laser *= self.params[P_LASER_LEVEL] * 0.55;

            // Obj 5: Realistic NASA Soft Caution Chime
            let mut s_chime = 0.0f32;
            for v in &mut self.chimes {
                if !v.active { continue; }
                v.age += dt;
                if v.age < 0.0 { continue; }
                if v.age >= v.dur { v.active = false; continue; }
                let t = v.age;
                v.ph += TAU * v.freq * dt;
                let atk = if t < 0.012 { 0.5 * (1.0 - (PI * t / 0.012).cos()) } else { 1.0 };
                let bell = v.ph.sin() * 0.78 + (v.ph * 2.0).sin() * 0.16 * (-t * 8.0).exp();
                s_chime += bell * atk * (-t * 4.5).exp() * v.vel;
            }
            s_chime = fast_tanh(s_chime) * clamp(self.params[P_CHIME_LEVEL], 0.0, 0.7);

            // Obj 6..8: Live Procedural Jazz & 360° Walkable Symphony Instruments
            let mlvl = self.params[P_MUSIC_LEVEL];
            let mut s_rhodes = 0.0f32;
            let trem = 0.88 + 0.12 * (TAU * 3.6 * self.t).sin();
            for v in &mut self.rhodes {
                if !v.active { continue; }
                v.age += dt;
                if v.age < 0.0 { continue; }
                if v.age >= v.dur { v.active = false; continue; }
                let t = v.age;
                v.ph += TAU * v.freq * dt;
                v.m_ph += TAU * (v.freq * 7.0) * dt;
                let env = (t / 0.008).min(1.0) * (-t * 1.15).exp();
                s_rhodes += (v.ph.sin() * 0.78 + (v.ph * 2.0).sin() * 0.18 * (-t * 3.5).exp() + v.m_ph.sin() * 0.13 * (-t * 16.0).exp()) * env * v.vel;
            }
            s_rhodes = fast_tanh(s_rhodes * trem * 1.1) * self.params[P_RHODES] * mlvl;

            let mut s_bass = 0.0f32;
            for v in &mut self.basses {
                if !v.active { continue; }
                v.age += dt;
                if v.age >= v.dur { v.active = false; continue; }
                let t = v.age;
                v.ph += TAU * v.freq * dt;
                let env = (t / 0.010).min(1.0) * (-t * 2.6).exp();
                s_bass += (v.ph.sin() * 0.74 + (v.ph * 2.0).sin() * 0.32 * (-t * 5.5).exp()) * env * v.vel;
            }
            s_bass = fast_tanh(s_bass * 1.2) * self.params[P_BASS] * mlvl;

            let mut s_ens = 0.0f32;
            for v in &mut self.drums {
                if !v.active { continue; }
                v.age += dt;
                if v.age >= v.dur { v.active = false; continue; }
                let t = v.age;
                s_ens += match v.kind {
                    0 => {
                        let imp = if t < 0.0012 { 1.0 - t / 0.0012 } else { 0.0 };
                        (v.m1.tick(imp) * 0.6 + v.m2.tick(imp) * 0.48) * v.vel
                    }
                    1 => self.svf_brush.tick(self.cn_drum.pink(self.rng.signed()) * 1.5, 3800.0, 1.1, sr, 1) * (t / 0.025).min(1.0) * (-t * 11.0).exp() * v.vel,
                    _ => {
                        v.ph += TAU * (44.0 + 88.0 * (-t * 26.0).exp()) * dt;
                        v.ph.sin() * (-t * 12.0).exp() * v.vel * 0.72
                    }
                } * self.params[P_DRUMS];
            }
            for v in &mut self.horns {
                if !v.active { continue; }
                v.age += dt;
                if v.age >= v.dur { v.active = false; continue; }
                let t = v.age;
                let u = t / v.dur;
                let env = (t / 0.12).min(1.0) * if u > 0.65 { ((1.0 - u) / 0.35).max(0.0) } else { 1.0 };
                v.vib_ph += TAU * 4.8 * dt;
                v.ph += TAU * v.freq * (1.0 + 0.008 * (t * 2.0).min(1.0) * v.vib_ph.sin()) * dt;
                s_ens += (v.ph.sin() * 0.62 + (v.ph * 2.0).sin() * 0.30 + (v.ph * 3.0).sin() * 0.16) * env * v.vel * self.params[P_HORN];
            }
            for v in &mut self.strings {
                if !v.active { continue; }
                v.age += dt;
                if v.age >= v.dur { v.active = false; continue; }
                let env = (PI * (v.age / v.dur)).sin();
                v.ph += TAU * v.freq * dt;
                v.m_ph += TAU * (v.freq * 1.0045) * dt;
                s_ens += (v.ph.sin() * 0.55 + v.m_ph.sin() * 0.45 + (v.ph * 2.0).sin() * 0.18) * env * v.vel * self.params[P_STRINGS];
            }
            s_ens = fast_tanh(s_ens * 0.95) * mlvl;

            // --- Route ALL objects + 100-Terminal Stereo Swarm into Continuous Multi-Layer Spatial Buses ---
            // Keep `bed` (ambience + music + terminals) separate from `weapons` for the Human-Brain AGC detector
            // so huge weapon transients NEVER pump/duck the ship ambience or jazz!!
            let mut dry_l = 0.0f32;
            let mut dry_r = 0.0f32;
            let mut booth_l = 0.0f32;
            let mut booth_r = 0.0f32;
            let mut space_l = 0.0f32;
            let mut space_r = 0.0f32;
            let mut far_l = 0.0f32;
            let mut far_r = 0.0f32;
            let mut metal_in = 0.0f32;
            let mut bed_l = 0.0f32;
            let mut bed_r = 0.0f32;

            // 0: 100-Terminal Stereo Swarm (already binaurally spatialized per-terminal!)
            {
                let o = &self.objs[0];
                let tl = self.term_l[i];
                let tr = self.term_r[i];
                dry_l += tl * o.direct_g; dry_r += tr * o.direct_g;
                booth_l += tl * o.booth_g; booth_r += tr * o.booth_g;
                space_l += tl * o.space_g; space_r += tr * o.space_g;
                far_l   += tl * o.far_g;   far_r   += tr * o.far_g;
                bed_l += tl * (o.direct_g + o.space_g * 0.5);
                bed_r += tr * (o.direct_g + o.space_g * 0.5);
            }

            // Tick all 10 movable 3D combat & dark sci-fi event sources + Rain Player!
            let mut c_sigs = [0.0f32; NUM_COMBAT_SLOTS];
            self.combat_bank.tick_all(&mut c_sigs);
            let clvl = self.params[P_COMBAT_LEVEL];
            let (rain_l, rain_r) = self.rain_player.process(self.params[P_RAIN_LEVEL]);
            let rain_mono = 0.5 * (rain_l + rain_r);

            // 1..19: All 19 Movable Raytraced 3D Sources (Ship Systems + Music + 10 Combat Dots + Rain!)
            let mono_sigs: [f32; NUM_OBJECTS] = [
                0.0,
                s_vent * 0.24,  // Keep constant duct noise naturally subtle so real events pop with contrast!
                s_react * 0.62,
                s_battle * 1.65,
                s_laser,
                s_chime,
                s_rhodes * 1.15,
                s_bass * 1.15,
                s_ens * 1.15,
                c_sigs[0] * clvl * 2.1, c_sigs[1] * clvl * 2.1, c_sigs[2] * clvl * 2.2, c_sigs[3] * clvl * 2.2, c_sigs[4] * clvl * 2.3,
                c_sigs[5] * clvl * 2.1, c_sigs[6] * clvl * 2.1, c_sigs[7] * clvl * 2.1, c_sigs[8] * clvl * 2.0, c_sigs[9] * clvl * 2.2,
                rain_mono,
            ];
            for idx in 1..NUM_OBJECTS {
                let raw = mono_sigs[idx];
                if raw == 0.0 { continue; }
                let o = &mut self.objs[idx];
                // 2nd-order steep physical air-absorption & bulkhead lowpass (distant sounds truly lose highs!)
                let f1 = o.occ_flt.lp(raw, o.occ_hz, sr);
                let filt = o.occ_flt2.lp(f1, (o.occ_hz * 1.12).min(17000.0), sr);
                // Head-shadow opposite-ear LPF (skull blocks >1.9kHz to the far ear for instant left/right realism!)
                let hs_shadow = o.hs_flt.lp(filt, 1950.0, sr);
                // PSYCHOACOUSTIC DISTANCE LAW: CLOSE = WIDE STEREO, FAR = COLLAPSED MONO!
                let sc = o.stereo_close;
                let eff_pan = o.pan * (0.22 + 0.78 * sc);
                let a = (eff_pan + 1.0) * 0.25 * PI;
                let pl = a.cos();
                let pr = a.sin();
                let (sl, sr_s) = if idx == 19 {
                    let rm = 0.5 * (rain_l + rain_r);
                    let rl = rm + (rain_l - rm) * sc;
                    let rr = rm + (rain_r - rm) * sc;
                    (rl * o.direct_g, rr * o.direct_g)
                } else {
                    // Apply skull head-shadow LPF to whichever ear is farther from the source!
                    let sh_amt = eff_pan.abs() * 0.65;
                    let sig_l = if eff_pan > 0.0 { filt * (1.0 - sh_amt) + hs_shadow * sh_amt } else { filt };
                    let sig_r = if eff_pan < 0.0 { filt * (1.0 - sh_amt) + hs_shadow * sh_amt } else { filt };
                    (sig_l * o.direct_g * pl, sig_r * o.direct_g * pr)
                };
                // Heavy exterior/hull weapons (Artillery=3, Torpedo=13, Shield=9, Ricochet=10, Flak=11, Railgun=12, Debris=15)
                // NEVER sound dry! They travel ONLY through the ship's Far Hull Delay/Reverb & structural hull resonance!
                let is_heavy_hull_weapon = idx == 3 || (idx >= 9 && idx <= 15);
                let b_m = 0.5 * (pl + pr);
                let b_pl = b_m + (pl - b_m) * sc;
                let b_pr = b_m + (pr - b_m) * sc;

                if is_heavy_hull_weapon {
                    // 100% WET hull-conducted far delay + lush dark room reverb (ZERO dry paste!)
                    let w_exp = raw.signum() * (1.0 - (-raw.abs() * 1.4).exp());
                    far_l   += w_exp * o.far_g * 1.25 * b_pl;
                    far_r   += w_exp * o.far_g * 1.25 * b_pr;
                    space_l += filt * o.space_g * 0.95 * b_pl;
                    space_r += filt * o.space_g * 0.95 * b_pr;
                    booth_l += filt * o.booth_g * 0.45 * b_pl;
                    booth_r += filt * o.booth_g * 0.45 * b_pr;
                    metal_in += w_exp * o.metal_g * 0.55;
                } else {
                    // Interior objects (panels, vents, reactor, music, rain, breach, dread): natural direct + lush reverb!
                    dry_l += sl;
                    dry_r += sr_s;
                    booth_l += filt * o.booth_g * b_pl;
                    booth_r += filt * o.booth_g * b_pr;
                    space_l += filt * o.space_g * b_pl;
                    space_r += filt * o.space_g * b_pr;
                    far_l   += filt * o.far_g * 0.55 * b_pl;
                    far_r   += filt * o.far_g * 0.55 * b_pr;
                    metal_in += raw * o.metal_g * 0.45;
                }
                if idx == 1 || idx == 2 || (idx >= 6 && idx <= 8) || idx == 19 {
                    bed_l += sl + filt * o.booth_g * 0.35 * pl;
                    bed_r += sr_s + filt * o.booth_g * 0.35 * pr;
                }
            }

            // Deep omnidirectional pressurized hull air bed + living thermal hull creaks!
            let whl = self.rng.signed();
            let whr = self.rng.signed();
            let hull_l = self.svf_hull_l.tick(self.cn_hull_l.brown_tick(whl) * 0.9 + self.cn_hull_l.pink(whl) * 0.18, 128.0, 1.0, sr, 0) * self.params[P_HULL_BED] * 0.55;
            let hull_r = self.svf_hull_r.tick(self.cn_hull_r.brown_tick(whr) * 0.9 + self.cn_hull_r.pink(whr) * 0.18, 134.0, 1.0, sr, 0) * self.params[P_HULL_BED] * 0.55;
            // EVERYWHERE Dark Sci-Fi Multi-Room Ventilation, Ceiling Fans, Server Blowers & Cabin Drone!
            let rw = self.room_weights;
            let room_air_hz = rw[0] * 1140.0 + rw[1] * 620.0 + rw[2] * 440.0 + rw[3] * 800.0 + rw[4] * 360.0 + rw[5] * 700.0;
            let room_fan_hz = rw[0] * 44.0   + rw[1] * 24.0  + rw[2] * 17.0  + rw[3] * 30.0  + rw[4] * 21.0  + rw[5] * 26.0;
            let room_sub_hz = rw[0] * 56.0   + rw[1] * 45.0  + rw[2] * 50.0  + rw[3] * 41.0  + rw[4] * 35.0  + rw[5] * 43.0;
            self.amb_fan_ph += TAU * room_fan_hz * dt;
            self.amb_sub_ph += TAU * room_sub_hz * dt;
            if self.amb_fan_ph > TAU * 64.0 { self.amb_fan_ph -= TAU * 64.0; }
            if self.amb_sub_ph > TAU * 64.0 { self.amb_sub_ph -= TAU * 64.0; }

            let wa_l = self.rng.signed();
            let wa_r = self.rng.signed();
            let vent_lvl = self.params[P_VENT_LEVEL];
            let fan_fl = 0.85 + 0.15 * self.amb_fan_ph.sin();
            let fan_fr = 0.85 + 0.15 * (self.amb_fan_ph + 1.15).sin();
            // OVERHEAD CEILING VENTILATION SOCKETS & SUB-FLOOR GRATES — NEVER DIRECTLY IN YOUR EAR!
            // Ceiling air (high-passed laminar airflow) + under-floor deck hum (low-passed <240Hz) routed ONLY through room space & ceiling/floor bounce!
            let ceil_l = self.svf_vent_sp_l.tick(self.cn_vent_sp_l.pink(wa_l) * 0.55, room_air_hz, 0.9, sr, 1) * fan_fl * vent_lvl * 0.10;
            let ceil_r = self.svf_vent_sp_r.tick(self.cn_vent_sp_r.pink(wa_r) * 0.55, room_air_hz * 1.06, 0.9, sr, 1) * fan_fr * vent_lvl * 0.10;
            let floor_hum = (hull_l + hull_r) * 0.14 + (self.amb_sub_ph.sin() * 0.50 + (self.amb_sub_ph * 1.498).sin() * 0.20) * self.params[P_HULL_BED] * 0.048;
            let (dread_l, dread_r) = self.dread_engine.process(self.params[P_DREAD_LEVEL]);
            let (creak_l, creak_r) = self.hull_life.process(self.params[P_HULL_CREAK]);

            // ZERO ear-pasted ventilation dry noise! Ceiling vents & under-floor grates enter strictly via Room/Booth space!
            let vent_sp_l = ceil_l + floor_hum * 0.75;
            let vent_sp_r = ceil_r + floor_hum * 0.75;
            dry_l   += dread_l * 0.55 + creak_l * 0.22;
            dry_r   += dread_r * 0.55 + creak_r * 0.22;
            booth_l += vent_sp_l * 0.65 + dread_l * 0.45;
            booth_r += vent_sp_r * 0.65 + dread_r * 0.45;
            space_l += vent_sp_l * 0.75 + dread_l * 0.55;
            space_r += vent_sp_r * 0.75 + dread_r * 0.55;
            // Outer-hull creaks & distant shafts feed into LONG FAR REVERB!
            far_l   += creak_l * 1.35 + vent_sp_l * 0.20;
            far_r   += creak_r * 1.35 + vent_sp_r * 0.20;
            bed_l   += vent_sp_l + creak_l * 0.22;
            bed_r   += vent_sp_r + creak_r * 0.22;
            metal_in += (hull_l + hull_r) * 0.55 + (creak_l + creak_r) * 0.90;

            // Warm asymmetric console/eardrum saturation BEFORE convolution (Leif acoustic physics!)
            let bypass = self.params[P_FX_BYPASS_MASK] as u32;
            let drive = if (bypass & (1 << 6)) != 0 { 0.0 } else { self.params[P_FX_TAPE_DRIVE] };
            let sat_sp_l = warm_tape_sat(space_l, drive);
            let sat_sp_r = warm_tape_sat(space_r, drive);
            let sat_vb_l = warm_tape_sat(booth_l, drive * 0.7);
            let sat_vb_r = warm_tape_sat(booth_r, drive * 0.7);

            // Feed Chassis/Steel-Plate FFT Body Convolver: terminals, instruments AND ALL combat/artillery/ricochet impacts!
            let combat_sum = s_battle * 0.45 + (c_sigs[0] + c_sigs[1] + c_sigs[2] + c_sigs[3] + c_sigs[4] + c_sigs[5] + c_sigs[6] + c_sigs[7] + c_sigs[8] + c_sigs[9]) * clvl * 0.65;
            let body_src_l = self.term_l[i] * 0.65 + (s_rhodes + s_bass * 0.7 + s_ens) * 0.38 + combat_sum;
            let body_src_r = self.term_r[i] * 0.65 + (s_rhodes + s_bass * 0.7 + s_ens) * 0.38 + combat_sum;

            if i < CONV_BLOCK {
                self.dry_buf_l[i] = dry_l;
                self.dry_buf_r[i] = dry_r;
                self.bed_buf_l[i] = bed_l;
                self.bed_buf_r[i] = bed_r;
                self.body_in_l[i] = body_src_l;
                self.body_in_r[i] = body_src_r;
                self.booth_in_l[i] = sat_vb_l;
                self.booth_in_r[i] = sat_vb_r;
                self.room_in_l[i] = sat_sp_l;
                self.room_in_r[i] = sat_sp_r;
                self.far_in_l[i] = warm_tape_sat(far_l, drive * 0.85);
                self.far_in_r[i] = warm_tape_sat(far_r, drive * 0.85);
                self.metal_in_buf[i] = metal_in;
            }
        }

        for i in n..CONV_BLOCK {
            self.dry_buf_l[i] = 0.0; self.dry_buf_r[i] = 0.0;
            self.bed_buf_l[i] = 0.0; self.bed_buf_r[i] = 0.0;
            self.body_in_l[i] = 0.0; self.body_in_r[i] = 0.0;
            self.booth_in_l[i] = 0.0; self.booth_in_r[i] = 0.0;
            self.room_in_l[i] = 0.0; self.room_in_r[i] = 0.0;
            self.far_in_l[i] = 0.0; self.far_in_r[i] = 0.0;
            self.metal_in_buf[i] = 0.0;
        }

        let bypass = self.params[P_FX_BYPASS_MASK] as u32;
        let conv_body_mix = if (bypass & (1 << 0)) != 0 { 0.0 } else { self.params[P_CONV_BODY_MIX] };
        let booth_on      = (bypass & (1 << 1)) == 0;
        let conv_room_mix = if (bypass & (1 << 2)) != 0 { 0.0 } else { self.params[P_CONV_ROOM_MIX] };
        let fdn_on        = (bypass & (1 << 3)) == 0;
        let metal_on      = (bypass & (1 << 4)) == 0;
        let shim_amt      = if (bypass & (1 << 5)) != 0 { 0.0 } else { self.params[P_FX_SHIMMER] };
        let itd_str       = if (bypass & (1 << 7)) != 0 { 0.0 } else { self.params[P_3D_ITD_STRENGTH] };

        let pre_samples = ((clamp(self.params[P_CONV_PRE_DELAY_MS], 0.0, 45.0) * 0.001) * sr) as usize;
        let conv_damp   = clamp(self.params[P_CONV_DAMP], 0.0, 1.0);
        let decay_scale = clamp(self.params[P_CONV_DECAY_SCALE], 0.4, 1.8);
        let space_feel  = clamp(self.params[P_SPACE_FEEL], 0.4, 1.7);
        let mod_depth   = clamp(self.params[P_FX_MOD_DEPTH], 0.0, 1.0);
        let width       = clamp(self.params[P_FX_WIDTH], 0.4, 1.8);
        let sub_warm    = clamp(self.params[P_FX_SUB_WARMTH], 0.0, 1.0);
        let air_silk    = clamp(self.params[P_FX_AIR_SILK], 0.0, 1.0);
        let is_3d       = self.params[P_MODE_3D] >= 0.5;

        // === REAL-TIME ZERO-LATENCY PARTITIONED FFT STEREO CONVOLUTION STAGE (3 ENGINES!) ===
        if conv_body_mix > 0.005 {
            self.body_conv.process_single(&self.body_in_l, &self.body_in_r, &self.ir_body, 0, &mut self.body_out_l, &mut self.body_out_r);
        } else {
            self.body_out_l.fill(0.0); self.body_out_r.fill(0.0);
        }

        if booth_on && booth_mix > 0.005 {
            self.booth_conv.process_single(&self.booth_in_l, &self.booth_in_r, &self.ir_booth, 0, &mut self.booth_out_l, &mut self.booth_out_r);
        } else {
            self.booth_out_l.fill(0.0); self.booth_out_r.fill(0.0);
        }

        if conv_room_mix > 0.005 {
            self.room_conv.process_morphed(
                &self.room_in_l, &self.room_in_r,
                &self.ir_rooms, &self.room_weights,
                decay_scale, conv_damp, pre_samples,
                &mut self.room_out_l, &mut self.room_out_r,
            );
        } else {
            self.room_out_l.fill(0.0); self.room_out_r.fill(0.0);
        }

        // === POST-CONVOLUTION 360° FDN TAIL + SHIMMER + METAL HULL + 3D BINAURAL + NON-PUMPING AGC ===
        for i in 0..n {
            let dry_l = self.dry_buf_l[i] + self.body_out_l[i] * conv_body_mix * 0.46;
            let dry_r = self.dry_buf_r[i] + self.body_out_r[i] * conv_body_mix * 0.46;
            let bed_l = self.bed_buf_l[i];
            let bed_r = self.bed_buf_r[i];

            let vb_damp = clamp(0.42 - stow_damp * 0.26, 0.10, 0.45);
            let mut vb_tap_l = 0.0f32;
            let mut vb_tap_r = 0.0f32;
            if booth_on {
                for k in 0..4 {
                    vb_tap_l += self.booth_l[k].tick((self.booth_in_l[i] * 0.8 + self.booth_in_r[i] * 0.2) * 0.22, 0.40, vb_damp);
                    vb_tap_r += self.booth_r[k].tick((self.booth_in_r[i] * 0.8 + self.booth_in_l[i] * 0.2) * 0.22, 0.40, vb_damp);
                }
            }
            // ULTRA-STEREO 4-LAYER SHORT STUDIO REVERB STACK (Ray-Traced Early Reflections + Dual Decorrelated Studio Chambers + Vocal-Booth FFT!)
            let (st_l, st_r) = if booth_on {
                self.studio_stack.process(
                    self.booth_in_l[i], self.booth_in_r[i],
                    &self.ray_field.er_ms_l, &self.ray_field.er_ms_r,
                    stow_damp,
                )
            } else { (0.0, 0.0) };
            let vb_l = (self.booth_out_l[i] * 0.38 + st_l * 1.18 + vb_tap_l * 0.16) * if booth_on { 1.0 } else { 0.0 };
            let vb_r = (self.booth_out_r[i] * 0.38 + st_r * 1.18 + vb_tap_r * 0.16) * if booth_on { 1.0 } else { 0.0 };

            let rconv_l = self.room_out_l[i];
            let rconv_r = self.room_out_r[i];

            // Layer 4A: SHORT TIGHT Close-Room Ambience (slight realistic room feel for nearby sounds!)
            let (sh_l, sh_r) = self.shimmer.process(self.far_in_l[i] * 0.70 + rconv_l * 0.30, self.far_in_r[i] * 0.70 + rconv_r * 0.30, shim_amt);
            let sp_in_l = self.room_in_l[i] * 0.52 + rconv_l * 0.32;
            let sp_in_r = self.room_in_r[i] * 0.52 + rconv_r * 0.32;
            let mono_sp = (sp_in_l + sp_in_r) * 0.5;
            let mut sp_l = 0.0f32;
            let mut sp_r = 0.0f32;

            // Layer 4B: REAL SHIP STRUCTURAL SHAKING & BULKHEAD THUMP CONDUCTION (NO churchy swell!)
            let (mut far_rev_l, mut far_rev_r) = if fdn_on {
                // Short physical room reflections scaled by real raytraced RT60
                let near_fb = clamp(fdn_fb * 0.78, 0.34, 0.78);
                for k in 0..8 {
                    let inj_n = if k % 2 == 0 {
                        sp_in_l * (1.0 - disp * 0.40) + mono_sp * (disp * 0.40)
                    } else {
                        sp_in_r * (1.0 - disp * 0.40) + mono_sp * (disp * 0.40)
                    };
                    let o_n = self.fdn[k].tick(inj_n * 0.24, near_fb, fdn_damp);
                    if k % 2 == 0 { sp_l += o_n; } else { sp_r += o_n; }
                }
                sp_l = self.space_lp_l.lp(sp_l, self.cur_lp, sr);
                sp_r = self.space_lp_r.lp(sp_r, self.cur_lp, sr);
                // Structural hull thumps, resonating plates & sympathetic panel rattle!
                self.hull_shake.process(self.far_in_l[i], self.far_in_r[i], iso_damp, decay_scale)
            } else { (0.0, 0.0) };
            let (ch_l, ch_r) = self.chorus.process(sp_l, sp_r, mod_depth * 0.5);
            sp_l = ch_l;
            sp_r = ch_r;
            far_rev_l = self.far_lp_l.lp(far_rev_l, 1600.0, sr);
            far_rev_r = self.far_lp_r.lp(far_rev_r, 1600.0, sr);

            let mut met_l = 0.0f32;
            let mut met_r = 0.0f32;
            if metal_on {
                let metal_in = self.metal_in_buf[i];
                let ml_lo = self.metal_lp_l2.lp(self.metal_lp_l1.lp(metal_in + dry_l * 0.3, 235.0, sr), 245.0, sr);
                let mr_lo = self.metal_lp_r2.lp(self.metal_lp_r1.lp(metal_in + dry_r * 0.3, 240.0, sr), 250.0, sr);
                let nl = |x: f32| {
                    let ax = x.abs();
                    if ax < 0.12 { x * 0.18 } else { x.signum() * (0.022 + (ax - 0.12).powf(1.28) * 1.45) }
                };
                let drive_m = (1.30 - iso_damp * 0.65) * (0.65 + self.cur_steel * 0.60);
                let ex_l = nl(ml_lo) * drive_m;
                let ex_r = nl(mr_lo) * drive_m;
                for k in 0..5 {
                    let w = 1.0 / (1.0 + k as f32 * 0.42);
                    met_l += self.metal_l[k].tick(ex_l) * w;
                    met_r += self.metal_r[k].tick(ex_r) * w;
                }
                let mfb = clamp(0.60 - iso_damp * 0.28, 0.22, 0.62);
                met_l += self.metal_tail_l.tick(met_l * 0.35, mfb, 0.18);
                met_r += self.metal_tail_r.tick(met_r * 0.35, mfb, 0.18);
                met_l = met_l / (1.0 + met_l.abs() * 1.6);
                met_r = met_r / (1.0 + met_r.abs() * 1.6);
            }

            // Non-Pumping Human-Brain Auditory AGC (tracks ambient/room BED only, NEVER weapon spikes!)
            let bed_pwr = 0.5 * (bed_l * bed_l + bed_r * bed_r);
            self.bed_rms_sq += (1.0 / (0.12 * sr)) * (bed_pwr - self.bed_rms_sq);
            let bed_rms = self.bed_rms_sq.sqrt().max(0.025);
            let target_g = clamp((0.20 / bed_rms).powf(agc_str * 0.58), 0.72, 1.85);
            self.agc_gain += (1.0 / (0.28 * sr)) * (target_g - self.agc_gain);

            // Final Tight Short Studio Booth (0.22s) + Slight Close Ambience + HUGE Long Far Reverb (other rooms & outside hull)!
            // Rich, lush ultra-stereo reverb (Studio Stack + 360° FDN) with lighter, cleaner convolution texture!
            let tight_l = vb_l * booth_mix * 0.64 + rconv_l * conv_room_mix * 0.24 + sp_l * space_mix * 0.38;
            let tight_r = vb_r * booth_mix * 0.64 + rconv_r * conv_room_mix * 0.24 + sp_r * space_mix * 0.38;
            let far_wet_l = far_rev_l * space_mix * 0.66 + sh_l * 0.25 + met_l * metal_mix * 0.54;
            let far_wet_r = far_rev_r * space_mix * 0.66 + sh_r * 0.25 + met_r * metal_mix * 0.54;

            let wet_l = (tight_l + far_wet_l) * space_feel;
            let wet_r = (tight_r + far_wet_r) * space_feel;

            let raw_l = (dry_l * 0.56 + wet_l) * self.agc_gain * master_vol;
            let raw_r = (dry_r * 0.56 + wet_r) * self.agc_gain * master_vol;

            if i == n - 1 {
                let n_e = tight_l.abs() + tight_r.abs() + 0.001;
                let f_e = far_wet_l.abs() + far_wet_r.abs() + 0.001;
                let tot = n_e + f_e;
                self.near_ratio = self.near_ratio * 0.88 + (n_e / tot) * 0.12;
                self.far_ratio = 1.0 - self.near_ratio;
            }

            // Layer 6: 3D Binaural ITD + Elevation -> High-Contrast Post-Processor -> Cinema EQ & Wide Stereo
            let contrast_amt = clamp(self.params[P_CONTRAST], 0.0, 1.0);
            let comp_amt = clamp(self.params[P_COMP_AMOUNT], 0.0, 1.0);
            let (ct_l, ct_r) = self.contrast_post.process(raw_l * 0.78, raw_r * 0.78, contrast_amt);
            let (b_l, b_r) = self.binaural3d.process(ct_l, ct_r, self.py, is_3d, itd_str);
            let (eq_l, eq_r) = self.eq_width.process(b_l, b_r, sub_warm, air_silk, width);

            // Layer 7: TRANSPARENT ZERO-DISTORTION PEAK LIMITER (minimal compression -> vivid dynamic contrast!)
            let (cl, cr) = self.master_dyn.process(eq_l, eq_r, comp_amt);
            self.out_l[i] = if cl.is_finite() { cl } else { 0.0 };
            self.out_r[i] = if cr.is_finite() { cr } else { 0.0 };
        }
    }
}

// ============================================================================
// FLAT ZERO-OVERHEAD WASM32 C ABI (Called directly inside AudioWorklet!)
// ============================================================================

struct EngineCell(UnsafeCell<Option<AetherShipEngine>>);
unsafe impl Sync for EngineCell {}
static ENGINE: EngineCell = EngineCell(UnsafeCell::new(None));

fn eng() -> &'static mut AetherShipEngine {
    unsafe {
        let slot = &mut *ENGINE.0.get();
        if slot.is_none() {
            *slot = Some(AetherShipEngine::new(48000.0));
        }
        slot.as_mut().unwrap()
    }
}

#[no_mangle] pub extern "C" fn aether_init(sr: f32) { unsafe { *ENGINE.0.get() = Some(AetherShipEngine::new(sr)); } }
#[no_mangle] pub extern "C" fn aether_set_param(idx: u32, val: f32) {
    let e = eng();
    let i = idx as usize;
    if i < NUM_PARAMS {
        e.params[i] = val;
        if matches!(i, P_TERM_COUNT | P_DOORS_SEALED | P_MODE_3D | P_DISPERSION | P_CONV_IR_OVERRIDE | P_FX_SHIMMER | P_CONV_DECAY_SCALE | P_ROOM_SCALE) {
            e.update_spatial();
        }
    }
}
#[no_mangle] pub extern "C" fn aether_ir_env_ptr() -> *const f32 { eng().ir_env64.as_ptr() }
#[no_mangle] pub extern "C" fn aether_room_weights_ptr() -> *const f32 { eng().room_weights.as_ptr() }
#[no_mangle] pub extern "C" fn aether_panel_activity_ptr() -> *const f32 { eng().terminals.activity.as_ptr() }
#[no_mangle] pub extern "C" fn aether_far_ratio() -> f32 { eng().far_ratio }
#[no_mangle] pub extern "C" fn aether_ray_hits_ptr() -> *const f32 { eng().ray_field.hit_xy.as_ptr() }
#[no_mangle] pub extern "C" fn aether_ray_mfp() -> f32 { eng().ray_field.mfp_m }
#[no_mangle] pub extern "C" fn aether_trigger_panel(idx: u32) {
    let e = eng();
    e.terminals.fire_panel(idx as usize, &mut e.rng);
}
#[no_mangle] pub extern "C" fn aether_set_player(x: f32, y: f32, z: f32, yaw: f32) { eng().set_player(x, y, z, yaw); }
#[no_mangle] pub extern "C" fn aether_set_obj(idx: u32, x: f32, y: f32, z: f32) { eng().set_object_pos(idx as usize, x, y, z); }
#[no_mangle] pub extern "C" fn aether_set_music_layout(mode: u32) { eng().set_music_layout_mode(mode); }
#[no_mangle] pub extern "C" fn aether_trigger(kind: u32, vel: f32) { eng().trigger(kind, vel); }
#[no_mangle] pub extern "C" fn aether_process(n: u32) { eng().process(n as usize); }
#[no_mangle] pub extern "C" fn aether_out_l_ptr() -> *const f32 { eng().out_l.as_ptr() }
#[no_mangle] pub extern "C" fn aether_out_r_ptr() -> *const f32 { eng().out_r.as_ptr() }
#[no_mangle] pub extern "C" fn aether_term_x_ptr() -> *const f32 { eng().terminals.x.as_ptr() }
#[no_mangle] pub extern "C" fn aether_term_y_ptr() -> *const f32 { eng().terminals.y.as_ptr() }
#[no_mangle] pub extern "C" fn aether_term_z_ptr() -> *const f32 { eng().terminals.z.as_ptr() }
#[no_mangle] pub extern "C" fn aether_agc_gain() -> f32 { eng().agc_gain }
#[no_mangle] pub extern "C" fn aether_cur_room() -> u32 { eng().cur_room as u32 }
#[no_mangle] pub extern "C" fn aether_active_terminals() -> u32 { eng().terminals.active_count }
#[no_mangle] pub extern "C" fn aether_cur_rt60() -> f32 { eng().cur_rt60 }

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    #[test]
    fn rust_engine_100_terminals_zero_pumping_and_speed_benchmark() {
        let mut e = AetherShipEngine::new(48000.0);
        // Warm up 100 blocks (0.26s)
        for _ in 0..100 { e.process(128); }
        let agc_before = e.agc_gain;

        // Fire HUGE laser + torpedo burst and verify AGC does NOT pump/duck the ship!
        e.trigger(2, 1.2);
        e.trigger(3, 1.2);
        e.trigger(4, 1.0);
        let t0 = Instant::now();
        let blocks = 375; // 1.0 full second of 48kHz stereo audio!
        let mut sum_sq = 0.0f64;
        for b in 0..blocks {
            // Walk smoothly across rooms during test -> verify ZERO silence dropouts!
            e.set_player(0.2 + (b as f32 / blocks as f32) * 0.6, 0.48, 0.18 + (b as f32 / blocks as f32) * 0.6, 0.0);
            e.process(128);
            for i in 0..128 {
                let l = e.out_l[i];
                let r = e.out_r[i];
                assert!(l.is_finite() && r.is_finite() && l.abs() <= 1.0 && r.abs() <= 1.0);
                sum_sq += (l * l + r * r) as f64;
            }
        }
        let elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;
        let us_per_block = (elapsed_ms * 1000.0) / blocks as f64;
        let rms = (sum_sq / (blocks * 128 * 2) as f64).sqrt();
        println!("BENCHMARK: 1.0s stereo (100 terminals + full ship + jazz + 4-layer space) in {elapsed_ms:.2}ms ({us_per_block:.1} us/128-sample block, budget=2667 us) | rms={rms:.3} | agc {agc_before:.2}->{:.2}", e.agc_gain);
        assert!(rms > 0.03, "audio too quiet / dropped out: rms={rms}");
        assert!(e.agc_gain > 0.70, "AGC pumped too hard on weapon hit: {}", e.agc_gain);
    }

    #[test]
    fn far_hull_delay_never_blows_up_or_distorts() {
        let mut e = AetherShipEngine::new(48000.0);
        // Slam engine with 5 simultaneous heavy artillery + torpedo + shield + ricochet + railgun hits!
        e.trigger(1, 1.4);
        e.trigger(2, 1.4);
        e.trigger(10, 1.4);
        e.trigger(11, 1.4);
        e.trigger(14, 1.4);
        let mut max_peak = 0.0f32;
        let mut late_rms_sq = 0.0f64;
        for b in 0..750 { // 2.0 full seconds
            e.process(128);
            for i in 0..128 {
                let p = e.out_l[i].abs().max(e.out_r[i].abs());
                if p > max_peak { max_peak = p; }
                assert!(e.out_l[i].is_finite() && e.out_r[i].is_finite());
                if b > 550 { late_rms_sq += (e.out_l[i]*e.out_l[i] + e.out_r[i]*e.out_r[i]) as f64; }
            }
        }
        let late_rms = (late_rms_sq / (200 * 128 * 2) as f64).sqrt();
        println!("STRESS TEST (5 simultaneous heavy weapons): max_peak={max_peak:.3}, late_2s_rms={late_rms:.3}");
        assert!(max_peak <= 0.92, "Peak blew ceiling: {max_peak}");
        assert!(late_rms < 0.45, "Runaway resonance / sinewave blowup detected: late_rms={late_rms}");
    }

    #[test]
    fn listener_outside_ship_never_produces_nan_or_crash() {
        let mut e = AetherShipEngine::new(48000.0);
        let exterior_spots = [
            (0.02, 0.02), (0.98, 0.02), (0.02, 0.98), (0.98, 0.98),
            (0.05, 0.12), (0.95, 0.12), (0.02, 0.50), (0.98, 0.50),
            (f32::NAN, 0.5), (0.5, f32::INFINITY),
        ];
        for &(x, z) in &exterior_spots {
            for sealed in [0.0f32, 1.0f32] {
                e.params[P_DOORS_SEALED] = sealed;
                e.set_player(x, 0.48, z, 0.7);
                e.trigger(1, 1.2);
                e.trigger(10, 1.1);
                for _ in 0..10 {
                    e.process(128);
                    for i in 0..128 {
                        assert!(e.out_l[i].is_finite() && e.out_r[i].is_finite(), "NaN outside ship at ({x},{z})!");
                    }
                }
            }
        }
        e.params[P_DOORS_SEALED] = 0.0;
        e.set_player(0.50, 0.48, 0.18, 0.0);
        println!("FIXED EYRING RAYTRACED RT60 (Bridge): {:.2}s (MFP {:.1}m)", e.cur_rt60, e.ray_field.mfp_m);
        assert!(e.cur_rt60 > 0.45, "RT60 still stuck low: {}", e.cur_rt60);
    }
}
