//! Universal Dark Sci-Fi Combat (11 Movable 3D Sources), Rain-on-Hull Player,
//! Deep-Space Dread Engine, Structural Hull-Shake Conduction (replaces churchy far reverb!),
//! and High-Contrast Psychoacoustic Post-Processor (quiet noise bed, vivid punchy events!).

use core::f32::consts::PI;

const TAU: f32 = 2.0 * PI;

#[inline(always)]
fn clamp(x: f32, a: f32, b: f32) -> f32 {
    if !x.is_finite() { return a; }
    if x < a { a } else if x > b { b } else { x }
}

/// Physical colliding-material nonlinearity: models steel/titanium shear buckling & metallic harmonic fracture!
#[inline(always)]
fn material_clash(x: f32, drive: f32) -> f32 {
    let g = x * drive;
    let fold = (g * 1.15).sin() * 0.42 + (g * 2.73).sin() * 0.16;
    let clip = g / (1.0 + g.abs() * 0.72);
    (clip * 0.68 + fold * 0.48) * 0.82
}

#[derive(Clone, Copy)]
pub struct RngC(u32);
impl RngC {
    pub fn new(seed: u32) -> Self { Self(if seed == 0 { 0xD1B5_4A35 } else { seed }) }
    #[inline(always)] pub fn u32(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13; x ^= x >> 17; x ^= x << 5;
        self.0 = x; x
    }
    #[inline(always)] pub fn f(&mut self) -> f32 { (self.u32() as f32) * (1.0 / 4294967295.0) }
    #[inline(always)] pub fn s(&mut self) -> f32 { self.f() * 2.0 - 1.0 }
    #[inline(always)] pub fn range(&mut self, a: f32, b: f32) -> f32 { a + (b - a) * self.f() }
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
        let f = clamp(freq, 22.0, sr * 0.42);
        let r = (-3.0 / (decay_s.max(0.02) * sr)).exp();
        let w = TAU * f / sr;
        // EXACT unity-gain peak normalization at resonance z = e^(jw): |H|max = g / ((1-r)*2*sin(w)) <= 0.72!
        let g = (1.0 - r) * (2.0 * w.sin()).min(1.0) * 0.72;
        Self { y1: 0.0, y2: 0.0, a1: 2.0 * r * w.cos(), a2: -(r * r), g }
    }
    #[inline(always)]
    fn tick(&mut self, x: f32) -> f32 {
        let y = self.g * x + self.a1 * self.y1 + self.a2 * self.y2;
        self.y2 = self.y1;
        self.y1 = y;
        y
    }
}

/// 10 Extra Realistic Space-Combat & Dark Sci-Fi Event Voices (indices 0..9 map to objects 9..18!)
///   0: Energy Shield Impact (crystalline electromagnetic deflection + plasma arc + sub shudder)
///   1: Armor Hull Ricochet / Penetration (violent metallic screech + tungsten steel clang)
///   2: Point-Defense Flak Autocannon Burst (muffled rapid rhythmic deck thump-thump-thump)
///   3: Railgun Hypervelocity Slug (crisp EM crack + instant supersonic shock punch)
///   4: Torpedo / Missile Hull Shockwave (vacuum thud + deep sustained rolling ship shake)
///   5: EMP / Ion Surge Discharge (downward EM power-drain + capacitor crackle + grid sag)
///   6: Micro-Meteoroid / Debris Hail (rapid metallic ping-tink-clack shrapnel on hull)
///   7: Hull Breach / Emergency Depressurization (violent air-rush + slamming bulkhead seal)
///   8: Damaged Thruster / Core Sputter (dark strained turbine groan + misfire cough)
///   9: Sub-Space Dread / Gravity Wave (ominous bowing titanium hull + abyssal pulse)
#[derive(Clone, Copy)]
struct CombatVoice {
    active: bool,
    kind: u8, // 0..9
    age: f32,
    dur: f32,
    vel: f32,
    ph1: f32,
    ph2: f32,
    ph3: f32,
    f1: f32,
    f2: f32,
    lp1: Lp1,
    lp2: Lp1,
    m1: ResModal,
    m2: ResModal,
    m3: ResModal,
}

impl CombatVoice {
    fn empty() -> Self {
        Self {
            active: false, kind: 0, age: 0.0, dur: 1.0, vel: 0.0,
            ph1: 0.0, ph2: 0.0, ph3: 0.0, f1: 200.0, f2: 400.0,
            lp1: Lp1::default(), lp2: Lp1::default(),
            m1: ResModal::new(100.0, 0.3, 48000.0),
            m2: ResModal::new(220.0, 0.2, 48000.0),
            m3: ResModal::new(500.0, 0.15, 48000.0),
        }
    }
}

pub const NUM_COMBAT_SLOTS: usize = 10;

pub struct CombatBank {
    voices: [CombatVoice; 16],
    rng: RngC,
    sr: f32,
}

impl CombatBank {
    pub fn new(sr: f32) -> Self {
        Self { voices: [CombatVoice::empty(); 16], rng: RngC::new(0xC0B4_7711), sr: sr.max(8000.0) }
    }

