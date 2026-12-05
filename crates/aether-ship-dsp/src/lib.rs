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
pub mod weapons_entities;
pub mod instruments;
pub mod forest_scene;
pub mod modular_synth;
pub mod composer;
pub mod plugins;
pub mod acoustic_instruments;
use modular_synth::AetherModularSynth;
use composer::ComposerEngine;
use instruments::{BowedMetalRack, Instrument};
use forest_scene::ForestSoundscape;
use weapons_entities::{HeavyWeaponExtras, MetalCollisionEngine, RoamingDroidEngine, SingularityChoirEngine, StalkingAlienEngine};
use conv::{CONV_BLOCK, BODY_PARTS, BOOTH_PARTS, ROOM_PARTS, NUM_SPACE_BANKS, StereoIrBank, StereoUpols, synth_physical_ir};
use fx::{Binaural3D, CinemaEqWidth, CleanMasterDynamics, HullLife, ShimmerHalo, SpaceChorus, StereoStudioStack, warm_tape_sat};
use raytrace::{ListenerRayField, trace_listener_space, trace_source_to_listener};
use combat_ambience::{ArmoryFactoryEngine, BridgeAmbienceEngine, CombatBank, ContrastPost, DarkDreadEngine, HullShakeEngine, NUM_COMBAT_SLOTS, NUM_HVAC, NUM_THRUSTERS, RainPlayer, ShipHvacNetwork, ShipThrusterArray};

const TAU: f32 = 2.0 * PI;
const MAX_BLOCK: usize = 512;
pub const NUM_TERMINALS: usize = 20;
pub const NUM_OBJECTS: usize = 41; // 0..34 + 35:BreechReload, 36:PlasmaLance, 37:HeavyMG, 38:RoamingDroid, 39:StalkingAlien, 40:GravityFold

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

const ROOMS: [RoomDef; 6] = [
    // 0: Command Bridge
    RoomDef { x0: 0.26, z0: 0.08, x1: 0.74, z1: 0.28, rt60: 0.76, steel: 0.40, stowage: 0.58, lp_hz: 8600.0 },
    // 1: Armored Spine Corridor
    RoomDef { x0: 0.38, z0: 0.28, x1: 0.62, z1: 0.68, rt60: 1.24, steel: 0.76, stowage: 0.40, lp_hz: 7000.0 },
    // 2: Crew Quarters & Hi-Fi
    RoomDef { x0: 0.10, z0: 0.30, x1: 0.38, z1: 0.68, rt60: 0.48, steel: 0.18, stowage: 0.78, lp_hz: 5200.0 },
    // 3: Armored Gun Deck
    RoomDef { x0: 0.62, z0: 0.30, x1: 0.90, z1: 0.50, rt60: 1.48, steel: 0.88, stowage: 0.34, lp_hz: 6400.0 },
    // 4: Armory & Munitions Factory (Continuous Industrial Bullet Manufacturing Hall!)
    RoomDef { x0: 0.62, z0: 0.50, x1: 0.90, z1: 0.68, rt60: 1.82, steel: 0.92, stowage: 0.26, lp_hz: 6000.0 },
    // 5: Reactor & Engine Room Cavern
    RoomDef { x0: 0.16, z0: 0.68, x1: 0.84, z1: 0.90, rt60: 2.18, steel: 0.80, stowage: 0.38, lp_hz: 5600.0 },
];

#[derive(Clone, Copy)]
#[allow(dead_code)]
struct ObjSpatial {
    x: f32, y: f32, z: f32,
    size_m: f32,
    spl_db: f32,
    bass_weight: f32,
    metal_couple: f32,
    direct_g: f32, booth_g: f32, space_g: f32, far_g: f32, metal_g: f32, pan: f32, occ_hz: f32, stereo_close: f32, ear_overload: f32,
    t_direct_g: f32, t_booth_g: f32, t_space_g: f32, t_far_g: f32, t_metal_g: f32, t_pan: f32, t_occ_hz: f32, t_stereo_close: f32, t_ear_overload: f32,
    mono_recessed: bool,
    occ_flt: OnePole,
    occ_flt2: OnePole,
    occ_flt3: OnePole,
    occ_flt4: OnePole,
    hs_flt: OnePole,
    front_dot: f32,
}

impl ObjSpatial {
    fn new(x: f32, y: f32, z: f32, size_m: f32, spl_db: f32, bass_weight: f32, metal_couple: f32) -> Self {
        Self {
            x, y, z, size_m, spl_db, bass_weight, metal_couple,
            direct_g: 0.08, booth_g: 0.6, space_g: 0.5, far_g: 0.3, metal_g: 0.4, pan: 0.0, occ_hz: 4000.0, stereo_close: 0.65, ear_overload: 0.0,
            t_direct_g: 0.08, t_booth_g: 0.6, t_space_g: 0.5, t_far_g: 0.3, t_metal_g: 0.4, t_pan: 0.0, t_occ_hz: 4000.0, t_stereo_close: 0.65, t_ear_overload: 0.0,
            mono_recessed: false,
            occ_flt: OnePole::default(),
            occ_flt2: OnePole::default(),
            occ_flt3: OnePole::default(),
            occ_flt4: OnePole::default(),
            hs_flt: OnePole::default(),
            front_dot: 1.0,
        }
    }

    fn mono_duct(x: f32, y: f32, z: f32, size_m: f32, spl_db: f32, bass_weight: f32, metal_couple: f32) -> Self {
        let mut o = Self::new(x, y, z, size_m, spl_db, bass_weight, metal_couple);
        o.mono_recessed = true;
        o
    }

