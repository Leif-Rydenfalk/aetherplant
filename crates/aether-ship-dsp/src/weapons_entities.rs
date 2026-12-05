//! Advanced Ship Weapons (Chamber Reloading, Plasma Lance, Continuous Heavy Machine Gun),
//! Autonomous Roaming Ship Entities (Emotional Maintenance Droid + Stalking Bio-Acoustic Alien),
//! 10-Parameter Procedural "Huge Metal-to-Metal Scraping Collision" (evolved from Dread Wave),
//! and Brand-New Signature Sound: "Quantum Gravity Fold / Singularity Resonance"!
//!
//! Zero external crates, zero heap allocations per block, 100% NaN-proof & click-free.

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
struct RngW(u32);
impl RngW {
    fn new(seed: u32) -> Self { Self(if seed == 0 { 0xE123_9871 } else { seed }) }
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
// 1. HEAVY WEAPONS WITH REAL CHAMBER RELOADING + PLASMA LANCE + CONTINUOUS HEAVY MACHINE GUN
// =================================================================================================

#[derive(Clone, Copy)]
struct ReloadVoice {
    active: bool,
    kind: u8, // 0=155mm Cannon Autoloader, 1=Railgun Sabot Chamber Reload, 2=Plasma Thermal-Cell Reload
    age: f32,
    dur: f32,
    ph: f32,
    lp: Lp1,
    m1: ResModal,
    m2: ResModal,
}

impl ReloadVoice {
    fn empty() -> Self {
        Self {
            active: false, kind: 0, age: 0.0, dur: 3.6, ph: 0.0,
            lp: Lp1::default(),
            m1: ResModal::new(340.0, 0.25, 48000.0),
            m2: ResModal::new(820.0, 0.14, 48000.0),
        }
    }
}

#[derive(Clone, Copy)]
struct PlasmaVoice {
    active: bool,
    age: f32,
    dur: f32,
    vel: f32,
    ph1: f32,
    ph2: f32,
    f0: f32,
    lp: Lp1,
    m1: ResModal,
}

impl PlasmaVoice {
    fn empty() -> Self {
        Self {
            active: false, age: 0.0, dur: 2.8, vel: 1.0, ph1: 0.0, ph2: 0.0, f0: 92.0,
            lp: Lp1::default(), m1: ResModal::new(62.0, 1.1, 48000.0),
        }
    }
}

pub struct HeavyWeaponExtras {
    reloads: [ReloadVoice; 6],
    plasmas: [PlasmaVoice; 4],
    // Continuous 30mm Heavy Rotary Machine Gun
    mg_spin: f32,
    mg_shot_t: f32,
    mg_shot_per: f32,
    mg_sub_ph: f32,
    mg_motor_ph: f32,
    mg_cur_pitch: f32,
    mg_lp: Lp1,
    mg_breech_m: ResModal,
    mg_brass_m: ResModal,
    rng: RngW,
    sr: f32,
}

impl HeavyWeaponExtras {
    pub fn new(sr: f32) -> Self {
        let s = sr.max(8000.0);
        Self {
            reloads: [ReloadVoice::empty(); 6],
            plasmas: [PlasmaVoice::empty(); 4],
            mg_spin: 0.0, mg_shot_t: 0.0, mg_shot_per: 0.105,
            mg_sub_ph: 0.0, mg_motor_ph: 0.0, mg_cur_pitch: 64.0,
            mg_lp: Lp1::default(),
            mg_breech_m: ResModal::new(260.0, 0.09, s),
            mg_brass_m: ResModal::new(1420.0, 0.04, s),
            rng: RngW::new(0x5A11_7741),
            sr: s,
        }
    }

    /// Schedule mechanical chamber reload inside Gun Deck turret breech!
    /// `kind`: 0 = 155mm Artillery Autoloader, 1 = Railgun Sabot Clamp, 2 = Plasma Thermal-Cell Cycle
    pub fn trigger_reload(&mut self, kind: u8) {
        let sr = self.sr;
        let slot = match self.reloads.iter_mut().find(|v| !v.active) {
            Some(s) => s,
            None => &mut self.reloads[0],
        };
        *slot = ReloadVoice::empty();
        slot.active = true;
        slot.kind = kind;
        slot.dur = match kind { 0 => 3.75, 1 => 3.35, _ => 3.05 };
        slot.m1 = ResModal::new(self.rng.range(290.0, 380.0), 0.28, sr);
        slot.m2 = ResModal::new(self.rng.range(740.0, 980.0), 0.16, sr);
    }

    /// Fire External Plasma Lance Cannon (superheated magnetic-bottle surge + deep plasma boom + auto cell reload!)
    pub fn trigger_plasma_lance(&mut self, vel: f32) {
        let sr = self.sr;
        let slot = match self.plasmas.iter_mut().find(|v| !v.active) {
            Some(s) => s,
            None => &mut self.plasmas[0],
        };
        *slot = PlasmaVoice::empty();
        slot.active = true;
        slot.dur = self.rng.range(2.9, 3.6);
        slot.vel = clamp(vel, 0.3, 1.5);
        slot.f0 = self.rng.range(68.0, 96.0);
        slot.m1 = ResModal::new(slot.f0 * 0.65, 1.35, sr);
        self.trigger_reload(2);
    }