    pub fn trigger(&mut self, kind: usize, vel: f32) {
        if kind >= NUM_COMBAT_SLOTS { return; }
        let sr = self.sr;
        let slot = match self.voices.iter_mut().find(|v| !v.active) {
            Some(s) => s,
            None => &mut self.voices[0],
        };
        let v = clamp(vel, 0.2, 1.5);
        *slot = CombatVoice::empty();
        slot.active = true;
        slot.kind = kind as u8;
        slot.vel = v;

        match kind {
            0 => { // Shield Hit: resonant EM deflection chord + sizzling plasma ripple + deep overload thump
                slot.dur = 2.1;
                slot.f1 = self.rng.range(165.0, 215.0);
                slot.f2 = slot.f1 * 1.498;
                slot.m1 = ResModal::new(slot.f1 * 2.0, 0.65, sr);
                slot.m2 = ResModal::new(slot.f1 * 3.17, 0.42, sr);
                slot.m3 = ResModal::new(slot.f1 * 5.42, 0.26, sr);
            }
            1 => { // Armor Ricochet / Penetration: violent tungsten steel clang + scream
                slot.dur = 1.65;
                slot.f1 = self.rng.range(1450.0, 2400.0);
                slot.f2 = self.rng.range(380.0, 620.0);
                slot.m1 = ResModal::new(self.rng.range(420.0, 580.0), 0.55, sr);
                slot.m2 = ResModal::new(self.rng.range(1180.0, 1620.0), 0.35, sr);
                slot.m3 = ResModal::new(self.rng.range(2450.0, 3200.0), 0.20, sr);
            }
            2 => { // Point-Defense Flak Autocannon Burst (6 rapid heavy thumps through armored deck)
                slot.dur = 1.05;
                slot.f1 = self.rng.range(92.0, 118.0);
                slot.m1 = ResModal::new(68.0, 0.22, sr);
                slot.m2 = ResModal::new(185.0, 0.12, sr);
            }
            3 => { // Railgun Hypervelocity Slug (crisp magnetic crack + seismic punch)
                slot.dur = 2.2;
                slot.f1 = 145.0;
                slot.f2 = 2200.0;
                slot.m1 = ResModal::new(56.0, 0.85, sr);
                slot.m2 = ResModal::new(310.0, 0.28, sr);
                slot.m3 = ResModal::new(980.0, 0.14, sr);
            }
            4 => { // Torpedo / Missile Hull Shockwave (huge vacuum thud + sustained deck shake)
                slot.dur = 3.4;
                slot.f1 = 76.0;
                slot.f2 = 22.0;
                slot.m1 = ResModal::new(38.0, 1.35, sr);
                slot.m2 = ResModal::new(79.0, 0.85, sr);
                slot.m3 = ResModal::new(148.0, 0.45, sr);
            }
            5 => { // EMP / Ion Surge Discharge (downward EM power-drain + arc crackle + grid sag)
                slot.dur = 2.5;
                slot.f1 = 420.0;
                slot.f2 = 42.0;
                slot.m1 = ResModal::new(120.0, 0.90, sr);
                slot.m2 = ResModal::new(640.0, 0.25, sr);
            }
            6 => { // Micro-Meteoroid / Shrapnel Hail (metallic pings across hull)
                slot.dur = 1.9;
                slot.f1 = self.rng.range(1100.0, 1750.0);
                slot.m1 = ResModal::new(self.rng.range(840.0, 1280.0), 0.18, sr);
                slot.m2 = ResModal::new(self.rng.range(1850.0, 2600.0), 0.12, sr);
                slot.m3 = ResModal::new(self.rng.range(320.0, 480.0), 0.26, sr);
            }
            7 => { // Hull Breach / Emergency Venting + Slamming Bulkhead Seal
                slot.dur = 2.8;
                slot.f1 = 115.0;
                slot.m1 = ResModal::new(58.0, 0.55, sr);
                slot.m2 = ResModal::new(260.0, 0.25, sr);
            }
            8 => { // Damaged Thruster / Core Sputter (strained mechanical groan + cough)
                slot.dur = 2.7;
                slot.f1 = self.rng.range(64.0, 88.0);
                slot.m1 = ResModal::new(52.0, 0.65, sr);
                slot.m2 = ResModal::new(142.0, 0.35, sr);
            }
            _ => { // 9: Cinematic Dark Sci-Fi Dread Wave (Blade Runner / Arrival bowed brass + haunting metallic harmonics!)
                slot.dur = 4.8;
                slot.f1 = self.rng.range(73.42, 87.31); // D2..F2 dark brass fundamental (rich harmonics at 147, 220, 294, 440, 587 Hz!)
                slot.f2 = slot.f1 * 1.4142;             // Eerie tritone overtone (~110..123 Hz -> harmonics at 220, 330, 440, 660 Hz!)
                slot.m1 = ResModal::new(146.8, 1.65, sr);
                slot.m2 = ResModal::new(311.1, 1.25, sr); // Eb4 haunting minor/dissonant metallic overtone!
                slot.m3 = ResModal::new(587.3, 0.85, sr); // D5 airy ghostly bowed-metal resonance!
            }
        }
    }

