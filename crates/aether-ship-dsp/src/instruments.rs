//! Aetherplant Typed Procedural Instrument Architecture (`Instrument` trait + `CompositeInstrument`)
//! + 10 Signature Dread-Wave-Caliber Bowed-Metal / Low-Stroke / Machine Instruments!
//!
//! Every sound source or machine is a typed `Instrument` with declarative `ParamSpec` metadata,
//! presets, speed/mass/grit/dissonance/pressure/sub/decay/ring controls, and recursive composition
//! via `CompositeInstrument` so complex factories, ships, and alien forests compose cleanly!

use core::f32::consts::PI;

const TAU: f32 = 2.0 * PI;

#[inline(always)]
fn clamp(x: f32, a: f32, b: f32) -> f32 {
    if !x.is_finite() { return a; }
    if x < a { a } else if x > b { b } else { x }
}

#[inline(always)]
fn material_clash(x: f32, drive: f32) -> f32 {
    let g = clamp(x * drive, -8.0, 8.0);
    let fold = (g * 1.15).sin() * 0.42 + (g * 2.68).sin() * 0.16;
    let clip = g / (1.0 + g.abs() * 0.72);
    (clip * 0.68 + fold * 0.48) * 0.82
}

#[derive(Clone, Copy)]
pub struct ParamSpec {
    pub name: &'static str,
    pub min: f32,
    pub max: f32,
    pub default: f32,
    pub unit: &'static str,
}

/// Core reusable typed Instrument trait for Aetherplant's modular DSP pipeline!
pub trait Instrument {
    fn id(&self) -> &'static str;
    fn param_specs(&self) -> &'static [ParamSpec];
    fn set_param(&mut self, idx: usize, val: f32);
    fn get_param(&self, idx: usize) -> f32;
    fn apply_preset(&mut self, preset_idx: usize);
    fn trigger(&mut self, vel: f32, intensity: f32);
    fn tick(&mut self, sr: f32) -> f32;
}

/// Recursive CompositeInstrument: nests ANY typed `Instrument`s (including other `CompositeInstrument`s!)
/// into reusable multi-machine pipelines with per-child gain & shared master saturation!
pub struct CompositeInstrument {
    pub name: &'static str,
    pub children: Vec<(Box<dyn Instrument>, f32)>,
    pub drive: f32,
    pub master_gain: f32,
}

impl CompositeInstrument {
    pub fn new(name: &'static str, drive: f32) -> Self {
        Self { name, children: Vec::new(), drive: clamp(drive, 0.5, 4.0), master_gain: 1.0 }
    }
    pub fn add(mut self, inst: Box<dyn Instrument>, gain: f32) -> Self {
        self.children.push((inst, gain));
        self
    }
}

const COMP_SPECS: [ParamSpec; 2] = [
    ParamSpec { name: "Master Gain", min: 0.0, max: 2.0, default: 1.0, unit: "x" },
    ParamSpec { name: "Bus Drive",   min: 0.5, max: 3.5, default: 1.25, unit: "x" },
];

impl Instrument for CompositeInstrument {
    fn id(&self) -> &'static str { self.name }
    fn param_specs(&self) -> &'static [ParamSpec] { &COMP_SPECS }
    fn set_param(&mut self, idx: usize, val: f32) {
        match idx {
            0 => self.master_gain = clamp(val, 0.0, 2.0),
            1 => self.drive = clamp(val, 0.5, 3.5),
            _ => {}
        }
    }
    fn get_param(&self, idx: usize) -> f32 {
        match idx { 0 => self.master_gain, 1 => self.drive, _ => 0.0 }
    }
    fn apply_preset(&mut self, preset_idx: usize) {
        for (c, _) in &mut self.children { c.apply_preset(preset_idx); }
    }
    fn trigger(&mut self, vel: f32, intensity: f32) {
        for (c, _) in &mut self.children { c.trigger(vel, intensity); }
    }
    #[inline(always)]
    fn tick(&mut self, sr: f32) -> f32 {
        let mut sum = 0.0f32;
        for (c, g) in &mut self.children { sum += c.tick(sr) * *g; }
        material_clash(sum, self.drive) * self.master_gain
    }
}