    /// Returns `(plasma_ext, heavy_mg_ext, breech_reload_interior)`!
    #[inline(always)]
    pub fn tick(&mut self, mg_firing: bool, mg_rpm: f32, mg_level: f32) -> (f32, f32, f32) {
        let sr = self.sr;
        let dt = 1.0 / sr;

        // 1. External Plasma Lance Cannon (magnetic pre-charge -> violent superheated discharge -> deep plasma sub-tail!)
        let mut s_plasma = 0.0f32;
        for v in &mut self.plasmas {
            if !v.active { continue; }
            v.age += dt;
            if v.age >= v.dur { v.active = false; continue; }
            let t = v.age;
            let fade = ((v.dur - t) / 0.16).clamp(0.0, 1.0);
            let s = if t < 0.32 {
                // Magnetic bottle containment charge whine (0..320ms)
                let u = t / 0.32;
                v.ph1 += TAU * (140.0 + 340.0 * u * u) * dt;
                v.ph2 += TAU * (70.0 + 90.0 * u) * dt;
                (v.ph1.sin() * 0.32 + v.ph2.sin() * 0.45) * u * 0.65
            } else {
                // Superheated plasma bolt discharge & deep magnetic recoil boom!
                let pt = t - 0.32;
                let atk = (pt / 0.015).min(1.0);
                let sub_f = 28.0 + v.f0 * (-pt * 2.6).exp();
                v.ph1 += TAU * sub_f * dt;
                v.ph2 += TAU * (sub_f * 2.48 + 45.0 * self.rng.s()) * dt;
                let arc = v.lp.tick(self.rng.s() * 1.4 + v.ph2.sin() * 0.6, 260.0 + 780.0 * (-pt * 3.0).exp(), sr);
                let sub = (v.ph1.sin() * 1.15 + (v.ph1 * 0.5).sin() * 0.55) * atk * (-pt * 0.72).exp();
                let res = v.m1.tick(arc * 0.6 + sub * 0.4) * 1.1;
                material_clash((sub * 0.95 + arc * 0.85 * (-pt * 1.8).exp() + res * 0.65) * 1.1, 1.65)
            };
            s_plasma += s * v.vel * fade;
        }

        // 2. Interior Gun Deck Breech Chamber Reload Sequences (155mm Cannon / Railgun Sabot / Plasma Cell!)
        let mut s_breech = 0.0f32;
        for v in &mut self.reloads {
            if !v.active { continue; }
            v.age += dt;
            if v.age >= v.dur { v.active = false; continue; }
            let t = v.age;
            let fade = ((v.dur - t) / 0.12).clamp(0.0, 1.0);
            let n = self.rng.s();
            let s = match v.kind {
                0 => { // 155mm Heavy Artillery Autoloader:
                    //   1.35s breech unlock + recoil hiss
                    //   1.90s spent hollow brass casing clang & roll
                    //   2.55s hydraulic rammer servo -> 2.85s heavy round KA-THUNK!
                    //   3.28s armored breech block slam & bolt lock!
                    let mut acc = 0.0f32;
                    if t > 1.35 && t < 1.82 {
                        let lt = t - 1.35;
                        let clunk = (lt / 0.004).min(1.0) * (-lt * 34.0).exp() * n * 0.95;
                        let hiss = v.lp.tick(n, 920.0, sr) * (lt / 0.08).min(1.0) * (-lt * 4.2).exp() * 0.35;
                        acc += v.m1.tick(clunk) * 0.95 + hiss;
                    }
                    if t > 1.90 && t < 2.48 {
                        let lt = t - 1.90;
                        // Spent steel/brass 155mm casing tumbling twice on deck grating!
                        let hit1 = (lt / 0.003).min(1.0) * (-lt * 24.0).exp();
                        let hit2 = if lt > 0.22 { ((lt - 0.22) / 0.003).min(1.0) * (-(lt - 0.22) * 28.0).exp() * 0.65 } else { 0.0 };
                        acc += v.m2.tick((hit1 + hit2) * (0.65 + 0.35 * n)) * 0.95 + v.m1.tick((hit1 + hit2) * 0.55) * 0.55;
                    }
                    if t > 2.52 && t < 3.08 {
                        let lt = t - 2.52;
                        v.ph += TAU * (135.0 + 65.0 * (lt / 0.35).min(1.0)) * dt;
                        let servo = v.ph.sin() * (lt / 0.06).min(1.0) * (1.0 - (lt / 0.36).min(1.0)) * 0.28;
                        let ram_thud = if lt > 0.30 {
                            let rt = lt - 0.30;
                            (TAU * (52.0 + 48.0 * (-rt * 22.0).exp()) * rt).sin() * (rt / 0.005).min(1.0) * (-rt * 16.0).exp() * 0.85
                        } else { 0.0 };
                        acc += servo + ram_thud;
                    }
                    if t > 3.24 && t < 3.68 {
                        let lt = t - 3.24;
                        let slam = (lt / 0.004).min(1.0) * (-lt * 20.0).exp();
                        let bolt = (TAU * (64.0 + 85.0 * (-lt * 28.0).exp()) * lt).sin() * slam * 0.92;
                        acc += bolt + v.m1.tick(slam * n * 1.1) * 1.05;
                    }
                    acc * 1.38
                }
                1 => { // Heavy Railgun Tungsten Sabot Feeder + EM Clamp + Coolant Purge!
                    let mut acc = 0.0f32;
                    if t > 1.45 && t < 2.25 {
                        let lt = t - 1.45;
                        v.ph += TAU * (195.0 + 120.0 * (lt / 0.65).min(1.0)) * dt;
                        let feed = v.ph.sin() * (lt / 0.06).min(1.0) * (1.0 - (lt / 0.72).min(1.0)) * 0.30;
                        let latch = if lt > 0.52 {
                            let rt = lt - 0.52;
                            v.m2.tick((rt / 0.003).min(1.0) * (-rt * 32.0).exp() * 1.1) * 0.95
                        } else { 0.0 };
                        acc += feed + latch;
                    }
                    if t > 2.30 && t < 3.18 {
                        let lt = t - 2.30;
                        let u = lt / 0.88;
                        // Rail cooling gas purge hiss + capacitor trickle hum
                        let purge = v.lp.tick(n, 1150.0, sr) * (u * PI).sin().max(0.0) * 0.42;
                        acc += purge;
                    }
                    acc * 1.32
                }
                _ => { // Plasma Lance Thermal-Cell Eject & New Core Cylinder Lock!
                    let mut acc = 0.0f32;
                    if t > 1.20 && t < 1.95 {
                        let lt = t - 1.20;
                        let u = lt / 0.75;
                        let steam = v.lp.tick(n, 1280.0, sr) * (u / 0.08).min(1.0) * (1.0 - u).max(0.0) * 0.52;
                        acc += steam;
                    }
                    if t > 2.05 && t < 2.90 {
                        let lt = t - 2.05;
                        let lock = (lt / 0.004).min(1.0) * (-lt * 26.0).exp();
                        v.ph += TAU * (240.0 + 160.0 * (lt / 0.55).min(1.0)) * dt;
                        let mag = v.ph.sin() * (lt / 0.08).min(1.0) * (-lt * 2.4).exp() * 0.32;
                        acc += v.m1.tick(lock * 1.15) * 0.88 + mag;
                    }
                    acc * 1.32
                }
            };
            s_breech += s * fade;
        }

        // 3. CONTINUOUS HEAVY 30MM ROTARY MACHINE GUN (Spin-up/down + continuous heavy bassy hammering + belt-feed!)
        let spin_tgt = if mg_firing && mg_level > 0.01 { 1.0 } else { 0.0 };
        let spin_c = 1.0 - (-1.0 / (if spin_tgt > 0.5 { 0.24 } else { 0.42 } * sr)).exp();
        self.mg_spin += spin_c * (spin_tgt - self.mg_spin);

        let mut s_mg_ext = 0.0f32;
        if self.mg_spin > 0.02 {
            let rps = clamp(mg_rpm / 60.0, 4.0, 16.0);
            self.mg_motor_ph += TAU * (62.0 + 135.0 * self.mg_spin) * dt;
            if self.mg_motor_ph > TAU * 64.0 { self.mg_motor_ph -= TAU * 64.0; }
            let motor = self.mg_motor_ph.sin() * 0.14 * self.mg_spin;
            s_breech += motor * mg_level;

            if self.mg_spin > 0.45 && mg_firing {
                self.mg_shot_t += dt;
                if self.mg_shot_t >= self.mg_shot_per {
                    self.mg_shot_t = 0.0;
                    // Subtle organic timing & pitch jitter per round so continuous fire sounds REAL, never robotic!
                    self.mg_shot_per = (1.0 / rps) * self.rng.range(0.92, 1.08);
                    self.mg_cur_pitch = self.rng.range(48.0, 74.0);
                    self.mg_sub_ph = 0.0;
                    self.mg_breech_m.retune(self.rng.range(210.0, 310.0), 0.075, sr);
                }
                let st = self.mg_shot_t;
                let atk = (st / 0.0025).min(1.0);
                let env = atk * (-st * 24.0).exp();
                let sub_f = self.mg_cur_pitch * (0.55 + 1.15 * (-st * 26.0).exp());
                self.mg_sub_ph += TAU * sub_f * dt;
                let sub = (self.mg_sub_ph.sin() * 1.18 + (self.mg_sub_ph * 0.5).sin() * 0.55) * env;
                let blast = self.mg_lp.tick(self.rng.s() * 1.4, 240.0 + 480.0 * env, sr) * env;
                s_mg_ext = material_clash((sub + blast * 0.78) * 1.25, 1.55) * mg_level * 1.18;

                // Interior linked ammo-belt bolt clack & falling 30mm brass casings!
                let bolt = self.mg_breech_m.tick(env * (0.55 + 0.45 * self.rng.s())) * 0.52;
                let brass_exc = if self.rng.f() < 0.003 { self.rng.s() * 0.55 } else { 0.0 };
                let brass = self.mg_brass_m.tick(brass_exc) * 0.35;
                s_breech += (bolt + brass) * mg_level * 0.75;
            }
        }

        (s_plasma, s_mg_ext, s_breech)
    }
}

// =================================================================================================
// 2. AUTONOMOUS ROAMING SHIP MAINTENANCE DROID (SERVO FOOTSTEPS + 6 EMOTIONAL VOCALIZATIONS!)
// =================================================================================================

const DROID_PATH: [(f32, f32); 10] = [
    (0.50, 0.22), // Bridge
    (0.50, 0.34), // Spine North
    (0.50, 0.49), // Spine Center
    (0.28, 0.49), // Quarters Doorway/Interior
    (0.50, 0.49), // Back to Spine
    (0.72, 0.40), // Gun Deck
    (0.76, 0.58), // Armory Factory
    (0.50, 0.59), // Spine South
    (0.50, 0.76), // Reactor Bay
    (0.50, 0.38), // Return North
];

pub struct RoamingDroidEngine {
    pub x: f32,
    pub z: f32,
    wp_idx: usize,
    pause_t: f32,
    step_t: f32,
    servo_ph: f32,
    // Emotional vocalization voice
    voc_active: bool,
    voc_mood: u8, // 0=Curious, 1=Happy, 2=Worried, 3=Scanning, 4=Grumpy, 5=Affectionate
    voc_age: f32,
    voc_dur: f32,
    voc_ph1: f32,
    voc_ph2: f32,
    voc_base_f: f32,
    auto_voc_t: f32,
    lp: Lp1,
    step_m: ResModal,
    rng: RngW,
    sr: f32,
}

impl RoamingDroidEngine {
    pub fn new(sr: f32) -> Self {
        let s = sr.max(8000.0);
        Self {
            x: 0.50, z: 0.34, wp_idx: 1, pause_t: 0.0, step_t: 0.0, servo_ph: 0.0,
            voc_active: false, voc_mood: 0, voc_age: 0.0, voc_dur: 0.7,
            voc_ph1: 0.0, voc_ph2: 0.0, voc_base_f: 620.0, auto_voc_t: 2.8,
            lp: Lp1::default(), step_m: ResModal::new(310.0, 0.08, s),
            rng: RngW::new(0xD801_D707), sr: s,
        }
    }