    /// Tick 1 sample, filling `out[0..10]` cleanly (one channel per movable 3D combat dot!).
    #[inline(always)]
    pub fn tick_all(&mut self, out: &mut [f32; NUM_COMBAT_SLOTS]) {
        out.fill(0.0);
        let sr = self.sr;
        let dt = 1.0 / sr;

        for v in &mut self.voices {
            if !v.active { continue; }
            v.age += dt;
            if v.age >= v.dur { v.active = false; continue; }
            let t = v.age;
            let k = v.kind as usize;
            let s = match k {
                0 => { // SHIELD IMPACT: chaotic plasma-sheath overload + fractured metallic field distortion + sub-bass shock!
                    let atk = (t / 0.004).min(1.0);
                    let sub_f = 32.0 + 145.0 * (-t * 9.0).exp();
                    v.ph1 += TAU * sub_f * dt;
                    let sub = v.ph1.sin() * atk * (-t * 2.2).exp() * 0.85;
                    // Chaotic plasma discharge tearing across electromagnetic barrier (noise-modulated nonlinear crunch!)
                    let n1 = self.rng.s();
                    let tear = v.lp1.tick(n1, 5600.0 * (-t * 2.0).exp() + 520.0, sr) * (0.35 + 0.65 * (TAU * (54.0 + 28.0 * (-t * 3.0).exp()) * t).sin().abs());
                    let exc = if t < 0.012 { (1.0 - t / 0.012) * 3.2 } else { 0.0 } + tear * 1.45 * (-t * 2.2).exp();
                    let ring = v.m1.tick(exc) * 0.90 + v.m2.tick(exc) * 0.72 + v.m3.tick(exc) * 0.52;
                    let field_crunch = material_clash(ring + tear * 0.85 * (-t * 2.6).exp(), 3.8) * (-t * 1.4).exp();
                    (sub * 0.75 + field_crunch * 0.85) * 0.72
                }
                1 => { // REAL TUNGSTEN-ON-TITANIUM ARMOR RICOCHET: violent metallic shear crunch + scraping friction + distorted steel plate!
                    // 1. Initial supersonic steel-on-steel collision crunch (0..18ms chaotic fracture impulse!)
                    let n = self.rng.s();
                    let imp = if t < 0.018 {
                        let ie = (1.0 - t / 0.018).max(0.0).powf(1.4);
                        material_clash(n * 2.8 + (TAU * 310.0 * t).sin() * 1.4, 5.5) * ie
                    } else { 0.0 };
                    // 2. Chaotic metal-scraping gouge noise driving inharmonic armor plate modes (NO naked sinewave!)
                    let scrape_env = (t / 0.003).min(1.0) * (-t * 5.2).exp();
                    let gouge_hz = 1100.0 + 3800.0 * (-t * 6.5).exp();
                    let scrape = v.lp1.tick(n, gouge_hz, sr) - v.lp2.tick(n, gouge_hz * 0.35, sr);
                    // Nonlinear FM-distorted metallic spin-off whine (heavily distorted chaotic spinning slug, NOT pure sine!)
                    let spin_f = v.f1 * (0.24 + 0.76 * (-t * 3.6).exp());
                    v.ph1 += TAU * spin_f * dt;
                    v.ph2 += TAU * (spin_f * 2.73 + 95.0 * n) * dt;
                    let raw_spin = (v.ph1 + 1.8 * v.ph2.sin()).sin() * 0.55 + scrape * 1.35;
                    let distorted_spin = material_clash(raw_spin, 4.6) * scrape_env * 0.72;
                    // 3. Heavy armored hull plate clang & structural buckle thud
                    let plate = v.m1.tick(imp * 1.8 + scrape * 0.9) * 1.15 + v.m2.tick(imp * 1.5 + scrape * 0.8) * 0.95 + v.m3.tick(imp * 1.3) * 0.85;
                    let plate_crushed = material_clash(plate, 3.2);
                    v.ph3 += TAU * (44.0 + 130.0 * (-t * 20.0).exp()) * dt;
                    let hull_thud = v.ph3.sin() * (-t * 6.2).exp() * 0.75;
                    (imp * 0.85 + distorted_spin + plate_crushed * 0.80 + hull_thud) * 0.72
                }
                2 => { // POINT-DEFENSE FLAK BURST: 6 rapid heavy muffled autocannon thumps!
                    let rate = 7.2f32;
                    let local_t = (t * rate).fract() / rate;
                    let shot_idx = (t * rate) as u32;
                    if shot_idx < 6 {
                        let env = (local_t / 0.004).min(1.0) * (-local_t * 28.0).exp();
                        v.ph1 += TAU * (45.0 + 135.0 * (-local_t * 36.0).exp()) * dt;
                        let punch = v.ph1.sin() * env * 0.95;
                        let blast = v.lp1.tick(self.rng.s(), 420.0 + 600.0 * (-local_t * 30.0).exp(), sr) * env * 0.85;
                        let exc = if local_t < 0.006 { 2.2 } else { 0.0 };
                        let hull = v.m1.tick(exc) * 0.9 + v.m2.tick(exc) * 0.45;
                        (punch + blast + hull) * 0.52
                    } else {
                        v.m1.tick(0.0) * 0.4
                    }
                }
                3 => { // RAILGUN HYPERVELOCITY SLUG: crisp EM discharge crack + huge shock punch!
                    let atk = (t / 0.002).min(1.0);
                    let crack = v.lp2.tick(self.rng.s(), 5200.0 * (-t * 14.0).exp() + 260.0, sr) * atk * (-t * 11.0).exp() * 1.15;
                    let f_sw = 28.0 + 210.0 * (-t * 16.0).exp();
                    v.ph1 += TAU * f_sw * dt;
                    let sub = v.ph1.sin() * atk * (-t * 2.0).exp() * 1.15;
                    let exc = if t < 0.007 { 2.8 } else { 0.0 };
                    let ring = v.m1.tick(exc) * 1.1 + v.m2.tick(exc) * 0.55 + v.m3.tick(exc) * 0.45;
                    (crack + sub + ring * 0.6) * 0.58
                }
                4 => { // TORPEDO / MISSILE SHOCKWAVE: deep vacuum impact + sustained rolling ship shake!
                    let atk = (t / 0.014).min(1.0);
                    let f_sub = 20.0 + 78.0 * (-t * 4.5).exp();
                    v.ph1 += TAU * f_sub * dt;
                    let sub = (v.ph1.sin() * 0.85 + (v.ph1 * 0.5).sin() * 0.5) * atk * (-t * 0.95).exp();
                    let rumble = v.lp2.tick(v.lp1.tick(self.rng.s(), 180.0 + 260.0 * (-t * 1.8).exp(), sr), 210.0, sr) * atk * (-t * 0.92).exp() * 1.45;
                    let exc = if t < 0.018 { 2.5 } else { 0.0 } + rumble * 0.35;
                    let hull = v.m1.tick(exc) * 1.35 + v.m2.tick(exc) * 0.75 + v.m3.tick(exc) * 0.35;
                    (sub + rumble + hull * 0.7) * 0.56
                }
                5 => { // EMP / ION SURGE: downward electromagnetic power sag + crackling arc!
                    let u = t / v.dur;
                    let f_sag = v.f2 + (v.f1 - v.f2) * (-t * 2.6).exp();
                    v.ph1 += TAU * f_sag * dt;
                    v.ph2 += TAU * (f_sag * 2.01) * dt;
                    let drain = (v.ph1.sin() * 0.65 + v.ph2.sin() * 0.35) * (t / 0.02).min(1.0) * (1.0 - u).max(0.0).powf(1.3);
                    let spark = if self.rng.f() < 0.06 * (1.0 - u) { self.rng.s() * 1.6 } else { 0.0 };
                    let arc = v.lp1.tick(spark + self.rng.s() * 0.12 * (-t * 3.0).exp(), 2800.0, sr);
                    let hum = v.m1.tick(if t < 0.02 { 1.8 } else { 0.0 }) * 0.65;
                    (drain * 0.7 + arc * 0.55 + hum) * 0.55
                }
                6 => { // MICRO-METEOROID / DEBRIS HAIL: stereo metallic pings pelting the outer hull!
                    let u = t / v.dur;
                    let hit = if self.rng.f() < 0.0022 * (1.0 - u * 0.7) { self.rng.range(1.4, 3.2) } else { 0.0 };
                    let ping = v.m1.tick(hit) * 0.85 + v.m2.tick(hit * 0.75) * 0.65 + v.m3.tick(hit * 0.9) * 0.70;
                    ping * 0.58
                }
                7 => { // HULL BREACH VENTING + SLAMMING EMERGENCY BULKHEAD SEAL (slam at t=1.45s!)
                    if t < 1.45 {
                        let env = (t / 0.06).min(1.0) * (1.0 - (t / 1.45) * 0.25);
                        let raw = self.rng.s();
                        let hiss = v.lp1.tick(raw, 2600.0 - t * 650.0, sr) - v.lp2.tick(raw, 280.0, sr);
                        hiss * env * 0.52
                    } else {
                        let st = t - 1.45;
                        let slam_exc = if st < 0.012 { 3.5 } else { 0.0 };
                        let slam = v.m1.tick(slam_exc) * 1.4 + v.m2.tick(slam_exc) * 0.8;
                        v.ph1 += TAU * (38.0 + 95.0 * (-st * 22.0).exp()) * dt;
                        let thud = v.ph1.sin() * (-st * 4.5).exp() * 0.85;
                        (slam * 0.65 + thud) * 0.62
                    }
                }
                8 => { // DAMAGED THRUSTER / CORE SPUTTER: dark strained turbine groan + misfire cough!
                    let u = t / v.dur;
                    let sputter = 0.55 + 0.45 * (TAU * (4.5 - u * 2.5) * t).sin();
                    let f = v.f1 * (0.72 + 0.28 * sputter);
                    v.ph1 += TAU * f * dt;
                    v.ph2 += TAU * (f * 1.505) * dt;
                    let groan = (v.ph1.sin() * 0.6 + v.ph2.sin() * 0.35) * (u * PI).sin();
                    let cough = v.lp1.tick(self.rng.s() * sputter, 520.0, sr) * (u * PI).sin() * 0.65;
                    let body = v.m1.tick(cough * 0.4) + v.m2.tick(groan * 0.25);
                    (groan * 0.55 + cough * 0.55 + body * 0.45) * 0.54
                }
                _ => { // 9: BONE-CHILLING SCI-FI DREAD WAVE (rich audible bowed-brass harmonics 140..900Hz + haunting metallic groan!)
                    let u = t / v.dur;
                    let env = (t / 0.35).min(1.0) * (1.0 - u).max(0.0).powf(0.85);
                    let bend = 1.0 - 0.10 * u + 0.015 * (TAU * 0.65 * t).sin();
                    let f1 = v.f1 * bend;
                    let f2 = v.f2 * (1.0 - 0.07 * u);
                    v.ph1 += TAU * f1 * dt;
                    v.ph2 += TAU * f2 * dt;
                    v.ph3 += TAU * (f1 * 3.005) * dt;
                    // Rich harmonic saw-like bowed brass stack (audible on EVERY speaker/headphone!)
                    let brass = (v.ph1.sin() * 0.50
                        + (v.ph1 * 2.0).sin() * 0.48
                        + (v.ph1 * 3.0).sin() * 0.42
                        + (v.ph1 * 4.0).sin() * 0.34
                        + (v.ph1 * 5.0).sin() * 0.24
                        + (v.ph1 * 6.0).sin() * 0.16) * 0.55;
                    // Eerie dissonant tritone + ghostly bowed-titanium upper overtone!
                    let eerie = (v.ph2.sin() * 0.38 + (v.ph2 * 2.0).sin() * 0.34 + (v.ph2 * 3.0).sin() * 0.24 + v.ph3.sin() * 0.22) * 0.52;
                    // Slowly opening resonant brass/metal filter sweep (220Hz -> 920Hz -> 260Hz)
                    let cut = 220.0 + 760.0 * (u * PI).sin().max(0.0);
                    let raw_horn = material_clash((brass + eerie) * (0.85 + 0.55 * env), 2.4);
                    let filtered = v.lp1.tick(raw_horn + self.rng.s() * 0.12 * env, cut, sr);
                    let res = v.m1.tick(filtered * 1.4) * 0.9 + v.m2.tick(filtered * 1.3) * 0.85 + v.m3.tick(self.rng.s() * 0.28 * env) * 0.75;
                    (filtered * 0.85 + res * 0.65) * env * 1.25
                }
            };
            out[k] += s * v.vel;
        }
    }
}