#[derive(Clone, Copy)]
struct RngI(u32);
impl RngI {
    fn new(seed: u32) -> Self { Self(if seed == 0 { 0x6D2B_79F5 } else { seed }) }
    #[inline(always)] fn u32(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13; x ^= x >> 17; x ^= x << 5;
        self.0 = x; x
    }
    #[inline(always)] fn f(&mut self) -> f32 { (self.u32() as f32) * (1.0 / 4294967295.0) }
    #[inline(always)] fn s(&mut self) -> f32 { self.f() * 2.0 - 1.0 }
    #[inline(always)] fn range(&mut self, a: f32, b: f32) -> f32 { a + (b - a) * self.f() }
}

#[derive(Clone, Copy, Default)]
struct Lp1 { y: f32 }
impl Lp1 {
    #[inline(always)]
    fn tick(&mut self, x: f32, hz: f32, sr: f32) -> f32 {
        let c = 1.0 - (-TAU * clamp(hz, 20.0, sr * 0.44) / sr).exp();
        self.y += c * (x - self.y);
        self.y
    }
}

#[derive(Clone, Copy)]
struct ResModal { y1: f32, y2: f32, a1: f32, a2: f32, g: f32 }
impl ResModal {
    fn new(freq: f32, decay_s: f32, sr: f32) -> Self {
        let mut m = Self { y1: 0.0, y2: 0.0, a1: 0.0, a2: 0.0, g: 0.0 };
        m.retune(freq, decay_s, sr);
        m
    }
    fn retune(&mut self, freq: f32, decay_s: f32, sr: f32) {
        let f = clamp(freq, 22.0, sr * 0.42);
        let r = (-3.0 / (decay_s.max(0.012) * sr)).exp();
        let w = TAU * f / sr;
        self.a1 = 2.0 * r * w.cos();
        self.a2 = -(r * r);
        self.g = (1.0 - r) * (2.0 * w.sin()).min(1.0) * 0.72;
    }
    #[inline(always)]
    fn tick(&mut self, x: f32) -> f32 {
        let y = self.g * x + self.a1 * self.y1 + self.a2 * self.y2;
        self.y2 = self.y1;
        self.y1 = y;
        y
    }
}

// =================================================================================================
// 10 SIGNATURE BOWED-METAL / LOW-STROKE / MACHINE TYPED INSTRUMENTS (DREAD-WAVE DNA!)
//   0: Bulkhead Shear Tear       — Ripping titanium armor plates & snapping rivets
//   1: Gravity Keel Bend         — Colossal orbital tidal strain bowing the ship spine
//   2: Mag-Lock Clamp Slam       — Heavy docking-collar slam + resonant harmonic ring
//   3: Cryo-Hull Ice Fracture    — Glacial sub-zero hull bowing + crystalline stress snaps
//   4: Turbine Seize Grind       — Failing mega-turbine rotor grinding against stator housing
//   5: Orbital Kinetic Impact    — Hypervelocity kinetic rod strike + whole-hull keel wobble
//   6: Abyssal Megastructure Gong— Dark bowed-bronze/titanium deep-space cathedral bell
//   7: Reactor Quench Arc        — Electromagnetic containment quench + bowed coil sub-roar
//   8: Hydraulic Forging Ram     — Reusable parameterized Armory forging hammer instrument
//   9: Ancient World-Tree Groan  — Colossal bowed living-wood & stone creak (shared with Forest!)
// =================================================================================================

pub const NUM_BOWED_PRESETS: usize = 10;

pub const BOWED_SPECS: [ParamSpec; 8] = [
    ParamSpec { name: "Speed / Rate",     min: 0.25, max: 2.50, default: 1.00, unit: "x"  },
    ParamSpec { name: "Mass Pitch",       min: 35.0, max: 180.0,default: 76.0, unit: "Hz" },
    ParamSpec { name: "Shear Grit",       min: 0.0,  max: 1.0,  default: 0.68, unit: ""   },
    ParamSpec { name: "Dissonance",       min: 0.0,  max: 1.0,  default: 0.58, unit: ""   },
    ParamSpec { name: "Bow Pressure",     min: 0.0,  max: 1.0,  default: 0.72, unit: ""   },
    ParamSpec { name: "Sub-Keel Wobble",  min: 0.0,  max: 1.0,  default: 0.76, unit: ""   },
    ParamSpec { name: "Stroke Length",    min: 0.6,  max: 7.0,  default: 3.8,  unit: "s"  },
    ParamSpec { name: "Overtone Ring",    min: 0.0,  max: 1.0,  default: 0.74, unit: ""   },
];