    pub fn trigger_emotion(&mut self, mood: Option<u8>) {
        let m = mood.unwrap_or((self.rng.u32() % 6) as u8) % 6;
        self.voc_active = true;
        self.voc_mood = m;
        self.voc_age = 0.0;
        self.voc_ph1 = 0.0;
        self.voc_ph2 = 0.0;
        self.voc_base_f = match m {
            0 => self.rng.range(540.0, 740.0),  // Curious chirp
            1 => self.rng.range(620.0, 860.0),  // Happy excited trill
            2 => self.rng.range(480.0, 660.0),  // Worried warble
            3 => self.rng.range(720.0, 1080.0), // Scanning telemetry
            4 => self.rng.range(180.0, 260.0),  // Grumpy mechanical buzz
            _ => self.rng.range(420.0, 580.0),  // Affectionate warm coo
        };
        self.voc_dur = match m { 1 | 3 => 0.95, 2 | 5 => 0.85, _ => 0.65 };
    }

    /// Advances roaming patrol smoothly (called once per block) and returns true if position moved!
    pub fn update_patrol(&mut self, block_dt: f32, enabled: bool) -> bool {
        if !enabled { return false; }
        if self.pause_t > 0.0 {
            self.pause_t -= block_dt;
            return false;
        }
        let (tx, tz) = DROID_PATH[self.wp_idx];
        let dx = tx - self.x;
        let dz = tz - self.z;
        let dist = dx.hypot(dz);
        if dist < 0.015 {
            self.wp_idx = (self.wp_idx + 1) % DROID_PATH.len();
            self.pause_t = self.rng.range(1.6, 4.2);
            self.trigger_emotion(None); // Expresses a reaction when arriving at a station!
            return false;
        }
        let spd = 0.036 * block_dt; // ~2.2 m/s realistic maintenance robot pace
        self.x += (dx / dist) * spd.min(dist);
        self.z += (dz / dist) * spd.min(dist);
        true
    }