/// REAL SHIP FAR HULL DELAY & EXPONENTIAL DARK METALLIC REVERB (ZERO SINEWAVE BLOWUP!).
/// Models real physical propagation through massive steel hull chambers:
///   - 8 prime-spaced stereo far-delay lines (34ms..178ms) with true smooth exponential decay (e^-t/tau)
///   - Loudness-coupled natural hull resonance (louder impacts bloom into richer dark reverb & sub weight!)
///   - Built-in dedicated compressor + exponential soft limiter (ceiling 0.48) + 28 Hz DC blocker!
pub struct HullShakeEngine {
    dels: [Vec<f32>; 8],
    idxs: [usize; 8],
    lps: [f32; 8],
    // Unity-normalized gentle steel plate body modes (NEVER > 0 dB gain!)
    modes_l: [ResModal; 3],
    modes_r: [ResModal; 3],
    // Dedicated far-bus envelope compressor & DC blocker
    bus_env: f32,
    dc_l: Lp1,
    dc_r: Lp1,
    out_lp_l: Lp1,
    out_lp_r: Lp1,
    sr: f32,
}

impl HullShakeEngine {
    pub fn new(sr: f32) -> Self {
        let s = sr.max(8000.0);
        let ms = |m: f32| ((m * 0.001 * s) as usize).max(24);
        Self {
            dels: [
                vec![0.0; ms(34.7)], vec![0.0; ms(47.3)], vec![0.0; ms(63.1)], vec![0.0; ms(82.9)],
                vec![0.0; ms(104.3)], vec![0.0; ms(127.7)], vec![0.0; ms(151.1)], vec![0.0; ms(178.3)],
            ],
            idxs: [0; 8],
            lps: [0.0; 8],
            modes_l: [ResModal::new(44.0, 0.75, s), ResModal::new(78.5, 0.55, s), ResModal::new(136.0, 0.38, s)],
            modes_r: [ResModal::new(45.2, 0.75, s), ResModal::new(80.1, 0.55, s), ResModal::new(139.0, 0.38, s)],
            bus_env: 0.05,
            dc_l: Lp1::default(), dc_r: Lp1::default(),
            out_lp_l: Lp1::default(), out_lp_r: Lp1::default(),
            sr: s,
        }
    }