    #[inline(always)]
    fn smooth_step(&mut self, alpha: f32) {
        self.direct_g     += alpha * (self.t_direct_g     - self.direct_g);
        self.booth_g      += alpha * (self.t_booth_g      - self.booth_g);
        self.space_g      += alpha * (self.t_space_g      - self.space_g);
        self.far_g        += alpha * (self.t_far_g        - self.far_g);
        self.metal_g      += alpha * (self.t_metal_g      - self.metal_g);
        self.pan          += alpha * (self.t_pan          - self.pan);
        self.occ_hz       += alpha * (self.t_occ_hz       - self.occ_hz);
        self.stereo_close += alpha * (self.t_stereo_close - self.stereo_close);
        self.ear_overload += alpha * (self.t_ear_overload - self.ear_overload);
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
pub const P_COMP_AMOUNT: usize = 53;       // Autonomous 3-Band Auto-Mixer Strength
pub const P_ARMORY_LEVEL: usize = 54;      // Armory Munitions Factory Continuous Machinery
pub const P_THRUST_THROTTLE: usize = 55;   // Ship Thruster Array Master Throttle (0..1)
pub const P_THRUST_MODE: usize = 56;       // 0=All-Cruise, 1=Main Aft, 2=Retro Bow, 3=Strafe Port, 4=Strafe Stbd, 5=Full All-Axis
pub const P_MG_FIRE: usize = 57;           // Continuous 30mm Heavy Machine Gun ON/OFF
pub const P_MG_RPM: usize = 58;            // Heavy Machine Gun Fire Rate (360..840 RPM)
pub const P_DROID_LEVEL: usize = 59;       // Roaming Maintenance Droid Level
pub const P_ALIEN_LEVEL: usize = 60;       // Stalking Hull Alien Level
pub const P_ENTITIES_ROAM: usize = 61;     // Autonomous Patrol Roaming ON/OFF
// 10 Live Shaping Parameters for Huge Metal-to-Metal Scraping Collision (evolved from Dread Wave!)
pub const P_COL_DAMAGE: usize = 62;
pub const P_COL_MASS: usize = 63;
pub const P_COL_GRIT: usize = 64;
pub const P_COL_DISSONANCE: usize = 65;
pub const P_COL_BOW: usize = 66;
pub const P_COL_RIVETS: usize = 67;
pub const P_COL_SUB: usize = 68;
pub const P_COL_BEND: usize = 69;
pub const P_COL_RING: usize = 70;
pub const P_COL_RAND: usize = 71;
// Multi-Environment Scene Selector + Alien Magical/Dark Forest Params + Typed Bowed-Metal Rack Controls (72..83)
pub const P_SCENE_MODE: usize = 72;       // 0 = Spacegame Dreadnought (default), 1 = Alien Magical & Dark Forest!
pub const P_FOREST_WIND: usize = 73;      // Forest Canopy Wind & Glass-Leaf Gusts
pub const P_FOREST_RIVER: usize = 74;     // Singing River & Waterfall Basin
pub const P_FOREST_MAGIC: usize = 75;     // Bioluminescent Magic, Chimes & Ley-Lines
pub const P_FOREST_DARK: usize = 76;      // Dark Shadow-Bog Creepy Forest Ambience
pub const P_FOREST_ANIMALS: usize = 77;   // Alien Forest Animals (Sky-Moths, Astral Stag, Frogs, Night-Beast)
pub const P_INST_SPEED: usize = 78;       // Typed Instrument Rack Speed / Rate (0.25..2.5x)
pub const P_INST_MASS_HZ: usize = 79;     // Typed Instrument Rack Mass Pitch (35..180 Hz)
pub const P_INST_GRIT: usize = 80;        // Typed Instrument Rack Shear Grit
pub const P_INST_DISS: usize = 81;        // Typed Instrument Rack Dissonance
pub const P_INST_BOW: usize = 82;         // Typed Instrument Rack Bow Pressure
pub const P_INST_SUB: usize = 83;         // Typed Instrument Rack Sub-Keel Wobble
pub const P_FOREST_STORM: usize = 84;     // Forest Storm / Rolling Thunder Toggle (0/1)
pub const P_SAMPLE_LEVEL: usize = 85;     // Real Loaded Audio Sample Layer Level (in Ship/Forest/Studio!)
pub const NUM_PARAMS: usize = 86;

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
    sm_rt60: f32,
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
    #[allow(dead_code)]
    cn_vent_sp_r: ColoredNoise,
    svf_vent_sp_l: Svf,
    #[allow(dead_code)]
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
    sm_room_weights: [f32; NUM_SPACE_BANKS],
    pub entity_xy: [f32; 4],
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
    armory_factory: ArmoryFactoryEngine,
    bridge_amb: BridgeAmbienceEngine,
    thrusters: ShipThrusterArray,
    hvac: ShipHvacNetwork,
    heavy_extras: HeavyWeaponExtras,
    droid: RoamingDroidEngine,
    alien: StalkingAlienEngine,
    metal_col: MetalCollisionEngine,
    gravity_fold: SingularityChoirEngine,
    bowed_rack: BowedMetalRack,
    forest: ForestSoundscape,
    pub modular: AetherModularSynth,
    pub composer: ComposerEngine,
    entity_sync_t: f32,

    // Scratch buffers (flat WASM memory -> zero alloc!)
    pub out_l: [f32; MAX_BLOCK],
    pub out_r: [f32; MAX_BLOCK],
    pub ext_in_buf: [f32; MAX_BLOCK],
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
        p[P_TERM_LEVEL] = 1.38;
        p[P_TERM_DENSITY] = 0.52;
        p[P_TERM_COUNT] = 20.0;
        p[P_VENT_LEVEL] = 0.86;
        p[P_VENT_RPM] = 21.0;
        p[P_REACTOR_LEVEL] = 1.25;
        p[P_PUMP_RATE] = 0.58;
        p[P_BATTLE_RATE] = 0.14;
        p[P_CANNON_LEVEL] = 1.55;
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
        p[P_COMP_AMOUNT] = 0.62;
        p[P_ARMORY_LEVEL] = 1.08;
        p[P_THRUST_THROTTLE] = 0.0; // STRICTLY SILENT AT IDLE!
        p[P_THRUST_MODE] = 0.0;
        p[P_MG_FIRE] = 0.0;
        p[P_MG_RPM] = 560.0;
        p[P_DROID_LEVEL] = 0.92;
        p[P_ALIEN_LEVEL] = 0.85;
        p[P_ENTITIES_ROAM] = 1.0;
        p[P_COL_DAMAGE] = 0.68;
        p[P_COL_MASS] = 0.66;
        p[P_COL_GRIT] = 0.68;
        p[P_COL_DISSONANCE] = 0.62;
        p[P_COL_BOW] = 0.74;
        p[P_COL_RIVETS] = 0.52;
        p[P_COL_SUB] = 0.78;
        p[P_COL_BEND] = 0.58;
        p[P_COL_RING] = 0.76;
        p[P_COL_RAND] = 0.55;
        p[P_SCENE_MODE] = 0.0;
        p[P_FOREST_WIND] = 0.85;
        p[P_FOREST_RIVER] = 0.90;
        p[P_FOREST_MAGIC] = 0.88;
        p[P_FOREST_DARK] = 0.55;
        p[P_FOREST_ANIMALS] = 0.90;
        p[P_INST_SPEED] = 1.00;
        p[P_INST_MASS_HZ] = 76.0;
        p[P_INST_GRIT] = 0.68;
        p[P_INST_DISS] = 0.58;
        p[P_INST_BOW] = 0.72;
        p[P_INST_SUB] = 0.76;
        p[P_FOREST_STORM] = 1.0;
        p[P_SAMPLE_LEVEL] = 0.85;

        let empty_b = BattleVoice { active: false, age: 0.0, dur: 1.0, vel: 0.0, heavy: false, sub_ph: 0.0, flex_ph: 0.0, sub_s: 150.0, sub_e: 30.0, lp1: OnePole::default(), lp2: OnePole::default(), m1: Modal::new(60.0, 0.6, s), m2: Modal::new(130.0, 0.4, s) };
        let empty_l = LaserVoice { active: false, age: 0.0, dur: 1.0, vel: 0.0, base: 600.0, c_ph: 0.0, m_ph: 0.0, sub_ph: 0.0, lp: OnePole::default(), hull_m: Modal::new(82.0, 0.6, s) };
        let empty_c = ChimeVoice { active: false, age: 0.0, dur: 1.0, freq: 329.6, vel: 0.0, ph: 0.0 };
        let empty_t = ToneVoice { active: false, age: 0.0, dur: 1.0, freq: 440.0, vel: 0.0, ph: 0.0, m_ph: 0.0, vib_ph: 0.0 };
        let empty_d = DrumVoice { active: false, kind: 0, age: 0.0, dur: 0.3, vel: 0.0, ph: 0.0, m1: Modal::new(3400.0, 0.2, s), m2: Modal::new(6200.0, 0.14, s) };

        let objs = [
            // 0: Bridge 20-Panel Console Array (quiet 65 dB local electronics -> naturally fades out outside Bridge!)
            ObjSpatial::new(0.50, 0.45, 0.17, 6.5,  77.0, 0.07, 0.22),
            // 1: Spine Main Trunk Duct Blower (LOUDER recessed mono ceiling shaft!)
            ObjSpatial::mono_duct(0.50, 0.88, 0.48, 5.5,  86.0, 0.56, 0.42),
            // 2: Reactor Core & Engine Room Constant Hum (LOUD 108 dB cavernous powerplant!)
            ObjSpatial::new(0.50, 0.42, 0.80, 10.0, 108.0, 0.96, 1.25),
            // 3: External Broadside Artillery Cannon (OUTSIDE starboard hull — 144 dB!)
            ObjSpatial::new(0.97, 0.50, 0.42, 14.0, 144.0, 0.98, 1.55),
            // 4: Optical Interlock Chime (quiet tactical console inside Gun Deck)
            ObjSpatial::new(0.76, 0.62, 0.40, 2.5,  70.0, 0.12, 0.20),
            // 5: NASA Caution PA Chime (Spine overhead PA)
            ObjSpatial::new(0.50, 0.78, 0.30, 4.0,  75.0, 0.15, 0.22),
            // 6..8: Optional Music Instruments (Crew Quarters Hi-Fi / 360° Orchestra — loud enough to carry!)
            ObjSpatial::new(0.20, 0.42, 0.48, 3.0,  91.0, 0.38, 0.35),
            ObjSpatial::new(0.24, 0.30, 0.54, 4.5,  96.0, 0.88, 0.95),
            ObjSpatial::new(0.18, 0.48, 0.56, 4.0,  93.0, 0.50, 0.45),
            // 9..18: 10 Movable 3D Combat & Dark Sci-Fi Sources (ALL exterior combat OUTSIDE hull where it belongs!)
            ObjSpatial::new(0.82, 0.58, 0.03, 10.0, 138.0, 0.78, 1.35), // 9:  Energy Shield Impact (Outside Bow Stbd)
            ObjSpatial::new(0.96, 0.44, 0.28, 8.0,  134.0, 0.84, 1.35), // 10: Armor Hull Ricochet (Outside Stbd Armor — muffled highs, heavy bass thud!)
            ObjSpatial::new(0.96, 0.66, 0.62, 10.0, 138.0, 0.88, 1.30), // 11: Point-Defense Flak (Outside Stbd Dorsal)
            ObjSpatial::new(0.03, 0.50, 0.26, 12.0, 142.0, 0.92, 1.45), // 12: Railgun Battery (Outside Port Forward)
            ObjSpatial::new(0.04, 0.40, 0.84, 16.0, 146.0, 1.00, 1.65), // 13: Torpedo Shockwave (Outside Port Aft)
            ObjSpatial::new(0.36, 0.55, 0.03, 9.0,  132.0, 0.78, 1.15), // 14: EMP Surge (Outside Forward Bow)
            ObjSpatial::new(0.62, 0.82, 0.03, 8.0,  130.0, 0.72, 1.10), // 15: Debris Hail (Outside Forward Canopy)
            ObjSpatial::new(0.11, 0.48, 0.40, 6.0,  112.0, 0.75, 0.95), // 16: Hull Breach Seam (Port Interior Wall)
            ObjSpatial::new(0.72, 0.36, 0.96, 12.0, 136.0, 0.96, 1.40), // 17: Thruster Burst Event (Outside Aft Stern)
            ObjSpatial::new(0.50, 0.50, 0.50, 45.0, 144.0, 0.96, 1.75), // 18: WHOLE-SHIP Metal Collision & Bowed-Metal Rack (shakes entire 68m hull!)
            // 19: Movable Rain-on-Canopy Player
            ObjSpatial::new(0.50, 0.88, 0.07, 7.0,  82.0, 0.25, 0.30),
            // 20: NEW Armory & Munitions Factory (Room 4 — continuous LOUD 107 dB bullet manufacturing!)
            ObjSpatial::new(0.76, 0.46, 0.59, 9.0,  107.0, 0.90, 1.25),
            // 21: NEW Continuous Organic Command Bridge Ambience (Room 0 — quiet 67 dB local avionics/gyro!)
            ObjSpatial::new(0.50, 0.52, 0.16, 5.0,  67.0, 0.16, 0.20),
            // 22: Bridge Overhead AC Unit (recessed mono!)
            ObjSpatial::mono_duct(0.30, 0.88, 0.12, 4.0,  79.0, 0.42, 0.28),
            // 23: Reactor Port Main Cooling Louver (heavy recessed mono!)
            ObjSpatial::mono_duct(0.24, 0.84, 0.82, 6.0,  90.0, 0.68, 0.55),
            // 24..29: 6 CONTROLLABLE OUTSIDE-HULL SHIP THRUSTERS ALONG THE ENTIRE SHIP!
            ObjSpatial::new(0.28, 0.42, 0.96, 12.0, 134.0, 0.98, 1.45), // 24: Aft Main Port Engine (Outside Stern)
            ObjSpatial::new(0.72, 0.42, 0.96, 12.0, 134.0, 0.98, 1.45), // 25: Aft Main Stbd Engine (Outside Stern)
            ObjSpatial::new(0.03, 0.50, 0.48, 7.0,  126.0, 0.88, 1.20), // 26: Port Mid Lateral RCS (Outside Port)
            ObjSpatial::new(0.97, 0.50, 0.48, 7.0,  126.0, 0.88, 1.20), // 27: Stbd Mid Lateral RCS (Outside Stbd)
            ObjSpatial::new(0.20, 0.48, 0.03, 8.0,  128.0, 0.92, 1.25), // 28: Port Bow Retro-Thruster (Outside Bow)
            ObjSpatial::new(0.80, 0.48, 0.03, 8.0,  128.0, 0.92, 1.25), // 29: Stbd Bow Retro-Thruster (Outside Bow)
            // 30..34: 5 MORE RECESSED MONO AC UNITS, EXHAUST FANS & SCRUBBER DUCTS ACROSS EVERY ROOM!
            ObjSpatial::mono_duct(0.70, 0.86, 0.14, 4.0,  78.0, 0.40, 0.26), // 30: Bridge Stbd O2 Scrubber Duct
            ObjSpatial::mono_duct(0.14, 0.82, 0.36, 4.0,  80.0, 0.48, 0.30), // 31: Quarters Wall AC & Dehumidifier
            ObjSpatial::mono_duct(0.82, 0.86, 0.36, 5.0,  85.0, 0.56, 0.42), // 32: Gun Deck Cordite Fume Extractor Fan
            ObjSpatial::mono_duct(0.84, 0.86, 0.62, 5.5,  88.0, 0.62, 0.48), // 33: Armory Industrial Fume Hood & Air Tank
            ObjSpatial::mono_duct(0.76, 0.84, 0.82, 6.0,  89.0, 0.66, 0.52), // 34: Reactor Stbd Turbine Cooling Blower
            // 35..40: Breech Reload, External Plasma Lance, Continuous Heavy MG, Roaming Droid, Stalking Alien, Gravity Fold!
            ObjSpatial::new(0.84, 0.45, 0.40, 6.0, 114.0, 0.72, 1.05), // 35: LOUD Gun Deck Armored Breech Autoloader & Chamber Reload!
            ObjSpatial::new(0.97, 0.52, 0.34, 12.0, 142.0, 0.94, 1.45), // 36: External Plasma Lance Cannon (Outside Hull!)
            ObjSpatial::new(0.97, 0.54, 0.48, 9.0,  138.0, 0.90, 1.35), // 37: External Continuous 30mm Heavy MG (Outside Hull!)
            ObjSpatial::new(0.50, 0.32, 0.34, 1.6,  84.0, 0.22, 0.25), // 38: Autonomous Roaming Maintenance Droid (DROID-7!)
            ObjSpatial::new(0.32, 0.38, 0.80, 2.4,  94.0, 0.68, 0.55), // 39: Autonomous Stalking Hull Alien!
            ObjSpatial::new(0.50, 0.55, 0.50, 18.0, 122.0, 0.85, 1.40), // 40: Quantum Gravity Fold / Singularity Resonance!
        ];

        let mut eng = Self {
            sr: s, t: 0.0, rng: Rng::new(20261205), params: p,
            px: 0.50, py: 0.48, pz: 0.19, pyaw: 0.0, cur_room: 0,
            cur_rt60: 0.72,
            sm_rt60: 0.92, cur_steel: 0.40, cur_lp: 8600.0,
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
                synth_physical_ir(s, ROOM_PARTS, 1.85, 0.68, 6000.0, 0.92, 1.75, 0xA005_0050),
                synth_physical_ir(s, ROOM_PARTS, 2.35, 0.62, 5200.0, 0.84, 2.05, 0xA006_0060),
            ],
            body_conv:  StereoUpols::new(BODY_PARTS, 256),
            booth_conv: StereoUpols::new(BOOTH_PARTS, 512),
            room_conv:  StereoUpols::new(ROOM_PARTS, ((0.048 * s) as usize).max(2048)),
            room_weights: [1.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            sm_room_weights: [1.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            entity_xy: [0.50, 0.34, 0.32, 0.80],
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
            armory_factory: ArmoryFactoryEngine::new(s),
            bridge_amb: BridgeAmbienceEngine::new(s),
            thrusters: ShipThrusterArray::new(s),
            hvac: ShipHvacNetwork::new(s),
            heavy_extras: HeavyWeaponExtras::new(s),
            droid: RoamingDroidEngine::new(s),
            alien: StalkingAlienEngine::new(s),
            metal_col: MetalCollisionEngine::new(s),
            gravity_fold: SingularityChoirEngine::new(s),
            bowed_rack: BowedMetalRack::new(s),
            forest: ForestSoundscape::new(s),
            modular: AetherModularSynth::new(s),
            composer: ComposerEngine::new(s),
            entity_sync_t: 0.0,
            out_l: [0.0; MAX_BLOCK], out_r: [0.0; MAX_BLOCK],
            ext_in_buf: [0.0; MAX_BLOCK],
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
        for o in &mut eng.objs { o.smooth_step(1.0); }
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
        let dx = (r.x0 - x).max(0.0).max(x - r.x1) * raytrace::BASE_SHIP_W_M;
        let dz = (r.z0 - z).max(0.0).max(z - r.z1) * raytrace::BASE_SHIP_L_M;
        (dx * dx + dz * dz).sqrt()
    }

    /// Continuous smooth multi-room spatial solver (ZERO cliffs, ZERO sudden volume drops!).
    pub fn update_spatial(&mut self) {
        // Determine nearest room + smoothly blend room acoustics by inverse distance weights!
        let mut w_sum = 0.0f32;
        let mut raw_w = [0.0f32; 6];
        let mut rt_acc = 0.0f32;
        let mut st_acc = 0.0f32;
        let mut lp_acc = 0.0f32;
        let mut best_r = 0usize;
        let mut best_d = 999.0f32;
        for (idx, r) in ROOMS.iter().enumerate() {
            let d = Self::room_signed_dist(r, self.px, self.pz);
            if d < best_d { best_d = d; best_r = idx; }
            let w = 1.0 / (0.65 + d * d * 0.36);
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
            for idx in 0..6 { self.room_weights[idx] = raw_w[idx] / w_sum; }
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
            let rp = trace_source_to_listener(o.x, o.z, self.px, self.pz, sealed, room_scale, o.spl_db, o.bass_weight, o.size_m, &self.ray_field);

            let dx = (rp.eff_x - self.px) * raytrace::BASE_SHIP_W_M * room_scale;
            let dz = (rp.eff_z - self.pz) * raytrace::BASE_SHIP_L_M * room_scale;
            let _dy = if mode_3d { (o.y - self.py) * 3.8 * room_scale } else { 0.0 };
            let eff_dist = rp.path_dist_m.max(0.45);

            if o.mono_recessed {
                // Ceiling/wall AC units, fans & ventilation ducts: STRICTLY MONO, ZERO DRY, recessed into room space!
                o.t_stereo_close = (rp.stereo_width * 0.22).min(0.18);
                o.t_direct_g     = 0.0;
                o.t_booth_g      = rp.wet_space_g * 0.42;
                o.t_space_g      = rp.wet_space_g * 1.15;
                o.t_far_g        = rp.far_hull_g * 0.65;
            } else {
                o.t_stereo_close = rp.stereo_width;
                o.t_direct_g     = rp.dry_g;
                o.t_booth_g      = rp.wet_space_g * (0.55 + 0.50 * rp.stereo_width);
                o.t_space_g      = rp.wet_space_g * (0.85 + 0.45 * (1.0 - rp.stereo_width));
                o.t_far_g        = rp.far_hull_g;
            }
            o.t_metal_g      = o.metal_couple * rp.far_hull_g * 0.85;
            o.t_ear_overload = rp.ear_overload;

            let rx = dx * cy - dz * sy;
            let rz = -(dx * sy + dz * cy);
            o.front_dot = clamp(rz / (eff_dist + 0.8), -1.0, 1.0);
            let back_darken = if o.front_dot < 0.0 { 1.0 + o.front_dot * 0.42 } else { 1.0 };
            o.t_occ_hz = clamp(rp.occ_hz * back_darken, 155.0, 15500.0);
            let raw_pan = clamp(rx / (eff_dist + 1.1), -0.88, 0.88);
            o.t_pan = raw_pan * (0.35 + 0.65 * rp.stereo_width);
        }

        self.terminals.update_spatial_bulk(
            self.px, self.py, self.pz, self.pyaw, mode_3d,
            clamp(self.params[P_TERM_COUNT], 1.0, NUM_TERMINALS as f32) as usize,
        );
    }

    pub fn trigger(&mut self, kind: u32, vel: f32) {
        let sr = self.sr;
        match kind {
            1 | 2 => { // 1=Heavy Deck Artillery Cannon, 2=Siege Naval Howitzer (4 VARIED DEEP BASS PROFILES!)
                let heavy = kind == 2;
                let var = (self.rng.u32() % 4) as u32;
                let (s_start, s_end, m1f, m2f, dur) = match (heavy, var) {
                    (true, 0)  => (78.0, 20.0, 34.0, 72.0, 6.2),
                    (true, 1)  => (96.0, 24.0, 44.0, 92.0, 5.6),
                    (true, 2)  => (68.0, 18.0, 29.0, 62.0, 6.5),
                    (true, _)  => (88.0, 23.0, 40.0, 84.0, 5.8),
                    (false, 0) => (104.0, 26.0, 48.0, 102.0, 4.8),
                    (false, 1) => (86.0, 22.0, 38.0, 82.0, 5.2),
                    (false, 2) => (118.0, 30.0, 56.0, 118.0, 4.4),
                    (false, _) => (94.0, 24.0, 42.0, 90.0, 5.0),
                };
                self.heavy_extras.trigger_reload(0); // Automatic 155mm breech chamber reload inside Gun Deck!
                if let Some(slot) = self.battles.iter_mut().find(|v| !v.active) {
                    *slot = BattleVoice {
                        active: true, age: 0.0, dur,
                        vel: vel * if heavy { 1.32 } else { 1.15 }, heavy,
                        sub_ph: 0.0, flex_ph: 0.0,
                        sub_s: s_start, sub_e: s_end,
                        lp1: OnePole::default(), lp2: OnePole::default(),
                        m1: Modal::new(m1f, 1.45, sr),
                        m2: Modal::new(m2f, 0.92, sr),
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
            10..=18 => {
                self.combat_bank.trigger((kind - 10) as usize, vel);
                if kind == 13 { self.heavy_extras.trigger_reload(1); } // Railgun sabot chamber reload!
            }
            19 => { // 19: HUGE METAL-TO-METAL SCRAPING COLLISION (10 live parameters!)
                let cp = self.collision_params10();
                self.metal_col.trigger(vel, None, &cp);
            }
            20 => { // 20: External Plasma Lance Cannon (+ automatic thermal-cell chamber reload!)
                self.heavy_extras.trigger_plasma_lance(vel);
            }
            21 => { // 21: BRAND-NEW SIGNATURE SOUND — Quantum Gravity Fold / Singularity Resonance!
                self.gravity_fold.trigger(vel);
            }
            22 => { // 22: Roaming Droid Emotional Reaction (mood from vel or random!)
                let m = if vel >= 1.5 { Some(((vel - 2.0).round() as u8) % 6) } else { None };
                self.droid.trigger_emotion(m);
            }
            23 => { // 23: Stalking Alien Vocalization (growl / hiss / clicks / hunting roar!)
                let k = if vel >= 1.5 { Some(((vel - 2.0).round() as u8) % 4) } else { None };
                self.alien.trigger_vocal(k);
            }
            24..=27 => { // 24..27: Damage-scaled Metal Collision Hits (Light 0.18 / Med 0.45 / Heavy 0.76 / Catastrophic 1.0!)
                let dmg = match kind { 24 => 0.18, 25 => 0.45, 26 => 0.76, _ => 1.00 };
                let cp = self.collision_params10();
                self.metal_col.trigger(vel, Some(dmg), &cp);
            }
            30..=39 => { // 30..39: 10 Signature Typed Bowed-Metal / Low-Stroke / Machine Instruments!
                let pid = (kind - 30) as usize;
                self.bowed_rack.apply_preset(pid);
                // Apply user live speed multiplier on top of preset!
                let base_spd = self.bowed_rack.get_param(0);
                self.bowed_rack.set_param(0, base_spd * self.params[P_INST_SPEED]);
                self.bowed_rack.trigger(vel, self.params[P_COL_DAMAGE].max(0.45));
            }
            40..=51 => { // 40..51: Forest Birds, Animals, Weather & 4 Huge Alien Leviathans!
                self.forest.trigger((kind - 40) as u8, vel);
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

    #[inline(always)]
    fn collision_params10(&self) -> [f32; 10] {
        [
            self.params[P_COL_DAMAGE],
            self.params[P_COL_MASS],
            self.params[P_COL_GRIT],
            self.params[P_COL_DISSONANCE],
            self.params[P_COL_BOW],
            self.params[P_COL_RIVETS],
            self.params[P_COL_SUB],
            self.params[P_COL_BEND],
            self.params[P_COL_RING],
            self.params[P_COL_RAND],
        ]
    }

    /// Process `n` stereo frames (<= MAX_BLOCK) into `self.out_l[0..n]` & `self.out_r[0..n]`!
    pub fn process(&mut self, n: usize) {
        let n = n.min(MAX_BLOCK);
        let sr = self.sr;
        let dt = 1.0 / sr;
        let block_dt = n as f32 * dt;

        let scene_mode = self.params[P_SCENE_MODE].round() as u32;
        let is_forest = scene_mode == 1;
        let is_studio = scene_mode == 2;
        let is_composer = scene_mode == 3;
        let booth_mix = self.params[P_BOOTH_MIX];
        let space_mix = self.params[P_SPACE_MIX];
        let metal_mix = if is_forest { self.params[P_METAL_MIX] * 0.28 } else { self.params[P_METAL_MIX] };
        let iso_damp = clamp(self.params[P_ISOGRID_DAMP], 0.0, 1.0);
        let stow_damp = clamp(self.params[P_STOWAGE_DAMP], 0.0, 1.0);
        let disp = clamp(self.params[P_DISPERSION], 0.0, 1.0);
        let agc_str = clamp(self.params[P_AGC_STRENGTH], 0.0, 1.0);
        let master_vol = clamp(self.params[P_MASTER_VOL], 0.0, 1.4);

        let fdn_fb = if is_composer {
            // UNIVERSAL 3D/2D MULTI-TRACK SONG & SOUNDSCAPE COMPOSER (composer.html + aether-compose CLI!)
            self.composer.process_block(
                n, &mut self.modular.sampler,
                &mut self.dry_buf_l[..n], &mut self.dry_buf_r[..n],
                &mut self.room_in_l[..n], &mut self.room_in_r[..n],
            );
            for i in 0..n {
                let wl = self.room_in_l[i];
                let wr = self.room_in_r[i];
                let dl = self.dry_buf_l[i];
                let dr = self.dry_buf_r[i];
                self.booth_in_l[i] = wl * 0.52;
                self.booth_in_r[i] = wr * 0.52;
                self.far_in_l[i]   = wl * 0.42;
                self.far_in_r[i]   = wr * 0.42;
                self.body_in_l[i]  = dl * 0.18;
                self.body_in_r[i]  = dr * 0.18;
                self.metal_in_buf[i] = (wl + wr) * 0.14;
                self.bed_buf_l[i]  = dl * 0.45;
                self.bed_buf_r[i]  = dr * 0.45;
            }
            self.cur_rt60 = 1.85;
            self.sm_rt60 = 1.85;
            0.76
        } else if is_studio {
            // PHASE-PLANT MODULAR SYNTH LAB (studio.html): 4-Layer Cross-FM + Real Sample/Granular + Auto-Tune + Bode FreqShifter + Modular Delay + Shared Shimmer Reverb & 3-Band Auto-Mixer!
            for i in 0..n {
                self.modular.ext_in_sample = self.ext_in_buf[i];
                let (dl, dr, wl, wr) = self.modular.tick();
                self.dry_buf_l[i] = dl;
                self.dry_buf_r[i] = dr;
                self.booth_in_l[i] = wl * 0.55;
                self.booth_in_r[i] = wr * 0.55;
                self.room_in_l[i]  = wl * 1.05;
                self.room_in_r[i]  = wr * 1.05;
                self.far_in_l[i]   = wl * 0.45;
                self.far_in_r[i]   = wr * 0.45;
                self.body_in_l[i]  = dl * 0.25;
                self.body_in_r[i]  = dr * 0.25;
                self.metal_in_buf[i] = (wl + wr) * 0.18;
                self.bed_buf_l[i]  = dl * 0.5;
                self.bed_buf_r[i]  = dr * 0.5;
            }
            self.cur_rt60 = 1.95;
            self.sm_rt60 = 1.95;
            0.78
        } else if is_forest {
            let blk_slew = 1.0 - (-block_dt / 0.14).exp();
            self.forest.process_block(
                n, self.px, self.pz, self.pyaw,
                self.params[P_FOREST_WIND], self.params[P_FOREST_RIVER],
                self.params[P_FOREST_MAGIC], self.params[P_FOREST_DARK], self.params[P_FOREST_ANIMALS], self.params[P_RAIN_LEVEL], self.params[P_FOREST_STORM] >= 0.5,
                self.params[P_MUSIC_ON] >= 0.5, self.params[P_MUSIC_LEVEL],
                self.params[P_PROG].round() as usize, self.params[P_BPM],
                &mut self.dry_buf_l[..n], &mut self.dry_buf_r[..n],
                &mut self.booth_in_l[..n], &mut self.booth_in_r[..n],
                &mut self.room_in_l[..n], &mut self.room_in_r[..n],
                &mut self.far_in_l[..n], &mut self.far_in_r[..n],
                &mut self.bed_buf_l[..n], &mut self.bed_buf_r[..n],
            );
            // Also allow triggering the 10 Bowed-Metal / World-Tree instruments & Gravity Fold inside Forest!
            for i in 0..n {
                let samp_env = if self.modular.sampler.len > 64 { self.modular.sampler.tick(1.0, 0.0, 0.12, 0.0) * self.params[P_SAMPLE_LEVEL] * 0.85 } else { 0.0 };
                let extra = self.bowed_rack.tick(sr) * 1.1 + self.gravity_fold.tick() * 1.25 + samp_env;
                if extra != 0.0 {
                    self.booth_in_l[i] += extra * 0.45;
                    self.booth_in_r[i] += extra * 0.45;
                    self.room_in_l[i]  += extra * 0.85;
                    self.room_in_r[i]  += extra * 0.85;
                    self.far_in_l[i]   += extra * 0.75;
                    self.far_in_r[i]   += extra * 0.75;
                }
                self.body_in_l[i] = self.booth_in_l[i] * 0.35;
                self.body_in_r[i] = self.booth_in_r[i] * 0.35;
                self.metal_in_buf[i] = (self.far_in_l[i] + self.far_in_r[i]) * 0.25;
            }
            self.cur_room = self.forest.cur_biome;
            self.entity_xy = self.forest.creature_xy;
            for k in 0..NUM_SPACE_BANKS {
                self.room_weights[k] = self.forest.biome_weights[k];
                self.sm_room_weights[k] += blk_slew * (self.room_weights[k] - self.sm_room_weights[k]);
            }
            // Lush enchanted woodland RT60 (1.55s open glade .. 2.45s hollow cavern & monolith!)
            let tgt_rt = 1.65 + self.forest.biome_weights[3] * 0.75 + self.forest.biome_weights[5] * 0.65;
            self.cur_rt60 = tgt_rt;
            self.sm_rt60 += blk_slew * (tgt_rt - self.sm_rt60);
            clamp((-6.9 * 0.052 / self.sm_rt60.max(0.40)).exp(), 0.35, 0.88)
        } else {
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

        // Spacegame Ship block synthesis:
        // Smooth block-level RT60 & 6-room FFT IR weights -> ZERO walking/morphing artifacts!
        let blk_slew = 1.0 - (-block_dt / 0.12).exp();
        self.sm_rt60 += blk_slew * (self.cur_rt60 - self.sm_rt60);
        for k in 0..NUM_SPACE_BANKS {
            self.sm_room_weights[k] += blk_slew * (self.room_weights[k] - self.sm_room_weights[k]);
        }
        // Advance autonomous roaming Maintenance Droid & Stalking Alien patrols (~12Hz spatial ray-refresh!)
        let roam = self.params[P_ENTITIES_ROAM] >= 0.5;
        let dm = self.droid.update_patrol(block_dt, roam);
        let am = self.alien.update_patrol(block_dt, roam);
        self.entity_xy = [self.droid.x, self.droid.z, self.alien.x, self.alien.z];
        self.entity_sync_t += block_dt;
        if (dm || am) && self.entity_sync_t >= 0.085 {
            self.entity_sync_t = 0.0;
            self.objs[38].x = self.droid.x; self.objs[38].z = self.droid.z;
            self.objs[39].x = self.alien.x; self.objs[39].z = self.alien.z;
            // Lightweight spatial refresh for the 2 moving entities using the ALREADY-TRACED 64x6 ray_field!
            let sealed = self.params[P_DOORS_SEALED] > 0.5;
            let room_scale = clamp(self.params[P_ROOM_SCALE], 0.45, 2.50);
            let cy = (-self.pyaw).cos();
            let sy = (-self.pyaw).sin();
            for &ei in &[38usize, 39usize] {
                let o = &mut self.objs[ei];
                let rp = trace_source_to_listener(o.x, o.z, self.px, self.pz, sealed, room_scale, o.spl_db, o.bass_weight, o.size_m, &self.ray_field);
                let dx = (rp.eff_x - self.px) * raytrace::BASE_SHIP_W_M * room_scale;
                let dz = (rp.eff_z - self.pz) * raytrace::BASE_SHIP_L_M * room_scale;
                let eff_dist = rp.path_dist_m.max(0.45);
                o.t_stereo_close = rp.stereo_width;
                o.t_direct_g = rp.dry_g;
                o.t_booth_g  = rp.wet_space_g * (0.55 + 0.50 * rp.stereo_width);
                o.t_space_g  = rp.wet_space_g * (0.85 + 0.45 * (1.0 - rp.stereo_width));
                o.t_far_g    = rp.far_hull_g;
                o.t_metal_g  = o.metal_couple * rp.far_hull_g * 0.85;
                let rx = dx * cy - dz * sy;
                let rz = -(dx * sy + dz * cy);
                o.front_dot = clamp(rz / (eff_dist + 0.8), -1.0, 1.0);
                let back_darken = if o.front_dot < 0.0 { 1.0 + o.front_dot * 0.42 } else { 1.0 };
                o.t_occ_hz = clamp(rp.occ_hz * back_darken, 155.0, 15500.0);
                o.t_pan = clamp(rx / (eff_dist + 1.1), -0.88, 0.88) * (0.35 + 0.65 * rp.stereo_width);
            }
        }
        let ship_fdn_fb = clamp((-6.9 * 0.052 / self.sm_rt60.max(0.30)).exp(), 0.25, 0.90);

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
            // Constant LOUD warm-saturated Reactor & Engine Room Magnetic Containment Hum + Plasma Turbine Throb!
            let core = self.react_ph.sin() * 0.72
                + (self.react_ph * 1.5).sin() * 0.34
                + (self.react_ph * 2.0).sin() * 0.44
                + self.react_ph2.sin() * 0.30
                + (self.react_ph * 3.0).sin() * 0.16;
            let turbine_throb = 0.86 + 0.14 * (TAU * 1.65 * self.t).sin();
            let prev_p = self.pump_ph;
            self.pump_ph += clamp(self.params[P_PUMP_RATE], 0.2, 2.4) * dt;
            if self.pump_ph >= 1.0 { self.pump_ph -= 1.0; }
            let mut surge = 0.0f32;
            let mut valve = 0.0f32;
            if self.pump_ph < 0.38 {
                let e = (PI * (self.pump_ph / 0.38)).sin();
                surge = self.svf_pump.tick(self.cn_pump.brown_tick(self.rng.signed()) * 1.6, 145.0 + 340.0 * e, 1.7, sr, 0) * e;
            } else if self.pump_ph > 0.48 && self.pump_ph < 0.85 {
                let e = (PI * ((self.pump_ph - 0.48) / 0.37)).sin();
                surge = self.svf_pump.tick(self.cn_pump.pink(self.rng.signed()) * 0.55, 580.0 + 280.0 * e, 1.4, sr, 1) * e * 0.35;
            }
            if prev_p < 0.38 && self.pump_ph >= 0.38 { valve = 1.3; }
            let pipe = self.pipe_m.tick(surge + valve * 0.3) * 1.15 + self.valve_m.tick(valve) * 0.65;
            let s_react = fast_tanh((core * 1.12 * turbine_throb + surge * 0.72 + pipe * 0.68) * 1.38) * self.params[P_REACTOR_LEVEL] * 1.20;

            // Obj 3: EARTH-SHATTERING HEAVY ARTILLERY BATTERY CANNON (AAA Dead Space / Alien: Isolation Spec!)
            // Massive ballistic crack + PARALLEL CRUSHED INDUSTRIAL GRIT + seismic mono sub bomb + whole-hull steel roar!
            let mut s_battle = 0.0f32;
            for v in &mut self.battles {
                if !v.active { continue; }
                v.age += dt;
                if v.age >= v.dur { v.active = false; continue; }
                let t = v.age;
                // OUTSIDE-SHIP ARTILLERY: DEEP BASS-ONLY (<180 Hz), MASSIVELY DRAGGED OUT, ZERO DRY/BRIGHT CRACK!
                let atk = (t / 0.040).min(1.0); // Soft rolling hull-transmitted onset (NOT a dry close crack!)
                let sub_f = v.sub_e + (v.sub_s - v.sub_e) * (-t * 2.0).exp();
                v.sub_ph += TAU * sub_f * dt;
                let sub_env = atk * (-t * if v.heavy { 0.42 } else { 0.56 }).exp();
                let sub = (v.sub_ph.sin() * 1.75 + (v.sub_ph * 0.5).sin() * 0.95) * sub_env;

                // Dark, dragged-out bass-only hull blast wave (180Hz -> 75Hz steep 2-pole lowpass!)
                let raw = self.rng.signed();
                let cut = 75.0 + 135.0 * (-t * 0.75).exp();
                let blast = v.lp2.lp(v.lp1.lp(raw, cut, sr), cut * 1.05, sr) * atk * (-t * 0.48).exp() * 2.6;

                let exc = if t < 0.035 { (1.0 - t / 0.035) * 1.8 } else { 0.0 } + blast * 0.42;
                let hull = (v.m1.tick(exc) * 1.6 + v.m2.tick(exc) * 0.95) * 1.15;

                let body = sub * 0.95 + blast * 1.05 + hull * 0.75;
                let sat = body.signum() * (1.0 - (-body.abs() * 1.35).exp());
                let tail_fade = ((v.dur - t) / 0.18).clamp(0.0, 1.0);
                s_battle += sat * v.vel * tail_fade;
            }
            s_battle = s_battle.signum() * (1.0 - (-s_battle.abs() * 1.45).exp()) * self.params[P_CANNON_LEVEL] * 1.48;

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

            // Smooth per-sample spatial slew (~18ms -> ZERO zipper crackling when walking or dragging!)
            let slew = 1.0 - (-1.0 / (0.055 * sr)).exp();

            // 0: Bridge 20-Panel Console Array (governed by the EXACT SAME emergent 65 dB acoustic law!)
            {
                let o = &mut self.objs[0];
                o.smooth_step(slew);
                let tl = self.term_l[i] * 2.45;
                let tr = self.term_r[i] * 2.45;
                dry_l   += tl * o.direct_g;
                dry_r   += tr * o.direct_g;
                booth_l += tl * o.booth_g;
                booth_r += tr * o.booth_g;
                space_l += tl * o.space_g;
                space_r += tr * o.space_g;
                far_l   += tl * o.far_g * 0.35;
                far_r   += tr * o.far_g * 0.35;
                bed_l   += tl * (o.direct_g + o.booth_g * 0.4);
                bed_r   += tr * (o.direct_g + o.booth_g * 0.4);
            }

            // Tick all 10 combat/dread sources, Rain, Armory Factory, Bridge Ambience, Distinct Vents & 6 Outside Thrusters!
            let mut c_sigs = [0.0f32; NUM_COMBAT_SLOTS];
            self.combat_bank.tick_all(&mut c_sigs);
            let clvl = self.params[P_COMBAT_LEVEL];
            let (rain_l, rain_r) = self.rain_player.process(self.params[P_RAIN_LEVEL]);
            let rain_mono = 0.5 * (rain_l + rain_r);
            let s_armory = self.armory_factory.tick(self.params[P_ARMORY_LEVEL]);
            let s_bridge_amb = self.bridge_amb.tick(0.85);
            let mut thr_sigs = [0.0f32; NUM_THRUSTERS];
            self.thrusters.tick_all(self.params[P_THRUST_THROTTLE], self.params[P_THRUST_MODE].round() as u32, &mut thr_sigs);
            let mut hvac_sigs = [0.0f32; NUM_HVAC];
            self.hvac.tick_all(self.params[P_VENT_LEVEL], self.params[P_VENT_RPM], &mut hvac_sigs);
            let (s_plasma, s_mg_ext, s_breech) = self.heavy_extras.tick(self.params[P_MG_FIRE] >= 0.5, self.params[P_MG_RPM], clvl);
            let s_droid = self.droid.tick(self.params[P_DROID_LEVEL]);
            let s_alien = self.alien.tick(self.params[P_ALIEN_LEVEL]);
            let s_col = self.metal_col.tick() + self.bowed_rack.tick(sr) * 1.15;
            let s_grav = self.gravity_fold.tick();

            let mono_sigs: [f32; NUM_OBJECTS] = [
                0.0,
                (hvac_sigs[2] * 0.85 + s_vent * 0.35), // 1: Spine Main Trunk Duct Blower (mono recessed!)
                s_react * 1.25,         // 2: Reactor & Engine Room Constant Hum (LOUD!)
                s_battle * 3.15,        // 3: External Broadside Artillery (~2x louder & massively bassy!)
                s_laser,                // 4: Silent Laser Optical Interlock
                s_chime,                // 5: PA Caution Chime
                s_rhodes * 1.15,        // 6: Rhodes
                s_bass * 1.20,          // 7: Upright Bass
                s_ens * 1.15,           // 8: Ensemble
                c_sigs[0] * clvl * 2.4, // 9:  Shield Hit
                c_sigs[1] * clvl * 1.45,// 10: Armor Ricochet (muffled highs, deep armor bass!)
                c_sigs[2] * clvl * 2.8, // 11: PD Flak (heavier & bassier in Gun Deck!)
                c_sigs[3] * clvl * 2.9, // 12: Railgun (heavier & bassier!)
                c_sigs[4] * clvl * 3.1, // 13: Torpedo (massive sub shockwave!)
                c_sigs[5] * clvl * 2.2, // 14: EMP
                c_sigs[6] * clvl * 2.1, // 15: Debris Hail
                c_sigs[7] * clvl * 2.1, // 16: Breach Vent
                c_sigs[8] * clvl * 2.3, // 17: Thruster Burst Event
                s_col * clvl * 2.25,    // 18: HUGE METAL-TO-METAL SCRAPING COLLISION (10-Param Procedural!)
                rain_mono,              // 19: Rain Canopy
                s_armory * 1.40,        // 20: Armory Munitions Factory (continuous loud bullet manufacturing!)
                s_bridge_amb * 0.90,    // 21: Continuous Command Bridge Ambience
                hvac_sigs[0] * 1.05,    // 22: Bridge Overhead AC Unit (mono recessed)
                hvac_sigs[6] * 1.22,    // 23: Reactor Port Main Cooling Louver (heavy mono recessed)
                thr_sigs[0] * 1.65,     // 24: Aft Main Port Thruster (outside)
                thr_sigs[1] * 1.65,     // 25: Aft Main Starboard Thruster (outside)
                thr_sigs[2] * 1.45,     // 26: Port Mid RCS Thruster (outside)
                thr_sigs[3] * 1.45,     // 27: Starboard Mid RCS Thruster (outside)
                thr_sigs[4] * 1.50,     // 28: Port Bow Retro Thruster (outside)
                thr_sigs[5] * 1.50,     // 29: Starboard Bow Retro Thruster (outside)
                hvac_sigs[1] * 1.00,    // 30: Bridge Stbd O2 Scrubber Duct (mono recessed)
                hvac_sigs[3] * 1.08,    // 31: Quarters Wall AC & Dehumidifier (mono recessed)
                hvac_sigs[4] * 1.15,    // 32: Gun Deck Cordite Fume Extractor Fan (mono recessed)
                hvac_sigs[5] * 1.20,    // 33: Armory Industrial Fume Hood & Air Tank (mono recessed)
                hvac_sigs[7] * 1.18,    // 34: Reactor Stbd Turbine Cooling Blower (mono recessed)
                s_breech * 1.25,        // 35: Gun Deck Armored Breech Autoloader & Brass Chamber Reload!
                s_plasma * 2.55,        // 36: External Plasma Lance Cannon (outside hull!)
                s_mg_ext * 2.65,        // 37: External Continuous 30mm Heavy Machine Gun (outside hull!)
                s_droid * 1.35,         // 38: Autonomous Roaming Maintenance Droid (DROID-7!)
                s_alien * 1.55,         // 39: Autonomous Stalking Hull Alien!
                s_grav * 2.15,          // 40: Brand-New Quantum Gravity Fold / Singularity Resonance!
            ];

            // 100% UNIVERSAL, NON-HARDCODED PROCEDURAL ROUTING FOR EVERY SINGLE SOURCE ON OR OUTSIDE THE SHIP!
            for idx in 1..NUM_OBJECTS {
                let o = &mut self.objs[idx];
                o.smooth_step(slew);
                let raw = mono_sigs[idx];
                if raw == 0.0 { continue; }

                // 4-POLE (-24 dB/oct) STEEP PHYSICAL HIGH-VS-LOW LAW:
                // Highs die sharply across walls & distance while deep lows carry full energy far!
                let f1 = o.occ_flt.lp(raw, o.occ_hz, sr);
                let f2 = o.occ_flt2.lp(f1, (o.occ_hz * 1.04).min(16500.0), sr);
                let f3 = o.occ_flt3.lp(f2, (o.occ_hz * 1.10).min(16500.0), sr);
                let filt = o.occ_flt4.lp(f3, (o.occ_hz * 1.18).min(16500.0), sr);

                let shaped = if o.ear_overload > 0.02 {
                    let drv = 1.0 + o.ear_overload * 3.2;
                    fast_tanh(filt * drv) * (1.0 - o.ear_overload * 0.25)
                } else {
                    filt
                };

                let hs_shadow = o.hs_flt.lp(shaped, 1900.0, sr);
                let sc = o.stereo_close;
                let eff_pan = o.pan * (0.20 + 0.80 * sc);
                let a = (eff_pan + 1.0) * 0.25 * PI;
                let pl = a.cos();
                let pr = a.sin();
                let b_m = 0.5 * (pl + pr);
                let b_pl = b_m + (pl - b_m) * sc;
                let b_pr = b_m + (pr - b_m) * sc;

                let (sl, sr_s) = if idx == 19 {
                    let rm = 0.5 * (rain_l + rain_r);
                    let rl = rm + (rain_l - rm) * sc;
                    let rr = rm + (rain_r - rm) * sc;
                    (rl * o.direct_g, rr * o.direct_g)
                } else {
                    let sh_amt = eff_pan.abs() * 0.65;
                    let sig_l = if eff_pan > 0.0 { shaped * (1.0 - sh_amt) + hs_shadow * sh_amt } else { shaped };
                    let sig_r = if eff_pan < 0.0 { shaped * (1.0 - sh_amt) + hs_shadow * sh_amt } else { shaped };
                    (sig_l * o.direct_g * pl, sig_r * o.direct_g * pr)
                };

                let wet_exp = shaped.signum() * (1.0 - (-shaped.abs() * 1.45).exp());
                dry_l    += sl;
                dry_r    += sr_s;
                booth_l  += shaped * o.booth_g * b_pl;
                booth_r  += shaped * o.booth_g * b_pr;
                space_l  += shaped * o.space_g * b_pl;
                space_r  += shaped * o.space_g * b_pr;
                far_l    += wet_exp * o.far_g * 1.32 * b_pl;
                far_r    += wet_exp * o.far_g * 1.32 * b_pr;
                metal_in += wet_exp * o.metal_g * 0.62;

                if idx == 1 || idx == 2 || (idx >= 6 && idx <= 8) || idx >= 19 {
                    bed_l += sl + shaped * o.booth_g * 0.30 * b_pl;
                    bed_r += sr_s + shaped * o.booth_g * 0.30 * b_pr;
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

            // PURE MONO RECESSED SUB-FLOOR HULL HUM (NO wide stereo in-your-face pink hiss!
            // All 8 AC units, exhaust fans & ventilation ducts now come from real mono recessed 3D points!)
            let wa_m = self.rng.signed();
            let vent_lvl = self.params[P_VENT_LEVEL];
            let fan_m = 0.86 + 0.14 * self.amb_fan_ph.sin();
            let mono_air = self.svf_vent_sp_l.tick(self.cn_vent_sp_l.pink(wa_m) * 0.32, (room_air_hz * 0.58).min(460.0), 0.85, sr, 0) * fan_m * vent_lvl * 0.09;
            let floor_hum = (hull_l + hull_r) * 0.16 + (self.amb_sub_ph.sin() * 0.50 + (self.amb_sub_ph * 1.498).sin() * 0.20) * self.params[P_HULL_BED] * 0.055;
            let (dread_l, dread_r) = self.dread_engine.process(self.params[P_DREAD_LEVEL]);
            let (creak_l, creak_r) = self.hull_life.process(self.params[P_HULL_CREAK]);

            let vent_sp_l = mono_air + floor_hum * 0.78;
            let vent_sp_r = vent_sp_l;
            booth_l += vent_sp_l * 0.75 + dread_l * 0.72 + creak_l * 0.22;
            booth_r += vent_sp_r * 0.75 + dread_r * 0.72 + creak_r * 0.22;
            space_l += vent_sp_l * 0.85 + dread_l * 0.85 + creak_l * 0.48;
            space_r += vent_sp_r * 0.85 + dread_r * 0.85 + creak_r * 0.48;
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

            // Feed Chassis/Steel-Plate FFT Body Convolver ONLY from ALREADY-RAYTRACED & LPF-FILTERED signals!
            let body_src_l = booth_l * 0.42 + space_l * 0.25;
            let body_src_r = booth_r * 0.42 + space_r * 0.25;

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

        ship_fdn_fb
        };
        let fdn_damp = clamp(0.45 - stow_damp * 0.32, 0.08, 0.48);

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
                &self.ir_rooms, &self.sm_room_weights,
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
#[no_mangle] pub extern "C" fn aether_entities_ptr() -> *const f32 { eng().entity_xy.as_ptr() }
#[no_mangle] pub extern "C" fn aether_sample_buf_ptr() -> *mut f32 { eng().modular.sampler.buf.as_mut_ptr() }
#[no_mangle] pub extern "C" fn aether_sample_set_len(n: u32) { eng().modular.sampler.set_len(n as usize); }
#[no_mangle] pub extern "C" fn aether_mz_clear() { eng().modular.mz_sampler.clear(); }
#[no_mangle] pub extern "C" fn aether_mz_staging_ptr() -> *mut f32 { eng().modular.mz_sampler.staging.as_mut_ptr() }
#[no_mangle] pub extern "C" fn aether_mz_commit_zone(len: u32, root_midi: f32, sustain: u32) -> u32 {
    eng().modular.mz_sampler.commit_zone(len as usize, root_midi, sustain != 0) as u32
}
#[no_mangle] pub extern "C" fn aether_mz_zone_count() -> u32 { eng().modular.mz_sampler.zone_count() as u32 }
#[no_mangle] pub extern "C" fn aether_mz_staging_r_ptr() -> *mut f32 { eng().modular.mz_sampler.staging_r.as_mut_ptr() }
#[no_mangle] pub extern "C" fn aether_mz_commit_zone_stereo(len: u32, root_midi: f32, sustain: u32, has_stereo: u32) -> u32 {
    eng().modular.mz_sampler.commit_zone_stereo(len as usize, root_midi, sustain != 0, has_stereo != 0) as u32
}
#[no_mangle] pub extern "C" fn aether_synth_param(idx: u32, val: f32) {
    let i = idx as usize;
    if i < modular_synth::NUM_SYNTH_PARAMS && val.is_finite() { eng().modular.p[i] = val; }
}
#[no_mangle] pub extern "C" fn aether_synth_note_on(midi: f32) { eng().modular.note_on(midi); }
#[no_mangle] pub extern "C" fn aether_synth_note_off() { eng().modular.note_off(); }
#[no_mangle] pub extern "C" fn aether_synth_note_on_mpe(midi: f32, vel: f32, slide: f32, press: f32) {
    eng().modular.note_on_mpe(midi, vel, slide, press);
}
#[no_mangle] pub extern "C" fn aether_synth_note_off_midi(midi: f32) { eng().modular.note_off_midi(midi); }
#[no_mangle] pub extern "C" fn aether_synth_mpe_expr(midi: f32, bend: f32, slide: f32, press: f32) {
    eng().modular.set_mpe_expr(midi, bend, slide, press);
}
#[no_mangle] pub extern "C" fn aether_wt_buf_ptr() -> *mut f32 { eng().modular.wt_frames.as_mut_ptr() }
#[no_mangle] pub extern "C" fn aether_mseg_buf_ptr(idx: u32) -> *mut f32 { eng().modular.mseg_curves[(idx & 1) as usize].as_mut_ptr() }
#[no_mangle] pub extern "C" fn aether_mod_set(slot: u32, active: u32, src: u32, dst: u32, amt: f32) {
    eng().modular.set_mod_slot(slot as usize, active != 0, src as u8, dst as u8, amt);
}
#[no_mangle] pub extern "C" fn aether_snapin_set(lane: u32, slot: u32, kind: u32, enabled: u32, p1: f32, p2: f32, p3: f32, mix: f32) {
    eng().modular.set_snapin(lane as usize, slot as usize, kind as u8, enabled != 0, p1, p2, p3, mix);
}
#[no_mangle] pub extern "C" fn aether_lane_set(lane: u32, gain: f32, pan: f32, mute: u32, solo: u32) {
    eng().modular.set_lane_mix(lane as usize, gain, pan, mute != 0, solo != 0);
}
#[no_mangle] pub extern "C" fn aether_mod_out_ptr() -> *const f32 { eng().modular.mod_out.as_ptr() }
#[no_mangle] pub extern "C" fn aether_ext_in_ptr() -> *mut f32 { eng().ext_in_buf.as_mut_ptr() }
#[no_mangle] pub extern "C" fn aether_comp_reset(bpm: f32, loop_beats: f32) { eng().composer.reset(bpm, loop_beats); }
#[no_mangle] pub extern "C" fn aether_comp_set_playing(on: u32) { eng().composer.playing = on != 0; }
#[no_mangle] pub extern "C" fn aether_comp_seek(beat: f32) { eng().composer.cur_beat = beat.max(0.0); }
#[no_mangle] pub extern "C" fn aether_comp_beat() -> f32 { eng().composer.cur_beat }
#[no_mangle] pub extern "C" fn aether_comp_set_bpm(bpm: f32) { eng().composer.bpm = clamp(bpm, 30.0, 240.0); }
#[no_mangle] pub extern "C" fn aether_comp_set_delay(ms: f32, fb: f32) { eng().composer.delay_time_ms = clamp(ms, 20.0, 1250.0); eng().composer.delay_fb = clamp(fb, 0.0, 0.86); }
#[no_mangle] pub extern "C" fn aether_comp_set_track(t: u32, engine: u32, voice: u32, vol: f32, pan: f32, space_3d: u32, x: f32, y: f32, z: f32, motion: u32, m_spd: f32, m_rad: f32) {
    eng().composer.set_track(t as usize, engine as u8, voice as u8, vol, pan, space_3d != 0, x, y, z, motion as u8, m_spd, m_rad);
}
#[no_mangle] pub extern "C" fn aether_comp_set_track_fx(t: u32, cutoff: f32, q: f32, drive: f32, bode_hz: f32, bode_mix: f32, at_amt: f32, at_scale: u32, del_send: f32, rev_send: f32, mute: u32, solo: u32) {
    eng().composer.set_track_fx(t as usize, cutoff, q, drive, bode_hz, bode_mix, at_amt, at_scale as u8, del_send, rev_send, mute != 0, solo != 0);
}
#[no_mangle] pub extern "C" fn aether_comp_set_track_env(t: u32, atk: f32, rel: f32, fm: f32, detune: f32, morph: f32, oct: f32) {
    eng().composer.set_track_env(t as usize, atk, rel, fm, detune, morph, oct);
}
#[no_mangle] pub extern "C" fn aether_comp_clear_events() { eng().composer.events.clear(); }
#[no_mangle] pub extern "C" fn aether_comp_add_event(track: u32, beat: f32, dur: f32, note: f32, vel: f32) {
    eng().composer.add_event(track as u8, beat, dur, note, vel);
}
#[no_mangle] pub extern "C" fn aether_comp_trigger_now(track: u32, note: f32, vel: f32, dur: f32) {
    eng().composer.trigger_track_event(track as usize, note, vel, dur);
}
#[no_mangle] pub extern "C" fn aether_comp_load_preset(id: u32) { eng().composer.load_preset(id); }
#[no_mangle] pub extern "C" fn aether_comp_track_pos_ptr() -> *const f32 { eng().composer.track_pos_xy.as_ptr() }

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

    #[test]
    fn emergent_physics_no_dry_outside_and_quiet_console_isolation() {
        let mut e = AetherShipEngine::new(48000.0);
        // Listener in Bridge (Room 0)
        e.set_player(0.50, 0.48, 0.18, 0.0);
        for o in &mut e.objs { o.smooth_step(1.0); }
        let term_bridge_wet = e.objs[0].booth_g + e.objs[0].space_g;
        let term_bridge_hz = e.objs[0].occ_hz;
        // Outside Artillery (idx 3) and Outside Ricochet (idx 10) MUST BOTH have strictly 0.0 dry!
        assert_eq!(e.objs[3].direct_g, 0.0, "Outside artillery leaked dry!");
        assert_eq!(e.objs[10].direct_g, 0.0, "Outside ricochet leaked dry!");
        assert!(e.objs[3].far_g > 0.65, "Outside artillery needs strong wet bass tail: {}", e.objs[3].far_g);
        assert!(e.objs[10].far_g > 0.70, "Outside ricochet needs strong wet tail: {}", e.objs[10].far_g);
        assert!(e.objs[10].occ_hz <= 235.0, "Outside ricochet highs must be heavily muffled: {}Hz", e.objs[10].occ_hz);
        // Verify all mono AC/Fan/Duct units are recessed mono & zero dry!
        for &hi in &[1usize, 22, 23, 30, 31, 32, 33, 34] {
            assert_eq!(e.objs[hi].direct_g, 0.0, "HVAC unit {hi} must be zero dry!");
            assert!(e.objs[hi].stereo_close <= 0.19, "HVAC unit {hi} must be mono recessed: {}", e.objs[hi].stereo_close);
        }
        // Inside Gun Deck (Room 3, next to Artillery): Artillery must be VERY loud & bassy!
        e.set_player(0.76, 0.48, 0.40, 0.0);
        for o in &mut e.objs { o.smooth_step(1.0); }
        let art_gundeck = e.objs[3].far_g;
        assert!(art_gundeck > 2.0, "Gun Deck artillery must be massively loud & bassy: {art_gundeck}");
        // Far away in Crew Quarters (Room 2): Artillery still powerfully audible!
        e.set_player(0.20, 0.48, 0.48, 0.0);
        for o in &mut e.objs { o.smooth_step(1.0); }
        let art_far = e.objs[3].far_g;
        assert!(art_far > 1.35, "Far-away artillery must still be loud: {art_far}");

        // Walk to Reactor Bay (Room 5): quiet Bridge consoles must drop sharply & lowpass, while Reactor & Armory roar!
        e.set_player(0.50, 0.48, 0.80, 0.0);
        for o in &mut e.objs { o.smooth_step(1.0); }
        let term_reactor_wet = e.objs[0].booth_g + e.objs[0].space_g;
        let term_reactor_hz = e.objs[0].occ_hz;
        assert_eq!(e.objs[0].direct_g, 0.0, "Bridge console in another room must have 0.0 dry!");
        assert!(term_reactor_wet < term_bridge_wet * 0.30, "Quiet console spread too far! bridge={term_bridge_wet:.3} reactor={term_reactor_wet:.3}");
        assert!(term_reactor_hz < term_bridge_hz * 0.40, "Quiet console LPF did not darken! bridge={term_bridge_hz:.0} reactor={term_reactor_hz:.0}");
        assert!(e.objs[2].space_g > 0.70, "Reactor must be loud & reverberant in Reactor Bay: {}", e.objs[2].space_g);

        // Fire all 6 ship thrusters at 100% Full Burn + Armory Factory + rapid movement -> ZERO crackle/clip!
        e.params[P_THRUST_THROTTLE] = 1.0;
        e.params[P_THRUST_MODE] = 5.0;
        e.params[P_ARMORY_LEVEL] = 1.2;
        let mut prev_l = 0.0f32;
        let mut max_step = 0.0f32;
        for b in 0..160 {
            e.set_player(0.18 + (b as f32 / 160.0) * 0.68, 0.48, 0.14 + (b as f32 / 160.0) * 0.72, 0.0);
            e.process(128);
            for i in 0..128 {
                let l = e.out_l[i];
                let d = (l - prev_l).abs();
                if b > 10 && d > max_step { max_step = d; }
                prev_l = l;
                assert!(l.is_finite() && l.abs() <= 0.94);
            }
        }
        println!("EMERGENT LAW TEST OK | console wet: Bridge {term_bridge_wet:.2} ({term_bridge_hz:.0}Hz) -> Reactor {term_reactor_wet:.2} ({term_reactor_hz:.0}Hz) | max_sample_step={max_step:.3}");
        assert!(max_step < 0.35, "Zipper click/crackle detected: max_sample_step={max_step:.3}");
    }

    #[test]
    fn real_64x6_dual_band_cone_raytracing_open_vs_sealed_doors() {
        let mut e = AetherShipEngine::new(48000.0);
        // Listener in Spine Corridor (Room 1), measuring Quarters Rhodes (idx 6) & Armory Factory (idx 20)
        e.params[P_DOORS_SEALED] = 0.0;
        e.set_player(0.50, 0.48, 0.48, 0.0);
        for o in &mut e.objs { o.smooth_step(1.0); }
        let rhodes_open_hz = e.objs[6].occ_hz;
        let armory_open_hz = e.objs[20].occ_hz;
        let segs_open = e.ray_field.num_segs;

        // Seal bulkhead doors -> bounced cones can NO LONGER pour through open doorways!
        e.params[P_DOORS_SEALED] = 1.0;
        e.set_player(0.50, 0.48, 0.48, 0.0);
        for o in &mut e.objs { o.smooth_step(1.0); }
        let rhodes_sealed_hz = e.objs[6].occ_hz;
        let armory_sealed_hz = e.objs[20].occ_hz;

        // Benchmark 100 full 64x6 cone-raytrace + 35-source updates
        let t0 = Instant::now();
        for k in 0..100 {
            e.set_player(0.20 + (k as f32 * 0.006), 0.48, 0.15 + (k as f32 * 0.006), 0.0);
        }
        let us_per_trace = (t0.elapsed().as_secs_f64() * 1e6) / 100.0;
        println!("CONE RAYTRACER OK | segs={segs_open} | Rhodes Hz open={rhodes_open_hz:.0} -> sealed={rhodes_sealed_hz:.0} | Armory Hz open={armory_open_hz:.0} -> sealed={armory_sealed_hz:.0} | {us_per_trace:.1} us/update");
        assert!(segs_open >= 250, "Expected 64x6 bounce segments: {segs_open}");
        assert!(rhodes_open_hz > rhodes_sealed_hz * 1.45, "Open doorway cones did not brighten Rhodes! open={rhodes_open_hz:.0} sealed={rhodes_sealed_hz:.0}");
        assert!(armory_open_hz > armory_sealed_hz * 1.30, "Open doorway cones did not brighten Armory! open={armory_open_hz:.0} sealed={armory_sealed_hz:.0}");
        assert!(us_per_trace < 1200.0, "Cone raytracer too slow: {us_per_trace:.1} us");
    }

    #[test]
    fn gradual_open_doorway_transition_has_zero_instant_cliffs() {
        let mut e = AetherShipEngine::new(48000.0);
        e.params[P_DOORS_SEALED] = 0.0;
        // Walk smoothly from Bridge (z=0.18) straight through the OPEN doorway (z=0.28) into Spine (z=0.40) in 32 tiny steps!
        let mut prev_hz = 0.0f32;
        let mut prev_wet = 0.0f32;
        let mut max_hz_ratio = 1.0f32;
        let mut max_wet_delta = 0.0f32;
        for step in 0..=32 {
            let z = 0.18 + (step as f32 / 32.0) * 0.22;
            e.set_player(0.50, 0.48, z, 0.0);
            for o in &mut e.objs { o.smooth_step(1.0); }
            let hz = e.objs[0].occ_hz;
            let wet = e.objs[0].booth_g + e.objs[0].space_g;
            if step > 0 {
                let ratio = (hz / prev_hz.max(1.0)).max(prev_hz / hz.max(1.0));
                if ratio > max_hz_ratio { max_hz_ratio = ratio; }
                let dw = (wet - prev_wet).abs();
                if dw > max_wet_delta { max_wet_delta = dw; }
            }
            prev_hz = hz;
            prev_wet = wet;
        }
        println!("GRADUAL OPEN-DOOR TEST OK | max_hz_ratio_per_step={max_hz_ratio:.3} | max_wet_delta_per_step={max_wet_delta:.3}");
        assert!(max_hz_ratio < 1.30, "Instant Hz cliff across open doorway! max_hz_ratio={max_hz_ratio:.3}");
        assert!(max_wet_delta < 0.14, "Instant gain cliff across open doorway! max_wet_delta={max_wet_delta:.3}");
    }

    #[test]
    fn armory_9_layer_factory_has_rich_dynamic_complexity() {
        let mut arm = ArmoryFactoryEngine::new(48000.0);
        let mut min_win = 999.0f32;
        let mut max_win = 0.0f32;
        // Measure 40 consecutive 100ms windows (4.0 seconds) -> verify rich polyrhythmic variation!
        for _ in 0..40 {
            let mut sq = 0.0f32;
            for _ in 0..4800 {
                let s = arm.tick(1.0);
                assert!(s.is_finite() && s.abs() < 2.5);
                sq += s * s;
            }
            let rms = (sq / 4800.0).sqrt();
            if rms < min_win { min_win = rms; }
            if rms > max_win { max_win = rms; }
        }
        let dyn_ratio = max_win / min_win.max(1e-4);
        println!("ARMORY 9-LAYER COMPLEXITY OK | 4s window rms min={min_win:.3} max={max_win:.3} dyn_ratio={dyn_ratio:.2}x");
        assert!(max_win > 0.20, "Armory too quiet: {max_win}");
        assert!(dyn_ratio > 1.35, "Armory too monotonous/flat: dyn_ratio={dyn_ratio:.2}");
    }

    #[test]
    fn full_performance_benchmark_and_new_systems_verification() {
        let mut e = AetherShipEngine::new(48000.0);
        // 1. Verify Thrusters are STRICTLY SILENT (0.0) when idle (throttle == 0.0)!
        let mut thr = [0.0f32; NUM_THRUSTERS];
        for _ in 0..256 { e.thrusters.tick_all(0.0, 0, &mut thr); }
        for k in 0..NUM_THRUSTERS {
            assert_eq!(thr[k], 0.0, "Thruster {k} made sound at 0% idle: {}", thr[k]);
        }

        // 2. Verify Damage-Scaled Huge Metal Collision (Light 0.18 vs Catastrophic 1.00) & Gravity Fold & Heavy MG & Droid & Alien!
        e.params[P_MG_FIRE] = 1.0;
        e.trigger(1, 1.1);  // Artillery + 155mm Chamber Reload
        e.trigger(20, 1.1); // Plasma Lance + Thermal-Cell Reload
        e.trigger(21, 1.1); // Brand-new Quantum Gravity Fold
        e.trigger(22, 1.0); // Droid Emotional Vocal
        e.trigger(23, 1.0); // Alien Growl
        e.trigger(24, 1.0); // Light Metal Collision Hit
        e.trigger(27, 1.0); // Catastrophic Metal Collision Hit

        // Micro-benchmark FULL 41-source engine + 64x6 cone raytracer + 3x FFT + 3-band auto-mixer for 2.0 real-time seconds!
        let blocks = 750; // 2.0 seconds @ 48 kHz
        let t0 = Instant::now();
        let mut max_peak = 0.0f32;
        let mut max_step = 0.0f32;
        let mut prev_l = 0.0f32;
        for b in 0..blocks {
            // Walk continuously every 6th block (~60 Hz movement rate!)
            if (b % 6) == 0 {
                let u = b as f32 / blocks as f32;
                e.set_player(0.28 + 0.45 * u, 0.48, 0.16 + 0.65 * u, 0.0);
            }
            e.process(128);
            for i in 0..128 {
                let l = e.out_l[i];
                let r = e.out_r[i];
                assert!(l.is_finite() && r.is_finite());
                let p = l.abs().max(r.abs());
                if p > max_peak { max_peak = p; }
                let d = (l - prev_l).abs();
                if b > 15 && d > max_step { max_step = d; }
                prev_l = l;
            }
        }
        let elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;
        let us_per_block = (elapsed_ms * 1000.0) / blocks as f64;
        let cpu_pct = (us_per_block / 2666.67) * 100.0;
        let x_realtime = 2000.0 / elapsed_ms;
        println!(
            "FULL ENGINE PERF (41 sources + MG + Reloads + Droid + Alien + MetalCol + GravityFold + 64x6 Rays + 3x FFT): {us_per_block:.1} us/block ({cpu_pct:.1}% CPU, {x_realtime:.2}x realtime) | max_peak={max_peak:.3} | max_step={max_step:.3}"
        );
        assert!(us_per_block < 2100.0, "Engine too slow for real-time: {us_per_block:.1} us/block");
        assert!(max_peak <= 0.92, "Peak exceeded ceiling: {max_peak}");
        assert!(max_step < 0.25, "Movement artifact detected: max_step={max_step:.3}");
    }

    #[test]
    fn typed_instruments_recursive_composition_and_10_bowed_presets() {
        let r1 = BowedMetalRack::new(48000.0);
        let r2 = BowedMetalRack::new(48000.0);
        let mut comp = instruments::CompositeInstrument::new("aether.armory_super_press", 1.35)
            .add(Box::new(r1), 0.7)
            .add(Box::new(r2), 0.5);
        for p in 0..10 {
            comp.apply_preset(p);
            comp.trigger(1.0, 0.85);
            let mut pk = 0.0f32;
            for _ in 0..2400 {
                let s = comp.tick(48000.0);
                assert!(s.is_finite());
                if s.abs() > pk { pk = s.abs(); }
            }
            assert!(pk > 0.05, "Bowed preset {p} silent! pk={pk}");
        }
        println!("TYPED INSTRUMENT & RECURSIVE COMPOSITE TEST OK (all 10 bowed-metal presets verified!)");
    }

    #[test]
    fn alien_magical_and_dark_forest_scene_runs_cleanly_and_fast() {
        let mut e = AetherShipEngine::new(48000.0);
        e.params[P_SCENE_MODE] = 1.0;
        e.params[P_MUSIC_ON] = 1.0;
        e.params[P_MUSIC_LEVEL] = 0.80;
        e.params[P_FX_SHIMMER] = 0.38;
        // Trigger all 8 forest magical/animal/dark events!
        for k in 40..=47 { e.trigger(k, 1.0); }
        let t0 = Instant::now();
        let blocks = 375; // 1.0 second @ 48 kHz
        let mut sum_sq = 0.0f64;
        let mut max_peak = 0.0f32;
        for b in 0..blocks {
            if (b % 8) == 0 {
                let u = b as f32 / blocks as f32;
                e.set_player(0.20 + 0.65 * u, 0.48, 0.22 + 0.58 * u, 0.0);
            }
            e.process(128);
            for i in 0..128 {
                let l = e.out_l[i];
                let r = e.out_r[i];
                assert!(l.is_finite() && r.is_finite());
                let p = l.abs().max(r.abs());
                if p > max_peak { max_peak = p; }
                sum_sq += (l * l + r * r) as f64;
            }
        }
        let us_per_block = (t0.elapsed().as_secs_f64() * 1e6) / blocks as f64;
        let rms = (sum_sq / (blocks * 128 * 2) as f64).sqrt();
        println!("ALIEN FOREST SCENE PERF: {us_per_block:.1} us/block ({:.1}% CPU) | rms={rms:.3} | max_peak={max_peak:.3}", (us_per_block / 2666.67) * 100.0);
        assert!(rms > 0.08, "Forest too quiet: rms={rms}");
        assert!(max_peak <= 0.92, "Forest clipped: max_peak={max_peak}");
        assert!(us_per_block < 1600.0, "Forest too slow: {us_per_block:.1} us/block");
    }

    #[test]
    fn phase_plant_modular_synth_autotune_freqshift_sampler_and_huge_aliens() {
        let mut e = AetherShipEngine::new(48000.0);
        // Load a real synthetic 0.5s audio buffer into the WASM Sample/Granular Loader!
        for i in 0..24000 {
            e.modular.sampler.buf[i] = (TAU * 220.0 * (i as f32 / 48000.0)).sin() * 0.5;
        }
        e.modular.sampler.set_len(24000);
        // Switch to Modular Synth Lab (mode 2) with Cross-FM + Granular + Auto-Tune + Bode FreqShifter (-85 Hz) + Delay!
        e.params[P_SCENE_MODE] = 2.0;
        e.modular.p[37] = 0.75; // Auto-Tune ON!
        e.modular.p[40] = -85.0; // Bode Frequency Shifter -85 Hz!
        e.modular.p[41] = 0.70;
        e.modular.note_on(45.0);
        let t0 = Instant::now();
        let mut pk = 0.0f32;
        for _ in 0..200 {
            e.process(128);
            for i in 0..128 {
                let l = e.out_l[i]; let r = e.out_r[i];
                assert!(l.is_finite() && r.is_finite());
                pk = pk.max(l.abs().max(r.abs()));
            }
        }
        let us = (t0.elapsed().as_secs_f64() * 1e6) / 200.0;
        println!("MODULAR SYNTH LAB PERF (Cross-FM + Granular Sampler + Auto-Tune + Bode FreqShifter + Delay + 3x FFT): {us:.1} us/block | peak={pk:.3}");
        assert!(pk > 0.12 && pk <= 0.92, "Modular synth bad peak: {pk}");
        assert!(us < 1200.0, "Modular synth too slow: {us:.1} us");

        // Also test all 4 Huge Non-Tonal Alien Leviathans (triggers 48..51) + Rain toggle in Forest!
        e.params[P_SCENE_MODE] = 1.0;
        e.params[P_RAIN_LEVEL] = 0.90;
        for k in 48..=51 { e.trigger(k, 1.1); }
        let mut apk = 0.0f32;
        for _ in 0..120 {
            e.process(128);
            for i in 0..128 {
                assert!(e.out_l[i].is_finite() && e.out_r[i].is_finite());
                apk = apk.max(e.out_l[i].abs().max(e.out_r[i].abs()));
            }
        }
        println!("HUGE ALIEN LEVIATHANS + RAIN TEST OK | peak={apk:.3}");
        assert!(apk > 0.15 && apk <= 0.92);
    }

    #[test]
    fn universal_3d_2d_composer_all_5_presets_and_perf() {
        let mut e = AetherShipEngine::new(48000.0);
        e.params[P_SCENE_MODE] = 3.0;
        e.params[P_FX_SHIMMER] = 0.35;
        e.params[P_CONV_ROOM_MIX] = 0.38;
        e.params[P_SPACE_MIX] = 1.15;
        for preset in 0..5u32 {
            e.composer.load_preset(preset);
            e.composer.playing = true;
            let t0 = Instant::now();
            let mut peak = 0.0f32;
            let mut sum_sq = 0.0f32;
            let blocks = 375; // 1.0s stereo per preset
            for _ in 0..blocks {
                e.process(128);
                for i in 0..128 {
                    let l = e.out_l[i];
                    let r = e.out_r[i];
                    assert!(l.is_finite() && r.is_finite(), "NaN in composer preset {}", preset);
                    peak = peak.max(l.abs().max(r.abs()));
                    sum_sq += 0.5 * (l * l + r * r);
                }
            }
            let us_per_blk = t0.elapsed().as_secs_f64() * 1e6 / blocks as f64;
            let rms = (sum_sq / (blocks * 128) as f32).sqrt();
            println!(
                "COMPOSER PRESET {} PERF: {:.1} us/block ({:.1}% CPU, {:.2}x RT) | rms={:.3} | peak={:.3}",
                preset, us_per_blk, us_per_blk / 2666.7 * 100.0, 2666.7 / us_per_blk.max(1.0), rms, peak
            );
            assert!(peak > 0.05 && peak <= 0.99, "Preset {} peak out of range: {}", preset, peak);
        }
    }

    #[test]
    fn phase_plant_pro_multipass_mseg_custom_wt_mod_matrix_mpe_polyphony() {
        let mut e = AetherShipEngine::new(48000.0);
        e.params[P_SCENE_MODE] = 2.0;
        // Enable Multipass 3-Band Crossover Split + Custom Drawable Wavetable + Disperser + Comb + OTT + Phaser!
        e.modular.p[0] = 4.0;   // Custom Wavetable
        e.modular.p[48] = 1.0;  // Multipass 3-Band Split ON!
        e.modular.p[49] = 180.0;
        e.modular.p[50] = 2400.0;
        // Write custom drawable MSEG curve & Wavetable harmonic frame
        for i in 0..modular_synth::MSEG_POINTS { e.modular.mseg_curves[0][i] = i as f32 / 63.0; }
        for i in 0..modular_synth::WT_SIZE { e.modular.wt_frames[i] = ((i as f32 / 256.0) * std::f32::consts::TAU * 3.0).sin(); }
        // Wire 6 Mod Matrix slots (MSEG1->Cutoff, MSEG2->BodeShift, Chaos->Morph, EnvFol->Dist, Macro3->Comb, Macro4->Delay)
        e.modular.set_mod_slot(0, true, 2, 10, 0.55);
        e.modular.set_mod_slot(1, true, 3, 13, 0.40);
        e.modular.set_mod_slot(2, true, 6, 1, 0.50);
        e.modular.set_mod_slot(3, true, 7, 12, 0.35);
        // Load Snapins across all 3 Multipass bands!
        e.modular.set_snapin(0, 0, 5, true, 160.0, 0.65, 12.0, 0.80); // Sub: Disperser
        e.modular.set_snapin(0, 1, 12, true, 0.0, -0.2, 0.0, 1.0);    // Sub: Pure Mono Maker!
        e.modular.set_snapin(1, 0, 6, true, 220.0, 0.68, 0.35, 0.45); // Mid: Comb Resonator
        e.modular.set_snapin(1, 1, 11, true, 0.55, 0.6, 0.0, 0.85);   // Mid: OTT Dynamics
        e.modular.set_snapin(2, 0, 3, true, 145.0, 0.0, 0.0, 0.65);   // High: Bode FreqShifter
        e.modular.set_snapin(2, 1, 8, true, 1.4, 0.75, 0.45, 0.60);   // High: 6-Stage Phaser
        // Play a 4-note Polyphonic MPE chord with per-note slide & pressure!
        e.modular.note_on_mpe(45.0, 0.95, 0.3, 0.5);
        e.modular.note_on_mpe(52.0, 0.90, 0.6, 0.4);
        e.modular.note_on_mpe(57.0, 0.85, 0.8, 0.7);
        e.modular.note_on_mpe(60.0, 0.88, 0.4, 0.6);

        let t0 = Instant::now();
        let mut peak = 0.0f32;
        for _ in 0..375 {
            e.process(128);
            for i in 0..128 {
                assert!(e.out_l[i].is_finite() && e.out_r[i].is_finite());
                peak = peak.max(e.out_l[i].abs().max(e.out_r[i].abs()));
            }
        }
        let us = t0.elapsed().as_secs_f64() * 1e6 / 375.0;
        println!(
            "PHASE PLANT PRO FULL PERF (4-voice MPE Poly + Custom WT + 2xMSEG + ModMatrix + Multipass 3-Band + Disperser/Comb/OTT/Bode/Phaser + 3xFFT): {:.1} us/block ({:.1}% CPU, {:.2}x RT) | voices={} | peak={:.3}",
            us, us / 2666.7 * 100.0, 2666.7 / us.max(1.0), e.modular.mod_out[8] as u32, peak
        );
        assert!(e.modular.mod_out[8] >= 4.0, "Expected 4 active polyphonic MPE voices");
        assert!(peak > 0.08 && peak <= 0.99, "Unexpected peak: {}", peak);
    }

    #[test]
    fn beyond_phase_plant_10_breakthrough_features_and_all_20_snapins() {
        let mut e = AetherShipEngine::new(48000.0);
        e.params[P_SCENE_MODE] = 2.0;
        // Test Additive Organ + Karplus-Strong + Gravity Well + Euclidean Arp + Lorenz Chaos + Live Mic + All Beyond Snapins (13..20)!
        e.modular.p[0] = 6.0;   // Karplus-Strong Physical String
        e.modular.p[8] = 5.0;   // Additive 16-Harmonic Organ
        e.modular.p[48] = 1.0;  // Multipass 3-Band Split
        e.modular.p[64] = 0.45; // Gravity Well Warp
        e.modular.p[65] = 0.55; // Gravity Sub Fold
        e.modular.p[66] = 1.0;  // Euclidean Polyrhythm Arp ON (5/8)
        e.modular.p[68] = 5.0; e.modular.p[69] = 8.0;
        e.modular.p[72] = 2.4;  // Lorenz Strange Attractor speed
        e.modular.p[73] = 0.8;  // Live Mic input gain
        e.modular.p[74] = 0.5;  // Psychoacoustic Exciter
        e.modular.p[75] = 0.8;  // Stereo Phase Guard (Mono-Sub)
        // Wire Lorenz X/Y mod matrix slots!
        e.modular.set_mod_slot(0, true, 14, 10, 0.50);
        e.modular.set_mod_slot(1, true, 15, 13, 0.45);
        // Load all NEW Snapins 13..20 across the 3 lanes!
        e.modular.set_snapin(0, 0, 15, true, 1200.0, 0.62, 0.4, 0.8); // 4-Pole Moog/303 Ladder
        e.modular.set_snapin(0, 1, 17, true, 140.0, 0.35, 0.0, 0.65); // Physical Material Body (Titanium)
        e.modular.set_snapin(0, 2, 14, true, 90.0, 0.5, 0.0, 0.30);   // Ring Modulator
        e.modular.set_snapin(1, 0, 13, true, 7.0, 35.0, 0.0, 0.45);   // Pitch Shifter (+7st)
        e.modular.set_snapin(1, 1, 18, true, 0.8, 6.0, 1.0, 0.75);    // 3D Doppler Orbit
        e.modular.set_snapin(1, 2, 16, true, 3.0, 12.0, 8.0, 0.35);   // Bit-Resampler & Haas
        e.modular.set_snapin(2, 0, 19, true, 0.0, 0.75, 0.6, 0.80);   // Spectral Freeze (capture then freeze!)
        e.modular.set_snapin(2, 1, 20, true, 0.45, 0.65, 0.0, 0.55);  // Lorenz Chaos Fold

        e.modular.note_on_mpe(45.0, 0.95, 0.5, 0.4);
        e.modular.note_on_mpe(52.0, 0.90, 0.4, 0.5);
        let t0 = Instant::now();
        let mut peak = 0.0f32;
        for blk in 0..375 {
            if blk == 180 { e.modular.set_snapin(2, 0, 19, true, 1.0, 0.75, 0.6, 0.85); } // Engage FREEZE mid-stream!
            for i in 0..128 { e.ext_in_buf[i] = ((blk * 128 + i) as f32 * 0.025).sin() * 0.15; } // Simulated live mic!
            e.process(128);
            for i in 0..128 {
                assert!(e.out_l[i].is_finite() && e.out_r[i].is_finite());
                peak = peak.max(e.out_l[i].abs().max(e.out_r[i].abs()));
            }
        }
        let us = t0.elapsed().as_secs_f64() * 1e6 / 375.0;
        println!(
            "BEYOND PHASE PLANT ULTRA PERF (All 20 Snapins + MaterialBody + 3D Doppler + SpectralFreeze + Lorenz + GravityWell + EuclideanArp + LiveMic + 3xFFT): {:.1} us/block ({:.1}% CPU, {:.2}x RT) | lorenz=({:.2},{:.2}) | peak={:.3}",
            us, us / 2666.7 * 100.0, 2666.7 / us.max(1.0), e.modular.mod_out[12], e.modular.mod_out[13], peak
        );
        assert!(peak > 0.08 && peak <= 0.99, "Unexpected peak: {}", peak);
    }

    #[test]
    fn spectral_resonators_key_harmonic_autotune_harmonizer_and_plugin_host() {
        // 1. Test General Modular PluginHost SDK with all 5 built-in Spectral/Harmonic plugins!
        let mut host = plugins::PluginHost::new();
        for id in [
            "aether.key_harmonic_resonator",
            "aether.spectral_resonator",
            "aether.autotune_harmonizer",
            "aether.spectral_blur",
            "aether.sympathetic_harp",
        ] {
            let p = plugins::create_builtin_plugin(id, 48000.0).expect("missing builtin plugin");
            host.add(p, 0.55);
        }
        host.set_key_context(2, 1, 50.0); // D Minor, MIDI D3
        let mut h_peak = 0.0f32;
        for i in 0..4800 {
            let x = ((i as f32 * 0.031).sin() * 0.45) + if i % 400 < 8 { 0.35 } else { 0.0 };
            let (l, r) = host.process(x, x * 0.9);
            assert!(l.is_finite() && r.is_finite());
            h_peak = h_peak.max(l.abs().max(r.abs()));
        }
        assert!(h_peak > 0.05, "PluginHost silent: {}", h_peak);

        // 2. Test all 5 Spectral/Key Resonator Snapins (21..25) inside AetherModularSynth live!
        let mut e = AetherShipEngine::new(48000.0);
        e.params[P_SCENE_MODE] = 2.0;
        e.modular.p[48] = 1.0; // Multipass 3-Band Split
        e.modular.p[76] = 2.0; // D root key
        e.modular.p[77] = 4.0; // Phrygian Dark scale
        e.modular.set_snapin(0, 0, 21, true, -1.0, 0.90, 2.0, 0.72); // Key-Tracked 12-Band Harmonic Resonator (Follow MIDI!)
        e.modular.set_snapin(1, 0, 22, true, 0.0, 0.88, 0.15, 0.65); // 16-Band Spectral Resonator (Follow MIDI!)
        e.modular.set_snapin(1, 1, 23, true, 0.80, -1.0, -1.0, 0.70);// Auto-Tune 4-Voice Key Harmonizer Choir!
        e.modular.set_snapin(2, 0, 24, true, 0.60, 0.72, 0.45, 0.65);// Spectral Pitch-Blur Diffuser
        e.modular.set_snapin(2, 1, 25, true, -1.0, 0.86, 4.0, 0.60); // Sympathetic 12-String Harp!
        e.modular.note_on_mpe(50.0, 0.95, 0.5, 0.4);
        let t0 = Instant::now();
        let mut peak = 0.0f32;
        for _ in 0..375 {
            e.process(128);
            for i in 0..128 {
                assert!(e.out_l[i].is_finite() && e.out_r[i].is_finite());
                peak = peak.max(e.out_l[i].abs().max(e.out_r[i].abs()));
            }
        }
        let us = t0.elapsed().as_secs_f64() * 1e6 / 375.0;
        println!(
            "SPECTRAL RESONATORS + 4-VOICE AUTO-TUNE HARMONIZER + PLUGIN HOST PERF: {:.1} us/block ({:.1}% CPU, {:.2}x RT) | host_pk={:.3} | synth_pk={:.3}",
            us, us / 2666.7 * 100.0, 2666.7 / us.max(1.0), h_peak, peak
        );
        assert!(peak > 0.08 && peak <= 0.99);
    }

    #[test]
    fn all_31_snapins_vinyl_reverse_vocoder_sub808_shimmer_stutter() {
        let mut e = AetherShipEngine::new(48000.0);
        e.params[P_SCENE_MODE] = 2.0;
        e.modular.p[48] = 1.0; // Multipass 3-Band Split
        e.modular.set_snapin(0, 0, 29, true, 0.95, 95.0, 0.45, 0.85);  // 808 Sub-Bass Harmonic Punch
        e.modular.set_snapin(0, 1, 26, true, 0.42, 0.45, 0.0, 0.65);   // Vinyl Lo-Fi & Tape Wow-Flutter
        e.modular.set_snapin(1, 0, 28, true, 0.35, 1.4, 0.65, 0.72);   // 16-Band Talkbox Vocoder
        e.modular.set_snapin(1, 1, 31, true, 8.0, 0.35, 0.0, 0.55);    // Stutter Glitch Slicer
        e.modular.set_snapin(2, 0, 27, true, 260.0, 12.0, 0.52, 0.72); // Reverse Crystal Shimmer Delay
        e.modular.set_snapin(2, 1, 30, true, 0.78, 0.68, 0.25, 0.75);  // Shimmering Liquid Cloud Micro-Reverb
        e.modular.note_on_mpe(43.0, 0.95, 0.4, 0.5);
        let t0 = Instant::now();
        let mut peak = 0.0f32;
        for _ in 0..375 {
            e.process(128);
            for i in 0..128 {
                assert!(e.out_l[i].is_finite() && e.out_r[i].is_finite());
                peak = peak.max(e.out_l[i].abs().max(e.out_r[i].abs()));
            }
        }
        let us = t0.elapsed().as_secs_f64() * 1e6 / 375.0;
        println!(
            "ALL 31 SNAPINS SUITE (808Punch + VinylTape + TalkboxVocoder + StutterGlitch + ReverseCrystal + LiquidShimmerCloud + 3xFFT): {:.1} us/block ({:.1}% CPU, {:.2}x RT) | peak={:.3}",
            us, us / 2666.7 * 100.0, 2666.7 / us.max(1.0), peak
        );
        assert!(peak > 0.08 && peak <= 0.99);
    }

    #[test]
    fn realistic_violin_piano_brass_flute_convolution_and_orchestral_songs() {
        // 1. Test all 5 physically modeled acoustic generators (7..11) + Snapins 32..36!
        let mut e = AetherShipEngine::new(48000.0);
        e.params[P_SCENE_MODE] = 2.0;
        e.modular.set_snapin(0, 0, 32, true, 0.0, 1.0, 0.65, 0.72); // Stradivarius Body Convolution IR
        e.modular.set_snapin(0, 1, 33, true, 0.55, 1.0, 0.85, 0.55);// 6-Voice Orchestral String Ensemble
        e.modular.set_snapin(1, 0, 34, true, 0.25, 0.15, 0.35, 0.8);// 4-Band Studio Parametric EQ
        e.modular.set_snapin(1, 1, 35, true, 0.45, 0.55, 0.35, 0.7);// Transformer Tape Warmth
        e.modular.set_snapin(2, 0, 36, true, 92.0, 0.42, 0.38, 0.5);// Golden-Ratio Rhythmic Multi-Delay
        for gen in 7..=11u32 {
            e.modular.p[0] = gen as f32;
            e.modular.note_on_mpe(57.0, 0.90, 0.3, 0.4);
            let mut pk = 0.0f32;
            for _ in 0..80 {
                e.process(128);
                for i in 0..128 {
                    assert!(e.out_l[i].is_finite() && e.out_r[i].is_finite());
                    pk = pk.max(e.out_l[i].abs().max(e.out_r[i].abs()));
                }
            }
            assert!(pk > 0.05 && pk <= 0.99, "Acoustic Gen {} peak {}", gen, pk);
        }

        // 2. Test all 3 brand-new Realistic Orchestral & Piano Songs (presets 5, 6, 7)!
        e.params[P_SCENE_MODE] = 3.0;
        for pid in 5..=7u32 {
            e.composer.load_preset(pid);
            e.composer.playing = true;
            let t0 = Instant::now();
            let mut pk = 0.0f32;
            for _ in 0..375 {
                e.process(128);
                for i in 0..128 {
                    assert!(e.out_l[i].is_finite() && e.out_r[i].is_finite());
                    pk = pk.max(e.out_l[i].abs().max(e.out_r[i].abs()));
                }
            }
            let us = t0.elapsed().as_secs_f64() * 1e6 / 375.0;
            println!("ORCHESTRAL SONG PRESET {} PERF: {:.1} us/block ({:.1}% CPU, {:.2}x RT) | peak={:.3}", pid, us, us / 2666.7 * 100.0, 2666.7 / us.max(1.0), pk);
            assert!(pk > 0.08 && pk <= 0.99, "Orchestral preset {} peak {}", pid, pk);
        }
    }

    #[test]
    fn test_legato_glide_and_multizone_sampler_and_realistic_strings() {
        let mut syn = crate::modular_synth::AetherModularSynth::new(48_000.0);
        // Load two synthetic studio-like zones (C4=60, A4=69)
        for i in 0..24_000 {
            let t = i as f32 / 48_000.0;
            syn.mz_sampler.staging[i] = (2.0 * core::f32::consts::PI * 261.63 * t).sin() * 0.7;
        }
        assert_eq!(syn.mz_sampler.commit_zone(24_000, 60.0, true), 1);
        for i in 0..24_000 {
            let t = i as f32 / 48_000.0;
            syn.mz_sampler.staging[i] = (2.0 * core::f32::consts::PI * 440.0 * t).sin() * 0.7;
        }
        assert_eq!(syn.mz_sampler.commit_zone(24_000, 69.0, true), 2);

        // Configure Generator 12 (Real Multi-Zone Sampler) + Mono Legato Glide (mode 2, 180ms)
        syn.p[0] = 12.0; syn.p[78] = 2.0; syn.p[57] = 180.0; syn.p[79] = 0.35; syn.p[80] = 0.65;
        syn.note_on(60.0);
        let mut energy_mz = 0.0f32;
        for _ in 0..8000 {
            let (l, r, _, _) = syn.tick();
            assert!(l.is_finite() && r.is_finite());
            energy_mz += l * l + r * r;
        }
        assert!(energy_mz > 1.0, "Real Multi-Zone Sampler must produce strong stereo output");

        // Trigger overlapping higher note -> true legato glide without dropout!
        syn.note_on(69.0);
        let mut energy_glide = 0.0f32;
        for _ in 0..8000 {
            let (l, r, _, _) = syn.tick();
            assert!(l.is_finite() && r.is_finite());
            energy_glide += l * l + r * r;
        }
        assert!(energy_glide > 1.0, "Legato glide must stay smooth & loud");
        // Release top note while bottom still held -> glides back to 60!
        syn.note_off_midi(69.0);
        for _ in 0..4000 {
            let (l, r, _, _) = syn.tick();
            assert!(l.is_finite() && r.is_finite());
        }
        syn.note_off_midi(60.0);

        // Test upgraded physical BowedStringVoice (Gen 7) & Vintage CS-80 Strings (Gen 13)
        for gen in [7.0f32, 13.0f32] {
            syn.p[0] = gen; syn.p[5] = 0.72; syn.p[78] = 1.0; syn.p[57] = 120.0;
            syn.note_on(62.0);
            let mut e = 0.0f32;
            for _ in 0..12_000 {
                let (l, r, _, _) = syn.tick();
                assert!(l.is_finite() && r.is_finite());
                e += l * l + r * r;
            }
            assert!(e > 1.0, "Generator {} must produce lush output", gen);
            syn.note_off();
        }
    }
}