    #[inline(always)]
    pub fn tick(&mut self, level: f32) -> f32 {
        if level < 0.005 { return 0.0; }
        let sr = self.sr;
        let dt = 1.0 / sr;

        // Autonomous emotional chatter every 4..8s
        self.auto_voc_t -= dt;
        if self.auto_voc_t <= 0.0 {
            self.auto_voc_t = self.rng.range(4.2, 8.8);
            if !self.voc_active { self.trigger_emotion(None); }
        }

        // 1. Motorized servo footsteps & actuator hum while moving!
        let mut s_move = 0.0f32;
        if self.pause_t <= 0.0 {
            self.step_t += dt;
            if self.step_t >= 0.42 {
                self.step_t = 0.0;
                self.step_m.retune(self.rng.range(240.0, 360.0), 0.07, sr);
            }
            let st = self.step_t;
            let foot = (st / 0.003).min(1.0) * (-st * 42.0).exp() * (0.6 + 0.4 * self.rng.s());
            self.servo_ph += TAU * (215.0 + 45.0 * (TAU * 2.4 * st).sin()) * dt;
            if self.servo_ph > TAU * 64.0 { self.servo_ph -= TAU * 64.0; }
            s_move = self.step_m.tick(foot) * 0.48 + self.servo_ph.sin() * 0.09;
        }

        // 2. Expressive Emotional Robotic Vocalizations (BD-1 / Wall-E style melodic FM synthesis!)
        let mut s_voc = 0.0f32;
        if self.voc_active {
            self.voc_age += dt;
            if self.voc_age >= self.voc_dur {
                self.voc_active = false;
            } else {
                let t = self.voc_age;
                let u = t / self.voc_dur;
                let fade = (t / 0.014).min(1.0) * ((self.voc_dur - t) / 0.06).clamp(0.0, 1.0);
                let (freq, fm_idx, env_mod) = match self.voc_mood {
                    0 => { // Curious rising twin chirp ("bwee-ooop?")
                        let f = self.voc_base_f * (0.85 + 0.65 * u * u + 0.08 * (TAU * 11.0 * t).sin());
                        (f, 0.45, 1.0)
                    }
                    1 => { // Happy excited 4-note pentatonic trill!
                        let step = ((u * 4.0) as usize).min(3);
                        let ratios = [1.0, 1.125, 1.25, 1.50];
                        let lt = (u * 4.0).fract();
                        let gate = (lt / 0.08).min(1.0) * (1.0 - lt).max(0.0).powf(0.45);
                        (self.voc_base_f * ratios[step] * (1.0 + 0.04 * (TAU * 18.0 * t).sin()), 0.35, gate)
                    }
                    2 => { // Worried / startled descending vibrato sigh ("ooh-waaah...")
                        let f = self.voc_base_f * (1.25 - 0.55 * u) * (1.0 + 0.06 * (TAU * 14.0 * t).sin());
                        (f, 0.65, 1.0)
                    }
                    3 => { // Scanning telemetry data blips ("bip-bop-bip-brrrt")
                        let step = ((u * 6.0) as usize).min(5);
                        let ratios = [1.0, 1.33, 0.90, 1.50, 1.18, 1.41];
                        let lt = (u * 6.0).fract();
                        let gate = if lt < 0.70 { 1.0 } else { 0.05 };
                        (self.voc_base_f * ratios[step], 0.25, gate)
                    }
                    4 => { // Grumpy low stubborn mechanical grumble ("bzz-grrr")
                        let f = self.voc_base_f * (1.0 - 0.22 * u + 0.12 * (TAU * 26.0 * t).sin());
                        (f, 2.2, 1.0)
                    }
                    _ => { // Affectionate warm rising-falling purr-coo
                        let f = self.voc_base_f * (0.92 + 0.36 * (u * PI).sin() + 0.025 * (TAU * 9.0 * t).sin());
                        (f, 0.30, 1.0)
                    }
                };
                self.voc_ph1 += TAU * freq * dt;
                self.voc_ph2 += TAU * (freq * 2.005) * dt;
                let raw = (self.voc_ph1 + fm_idx * self.voc_ph2.sin()).sin() * 0.68
                    + (self.voc_ph1 * 2.0).sin() * 0.22;
                s_voc = self.lp.tick(raw, 2800.0, sr) * fade * env_mod * 0.78;
            }
        }

        (s_move + s_voc) * level
    }
}

// =================================================================================================
// 3. AUTONOMOUS STALKING HULL ALIEN (BIO-ACOUSTIC FORMANT GROWLS, WET HISSES & MANDIBLE CLICKS!)
// =================================================================================================

const ALIEN_PATH: [(f32, f32); 8] = [
    (0.32, 0.80), // Reactor Port Shadow
    (0.66, 0.82), // Reactor Stbd Shadow
    (0.50, 0.62), // Spine South
    (0.74, 0.59), // Armory Shadows
    (0.50, 0.48), // Spine Mid
    (0.24, 0.56), // Quarters Corner
    (0.50, 0.42), // Spine North
    (0.50, 0.74), // Retreat to Reactor
];

pub struct StalkingAlienEngine {
    pub x: f32,
    pub z: f32,
    wp_idx: usize,
    pause_t: f32,
    step_t: f32,
    voc_active: bool,
    voc_kind: u8, // 0=Deep Guttural Growl, 1=Wet Predatory Hiss, 2=Mandible Clicks, 3=Low Hunting Roar
    voc_age: f32,
    voc_dur: f32,
    glottal_ph: f32,
    jitter_ph: f32,
    f0: f32,
    auto_voc_t: f32,
    form1: ResModal,
    form2: ResModal,
    form3: ResModal,
    step_m: ResModal,
    lp: Lp1,
    rng: RngW,
    sr: f32,
}

impl StalkingAlienEngine {
    pub fn new(sr: f32) -> Self {
        let s = sr.max(8000.0);
        Self {
            x: 0.32, z: 0.80, wp_idx: 0, pause_t: 1.5, step_t: 0.0,
            voc_active: false, voc_kind: 0, voc_age: 0.0, voc_dur: 2.4,
            glottal_ph: 0.0, jitter_ph: 0.0, f0: 62.0, auto_voc_t: 5.5,
            form1: ResModal::new(260.0, 0.055, s),
            form2: ResModal::new(660.0, 0.040, s),
            form3: ResModal::new(1420.0, 0.025, s),
            step_m: ResModal::new(92.0, 0.16, s),
            lp: Lp1::default(),
            rng: RngW::new(0xA11E_4099), sr: s,
        }
    }

