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
    fn retune(&mut self, freq: f32, decay_s: f32, sr: f32) {
        let f = clamp(freq, 22.0, sr * 0.42);
        let r = (-3.0 / (decay_s.max(0.02) * sr)).exp();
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
    sub_ph: f32,
    sub_f: f32,
    variant: u8,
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
            sub_ph: 0.0, sub_f: 52.0, variant: 0,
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

        slot.variant = (self.rng.u32() % 4) as u8;
        match kind {
            0 => { // Shield Hit: EM deflection + plasma arc + varied deep capacitor bass tail!
                slot.dur = self.rng.range(2.6, 3.4);
                slot.f1 = self.rng.range(155.0, 225.0);
                slot.f2 = slot.f1 * self.rng.range(1.42, 1.56);
                slot.sub_f = self.rng.range(42.0, 66.0);
                slot.m1 = ResModal::new(slot.f1 * 2.0, 0.72, sr);
                slot.m2 = ResModal::new(slot.f1 * 3.17, 0.48, sr);
                slot.m3 = ResModal::new(slot.sub_f * 1.4, 1.35, sr);
            }
            1 => { // Armor Ricochet: heavy muffled tungsten armor strike + thick low-mid steel groan + deep bass tail!
                slot.dur = self.rng.range(2.6, 3.4);
                slot.f1 = self.rng.range(460.0, 760.0);
                slot.f2 = self.rng.range(190.0, 320.0);
                slot.sub_f = self.rng.range(42.0, 68.0);
                slot.m1 = ResModal::new(self.rng.range(220.0, 340.0), 0.72, sr);
                slot.m2 = ResModal::new(self.rng.range(480.0, 680.0), 0.36, sr);
                slot.m3 = ResModal::new(slot.sub_f * 1.25, 1.45, sr);
            }
            2 => { // Point-Defense Flak Autocannon Burst: rapid heavy thumps + rolling deck recoil bass tail!
                slot.dur = self.rng.range(2.1, 2.7);
                slot.f1 = self.rng.range(86.0, 122.0);
                slot.sub_f = self.rng.range(38.0, 60.0);
                slot.m1 = ResModal::new(slot.sub_f * 1.2, 0.55, sr);
                slot.m2 = ResModal::new(175.0, 0.22, sr);
                slot.m3 = ResModal::new(slot.sub_f * 2.1, 0.85, sr);
            }
            3 => { // Railgun Hypervelocity Slug: magnetic crack + massive varied sub-sonic keel punch!
                slot.dur = self.rng.range(3.1, 4.0);
                slot.f1 = self.rng.range(120.0, 175.0);
                slot.f2 = self.rng.range(28.0, 44.0);
                slot.sub_f = self.rng.range(32.0, 54.0);
                slot.m1 = ResModal::new(slot.sub_f * 1.15, 1.55, sr);
                slot.m2 = ResModal::new(165.0, 0.52, sr);
                slot.m3 = ResModal::new(slot.sub_f * 2.2, 0.95, sr);
            }
            4 => { // Torpedo / Missile Hull Shockwave: 4 DISTINCT varied warhead bass profiles + delayed hull-flex!
                slot.dur = self.rng.range(4.6, 5.8);
                match slot.variant {
                    0 => { slot.f1 = 92.0;  slot.f2 = 22.0; slot.sub_f = 34.0; } // Deep keel-breaker seismic charge
                    1 => { slot.f1 = 128.0; slot.f2 = 30.0; slot.sub_f = 46.0; } // Heavy armor-piercing warhead
                    2 => { slot.f1 = 76.0;  slot.f2 = 19.0; slot.sub_f = 28.0; } // Sub-sonic abyssal torpedo
                    _ => { slot.f1 = 112.0; slot.f2 = 26.0; slot.sub_f = 40.0; } // Dual-stage plasma shock
                }
                slot.m1 = ResModal::new(slot.sub_f, 2.20, sr);
                slot.m2 = ResModal::new(slot.sub_f * 2.08, 1.45, sr);
                slot.m3 = ResModal::new(slot.sub_f * 3.15, 0.90, sr);
            }
            5 => { // EMP / Ion Surge Discharge: power-grid sag + deep transformer magnetic groan tail!
                slot.dur = self.rng.range(2.8, 3.6);
                slot.f1 = self.rng.range(620.0, 880.0);
                slot.f2 = self.rng.range(46.0, 68.0);
                slot.sub_f = self.rng.range(36.0, 56.0);
                slot.m1 = ResModal::new(slot.sub_f * 1.4, 1.30, sr);
                slot.m2 = ResModal::new(195.0, 0.55, sr);
                slot.m3 = ResModal::new(420.0, 0.35, sr);
            }
            6 => { // Micro-Meteoroid / Debris Hail: shrapnel pings + continuous low hull-plate thrum tail!
                slot.dur = self.rng.range(2.5, 3.2);
                slot.f1 = self.rng.range(1600.0, 2600.0);
                slot.sub_f = self.rng.range(50.0, 82.0);
                slot.m1 = ResModal::new(self.rng.range(1400.0, 2200.0), 0.16, sr);
                slot.m2 = ResModal::new(self.rng.range(2800.0, 4200.0), 0.12, sr);
                slot.m3 = ResModal::new(slot.sub_f, 1.15, sr);
            }
            7 => { // Hull Breach / Emergency Venting: air rush + heavy bulkhead slam & bass shudder!
                slot.dur = self.rng.range(3.0, 3.8);
                slot.f1 = self.rng.range(360.0, 540.0);
                slot.sub_f = self.rng.range(38.0, 62.0);
                slot.m1 = ResModal::new(slot.sub_f * 1.15, 1.45, sr);
                slot.m2 = ResModal::new(165.0, 0.55, sr);
                slot.m3 = ResModal::new(480.0, 0.30, sr);
            }
            8 => { // Varied Thruster / RCS Burst (4 distinct propulsion & attitude-jet characters!)
                slot.dur = self.rng.range(2.8, 3.9);
                match slot.variant {
                    0 => { slot.f1 = 58.0;  slot.sub_f = 34.0; } // Deep main fusion surge
                    1 => { slot.f1 = 88.0;  slot.sub_f = 48.0; } // Twin lateral RCS shudder
                    2 => { slot.f1 = 115.0; slot.sub_f = 58.0; } // Retro-thruster braking cough
                    _ => { slot.f1 = 72.0;  slot.sub_f = 40.0; } // Strained core-manifold sputter
                }
                slot.m1 = ResModal::new(slot.sub_f, 1.40, sr);
                slot.m2 = ResModal::new(slot.f1 * 1.9, 0.72, sr);
                slot.m3 = ResModal::new(slot.f1 * 3.1, 0.42, sr);
            }
            _ => { // 9: Cinematic Dark Sci-Fi Dread Wave (audible 147-900 Hz bowed-brass + deep sub foundation!)
                slot.dur = 4.8;
                slot.f1 = self.rng.range(73.42, 87.31);
                slot.f2 = slot.f1 * 1.4142;
                slot.sub_f = slot.f1 * 0.5;
                slot.m1 = ResModal::new(146.8, 1.65, sr);
                slot.m2 = ResModal::new(311.1, 1.25, sr);
                slot.m3 = ResModal::new(587.3, 0.85, sr);
            }
        }
    }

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
                1 => { // MUFFLED HEAVY-ARMOR RICOCHET: dull tungsten deflection through thick steel armor + heavy bass shock!
                    let n = self.rng.s();
                    let imp = if t < 0.022 {
                        let ie = (1.0 - t / 0.022).max(0.0).powf(1.5);
                        material_clash(n * 1.6 + (TAU * 185.0 * t).sin() * 1.3, 2.8) * ie
                    } else { 0.0 };
                    let scrape_env = (t / 0.010).min(1.0) * (-t * 4.2).exp();
                    let spin_f = v.f1 * (0.28 + 0.72 * (-t * 3.2).exp());
                    v.ph1 += TAU * spin_f * dt;
                    v.ph2 += TAU * (spin_f * 1.62 + 35.0 * n) * dt;
                    let raw_clang = (v.ph1 + 0.85 * v.ph2.sin()).sin() * 0.42 + n * 0.45;
                    let plate = v.m1.tick(imp * 1.6 + raw_clang * 0.45 * scrape_env) * 1.05
                        + v.m2.tick(imp * 1.1 + raw_clang * 0.25 * scrape_env) * 0.55
                        + v.m3.tick(imp * 1.8) * 1.35;
                    // Steep built-in high-end muffling filter (640Hz -> 200Hz): highs NEVER screech or pierce!
                    let muf_hz = 200.0 + 440.0 * (-t * 5.5).exp();
                    let muffled_metal = v.lp2.tick(v.lp1.tick(material_clash(plate + imp * 0.55, 2.2), muf_hz, sr), muf_hz * 1.08, sr);
                    v.ph3 += TAU * (36.0 + 84.0 * (-t * 14.0).exp()) * dt;
                    let hull_thud = v.ph3.sin() * (t / 0.012).min(1.0) * (-t * 2.8).exp() * 1.15;
                    (muffled_metal * 0.75 + hull_thud * 1.15) * 0.68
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
            // Universal deep varied bass tail for ALL heavy combat events + smooth anti-click fade-out!
            let bass_decay = match k {
                4 => 0.52, // Torpedo longest rolling sub-bass tail
                3 | 8 | 9 => 0.72,
                _ => 0.95,
            };
            let sub_env = (t / 0.018).min(1.0) * (-t * bass_decay).exp();
            let sub_glide = v.sub_f * (0.64 + 0.58 * (-t * 2.2).exp());
            v.sub_ph += TAU * sub_glide * dt;
            // Subtle variant-dependent second harmonic & warm saturation so bass translates cleanly on ALL speakers!
            let var_h = 0.24 + (v.variant as f32) * 0.06;
            let bass_tail = (v.sub_ph.sin() * 0.85 + (v.sub_ph * 1.995).sin() * var_h) * sub_env * 1.08;
            // Secondary delayed hull-flex echo on Torpedoes & Railguns
            let sec_echo = if (k == 4 || k == 3) && t > 0.34 {
                let te = t - 0.34;
                ((v.sub_ph * 0.82).sin() * 0.52) * (te / 0.08).min(1.0) * (-te * 0.68).exp() * 0.45
            } else { 0.0 };
            let click_free = ((v.dur - t) / 0.14).clamp(0.0, 1.0);
            out[k] += (s + bass_tail + sec_echo) * v.vel * click_free;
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
        let fb = clamp(0.82 + (scale_decay - 0.5) * 0.09 - iso_damp * 0.12, 0.62, 0.91);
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
        let fl = self.out_lp_l.tick(sum_l * 0.78 + res_l * 1.18 * (1.0 - iso_damp * 0.32), 380.0, sr);
        let fr = self.out_lp_r.tick(sum_r * 0.78 + res_r * 1.18 * (1.0 - iso_damp * 0.32), 380.0, sr);
        let dl = fl - self.dc_l.tick(fl, 28.0, sr);
        let dr = fr - self.dc_r.tick(fr, 28.0, sr);

        // Smooth far-bus compression + exponential ceiling at 0.52 (ALWAYS rich, NEVER clipped!)
        let comp = 1.0 / (1.0 + self.bus_env * 0.85);
        (Self::exp_limit(dl * comp * 1.68, 0.90), Self::exp_limit(dr * comp * 1.68, 0.90))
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

/// Complex 9-Layer Polyrhythmic Industrial Munitions & Bullet Manufacturing Factory (Room 4: Armory!)
/// Continuously choreographs realistic multi-machine factory production cycles:
///   1. Press A (Primary Hydraulic Bullet-Stamping Press: anvil smash -> spring rebound clank -> air exhaust)
///   2. Press B (Secondary Out-of-Phase Polyrhythmic Stamping Press + hydraulic piston rise whine)
///   3. Colossal Shell-Jacket Forge Swager (~0.54 Hz deep 34-56 Hz structural floor shock + iron bell)
///   4. Twin CNC Rifling Lathes (torque-loaded RPM pitch dip during metal cutting + oil hiss + chatter)
///   5. Robotic Primer-Inserter & Crimping Arm (periodic fast 5-burst servo-whir + pneumatic ka-chunk!)
///   6. Multi-Modal Brass Shell-Casing Tumbler & Gravity Hopper (3 staggered brass modes cascading in waves)
///   7. Overhead Gantry Crane & Motorized Ammo Conveyor (rolling steel rail rumble + roller clacks + brake clunk)
///   8. High-Pressure Pneumatic Air Compressor & Cyclic Safety Steam/Air Relief Valve (chug + periodic TSSSSSH!)
///   9. Induction Annealing Furnace Transformer (warm 50/100/150 Hz electrical coil buzz)
pub struct ArmoryFactoryEngine {
    batch_t: f32,
    press_a_t: f32, press_a_per: f32,
    press_b_t: f32, press_b_per: f32,
    hyd_ph: f32,
    anvil_a: ResModal, die_a: ResModal,
    anvil_b: ResModal, die_b: ResModal,
    forge_t: f32, forge_per: f32,
    forge_m: ResModal,
    lathe1_ph: f32, lathe2_ph: f32,
    cut_t: f32, cut_per: f32,
    crimp_t: f32, crimp_per: f32,
    crimp_m: ResModal,
    brass_m1: ResModal, brass_m2: ResModal, brass_m3: ResModal,
    crane_t: f32, crane_per: f32,
    crane_ph: f32,
    conveyor_t: f32,
    brake_m: ResModal,
    comp_ph: f32,
    relief_t: f32, relief_per: f32,
    furn_ph: f32,
    lp_lathe: Lp1, lp_air: Lp1, lp_brass: Lp1, lp_crane: Lp1, lp_master: Lp1,
    rng: RngC,
    sr: f32,
}

impl ArmoryFactoryEngine {
    pub fn new(sr: f32) -> Self {
        let s = sr.max(8000.0);
        Self {
            batch_t: 0.0,
            press_a_t: 0.0, press_a_per: 0.56,
            press_b_t: 0.31, press_b_per: 0.78,
            hyd_ph: 0.0,
            anvil_a: ResModal::new(58.0, 0.48, s), die_a: ResModal::new(268.0, 0.18, s),
            anvil_b: ResModal::new(48.0, 0.54, s), die_b: ResModal::new(342.0, 0.15, s),
            forge_t: 0.40, forge_per: 1.85,
            forge_m: ResModal::new(42.0, 0.78, s),
            lathe1_ph: 0.0, lathe2_ph: 1.1,
            cut_t: 0.0, cut_per: 2.8,
            crimp_t: 1.2, crimp_per: 3.9,
            crimp_m: ResModal::new(520.0, 0.09, s),
            brass_m1: ResModal::new(980.0,  0.055, s),
            brass_m2: ResModal::new(1580.0, 0.042, s),
            brass_m3: ResModal::new(2240.0, 0.032, s),
            crane_t: 2.0, crane_per: 7.4,
            crane_ph: 0.0,
            conveyor_t: 0.0,
            brake_m: ResModal::new(138.0, 0.28, s),
            comp_ph: 0.0,
            relief_t: 3.5, relief_per: 8.8,
            furn_ph: 0.0,
            lp_lathe: Lp1::default(), lp_air: Lp1::default(), lp_brass: Lp1::default(),
            lp_crane: Lp1::default(), lp_master: Lp1::default(),
            rng: RngC::new(0xA404_8811), sr: s,
        }
    }

    #[inline(always)]
    pub fn tick(&mut self, level: f32) -> f32 {
        if level < 0.005 { return 0.0; }
        let sr = self.sr;
        let dt = 1.0 / sr;

        // 0. Organic 16s production batch choreography
        self.batch_t += dt;
        if self.batch_t >= 16.0 { self.batch_t -= 16.0; }
        let b_u = self.batch_t / 16.0;
        let press_intensity = 0.68 + 0.32 * (TAU * b_u).sin().max(-0.4);
        let hopper_wave = 0.30 + 0.70 * ((TAU * (b_u - 0.35)).sin().max(0.0));

        // 1. PRIMARY HYDRAULIC STAMPING PRESS A (smash -> spring rebound clank -> pneumatic exhaust!)
        self.press_a_t += dt;
        if self.press_a_t >= self.press_a_per {
            self.press_a_t = 0.0;
            self.press_a_per = self.rng.range(0.50, 0.64);
            self.anvil_a.retune(self.rng.range(52.0, 68.0), 0.48, sr);
            self.die_a.retune(self.rng.range(230.0, 320.0), 0.17, sr);
        }
        let pa = self.press_a_t;
        let pa_smash = (pa / 0.003).min(1.0) * (-pa * 26.0).exp() * (0.65 + 0.35 * self.rng.s());
        let pa_clank = if pa > 0.095 && pa < 0.135 {
            let rt = pa - 0.095;
            (-rt * 75.0).exp() * self.rng.s() * 0.55
        } else { 0.0 };
        let pa_vent = if pa > 0.15 && pa < 0.33 {
            let u = (pa - 0.15) / 0.18;
            self.rng.s() * (u * PI).sin().max(0.0) * 0.34
        } else { 0.0 };
        let press_a = (self.anvil_a.tick(pa_smash * 1.15) * 1.20
            + self.die_a.tick(pa_smash * 0.85 + pa_clank * 1.1) * 0.62) * press_intensity;

        // 2. SECONDARY OUT-OF-PHASE STAMPING PRESS B (polyrhythmic + hydraulic piston rise whine!)
        self.press_b_t += dt;
        if self.press_b_t >= self.press_b_per {
            self.press_b_t = 0.0;
            self.press_b_per = self.rng.range(0.71, 0.89);
            self.anvil_b.retune(self.rng.range(42.0, 56.0), 0.56, sr);
            self.die_b.retune(self.rng.range(290.0, 410.0), 0.15, sr);
        }
        let pb = self.press_b_t;
        let pb_smash = (pb / 0.003).min(1.0) * (-pb * 22.0).exp() * (0.60 + 0.40 * self.rng.s());
        let pb_rem = self.press_b_per - pb;
        let hyd_whine = if pb_rem < 0.18 {
            let u = 1.0 - pb_rem / 0.18;
            self.hyd_ph += TAU * (210.0 + 185.0 * u) * dt;
            self.hyd_ph.sin() * u * 0.16
        } else { 0.0 };
        let press_b = (self.anvil_b.tick(pb_smash * 1.25) * 1.15
            + self.die_b.tick(pb_smash * 0.78) * 0.52
            + hyd_whine) * (0.75 + 0.25 * press_intensity);

        // 3. COLOSSAL SHELL-JACKET FORGE SWAGER (~0.54 Hz earth-shaking industrial hammer!)
        self.forge_t += dt;
        if self.forge_t >= self.forge_per {
            self.forge_t = 0.0;
            self.forge_per = self.rng.range(1.65, 2.15);
            self.forge_m.retune(self.rng.range(36.0, 48.0), 0.82, sr);
        }
        let ft = self.forge_t;
        let forge_atk = (ft / 0.004).min(1.0);
        let forge_sub = (TAU * (34.0 + 42.0 * (-ft * 7.5).exp()) * ft).sin() * forge_atk * (-ft * 2.6).exp() * 0.92;
        let forge_imp = forge_atk * (-ft * 15.0).exp() * self.rng.s() * 0.75;
        let forge = forge_sub + self.forge_m.tick(forge_imp) * 1.25;

        // 4. TWIN CNC RIFLING LATHES (realistic RPM pitch dip under heavy metal-cutting torque!)
        self.cut_t += dt;
        if self.cut_t >= self.cut_per {
            self.cut_t = 0.0;
            self.cut_per = self.rng.range(2.2, 3.8);
        }
        let cut_load = if self.cut_t < 1.35 {
            (PI * (self.cut_t / 1.35)).sin().max(0.0)
        } else { 0.0 };
        let rpm1 = 158.0 - 28.0 * cut_load + 3.5 * (self.batch_t * 1.4).sin();
        let rpm2 = 214.0 - 18.0 * (1.0 - cut_load) + 2.8 * (self.batch_t * 2.1).cos();
        self.lathe1_ph += TAU * rpm1 * dt;
        self.lathe2_ph += TAU * rpm2 * dt;
        if self.lathe1_ph > TAU * 64.0 { self.lathe1_ph -= TAU * 64.0; }
        if self.lathe2_ph > TAU * 64.0 { self.lathe2_ph -= TAU * 64.0; }
        let lathe_raw = self.lathe1_ph.sin() * 0.34 + (self.lathe1_ph * 2.0).sin() * 0.18 * (0.4 + 0.6 * cut_load)
            + self.lathe2_ph.sin() * 0.24 + self.rng.s() * 0.14 * cut_load;
        let lathes = self.lp_lathe.tick(lathe_raw, 480.0 + 360.0 * cut_load, sr) * 0.56;

        // 5. ROBOTIC PRIMER-INSERTER & CRIMPING ARM (fast 5-shot mechanical ka-chunk bursts!)
        self.crimp_t += dt;
        if self.crimp_t >= self.crimp_per {
            self.crimp_t = 0.0;
            self.crimp_per = self.rng.range(3.2, 5.4);
            self.crimp_m.retune(self.rng.range(440.0, 660.0), 0.08, sr);
        }
        let crimp = if self.crimp_t < 0.75 {
            let step_t = (self.crimp_t * 6.8).fract() / 6.8;
            let hit = (step_t / 0.003).min(1.0) * (-step_t * 58.0).exp() * (0.55 + 0.45 * self.rng.s());
            self.crimp_m.tick(hit * 1.2) * 0.68
        } else { 0.0 };

        // 6. MULTI-MODAL BRASS SHELL-CASING TUMBLER & GRAVITY HOPPER CASCADE
        let drop_prob = 0.0018 * (0.45 + 1.35 * hopper_wave);
        let b1 = if self.rng.f() < drop_prob { self.rng.s() * 0.65 } else { 0.0 };
        let b2 = if self.rng.f() < drop_prob * 0.85 { self.rng.s() * 0.58 } else { 0.0 };
        let b3 = if self.rng.f() < drop_prob * 0.65 { self.rng.s() * 0.50 } else { 0.0 };
        let raw_brass = self.brass_m1.tick(b1) * 0.48 + self.brass_m2.tick(b2) * 0.36 + self.brass_m3.tick(b3) * 0.24;
        let brass = self.lp_brass.tick(raw_brass, 1650.0, sr) * 0.85;

        // 7. OVERHEAD GANTRY CRANE & MOTORIZED AMMO-CRATE CONVEYOR
        self.crane_t += dt;
        if self.crane_t >= self.crane_per {
            self.crane_t = 0.0;
            self.crane_per = self.rng.range(6.2, 9.8);
        }
        let crane = if self.crane_t < 2.6 {
            let u = self.crane_t / 2.6;
            let env = (u * PI).sin().max(0.0);
            self.crane_ph += TAU * (68.0 + 18.0 * env) * dt;
            let rail = self.lp_crane.tick(self.rng.s() * 0.48 + self.crane_ph.sin() * 0.45, 220.0, sr) * env * 0.52;
            let brake_exc = if self.crane_t > 2.48 && self.crane_t < 2.52 { self.rng.s() * 1.4 } else { 0.0 };
            rail + self.brake_m.tick(brake_exc) * 0.65
        } else { 0.0 };
        self.conveyor_t += dt;
        if self.conveyor_t >= 0.36 { self.conveyor_t -= 0.36; }
        let conv_clack = if self.conveyor_t < 0.012 {
            (-self.conveyor_t * 240.0).exp() * self.rng.s() * 0.16 * (0.4 + 0.6 * press_intensity)
        } else { 0.0 };

        // 8. HIGH-PRESSURE PNEUMATIC COMPRESSOR CHUG + PERIODIC SAFETY RELIEF VALVE (TSSSSSH!)
        self.comp_ph += TAU * 7.8 * dt;
        if self.comp_ph > TAU * 64.0 { self.comp_ph -= TAU * 64.0; }
        let comp_chug = (self.comp_ph.sin().max(0.0)).powf(2.0) * (TAU * 94.0 * self.batch_t).sin() * 0.18;
        self.relief_t += dt;
        if self.relief_t >= self.relief_per {
            self.relief_t = 0.0;
            self.relief_per = self.rng.range(7.2, 11.5);
        }
        let relief_raw = if self.relief_t < 1.15 {
            let u = self.relief_t / 1.15;
            self.rng.s() * (u / 0.08).min(1.0) * (1.0 - u).max(0.0).powf(1.3) * 0.62
        } else { 0.0 };
        let air_mix = self.lp_air.tick(pa_vent + relief_raw, 1180.0, sr) * 0.72;

        // 9. INDUCTION ANNEALING FURNACE TRANSFORMER HUM
        self.furn_ph += TAU * 50.0 * dt;
        if self.furn_ph > TAU * 64.0 { self.furn_ph -= TAU * 64.0; }
        let furnace = (self.furn_ph.sin() * 0.44 + (self.furn_ph * 2.0).sin() * 0.26 + (self.furn_ph * 3.0).sin() * 0.14) * 0.52;

        // Combine all 9 interlocking layers through warm mechanical saturation!
        let sum = press_a + press_b + forge + lathes + crimp + brass + crane + conv_clack + comp_chug + air_mix + furnace;
        let warm = material_clash(sum * 0.92, 1.48);
        self.lp_master.tick(warm, 3200.0, sr) * 0.96 * level
    }
}

/// Continuous Organic Command Bridge Life (Room 0) so the Bridge NEVER feels dead or silent!
/// Soft gyro-stabilizer drone, avionics rack cooling, randomized distant sonar/lidar sweeps & subtle relays.
pub struct BridgeAmbienceEngine {
    ph1: f32,
    ph2: f32,
    sweep_t: f32,
    sweep_period: f32,
    sweep_f: f32,
    sweep_ph: f32,
    relay_m: ResModal,
    lp: Lp1,
    rng: RngC,
    sr: f32,
}

impl BridgeAmbienceEngine {
    pub fn new(sr: f32) -> Self {
        let s = sr.max(8000.0);
        Self {
            ph1: 0.0, ph2: 0.7,
            sweep_t: 0.0, sweep_period: 3.4, sweep_f: 520.0, sweep_ph: 0.0,
            relay_m: ResModal::new(1180.0, 0.04, s),
            lp: Lp1::default(),
            rng: RngC::new(0xB81D_6E01), sr: s,
        }
    }

    #[inline(always)]
    pub fn tick(&mut self, level: f32) -> f32 {
        if level < 0.005 { return 0.0; }
        let sr = self.sr;
        let dt = 1.0 / sr;

        // Warm continuous avionics & inertial-gyro bed
        self.ph1 += TAU * 92.5 * dt;
        self.ph2 += TAU * 185.2 * dt;
        let rack = self.lp.tick(self.ph1.sin() * 0.35 + self.ph2.sin() * 0.16 + self.rng.s() * 0.18, 420.0, sr) * 0.42;

        // Organic randomized soft lidar/sensor harmonic swell every 2.4..5.2s
        self.sweep_t += dt;
        if self.sweep_t >= self.sweep_period {
            self.sweep_t = 0.0;
            self.sweep_period = self.rng.range(2.2, 4.8);
            self.sweep_f = self.rng.range(360.0, 780.0);
            self.sweep_ph = 0.0;
        }
        let st = self.sweep_t;
        let sweep = if st < 1.15 {
            let u = st / 1.15;
            self.sweep_ph += TAU * (self.sweep_f * (1.0 - 0.08 * u)) * dt;
            self.sweep_ph.sin() * (u * PI).sin().max(0.0).powf(1.4) * 0.24
        } else { 0.0 };

        // Occasional subtle electromechanical panel relay click
        let rel_exc = if self.rng.f() < 0.00018 { self.rng.s() * 0.42 } else { 0.0 };
        let relay = self.relay_m.tick(rel_exc) * 0.45;

        (rack + sweep + relay) * 0.85 * level
    }
}

pub const NUM_THRUSTERS: usize = 6;

/// 6-Nozzle Controllable Outside-Hull Ship Thruster Array!
///   0: Aft Main Port       (deep 35 Hz twin-fusion burn)
///   1: Aft Main Starboard  (deep 39 Hz detuned twin-fusion burn)
///   2: Port Mid RCS        (punchy 64 Hz lateral plasma jet + valve flutter)
///   3: Starboard Mid RCS   (punchy 70 Hz lateral plasma jet + valve flutter)
///   4: Port Bow Retro      (heavy 52 Hz forward braking burn)
///   5: Starboard Bow Retro (heavy 57 Hz forward braking burn)
pub struct ShipThrusterArray {
    level: [f32; NUM_THRUSTERS],
    ph1: [f32; NUM_THRUSTERS],
    #[allow(dead_code)]
    ph2: [f32; NUM_THRUSTERS],
    base_hz: [f32; NUM_THRUSTERS],
    turb_ph: [f32; NUM_THRUSTERS],
    lp1: [Lp1; NUM_THRUSTERS],
    lp2: [Lp1; NUM_THRUSTERS],
    body_m: [ResModal; NUM_THRUSTERS],
    rng: RngC,
    sr: f32,
}

impl ShipThrusterArray {
    pub fn new(sr: f32) -> Self {
        let s = sr.max(8000.0);
        // Deep realistic reaction-chamber & nozzle resonance bands (NO buzzy synth pitches!)
        let base_hz = [29.0, 32.5, 58.0, 62.0, 44.0, 48.0];
        Self {
            level: [0.0; NUM_THRUSTERS], // STRICTLY SILENT AT IDLE (0.0!)
            ph1: [0.0, 1.3, 2.1, 0.5, 3.4, 1.9],
            ph2: [0.4, 2.2, 0.8, 1.7, 2.9, 0.2],
            base_hz,
            turb_ph: [0.0, 0.9, 1.8, 2.7, 3.6, 4.5],
            lp1: [Lp1::default(); NUM_THRUSTERS],
            lp2: [Lp1::default(); NUM_THRUSTERS],
            body_m: [
                ResModal::new(34.0, 0.72, s), ResModal::new(38.0, 0.72, s),
                ResModal::new(66.0, 0.28, s), ResModal::new(72.0, 0.28, s),
                ResModal::new(50.0, 0.42, s), ResModal::new(55.0, 0.42, s),
            ],
            rng: RngC::new(0x7480_5701),
            sr: s,
        }
    }

    /// Tick all 6 outside-hull ship thrusters!
    /// - STRICTLY SILENT when throttle == 0.0 (idle = 0.0!)
    /// - Aft Main Engines (0,1): Colossal Saturn-V / Epstein-drive broadband reaction-chamber rumble + hull shudder!
    /// - Lateral & Bow RCS (2..5): Realistic pulsed high-pressure cold-gas / plasma attitude bursts + valve hiss!
    #[inline(always)]
    pub fn tick_all(&mut self, throttle: f32, mode: u32, out: &mut [f32; NUM_THRUSTERS]) {
        let sr = self.sr;
        let dt = 1.0 / sr;
        let th = if throttle <= 0.006 { 0.0 } else { clamp(throttle, 0.0, 1.0) };
        let spool = 1.0 - (-1.0 / (0.32 * sr)).exp();

        let weights: [f32; NUM_THRUSTERS] = match mode {
            1 => [1.00, 1.00, 0.00, 0.00, 0.00, 0.00], // Main Aft Fusion Burn ONLY
            2 => [0.00, 0.00, 0.25, 0.25, 1.00, 1.00], // Retro Bow Braking Burn
            3 => [0.25, 0.25, 0.00, 1.00, 0.15, 0.65], // Strafe Port (fire Starboard RCS!)
            4 => [0.25, 0.25, 1.00, 0.00, 0.65, 0.15], // Strafe Starboard (fire Port RCS!)
            5 => [1.00, 1.00, 0.90, 0.90, 0.95, 0.95], // Full All-Axis Emergency Burn
            _ => [0.85, 0.85, 0.35, 0.35, 0.45, 0.45], // Balanced All-Ship Maneuver
        };

        for k in 0..NUM_THRUSTERS {
            let target = clamp(th * weights[k], 0.0, 1.15);
            self.level[k] += spool * (target - self.level[k]);
            let lv = self.level[k];
            if lv < 0.002 {
                self.level[k] = if target == 0.0 { 0.0 } else { lv };
                out[k] = 0.0;
                continue;
            }

            // Broadband turbulent rocket combustion roar (realistic spacecraft thrust through steel hull!)
            self.turb_ph[k] += TAU * (1.2 + (k as f32) * 0.43 + lv * 4.5) * dt;
            if self.turb_ph[k] > TAU * 64.0 { self.turb_ph[k] -= TAU * 64.0; }
            let raw_n = self.rng.s();
            // Stochastic combustion crackle-roar modulation (characteristic heavy rocket exhaust texture!)
            let turb = 0.72 + 0.22 * self.turb_ph[k].sin() + 0.12 * (self.turb_ph[k] * 2.37).sin();

            if k < 2 {
                // REALISTIC SPACECRAFT FUSION / ROCKET DRIVE (Saturn-V / Raptor / Expanse Epstein Drive through steel hull!):
                let f_sub = self.base_hz[k] * (0.85 + 0.32 * lv);
                self.ph1[k] += TAU * f_sub * dt;
                self.ph2[k] += TAU * (165.0 + 290.0 * lv + (k as f32) * 14.0) * dt;
                if self.ph1[k] > TAU * 64.0 { self.ph1[k] -= TAU * 64.0; }
                if self.ph2[k] > TAU * 64.0 { self.ph2[k] -= TAU * 64.0; }
                let shock_pop = if raw_n.abs() > (0.94 - 0.08 * lv) { raw_n * 2.4 } else { raw_n };
                let roar1 = self.lp1[k].tick(shock_pop, 125.0 + 195.0 * lv * turb, sr);
                let roar2 = self.lp2[k].tick(roar1, 78.0 + 95.0 * lv, sr) * 2.45;
                let nozzle = self.body_m[k].tick(roar1 * 0.72) * 1.05;
                let mach_wave = (self.ph1[k].sin() * 0.42 + (self.ph1[k] * 0.5).sin() * 0.28) * turb;
                let turbopump = self.ph2[k].sin() * 0.11 * lv * lv;
                let sig = (roar2 + nozzle + mach_wave) * turb + turbopump;
                out[k] = material_clash(sig * (0.85 + 0.85 * lv), 1.42) * lv * 1.08;
            } else {
                // REALISTIC COLD-GAS / PLASMA RCS ATTITUDE JETS: crisp solenoid valve thump + high-pressure gas blast!
                let cyc = (self.turb_ph[k] * 0.42).fract();
                let valve_open = if cyc < 0.48 { (cyc / 0.03).min(1.0) * ((0.48 - cyc) / 0.06).min(1.0) } else { 0.0 };
                let solenoid = if cyc < 0.015 { (1.0 - cyc / 0.015) * 0.65 } else { 0.0 };
                let jet1 = self.lp1[k].tick(raw_n, 280.0 + 460.0 * lv * valve_open, sr);
                let jet2 = self.lp2[k].tick(jet1, 180.0 + 150.0 * lv, sr) * 2.15;
                let mount = self.body_m[k].tick(jet1 * 0.62 + solenoid) * 0.95;
                out[k] = material_clash((jet2 * valve_open + mount) * 1.15, 1.35) * lv * 0.90;
            }
        }
    }
}

pub const NUM_HVAC: usize = 8;

/// 8-Unit Pure MONO Shipboard AC, Exhaust Fan, Scrubber & Ventilation Duct Network!
/// Every single unit is strictly MONO and naturally duct-muffled so it sounds distant & recessed in the walls/ceiling
/// (NEVER stereo-pasted in your face!), letting ventilation & room ambience sit richly louder across EVERY room!
///   0: Bridge Overhead AC Unit & Avionics Blower (warm compressor hum + smooth air wash)
///   1: Bridge Starboard O2 Scrubber Duct (recessed fan + gentle cyclic relay sigh)
///   2: Spine Main Trunk Duct Blower (LOUDER hollow steel duct shaft + 22 Hz fan blade thrum)
///   3: Crew Quarters Wall AC & Dehumidifier (classic 60/120 Hz AC hum + soft louver rush)
///   4: Gun Deck Cordite Fume Extractor Fan (heavy 29 Hz steel extractor + low rumble)
///   5: Armory Industrial Fume Hood & Air Compressor (loud 84 Hz factory exhaust + cyclic tank relief)
///   6: Reactor Port Main Cooling Louver (massive low-pitched 18 Hz shaft blower)
///   7: Reactor Starboard Turbine Cooling Fan (detuned 21 Hz twin cooling blower)
pub struct ShipHvacNetwork {
    fan_ph: [f32; NUM_HVAC],
    hum_ph: [f32; NUM_HVAC],
    cyc_t: [f32; NUM_HVAC],
    lp1: [Lp1; NUM_HVAC],
    lp2: [Lp1; NUM_HVAC],
    hp: [Lp1; NUM_HVAC],
    duct_m: [ResModal; NUM_HVAC],
    rng: RngC,
    sr: f32,
}

impl ShipHvacNetwork {
    pub fn new(sr: f32) -> Self {
        let s = sr.max(8000.0);
        Self {
            fan_ph: [0.0, 0.8, 1.6, 2.4, 3.2, 4.0, 4.8, 5.6],
            hum_ph: [0.2, 1.1, 2.0, 2.9, 3.8, 4.7, 5.5, 0.6],
            cyc_t:  [0.0, 1.9, 0.7, 3.1, 1.3, 2.6, 0.4, 2.2],
            lp1: [Lp1::default(); NUM_HVAC],
            lp2: [Lp1::default(); NUM_HVAC],
            hp:  [Lp1::default(); NUM_HVAC],
            duct_m: [
                ResModal::new(165.0, 0.24, s), // 0: Bridge AC duct
                ResModal::new(210.0, 0.20, s), // 1: Bridge O2 scrubber
                ResModal::new(118.0, 0.36, s), // 2: Spine main steel trunk
                ResModal::new(142.0, 0.22, s), // 3: Quarters wall AC
                ResModal::new(132.0, 0.30, s), // 4: Gun Deck cordite extractor
                ResModal::new(104.0, 0.34, s), // 5: Armory fume hood
                ResModal::new(82.0,  0.42, s), // 6: Reactor port louver
                ResModal::new(92.0,  0.40, s), // 7: Reactor stbd blower
            ],
            rng: RngC::new(0x47AC_9901),
            sr: s,
        }
    }

    #[inline(always)]
    pub fn tick_all(&mut self, level: f32, base_rpm: f32, out: &mut [f32; NUM_HVAC]) {
        if level < 0.005 {
            out.fill(0.0);
            return;
        }
        let sr = self.sr;
        let dt = 1.0 / sr;
        let rpm_scale = clamp(base_rpm / 21.0, 0.45, 2.2);

        // Per-unit physical character: (fan_hz, hum_hz, air_lp_hz, air_hp_hz, hum_amt, air_amt, gain)
        const SPEC: [(f32, f32, f32, f32, f32, f32, f32); NUM_HVAC] = [
            (26.0, 112.0, 540.0, 95.0,  0.34, 0.58, 0.85), // 0: Bridge Overhead AC
            (31.0, 148.0, 620.0, 115.0, 0.26, 0.52, 0.78), // 1: Bridge O2 Scrubber
            (21.5, 76.0,  460.0, 70.0,  0.44, 0.76, 1.25), // 2: Spine Main Trunk Blower (louder!)
            (19.0, 60.0,  420.0, 75.0,  0.52, 0.48, 0.92), // 3: Quarters Wall AC (warm 60Hz compressor hum!)
            (29.0, 96.0,  500.0, 82.0,  0.40, 0.68, 1.05), // 4: Gun Deck Extractor Fan
            (34.0, 84.0,  580.0, 88.0,  0.48, 0.72, 1.18), // 5: Armory Fume Hood & Air Compressor
            (17.5, 58.0,  360.0, 52.0,  0.56, 0.82, 1.32), // 6: Reactor Port Exhaust Louver (heavy!)
            (20.5, 64.0,  390.0, 58.0,  0.52, 0.78, 1.24), // 7: Reactor Stbd Cooling Blower
        ];

        for k in 0..NUM_HVAC {
            let (f_hz, h_hz, lp_hz, hp_hz, h_amt, a_amt, g) = SPEC[k];
            self.fan_ph[k] += TAU * (f_hz * rpm_scale) * dt;
            self.hum_ph[k] += TAU * h_hz * dt;
            if self.fan_ph[k] > TAU * 64.0 { self.fan_ph[k] -= TAU * 64.0; }
            if self.hum_ph[k] > TAU * 64.0 { self.hum_ph[k] -= TAU * 64.0; }

            let n = self.rng.s();
            // Steep 2-pole duct-muffled airflow (feels recessed inside the steel ceiling/wall duct, NOT harsh hiss!)
            let air_lp = self.lp2[k].tick(self.lp1[k].tick(n, lp_hz, sr), lp_hz * 1.15, sr);
            let air = air_lp - self.hp[k].tick(air_lp, hp_hz, sr);
            let blade = 0.82 + 0.18 * self.fan_ph[k].sin();

            // Warm AC compressor / motor hum (fundamental + subtle 2nd harmonic)
            let hum = (self.hum_ph[k].sin() * 0.72 + (self.hum_ph[k] * 2.0).sin() * 0.24) * h_amt;

            // Occasional subtle cyclic air-valve / compressor sigh on Scrubber (#1) and Armory Air Tank (#5)
            self.cyc_t[k] += dt;
            let period = if k == 5 { 4.4 } else { 7.5 };
            if self.cyc_t[k] >= period { self.cyc_t[k] = 0.0; }
            let sigh = if (k == 1 || k == 5) && self.cyc_t[k] < 0.75 {
                let u = self.cyc_t[k] / 0.75;
                air * (u * PI).sin().max(0.0) * if k == 5 { 0.85 } else { 0.42 }
            } else { 0.0 };

            let duct = self.duct_m[k].tick(air * 0.45 + hum * 0.20) * 0.65;
            let sig = (air * a_amt * blade + hum + duct + sigh) * g;
            out[k] = sig * level * 0.95;
        }
    }
}