// [speed, mass_hz, grit, dissonance, bow_pressure, sub_wobble, dur_s, ring]
pub const BOWED_PRESETS: [[f32; 8]; NUM_BOWED_PRESETS] = [
    [1.05, 82.0,  0.88, 0.72, 0.80, 0.78, 3.9, 0.80], // 0: Bulkhead Shear Tear
    [0.65, 52.0,  0.55, 0.64, 0.90, 0.96, 5.8, 0.72], // 1: Gravity Keel Bend
    [1.45, 96.0,  0.62, 0.34, 0.52, 0.84, 2.4, 0.88], // 2: Mag-Lock Clamp Slam
    [1.15, 132.0, 0.74, 0.82, 0.64, 0.42, 3.4, 0.96], // 3: Cryo-Hull Ice Fracture
    [1.30, 108.0, 0.94, 0.76, 0.85, 0.70, 4.2, 0.66], // 4: Turbine Seize Grind
    [0.85, 44.0,  0.82, 0.54, 0.76, 1.00, 5.4, 0.70], // 5: Orbital Kinetic Impact
    [0.58, 68.0,  0.34, 0.48, 0.78, 0.82, 6.2, 0.98], // 6: Abyssal Megastructure Gong
    [1.20, 62.0,  0.90, 0.68, 0.86, 0.90, 3.6, 0.76], // 7: Reactor Quench Arc
    [1.55, 58.0,  0.76, 0.40, 0.58, 0.92, 1.9, 0.62], // 8: Hydraulic Forging Ram
    [0.60, 64.0,  0.48, 0.44, 0.88, 0.86, 5.2, 0.68], // 9: Ancient World-Tree Groan
];

#[derive(Clone, Copy)]
struct BowedVoice {
    active: bool,
    preset: u8,
    age: f32,
    dur: f32,
    vel: f32,
    f1: f32,
    f2: f32,
    sub_f: f32,
    grit: f32,
    bow: f32,
    sub_w: f32,
    ring: f32,
    speed: f32,
    ph1: f32,
    ph2: f32,
    ph3: f32,
    sub_ph: f32,
    lp: Lp1,
    m1: ResModal,
    m2: ResModal,
    m3: ResModal,
    snap_m: ResModal,
}

impl BowedVoice {
    fn empty() -> Self {
        Self {
            active: false, preset: 0, age: 0.0, dur: 3.5, vel: 1.0,
            f1: 76.0, f2: 108.0, sub_f: 38.0, grit: 0.68, bow: 0.72, sub_w: 0.76, ring: 0.74, speed: 1.0,
            ph1: 0.0, ph2: 0.0, ph3: 0.0, sub_ph: 0.0, lp: Lp1::default(),
            m1: ResModal::new(152.0, 1.5, 48000.0),
            m2: ResModal::new(324.0, 1.1, 48000.0),
            m3: ResModal::new(648.0, 0.8, 48000.0),
            snap_m: ResModal::new(1640.0, 0.04, 48000.0),
        }
    }
}

/// Reusable Typed Bowed-Metal & Heavy Low-Stroke Instrument Rack (6-voice polyphonic!)
pub struct BowedMetalRack {
    pub params: [f32; 8],
    pub cur_preset: usize,
    voices: [BowedVoice; 6],
    rng: RngI,
    sr: f32,
}

impl BowedMetalRack {
    pub fn new(sr: f32) -> Self {
        Self {
            params: BOWED_PRESETS[0],
            cur_preset: 0,
            voices: [BowedVoice::empty(); 6],
            rng: RngI::new(0xB07E_D111),
            sr: sr.max(8000.0),
        }
    }