    pub fn trigger_vocal(&mut self, kind: Option<u8>) {
        let sr = self.sr;
        let k = kind.unwrap_or((self.rng.u32() % 4) as u8) % 4;
        self.voc_active = true;
        self.voc_kind = k;
        self.voc_age = 0.0;
        self.glottal_ph = 0.0;
        self.f0 = match k {
            0 => self.rng.range(46.0, 74.0),  // Deep guttural chest growl
            1 => self.rng.range(85.0, 125.0), // Wet predatory hiss
            2 => self.rng.range(95.0, 150.0), // Mandible clicks
            _ => self.rng.range(54.0, 82.0),  // Hunting resonant roar
        };
        self.voc_dur = match k { 0 => 2.6, 1 => 2.1, 2 => 1.35, _ => 3.2 };
        self.form1.retune(self.rng.range(220.0, 320.0), 0.055, sr);
        self.form2.retune(self.rng.range(560.0, 820.0), 0.038, sr);
        self.form3.retune(self.rng.range(1250.0, 1780.0), 0.024, sr);
    }

    pub fn update_patrol(&mut self, block_dt: f32, enabled: bool) -> bool {
        if !enabled { return false; }
        if self.pause_t > 0.0 {
            self.pause_t -= block_dt;
            return false;
        }
        let (tx, tz) = ALIEN_PATH[self.wp_idx];
        let dx = tx - self.x;
        let dz = tz - self.z;
        let dist = dx.hypot(dz);
        if dist < 0.018 {
            self.wp_idx = (self.wp_idx + 1) % ALIEN_PATH.len();
            self.pause_t = self.rng.range(2.8, 6.2);
            self.trigger_vocal(None);
            return false;
        }
        let spd = 0.024 * block_dt; // Slow eerie stalking pace (~1.5 m/s)
        self.x += (dx / dist) * spd.min(dist);
        self.z += (dz / dist) * spd.min(dist);
        true
    }