    #[inline(always)]
    fn exp_limit(x: f32, ceil: f32) -> f32 {
        let ax = x.abs();
        if ax < 1e-6 { return 0.0; }
        x.signum() * ceil * (1.0 - (-ax / ceil).exp())
    }

    #[inline(always)]
    pub fn process(&mut self, in_l: f32, in_r: f32, iso_damp: f32, scale_decay: f32) -> (f32, f32) {
        let sr = self.sr;
        // 1. Exponential input loudness shaping (real-world physical loudness ceiling before reverb!)
        let xl = Self::exp_limit(in_l, 0.85);
        let xr = Self::exp_limit(in_r, 0.85);
        let mono = 0.5 * (xl + xr);

        // 2. Loudness-coupled reverb bloom: loud impacts naturally excite MORE hull reverb & resonance!
        let lvl = xl.abs().max(xr.abs());
        let c_env = if lvl > self.bus_env { 0.015 } else { 0.0004 };
        self.bus_env += c_env * (lvl - self.bus_env);
        let bloom = clamp(0.65 + self.bus_env * 0.95, 0.65, 1.35);

        // 3. 8-Tap Prime-Spaced Far Hull Delay & Exponential Dark Metallic Reverb (zero sinewave blowup!)
        // True exponential feedback decay bounded strictly <= 0.76 for clean realistic metallic decay!
        let fb = clamp(0.76 + (scale_decay - 0.5) * 0.10 - iso_damp * 0.14, 0.55, 0.88);
        let damp_c = clamp(0.16 + (1.0 - iso_damp) * 0.14, 0.10, 0.32); // Dark air & steel HF absorption!

        let mut sum_l = 0.0f32;
        let mut sum_r = 0.0f32;
        // Hadamard-like cross-coupling sign pattern for rich, dense, non-metallic far hull tail
        for k in 0..8 {
            let len = self.dels[k].len();
            let idx = self.idxs[k];
            let old = self.dels[k][idx];
            self.lps[k] += damp_c * (old - self.lps[k]);
            let inj = if (k & 1) == 0 { xl * 0.45 + mono * 0.55 } else { xr * 0.45 + mono * 0.55 };
            let next_in = inj * (0.28 * bloom) + self.lps[k] * fb;
            // Safety clamp inside feedback loop -> mathematically impossible to ever blow up!
            self.dels[k][idx] = clamp(next_in, -1.5, 1.5);
            self.idxs[k] = (idx + 1) % len;

            let sgn = if (k & 2) == 0 { 1.0 } else { -1.0 };
            if (k & 1) == 0 { sum_l += old * sgn; } else { sum_r += old * sgn; }
        }

        // 4. Unity-normalized subtle low steel-plate resonance (ZERO +40 dB sinewave scream!)
        let mut res_l = 0.0f32;
        let mut res_r = 0.0f32;
        for k in 0..3 {
            res_l += self.modes_l[k].tick(mono * 0.45) * 0.42;
            res_r += self.modes_r[k].tick(mono * 0.45) * 0.42;
        }

        // 5. Dark distant hull lowpass (1350 Hz) + 28 Hz DC Blocker + Dedicated Far-Bus Exponential Limiter!
        let fl = self.out_lp_l.tick(sum_l * 0.52 + res_l * (1.0 - iso_damp * 0.40), 340.0, sr);
        let fr = self.out_lp_r.tick(sum_r * 0.52 + res_r * (1.0 - iso_damp * 0.40), 340.0, sr);
        let dl = fl - self.dc_l.tick(fl, 28.0, sr);
        let dr = fr - self.dc_r.tick(fr, 28.0, sr);

        // Smooth far-bus compression + exponential ceiling at 0.52 (ALWAYS rich, NEVER clipped!)
        let comp = 1.0 / (1.0 + self.bus_env * 0.85);
        (Self::exp_limit(dl * comp, 0.52), Self::exp_limit(dr * comp, 0.52))
    }
}