    /// Trigger any of the 10 signature bowed-metal instruments by preset index (0..9)!
    pub fn trigger_preset(&mut self, preset_idx: usize, vel: f32, intensity: f32) {
        let p_id = preset_idx % NUM_BOWED_PRESETS;
        self.apply_preset(p_id);
        self.trigger(vel, intensity);
    }
}

impl Instrument for BowedMetalRack {
    fn id(&self) -> &'static str { "aether.bowed_metal_rack" }
    fn param_specs(&self) -> &'static [ParamSpec] { &BOWED_SPECS }
    fn set_param(&mut self, idx: usize, val: f32) {
        if idx < 8 {
            let sp = BOWED_SPECS[idx];
            self.params[idx] = clamp(val, sp.min, sp.max);
        }
    }
    fn get_param(&self, idx: usize) -> f32 {
        if idx < 8 { self.params[idx] } else { 0.0 }
    }
    fn apply_preset(&mut self, preset_idx: usize) {
        self.cur_preset = preset_idx % NUM_BOWED_PRESETS;
        self.params = BOWED_PRESETS[self.cur_preset];
    }
    fn trigger(&mut self, vel: f32, intensity: f32) {
        let sr = self.sr;
        let slot = match self.voices.iter_mut().find(|v| !v.active) {
            Some(s) => s,
            None => &mut self.voices[0],
        };
        let dmg = clamp(intensity, 0.25, 1.5);
        let spd = self.params[0];
        let base_f = self.params[1] * self.rng.range(0.90, 1.12);
        let grit = self.params[2];
        let diss = self.params[3];
        let bow = self.params[4];
        let sub_w = self.params[5];
        let dur = clamp((self.params[6] * dmg) / spd.max(0.35), 0.7, 7.5);
        let ring = self.params[7];

        // Each preset has its own harmonic interval ratio & modal character!
        let ratio = match self.cur_preset {
            2 => 1.498, // Mag-Lock fifth
            3 => 1.618, // Cryo-Ice golden-ratio glassy fracture
            6 => 1.334, // Abyssal Gong dark fourth
            9 => 1.189, // Ancient World-Tree woody minor-third creak
            _ => 1.18 + diss * 0.44,
        };

        *slot = BowedVoice::empty();
        slot.active = true;
        slot.preset = self.cur_preset as u8;
        slot.dur = dur;
        slot.vel = clamp(vel, 0.25, 1.5);
        slot.f1 = clamp(base_f, 34.0, 210.0);
        slot.f2 = slot.f1 * ratio;
        slot.sub_f = clamp(slot.f1 * 0.50, 24.0, 74.0);
        slot.grit = grit;
        slot.bow = bow;
        slot.sub_w = sub_w;
        slot.ring = ring;
        slot.speed = spd;
        slot.m1 = ResModal::new(slot.f1 * 2.0, 0.9 + dur * 0.28, sr);
        slot.m2 = ResModal::new(slot.f1 * (3.1 + diss * 1.4), 0.65 + dur * 0.20, sr);
        slot.m3 = ResModal::new(slot.f1 * (5.8 + ring * 2.4), 0.45 + dur * 0.16, sr);
        let snap_hz = if self.cur_preset == 3 { self.rng.range(1800.0, 3200.0) } else { self.rng.range(850.0, 1750.0) };
        slot.snap_m = ResModal::new(snap_hz, if self.cur_preset == 3 { 0.08 } else { 0.045 }, sr);
    }