    #[inline(always)]
    pub fn tick(&mut self, level: f32) -> f32 {
        if level < 0.005 { return 0.0; }
        let sr = self.sr;
        let dt = 1.0 / sr;

        self.auto_voc_t -= dt;
        if self.auto_voc_t <= 0.0 {
            self.auto_voc_t = self.rng.range(6.5, 13.0);
            if !self.voc_active { self.trigger_vocal(None); }
        }

        // 1. Heavy clawed prowling footsteps on steel grating
        let mut s_step = 0.0f32;
        if self.pause_t <= 0.0 {
            self.step_t += dt;
            if self.step_t >= 0.72 {
                self.step_t = 0.0;
                self.step_m.retune(self.rng.range(72.0, 118.0), 0.16, sr);
            }
            let st = self.step_t;
            let thud = (st / 0.006).min(1.0) * (-st * 22.0).exp() * (0.65 + 0.35 * self.rng.s());
            s_step = self.step_m.tick(thud) * 0.58;
        }

        // 2. Bio-Acoustic Vocal Tract Synthesis (glottal pulse train + wet throat rasp + 3 vocal formants!)
        let mut s_voc = 0.0f32;
        if self.voc_active {
            self.voc_age += dt;
            if self.voc_age >= self.voc_dur {
                self.voc_active = false;
            } else {
                let t = self.voc_age;
                let u = t / self.voc_dur;
                let env = (t / 0.14).min(1.0) * ((self.voc_dur - t) / 0.25).clamp(0.0, 1.0);
                let n = self.rng.s();
                self.jitter_ph += TAU * (19.0 + 14.0 * u) * dt;
                let s = match self.voc_kind {
                    0 | 3 => { // Deep Chesty Guttural Growl / Hunting Roar
                        let bend = if self.voc_kind == 3 { 1.15 - 0.38 * u } else { 1.0 - 0.24 * u };
                        let f = self.f0 * bend * (1.0 + 0.09 * self.jitter_ph.sin() + 0.04 * n);
                        self.glottal_ph += TAU * f * dt;
                        // Asymmetric biological glottal pulse (rich chesty vocal harmonics!)
                        let p = (self.glottal_ph / TAU).fract();
                        let glot = if p < 0.32 { (p / 0.32 * PI).sin() } else { -0.22 * (1.0 - (p - 0.32) / 0.68) };
                        let rasp = glot * (0.75 + 0.45 * self.jitter_ph.sin().abs()) + n * 0.24 * (0.5 + 0.5 * glot.abs());
                        let tract = self.form1.tick(rasp * 1.45) * 1.15
                            + self.form2.tick(rasp * 1.15) * 0.85
                            + self.form3.tick(rasp * 0.70) * 0.52;
                        let chest = (self.glottal_ph.sin() * 0.55 + (self.glottal_ph * 0.5).sin() * 0.35) * 0.65;
                        material_clash((tract + chest) * 1.15, 1.75) * 0.95
                    }
                    1 => { // Wet Predatory Hiss (turbulent vocal-cavity air rush!)
                        let cut = 750.0 + 1850.0 * (u * PI).sin().max(0.0);
                        let breath = self.lp.tick(n, cut, sr);
                        let wet = breath * (0.65 + 0.35 * (TAU * 38.0 * t).sin());
                        (self.form2.tick(wet * 1.2) * 0.95 + self.form3.tick(wet * 1.35) * 1.05 + wet * 0.35) * 0.85
                    }
                    _ => { // Rapid Organic Mandible Chittering Clicks!
                        let rate = 12.5 + 6.0 * (u * PI).sin();
                        let ct = (t * rate).fract() / rate;
                        let clk = (ct / 0.0015).min(1.0) * (-ct * 160.0).exp() * (0.7 + 0.3 * n);
                        (self.form2.tick(clk * 1.6) * 0.9 + self.form3.tick(clk * 1.8) * 1.1) * 0.92
                    }
                };
                s_voc = s * env * 1.15;
            }
        }

        (s_step + s_voc) * level
    }
}

// =================================================================================================
// 4. 10-PARAMETER PROCEDURAL "HUGE METAL-TO-METAL SCRAPING COLLISION" (EVOLVED FROM DREAD WAVE!)
// =================================================================================================

#[derive(Clone, Copy)]
struct CollisionVoice {
    active: bool,
    age: f32,
    dur: f32,
    vel: f32,
    damage: f32,
    f1: f32,
    f2: f32,
    sub_f: f32,
    grit: f32,
    bow: f32,
    rivet_prob: f32,
    sub_w: f32,
    bend_amt: f32,
    ring_amt: f32,
    ph1: f32,
    ph2: f32,
    ph3: f32,
    sub_ph: f32,
    lp: Lp1,
    m1: ResModal,
    m2: ResModal,
    m3: ResModal,
    rivet_m: ResModal,
}

impl CollisionVoice {
    fn empty() -> Self {
        Self {
            active: false, age: 0.0, dur: 3.0, vel: 1.0, damage: 0.6,
            f1: 78.0, f2: 110.0, sub_f: 38.0, grit: 0.65, bow: 0.70, rivet_prob: 0.45,
            sub_w: 0.72, bend_amt: 0.55, ring_amt: 0.75,
            ph1: 0.0, ph2: 0.0, ph3: 0.0, sub_ph: 0.0, lp: Lp1::default(),
            m1: ResModal::new(146.8, 1.6, 48000.0),
            m2: ResModal::new(311.1, 1.2, 48000.0),
            m3: ResModal::new(587.3, 0.85, 48000.0),
            rivet_m: ResModal::new(1380.0, 0.05, 48000.0),
        }
    }
}

pub struct MetalCollisionEngine {
    voices: [CollisionVoice; 4],
    rng: RngW,
    sr: f32,
}

impl MetalCollisionEngine {
    pub fn new(sr: f32) -> Self {
        Self { voices: [CollisionVoice::empty(); 4], rng: RngW::new(0xC011_1510), sr: sr.max(8000.0) }
    }

    /// Trigger a procedural Huge Metal-to-Metal Scraping Collision shaped by ALL 10 parameters!
    /// `params10`:
    ///   0: damage (0.1..1.0 -> scales duration 0.85s..6.5s & impact brutality!)
    ///   1: mass_pitch (0..1 -> 155Hz light frigate .. 45Hz colossal dreadnought keel)
    ///   2: scrape_grit (0..1 -> material_clash friction shear drive)
    ///   3: dissonance (0..1 -> harmonic interval spread / twisted steel tritone)
    ///   4: bow_pressure (0..1 -> horn-like grinding filter sweep intensity)
    ///   5: rivet_snap (0..1 -> titanium bolt fracture snap density)
    ///   6: sub_shock (0..1 -> deep keel sub-bass shockwave weight)
    ///   7: pitch_bend (0..1 -> downward slip-stick momentum drag)
    ///   8: overtone_ring (0..1 -> airy bowed-titanium ghostly metallic partials)
    ///   9: char_rand (0..1 -> procedural character randomization per hit!)
    pub fn trigger(&mut self, vel: f32, damage_override: Option<f32>, params10: &[f32; 10]) {
        let sr = self.sr;
        let slot = match self.voices.iter_mut().find(|v| !v.active) {
            Some(s) => s,
            None => &mut self.voices[0],
        };
        let dmg = clamp(damage_override.unwrap_or(params10[0]), 0.10, 1.0);
        let mass = clamp(params10[1], 0.0, 1.0);
        let grit = clamp(params10[2], 0.0, 1.0);
        let diss = clamp(params10[3], 0.0, 1.0);
        let bow  = clamp(params10[4], 0.0, 1.0);
        let riv  = clamp(params10[5], 0.0, 1.0);
        let subw = clamp(params10[6], 0.0, 1.0);
        let bend = clamp(params10[7], 0.0, 1.0);
        let ring = clamp(params10[8], 0.0, 1.0);
        let rand = clamp(params10[9], 0.0, 1.0);

        let jitter = |rng: &mut RngW, span: f32| 1.0 + rng.s() * span * rand;

        // Damage scales duration dramatically: 0.85s glancing hit -> 6.5s catastrophic hull tear!
        let dur = clamp((0.85 + dmg.powf(1.25) * 5.65) * jitter(&mut self.rng, 0.18), 0.70, 7.2);
        let base_f = (145.0 - mass * 95.0) * jitter(&mut self.rng, 0.22); // 50..145 Hz
        let ratio = (1.18 + diss * 0.42) * jitter(&mut self.rng, 0.10);   // minor3rd..tritone..aug5th!

        *slot = CollisionVoice::empty();
        slot.active = true;
        slot.dur = dur;
        slot.vel = clamp(vel, 0.25, 1.5);
        slot.damage = dmg;
        slot.f1 = clamp(base_f, 38.0, 190.0);
        slot.f2 = slot.f1 * ratio;
        slot.sub_f = clamp(slot.f1 * 0.52, 26.0, 72.0);
        slot.grit = grit;
        slot.bow = bow;
        slot.rivet_prob = riv;
        slot.sub_w = subw;
        slot.bend_amt = bend;
        slot.ring_amt = ring;
        slot.m1 = ResModal::new(slot.f1 * 2.0 * jitter(&mut self.rng, 0.08), 0.8 + dmg * 1.2, sr);
        slot.m2 = ResModal::new(slot.f1 * 4.18 * jitter(&mut self.rng, 0.12), 0.6 + dmg * 0.9, sr);
        slot.m3 = ResModal::new(slot.f1 * 7.85 * jitter(&mut self.rng, 0.14), 0.45 + dmg * 0.65, sr);
        slot.rivet_m = ResModal::new(self.rng.range(920.0, 1950.0), 0.055, sr);
    }