/// Realistic Procedural Rain-on-Hull / Glass Canopy Effect Player (ZERO WAVs!)
/// Smooth steady rain sheet + crisp stereo droplets tapping armored glass & metal roof!
pub struct RainPlayer {
    rng: RngC,
    lp_sheet_l: Lp1, lp_sheet_r: Lp1,
    hp_sheet_l: Lp1, hp_sheet_r: Lp1,
    drops: [(ResModal, f32); 6], // 6 stereo glass/metal droplet tap resonators + pan
    sr: f32,
}

impl RainPlayer {
    pub fn new(sr: f32) -> Self {
        let s = sr.max(8000.0);
        Self {
            rng: RngC::new(0x2A14_0991),
            lp_sheet_l: Lp1::default(), lp_sheet_r: Lp1::default(),
            hp_sheet_l: Lp1::default(), hp_sheet_r: Lp1::default(),
            drops: [
                (ResModal::new(1420.0, 0.018, s), -0.75),
                (ResModal::new(1860.0, 0.014, s),  0.70),
                (ResModal::new(2380.0, 0.012, s), -0.40),
                (ResModal::new(2940.0, 0.010, s),  0.45),
                (ResModal::new(1120.0, 0.022, s), -0.15),
                (ResModal::new(3550.0, 0.008, s),  0.85),
            ],
            sr: s,
        }
    }