    #[inline(always)]
    fn tick(&mut self, sr: f32) -> f32 {
        let dt = 1.0 / sr.max(8000.0);
        let mut out = 0.0f32;
        for v in &mut self.voices {
            if !v.active { continue; }
            v.age += dt;
            if v.age >= v.dur { v.active = false; continue; }
            let t = v.age;
            let u = t / v.dur;
            let click_free = ((v.dur - t) / 0.12).clamp(0.0, 1.0);
            let n = self.rng.s();

            // Preset-specific attack & pitch-drag contour (low bowed strokes vs violent impact vs turbine seize!)
            let (atk_s, bend) = match v.preset {
                4 => (0.04, 1.0 - 0.58 * u * u + 0.03 * (TAU * 9.0 * t).sin()), // Turbine Seize pitch-down grind!
                2 | 5 | 8 => (0.012, 1.0 - 0.22 * u),                           // Heavy Slam / Orbital Strike / Forge Ram
                6 => (0.035, 1.0 - 0.04 * u + 0.008 * (TAU * 0.9 * t).sin()),   // Abyssal Gong slow shimmer
                9 => (0.28,  1.0 - 0.16 * u + 0.04 * (TAU * 1.8 * t).sin()),    // Ancient World-Tree creaking groan
                _ => (0.14,  1.0 - 0.18 * u + 0.02 * (TAU * 0.8 * v.speed * t).sin()),
            };
            let env = (t / atk_s).min(1.0) * (1.0 - u).max(0.0).powf(0.82);

            let f1 = (v.f1 * bend).max(24.0);
            let f2 = (v.f2 * (0.94 + 0.06 * bend)).max(32.0);
            v.ph1 += TAU * f1 * dt;
            v.ph2 += TAU * f2 * dt;
            v.ph3 += TAU * (f1 * 3.011) * dt;
            v.sub_ph += TAU * (v.sub_f * (0.65 + 0.45 * (-t * 1.9).exp())) * dt;

            // Rich bowed-metal / low-stroke harmonic spectrum (always richly audible 130..1050 Hz!)
            let stack = (v.ph1.sin() * 0.52
                + (v.ph1 * 2.0).sin() * 0.46
                + (v.ph1 * 3.0).sin() * 0.40
                + (v.ph1 * 4.0).sin() * (0.26 + 0.14 * v.grit)
                + (v.ph1 * 5.0).sin() * (0.16 + 0.16 * v.ring)) * 0.56;
            let over = (v.ph2.sin() * 0.40 + (v.ph2 * 2.0).sin() * 0.34 + v.ph3.sin() * (0.20 + 0.18 * v.ring)) * 0.52;

            // Preset-tailored resonant filter sweep + colliding-material shear drive
            let sweep = (u * PI).sin().max(0.0);
            let cut = match v.preset {
                3 => 360.0 + 1350.0 * sweep,                     // Cryo-Ice bright crystalline resonance
                6 => 240.0 + 820.0 * (-t * 0.5).exp(),           // Abyssal Gong dark-to-warm shimmer
                9 => 150.0 + 480.0 * sweep,                      // Ancient World-Tree deep woody warmth
                _ => 175.0 + (380.0 + 760.0 * v.bow) * sweep,
            };
            let raw = material_clash((stack + over) * (0.82 + 0.60 * env), 1.35 + v.grit * 2.4);
            let filt = v.lp.tick(raw + n * (0.07 + 0.14 * v.grit) * env, cut, sr);
            let res = v.m1.tick(filt * 1.35) * 0.90
                + v.m2.tick(filt * 1.25) * (0.62 + 0.44 * v.ring)
                + v.m3.tick(n * 0.22 * env) * (0.45 + 0.55 * v.ring);

            // Structural fracture snaps (rivets on Shear Tear, ice cracks on Cryo, arc crackle on Reactor Quench!)
            let snap_rate = match v.preset { 0 | 3 | 7 => 0.00095, 9 => 0.00045, _ => 0.00020 };
            let snap_exc = if self.rng.f() < snap_rate * env * v.speed { n * 1.9 } else { 0.0 };
            let snaps = v.snap_m.tick(snap_exc) * (0.45 + 0.65 * v.ring);

            // Whole-structure sub-keel elastic wobble underneath!
            let sub_env = (t / 0.018).min(1.0) * (-t * 0.50).exp();
            let wobble = 0.76 + 0.24 * (TAU * 2.8 * t).sin();
            let sub = (v.sub_ph.sin() * 0.92 + (v.sub_ph * 2.0).sin() * 0.25) * sub_env * wobble * v.sub_w * 0.95;

            out += ((filt * 0.85 + res * 0.68 + snaps) * env + sub) * v.vel * click_free * 1.18;
        }
        out
    }
}