    #[inline(always)]
    pub fn tick(&mut self) -> f32 {
        let sr = self.sr;
        let dt = 1.0 / sr;
        let mut out = 0.0f32;
        for v in &mut self.voices {
            if !v.active { continue; }
            v.age += dt;
            if v.age >= v.dur { v.active = false; continue; }
            let t = v.age;
            let u = t / v.dur;
            let atk_s = 0.015 + (1.0 - v.damage) * 0.08 + v.bow * 0.22;
            let env = (t / atk_s).min(1.0) * (1.0 - u).max(0.0).powf(0.85);
            let click_free = ((v.dur - t) / 0.12).clamp(0.0, 1.0);

            // Slip-stick metallic drag bend + slow hull-buckling shudder
            let bend = 1.0 - (0.06 + 0.24 * v.bend_amt) * u + (0.012 + 0.024 * v.grit) * (TAU * (0.55 + 1.1 * v.grit) * t).sin();
            let f1 = v.f1 * bend;
            let f2 = v.f2 * (1.0 - 0.10 * v.bend_amt * u);
            v.ph1 += TAU * f1 * dt;
            v.ph2 += TAU * f2 * dt;
            v.ph3 += TAU * (f1 * 3.007) * dt;
            v.sub_ph += TAU * (v.sub_f * (0.68 + 0.52 * (-t * 2.4).exp())) * dt;

            // Signature bowed-brass & scraping-steel harmonic stack (audible across 140..1100 Hz!)
            let brass = (v.ph1.sin() * 0.50
                + (v.ph1 * 2.0).sin() * 0.48
                + (v.ph1 * 3.0).sin() * 0.42
                + (v.ph1 * 4.0).sin() * (0.28 + 0.14 * v.grit)
                + (v.ph1 * 5.0).sin() * (0.18 + 0.14 * v.ring_amt)
                + (v.ph1 * 6.0).sin() * (0.12 + 0.12 * v.ring_amt)) * 0.55;
            let eerie = (v.ph2.sin() * 0.38 + (v.ph2 * 2.0).sin() * 0.34 + (v.ph2 * 3.0).sin() * 0.24 + v.ph3.sin() * (0.18 + 0.18 * v.ring_amt)) * 0.52;

            // Bow-pressure resonant filter sweep + colliding steel friction drive
            let cut = 180.0 + (420.0 + 720.0 * v.bow) * (u * PI).sin().max(0.0) + 260.0 * v.damage * (-t * 4.0).exp();
            let drive = 1.35 + v.grit * 2.6 + v.damage * 0.85;
            let raw_scrape = material_clash((brass + eerie) * (0.80 + 0.65 * env), drive);
            let n = self.rng.s();
            let filtered = v.lp.tick(raw_scrape + n * (0.08 + 0.14 * v.grit) * env, cut, sr);
            let res = v.m1.tick(filtered * 1.35) * 0.92
                + v.m2.tick(filtered * 1.25) * (0.65 + 0.45 * v.ring_amt)
                + v.m3.tick(n * 0.24 * env) * (0.45 + 0.55 * v.ring_amt);

            // Snapping titanium hull rivets & stress fractures!
            let riv_exc = if v.rivet_prob > 0.02 && self.rng.f() < (0.00012 + 0.00085 * v.rivet_prob * v.damage) * env {
                n * 1.85
            } else { 0.0 };
            let rivet = v.rivet_m.tick(riv_exc) * (0.4 + 0.7 * v.rivet_prob);

            // Whole-ship elastic keel wobble & structural impact tremor (the ENTIRE 68m ship shakes & flexes from the hit!)
            let sub_env = (t / 0.020).min(1.0) * (-t * (0.42 + (1.0 - v.damage) * 0.95)).exp();
            let wobble_lfo = 0.72 + 0.28 * (TAU * (2.6 + 1.8 * v.damage) * t).sin();
            let hull_flex = (TAU * (24.0 + 14.0 * (-t * 1.2).exp()) * t).sin() * wobble_lfo * 0.62;
            let sub = (v.sub_ph.sin() * 0.95 + (v.sub_ph * 2.0).sin() * 0.30 + hull_flex) * sub_env * v.sub_w * (0.78 + 0.68 * v.damage);

            out += ((filtered * 0.88 + res * 0.72 + rivet) * env + sub) * v.vel * click_free * 1.28;
        }
        out
    }
}

// =================================================================================================
// 5. BRAND-NEW CREATIVE SIGNATURE SOUND: "QUANTUM GRAVITY FOLD / SINGULARITY RESONANCE"!
//    3-Phase Cinematic Sci-Fi Sound (Interstellar / Arrival / Event Horizon):
//      Phase 1 (0..0.95s): Reverse-swelling vacuum pull + descending time-dilated spectral choir chord
//      Phase 2 (0.95s):    Micro-vacuum snap -> colossal 30Hz spacetime fold boom + harmonic overtone shatter
//      Phase 3 (0.95..6s): Infinite Shepard-falling ghostly bowed-glass & titanium harmonic beating!
// =================================================================================================

#[derive(Clone, Copy)]
struct GravityVoice {
    active: bool,
    age: f32,
    dur: f32,
    vel: f32,
    root_hz: f32,
    ph: [f32; 5],
    sub_ph: f32,
    shep_ph: f32,
    lp: Lp1,
    f1: ResModal,
    f2: ResModal,
    f3: ResModal,
}

impl GravityVoice {
    fn empty() -> Self {
        Self {
            active: false, age: 0.0, dur: 5.8, vel: 1.0, root_hz: 73.42,
            ph: [0.0; 5], sub_ph: 0.0, shep_ph: 0.0, lp: Lp1::default(),
            f1: ResModal::new(293.66, 1.8, 48000.0),
            f2: ResModal::new(440.00, 1.6, 48000.0),
            f3: ResModal::new(698.46, 1.3, 48000.0),
        }
    }
}

pub struct SingularityChoirEngine {
    voices: [GravityVoice; 2],
    rng: RngW,
    sr: f32,
}

impl SingularityChoirEngine {
    pub fn new(sr: f32) -> Self {
        Self { voices: [GravityVoice::empty(); 2], rng: RngW::new(0x98A7_1770), sr: sr.max(8000.0) }
    }