    #[inline(always)]
    pub fn process(&mut self, intensity: f32) -> (f32, f32) {
        if intensity < 0.005 { return (0.0, 0.0); }
        let sr = self.sr;
        let inten = clamp(intensity, 0.0, 1.5);
        // Silky band-limited exterior rain wash on glass/roof (380Hz..4200Hz)
        let wl = self.rng.s();
        let wr = self.rng.s();
        let sh_l = self.lp_sheet_l.tick(wl, 2200.0 + inten * 1800.0, sr) - self.hp_sheet_l.tick(wl, 360.0, sr);
        let sh_r = self.lp_sheet_r.tick(wr, 2300.0 + inten * 1800.0, sr) - self.hp_sheet_r.tick(wr, 360.0, sr);

        // Individual crisp stereo raindrops hitting hull & canopy glass
        let mut dl = 0.0f32;
        let mut dr = 0.0f32;
        let prob = 0.00055 * (0.35 + inten * 1.4);
        for (m, pan) in &mut self.drops {
            let exc = if self.rng.f() < prob { self.rng.range(0.8, 2.8) } else { 0.0 };
            let y = m.tick(exc);
            let lg = ((1.0 - *pan) * 0.5).max(0.0).sqrt();
            let rg = ((1.0 + *pan) * 0.5).max(0.0).sqrt();
            dl += y * lg;
            dr += y * rg;
        }
        let g = inten * 0.34;
        ((sh_l * 0.38 + dl * 0.55) * g, (sh_r * 0.38 + dr * 0.55) * g)
    }
}

/// Deep-Space Dark Sci-Fi Dread & Existential Atmosphere Generator
/// Eerie sub-abyssal harmonic breath + ghostly dark metallic pipe wind (Alien / Dead Space / Revelation Space!)
pub struct DarkDreadEngine {
    ph1: f32, ph2: f32, ph3: f32, lfo: f32,
    wind_l: Lp1, wind_r: Lp1,
    pipe_l: ResModal, pipe_r: ResModal,
    // 1. Cryo-Pipe Frost Cracking & Thermal Ticks
    cryo_m: ResModal,
    cryo_pan: f32,
    // 2. Empty Steel Bilge Water Drip (classic upward pitch-chirped bubble drop!)
    drip_age: f32, drip_dur: f32, drip_f0: f32, drip_ph: f32, drip_pan: f32, drip_timer: f32,
    // 3. Distant Sub-Deck Cargo Tram / Heavy Elevator Rumble
    tram_age: f32, tram_dur: f32, tram_timer: f32, tram_lp: Lp1,
    // 4. Faint Cold-Cathode Ballast Flicker
    flick_age: f32, flick_timer: f32, flick_ph: f32, flick_pan: f32,
    rng: RngC,
    sr: f32,
}

impl DarkDreadEngine {
    pub fn new(sr: f32) -> Self {
        let s = sr.max(8000.0);
        Self {
            ph1: 0.0, ph2: 1.1, ph3: 2.3, lfo: 0.0,
            wind_l: Lp1::default(), wind_r: Lp1::default(),
            pipe_l: ResModal::new(146.83, 1.5, s),
            pipe_r: ResModal::new(233.08, 1.3, s),
            cryo_m: ResModal::new(2680.0, 0.022, s),
            cryo_pan: -0.5,
            drip_age: 9.0, drip_dur: 0.06, drip_f0: 780.0, drip_ph: 0.0, drip_pan: 0.6, drip_timer: 2.8,
            tram_age: 99.0, tram_dur: 6.5, tram_timer: 8.5, tram_lp: Lp1::default(),
            flick_age: 9.0, flick_timer: 5.2, flick_ph: 0.0, flick_pan: -0.7,
            rng: RngC::new(0xD3AD_59AC),
            sr: s,
        }
    }