    pub fn trigger(&mut self, vel: f32) {
        let sr = self.sr;
        let slot = match self.voices.iter_mut().find(|v| !v.active) {
            Some(s) => s,
            None => &mut self.voices[0],
        };
        // Randomized dark cosmic root (C2..F2 -> harmonics fill 130..1400 Hz unmistakably!)
        let root = self.rng.range(65.41, 87.31);
        *slot = GravityVoice::empty();
        slot.active = true;
        slot.dur = self.rng.range(5.4, 6.4);
        slot.vel = clamp(vel, 0.3, 1.5);
        slot.root_hz = root;
        // Haunting dark Lydian/minor-9th choir formant resonators
        slot.f1 = ResModal::new(root * 4.0, 1.85, sr);
        slot.f2 = ResModal::new(root * 6.0, 1.55, sr);
        slot.f3 = ResModal::new(root * self.rng.range(8.4, 9.5), 1.25, sr);
    }

    #[inline(always)]
    pub fn tick(&mut self) -> f32 {
        let sr = self.sr;
        let dt = 1.0 / sr;
        let mut out = 0.0f32;
        // Dark cinematic minor-9th / Lydian ratios (root, fifth, octave, minor-9th/2nd, eerie major-7th!)
        const RATIOS: [f32; 5] = [1.0, 1.498, 2.0, 2.245, 3.775];

        for v in &mut self.voices {
            if !v.active { continue; }
            v.age += dt;
            if v.age >= v.dur { v.active = false; continue; }
            let t = v.age;
            let click_free = ((v.dur - t) / 0.18).clamp(0.0, 1.0);
            let n = self.rng.s();

            let s = if t < 0.92 {
                // PHASE 1: Reverse-swelling gravitational intake + slowing time-dilation choir!
                let u = t / 0.92;
                let rev_env = u.powf(2.2); // Exponential reverse vacuum suck!
                let warp = 1.0 + 0.18 * (1.0 - u) * (1.0 - u);
                let mut chord = 0.0f32;
                for k in 0..5 {
                    v.ph[k] += TAU * (v.root_hz * RATIOS[k] * warp) * dt;
                    chord += v.ph[k].sin() * (0.45 / (1.0 + k as f32 * 0.25));
                }
                let breath = v.lp.tick(n * 0.45 + chord, 280.0 + 1400.0 * rev_env, sr);
                let choir = v.f1.tick(breath * 1.1) + v.f2.tick(breath * 0.95) + v.f3.tick(breath * 0.75);
                // 40ms eerie silence gap right at the event-horizon fold (0.88..0.92s) makes the drop hit 10x harder!
                let gap = if t > 0.87 { (1.0 - (t - 0.87) / 0.05).max(0.0) } else { 1.0 };
                (chord * 0.55 + choir * 0.85) * rev_env * gap * 0.92
            } else {
                // PHASE 2 & 3: Spacetime Fold Boom + Infinite Shepard-Falling Ghostly Titanium Choir!
                let pt = t - 0.92;
                let pu = pt / (v.dur - 0.92).max(0.5);
                let boom_atk = (pt / 0.018).min(1.0);
                // Colossal 30 Hz gravity-well sub drop
                let sub_f = 28.0 + 48.0 * (-pt * 1.8).exp();
                v.sub_ph += TAU * sub_f * dt;
                let boom = (v.sub_ph.sin() * 1.15 + (v.sub_ph * 2.0).sin() * 0.35) * boom_atk * (-pt * 0.52).exp();

                // Shepard-like slowly falling eerie glassy-choir chord + harmonic beating!
                let fall = 1.0 - 0.24 * pu;
                let beat = 0.78 + 0.22 * (TAU * (0.8 + 1.6 * (1.0 - pu)) * pt).sin();
                let mut choir_src = 0.0f32;
                for k in 0..5 {
                    let f = v.root_hz * RATIOS[k] * fall * (1.0 + 0.008 * ((k as f32) * 1.3 + pt * 1.7).sin());
                    v.ph[k] += TAU * f * dt;
                    choir_src += (v.ph[k].sin() * 0.65 + (v.ph[k] * 2.0).sin() * 0.28) * (0.45 / (1.0 + k as f32 * 0.22));
                }
                // Shimmering descending crystalline overtone sweep
                v.shep_ph += TAU * (v.root_hz * 6.0 * (1.0 - 0.42 * pu)) * dt;
                let glass = v.shep_ph.sin() * (pt / 0.25).min(1.0) * (1.0 - pu).max(0.0).powf(0.75) * 0.34;

                let tail_env = (1.0 - pu).max(0.0).powf(0.82);
                let shimmer_in = material_clash(choir_src * 1.15, 1.55) + n * 0.08 * (-pt * 1.5).exp();
                let res = v.f1.tick(shimmer_in * 1.2) * 0.85
                    + v.f2.tick(shimmer_in * 1.1) * 0.85
                    + v.f3.tick(shimmer_in * 0.95 + glass) * 0.80;
                let dark = v.lp.tick(res + choir_src * 0.45 + glass, 1650.0 * (1.0 - 0.65 * pu) + 280.0, sr);
                (boom * 0.88 + dark * tail_env * beat * 1.15) * 1.15
            };
            out += s * v.vel * click_free;
        }
        out
    }
}