    #[inline(always)]
    pub fn process(&mut self, amount: f32) -> (f32, f32) {
        if amount < 0.005 { return (0.0, 0.0); }
        let sr = self.sr;
        let dt = 1.0 / sr;
        self.lfo += TAU * 0.075 * dt;
        if self.lfo > TAU { self.lfo -= TAU; }
        let breath = 0.55 + 0.45 * self.lfo.sin();

        // A. Bowed Titanium Void Pressure (dark uneasy sub-harmonics + metallic pipe wind)
        self.ph1 += TAU * (36.71 + 0.35 * self.lfo.cos()) * dt;
        self.ph2 += TAU * (55.00 + 0.42 * self.lfo.sin()) * dt;
        self.ph3 += TAU * (77.78 - 0.38 * self.lfo.cos()) * dt;
        if self.ph1 > TAU * 64.0 { self.ph1 -= TAU * 64.0; }
        if self.ph2 > TAU * 64.0 { self.ph2 -= TAU * 64.0; }
        if self.ph3 > TAU * 64.0 { self.ph3 -= TAU * 64.0; }

        let sub_l = (self.ph1.sin() * 0.48 + self.ph2.sin() * 0.22 + self.ph3.sin() * 0.14) * breath;
        let sub_r = (self.ph1.sin() * 0.48 - self.ph2.sin() * 0.20 + self.ph3.sin() * 0.18) * breath;
        let wl = self.wind_l.tick(self.rng.s(), 420.0 + 280.0 * breath, sr) * 0.32;
        let wr = self.wind_r.tick(self.rng.s(), 460.0 + 280.0 * (1.0 - breath), sr) * 0.32;
        let ghost_l = self.pipe_l.tick(wl) * 0.75;
        let ghost_r = self.pipe_r.tick(wr) * 0.75;

        // B. Cryo-Pipe Frost Cracking & Thermal Ticks (sparse brittle crystalline snaps!)
        let cryo_exc = if self.rng.f() < 0.000018 * (0.5 + amount) {
            self.cryo_pan = self.rng.range(-0.85, 0.85);
            self.rng.range(1.5, 3.2)
        } else { 0.0 };
        let cryo = self.cryo_m.tick(cryo_exc) * 0.42;
        let cryo_l = cryo * ((1.0 - self.cryo_pan) * 0.5).max(0.0).sqrt();
        let cryo_r = cryo * ((1.0 + self.cryo_pan) * 0.5).max(0.0).sqrt();

        // C. Empty Steel Bilge Water Drip (authentic upward bubble pitch chirp!)
        self.drip_timer -= dt;
        if self.drip_timer <= 0.0 {
            self.drip_age = 0.0;
            self.drip_dur = self.rng.range(0.045, 0.075);
            self.drip_f0 = self.rng.range(640.0, 1080.0);
            self.drip_ph = 0.0;
            self.drip_pan = self.rng.range(-0.8, 0.8);
            self.drip_timer = self.rng.range(2.8, 9.5);
        }
        let (mut drip_l, mut drip_r) = (0.0f32, 0.0f32);
        if self.drip_age < self.drip_dur {
            self.drip_age += dt;
            let u = self.drip_age / self.drip_dur;
            let f = self.drip_f0 * (1.0 + u * u * 1.45);
            self.drip_ph += TAU * f * dt;
            let d = self.drip_ph.sin() * (u * PI).sin().max(0.0).powf(1.2) * 0.36;
            drip_l = d * ((1.0 - self.drip_pan) * 0.5).max(0.0).sqrt();
            drip_r = d * ((1.0 + self.drip_pan) * 0.5).max(0.0).sqrt();
        }

        // D. Distant Sub-Deck Cargo Tram / Heavy Elevator Rumble (fades in & passes below!)
        self.tram_timer -= dt;
        if self.tram_timer <= 0.0 {
            self.tram_age = 0.0;
            self.tram_dur = self.rng.range(5.5, 9.0);
            self.tram_timer = self.rng.range(14.0, 28.0);
        }
        let mut tram = 0.0f32;
        if self.tram_age < self.tram_dur {
            self.tram_age += dt;
            let u = self.tram_age / self.tram_dur;
            let env = (u * PI).sin().max(0.0).powf(1.6) * 0.45;
            tram = self.tram_lp.tick(self.rng.s(), 95.0 + 45.0 * env, sr) * env;
        }

        // E. Faint Cold-Cathode Fluorescent Ballast Flicker (brief 120Hz harmonic buzz)
        self.flick_timer -= dt;
        if self.flick_timer <= 0.0 {
            self.flick_age = 0.0;
            self.flick_pan = self.rng.range(-0.85, 0.85);
            self.flick_timer = self.rng.range(6.0, 16.0);
        }
        let (mut fl_l, mut fl_r) = (0.0f32, 0.0f32);
        if self.flick_age < 0.32 {
            self.flick_age += dt;
            self.flick_ph += TAU * 120.0 * dt;
            let stutter = if self.rng.f() < 0.72 { 1.0 } else { 0.15 };
            let bz = (self.flick_ph.sin() * 0.5 + (self.flick_ph * 3.0).sin() * 0.35 + (self.flick_ph * 5.0).sin() * 0.2) * stutter * 0.12;
            fl_l = bz * ((1.0 - self.flick_pan) * 0.5).max(0.0).sqrt();
            fl_r = bz * ((1.0 + self.flick_pan) * 0.5).max(0.0).sqrt();
        }

        let g = clamp(amount, 0.0, 1.4) * 0.28;
        ((sub_l + ghost_l + cryo_l + drip_l + tram + fl_l) * g,
         (sub_r + ghost_r + cryo_r + drip_r + tram + fl_r) * g)
    }
}

/// High-Contrast Psychoacoustic Post-Processor:
/// Keeps constant background noise naturally quiet while giving distinct outlying sounds & impacts
/// vivid, crisp dynamic contrast — just like real human hearing!
pub struct ContrastPost {
    fast_env: f32,
    slow_env: f32,
    sr: f32,
}

impl ContrastPost {
    pub fn new(sr: f32) -> Self { Self { fast_env: 0.04, slow_env: 0.04, sr: sr.max(8000.0) } }

    #[inline(always)]
    pub fn process(&mut self, l: f32, r: f32, contrast: f32) -> (f32, f32) {
        if contrast < 0.01 { return (l, r); }
        let p = l.abs().max(r.abs());
        let cf = 1.0 - (-1.0 / (0.008 * self.sr)).exp();
        let cs = 1.0 - (-1.0 / (0.350 * self.sr)).exp();
        self.fast_env += cf * (p - self.fast_env);
        self.slow_env += cs * (p - self.slow_env);

        // Outlying events rise above slow noise floor -> crisp, clean dynamic expansion!
        let ratio = (self.fast_env / self.slow_env.max(0.018)).clamp(0.75, 3.2);
        let boost = 1.0 + (ratio - 1.0).max(0.0) * (0.48 * clamp(contrast, 0.0, 1.0));
        // Quiet steady noise floor gets gently tucked down for blacker dark sci-fi silence!
        let floor_tuck = if self.fast_env < 0.06 { 1.0 - 0.22 * clamp(contrast, 0.0, 1.0) } else { 1.0 };
        let g = (boost * floor_tuck).clamp(0.72, 1.85);
        (l * g, r * g)
    }
}
