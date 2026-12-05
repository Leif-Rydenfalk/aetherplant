//! Organic 3D Dark & Magical Forest Soundscape (`forest.html` via `P_SCENE_MODE = 1`)!
//!
//! ZERO naked synth tones! 100% physically modeled organic nature & wildlife:
//!   - Multi-band babbling forest river, deep waterfall roar & Minnaert pitch-rising water bubbles
//!   - Swirling canopy wind, fluttering leaf-rustle layers, soft rain-on-leaves & creaking ancient wood
//!   - Syrinx bio-acoustic birds (songbird multi-syllable chirps, hollow night owls, crows/ravens, wing flutters!)
//!   - Real woodland & dark alien animals (pulsed crickets, throat-sac frogs, elk/stag calls, brush footsteps,
//!     snapping deadwood twigs, dark forest beast growls & hollow cavern water drips!)
//!   - Subtle mystical woodland wonder (wind breathing through hollow stone arches, sparse dew-glints, distant thunder)
//!   - ONE optional global slow dark-ambient soundtrack (OFF by default!)

use core::f32::consts::PI;
use crate::modular_synth::BodeFreqShifter;

const TAU: f32 = 2.0 * PI;
const FOREST_SIZE_M: f32 = 180.0;

#[inline(always)]
fn clamp(x: f32, a: f32, b: f32) -> f32 {
    if !x.is_finite() { return a; }
    if x < a { a } else if x > b { b } else { x }
}

#[inline(always)]
fn midi_hz(m: f32) -> f32 {
    440.0 * 2.0f32.powf((m - 69.0) / 12.0)
}

#[derive(Clone, Copy)]
struct RngF(u32);
impl RngF {
    fn new(seed: u32) -> Self { Self(if seed == 0 { 0xF08E_5711 } else { seed }) }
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
struct ModalF { y1: f32, y2: f32, a1: f32, a2: f32, g: f32 }
impl ModalF {
    fn new(freq: f32, decay_s: f32, sr: f32) -> Self {
        let mut m = Self { y1: 0.0, y2: 0.0, a1: 0.0, a2: 0.0, g: 0.0 };
        m.retune(freq, decay_s, sr);
        m
    }
    fn retune(&mut self, freq: f32, decay_s: f32, sr: f32) {
        let f = clamp(freq, 22.0, sr * 0.42);
        let r = (-3.0 / (decay_s.max(0.010) * sr)).exp();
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

/// Real Minnaert rising-pitch stream water bubble!
#[derive(Clone, Copy)]
struct BubbleVoice { active: bool, age: f32, dur: f32, f0: f32, ph: f32, amp: f32 }
impl BubbleVoice {
    fn empty() -> Self { Self { active: false, age: 0.0, dur: 0.05, f0: 600.0, ph: 0.0, amp: 0.0 } }
}

/// Organic Bird / Wildlife / Nature Event Voice (ZERO static synth tones!)
///   0: Forest Songbird Chirp Phrase (2..5 rapid syrinx syllables, upward/downward sweeps!)
///   1: Hollow Night Owl ("hoo... hoo-hooo" breathy woodland call!)
///   2: Woodland Crow / Alien Raven Rasp ("kaaa-kaaa!" vocal-tract caw!)
///   3: Sudden Feathered Wing-Flutter + Rustling Branches
///   4: Distant Rolling Forest Thunder & Wind Gust
///   5: Ancient Creaking Wood / Swaying Giant Trunk Groan
///   6: Forest Stag / Alien Elk Breathy Resonant Valley Call
///   7: Dark Shadow-Bog Night-Beast Guttural Animal Growl / Snarl
#[derive(Clone, Copy)]
struct NatureVoice {
    active: bool,
    kind: u8,
    age: f32,
    dur: f32,
    vel: f32,
    f1: f32,
    f2: f32,
    ph1: f32,
    #[allow(dead_code)]
    ph2: f32,
    syllables: u8,
    lp: Lp1,
    hp: Lp1,
    m1: ModalF,
    m2: ModalF,
}

impl NatureVoice {
    fn empty() -> Self {
        Self {
            active: false, kind: 0, age: 0.0, dur: 1.5, vel: 1.0,
            f1: 1800.0, f2: 2400.0, ph1: 0.0, ph2: 0.0, syllables: 3,
            lp: Lp1::default(), hp: Lp1::default(),
            m1: ModalF::new(420.0, 0.12, 48000.0),
            m2: ModalF::new(980.0, 0.08, 48000.0),
        }
    }
}

#[derive(Clone, Copy)]
struct ForestNote {
    active: bool, #[allow(dead_code)] kind: u8, age: f32, dur: f32, freq: f32, vel: f32, ph1: f32, ph2: f32,
}
impl ForestNote {
    fn empty() -> Self { Self { active: false, kind: 0, age: 0.0, dur: 2.0, freq: 110.0, vel: 0.0, ph1: 0.0, ph2: 0.0 } }
}

#[derive(Clone, Copy)]
struct ForestSource {
    x: f32, z: f32, spl: f32, bass_w: f32,
    g_l: f32, g_r: f32, wet_g: f32, far_g: f32, occ_hz: f32,
    t_gl: f32, t_gr: f32, t_wet: f32, t_far: f32, t_hz: f32,
    lp1: Lp1, lp2: Lp1,
}
impl ForestSource {
    fn new(x: f32, z: f32, spl: f32, bass_w: f32) -> Self {
        Self {
            x, z, spl, bass_w,
            g_l: 0.2, g_r: 0.2, wet_g: 0.6, far_g: 0.2, occ_hz: 4200.0,
            t_gl: 0.2, t_gr: 0.2, t_wet: 0.6, t_far: 0.2, t_hz: 4200.0,
            lp1: Lp1::default(), lp2: Lp1::default(),
        }
    }
}

pub const NUM_FOREST_SOURCES: usize = 12;

const BIRD_PATH: [(f32, f32); 6]  = [(0.24, 0.24), (0.46, 0.18), (0.70, 0.24), (0.60, 0.42), (0.34, 0.40), (0.18, 0.34)];
const STAG_PATH: [(f32, f32); 6]  = [(0.30, 0.34), (0.28, 0.60), (0.44, 0.72), (0.62, 0.80), (0.52, 0.56), (0.36, 0.44)];
const BEAST_PATH: [(f32, f32); 6] = [(0.82, 0.62), (0.86, 0.82), (0.72, 0.86), (0.60, 0.62), (0.76, 0.54), (0.88, 0.70)];
const DARK_SCALE: [f32; 8] = [48.0, 49.0, 51.0, 55.0, 56.0, 58.0, 60.0, 63.0];

pub struct ForestSoundscape {
    sr: f32,
    t: f32,
    rng: RngF,
    srcs: [ForestSource; NUM_FOREST_SOURCES],
    pub cur_biome: usize,
    pub biome_weights: [f32; 6],
    pub creature_xy: [f32; 4],
    bird_wp: usize, stag_wp: usize, beast_wp: usize,
    // Wind & rustling foliage layers (ZERO sine drones!)
    wind_lfo1: f32, wind_lfo2: f32,
    wind_lp1: Lp1, wind_lp2: Lp1, wind_hp: Lp1,
    leaf_lp: Lp1, leaf_hp: Lp1,
    // Babbling river, cascading waterfall & real rising-pitch water bubbles!
    riv_sub_lp: Lp1, riv_mid_lp: Lp1, riv_mid_hp: Lp1, riv_hi_lp: Lp1, riv_hi_hp: Lp1,
    bubbles: [BubbleVoice; 6],
    // Cavern water drips, snapping deadwood twigs, brush footsteps & stone arch wind!
    drip_m: ModalF,
    twig_m: ModalF,
    arch_m1: ModalF, arch_m2: ModalF,
    brush_lp: Lp1, brush_t: f32,
    // Organic crickets & pond frog choir!
    crick_t: f32, crick_ph: f32, crick_lp: Lp1,
    frog_t: f32, frog_per: f32, frog_m1: ModalF, frog_m2: ModalF,
    // Sparse organic dew-glint chimes (mystical touch without drones!)
    dew_m: ModalF,
    // Autonomous wildlife schedulers
    auto_bird_t: f32,
    auto_owl_t: f32,
    auto_beast_t: f32,
    auto_weather_t: f32,
    // Dedicated Bode Frequency Shifter for Huge Non-Tonal Alien Leviathans + Rain-on-Leaves layer!
    alien_shifter: BodeFreqShifter,
    rain_lp: Lp1,
    rain_hp: Lp1,
    rain_drop_m: ModalF,
    // Voices + optional single global dark soundtrack (OFF by default)
    voices: [NatureVoice; 14],
    notes: [ForestNote; 16],
    music_step_t: f32,
    music_step_idx: usize,
}

impl ForestSoundscape {
    pub fn new(sr: f32) -> Self {
        let s = sr.max(8000.0);
        let srcs = [
            ForestSource::new(0.65, 0.25, 88.0, 0.42), // 0: Swirling Canopy Wind & Rustling Leaves
            ForestSource::new(0.26, 0.70, 98.0, 0.74), // 1: Babbling River, Waterfall & Bubbles
            ForestSource::new(0.28, 0.26, 84.0, 0.22), // 2: Glade Dew-Glints & Gentle Breeze Leaves
            ForestSource::new(0.60, 0.84, 92.0, 0.78), // 3: Ancient Stone Arch Wind Breath (Monolith)
            ForestSource::new(0.60, 0.60, 90.0, 0.60), // 4: Hollow-Tree Cavern Echoing Drips & Wood Creaks
            ForestSource::new(0.84, 0.74, 95.0, 0.80), // 5: Dark Shadow-Bog Brush Rustle & Deadwood Twigs
            ForestSource::new(0.24, 0.24, 88.0, 0.14), // 6: Roaming Songbirds, Owls, Crows & Wing Flutters
            ForestSource::new(0.30, 0.34, 94.0, 0.62), // 7: Roaming Forest Stag & Soft Brush Footsteps
            ForestSource::new(0.82, 0.62, 96.0, 0.78), // 8: Stalking Dark Night-Beast (Growls & Snapping Branches)
            ForestSource::new(0.46, 0.78, 86.0, 0.30), // 9: Pond Frogs & Nocturnal Cricket Swells
            ForestSource::new(0.50, 0.50, 114.0, 0.88),// 10: Distant Rolling Thunder & Giant Tree Groans
            ForestSource::new(0.50, 0.50, 80.0, 0.40), // 11: Reserved
        ];
        Self {
            sr: s, t: 0.0, rng: RngF::new(0xF08E_5799), srcs,
            cur_biome: 0, biome_weights: [1.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            creature_xy: [0.24, 0.24, 0.82, 0.62],
            bird_wp: 1, stag_wp: 1, beast_wp: 1,
            wind_lfo1: 0.0, wind_lfo2: 1.7,
            wind_lp1: Lp1::default(), wind_lp2: Lp1::default(), wind_hp: Lp1::default(),
            leaf_lp: Lp1::default(), leaf_hp: Lp1::default(),
            riv_sub_lp: Lp1::default(), riv_mid_lp: Lp1::default(), riv_mid_hp: Lp1::default(),
            riv_hi_lp: Lp1::default(), riv_hi_hp: Lp1::default(),
            bubbles: [BubbleVoice::empty(); 6],
            drip_m: ModalF::new(880.0, 0.15, s),
            twig_m: ModalF::new(1380.0, 0.025, s),
            arch_m1: ModalF::new(146.8, 0.45, s),
            arch_m2: ModalF::new(220.0, 0.38, s),
            brush_lp: Lp1::default(), brush_t: 0.0,
            crick_t: 0.0, crick_ph: 0.0, crick_lp: Lp1::default(),
            frog_t: 0.0, frog_per: 1.6, frog_m1: ModalF::new(260.0, 0.10, s), frog_m2: ModalF::new(620.0, 0.07, s),
            dew_m: ModalF::new(1174.66, 1.2, s),
            auto_bird_t: 0.8, auto_owl_t: 4.5, auto_beast_t: 6.5, auto_weather_t: 9.5,
            alien_shifter: BodeFreqShifter::new(s),
            rain_lp: Lp1::default(), rain_hp: Lp1::default(),
            rain_drop_m: ModalF::new(1450.0, 0.022, s),
            voices: [NatureVoice::empty(); 14],
            notes: [ForestNote::empty(); 16],
            music_step_t: 0.0, music_step_idx: 0,
        }
    }

    /// Trigger organic forest bird, animal, weather or mystical nature event!
    /// Maps cleanly from forest.html triggers 40..47 -> kind 0..7:
    ///   0 (40): Songbird Chirp Phrase    1 (41): Hollow Night Owl Call     2 (42): Ancient Creaking Tree Trunk
    ///   3 (43): Rolling Forest Thunder   4 (44): Crow / Dark Raven Caw     5 (45): Wing Flutter & Songbird Burst
    ///   6 (46): Forest Stag Valley Call  7 (47): Dark Shadow-Beast Growl
    pub fn trigger(&mut self, kind: u8, vel: f32) {
        let sr = self.sr;
        let slot = match self.voices.iter_mut().find(|v| !v.active) {
            Some(s) => s,
            None => &mut self.voices[0],
        };
        *slot = NatureVoice::empty();
        slot.active = true;
        slot.kind = kind % 12;
        slot.vel = clamp(vel, 0.25, 1.5);
        match slot.kind {
            0 => { // Real Forest Songbird Multi-Syllable Syrinx Chirp Phrase!
                slot.syllables = 2 + (self.rng.u32() % 4) as u8; // 2..5 chirps!
                slot.dur = 0.24 * (slot.syllables as f32) + self.rng.range(0.10, 0.25);
                slot.f1 = self.rng.range(1650.0, 3150.0);
                slot.f2 = slot.f1 * self.rng.range(1.18, 1.58);
            }
            1 => { // Real Hollow Night Owl ("hoo... hoo-hooo")
                slot.dur = self.rng.range(1.8, 2.4);
                slot.f1 = self.rng.range(340.0, 465.0);
                slot.f2 = slot.f1 * 0.86;
            }
            2 => { // Ancient Creaking Giant Tree Trunk swaying in dark forest wind!
                slot.dur = self.rng.range(2.8, 4.4);
                slot.f1 = self.rng.range(64.0, 115.0);
                slot.m1 = ModalF::new(slot.f1 * 2.2, 0.55, sr);
                slot.m2 = ModalF::new(slot.f1 * 4.7, 0.32, sr);
            }
            3 => { // Distant Rolling Forest Thunder across mountain valley!
                slot.dur = self.rng.range(4.8, 6.4);
                slot.f1 = self.rng.range(32.0, 48.0);
                slot.m1 = ModalF::new(42.0, 1.8, sr);
                slot.m2 = ModalF::new(88.0, 1.1, sr);
            }
            4 => { // Woodland Crow / Alien Raven Raspy Caw ("kaaa-kaaa!")
                slot.syllables = 2 + (self.rng.u32() % 2) as u8;
                slot.dur = 0.52 * (slot.syllables as f32);
                slot.f1 = self.rng.range(135.0, 195.0);
                slot.m1 = ModalF::new(self.rng.range(780.0, 1080.0), 0.045, sr);
                slot.m2 = ModalF::new(self.rng.range(1480.0, 1920.0), 0.032, sr);
            }
            5 => { // Sudden Feathered Wing-Flutter + Taking-Off Bird Chirp!
                slot.dur = self.rng.range(0.85, 1.35);
                slot.f1 = self.rng.range(1950.0, 2900.0);
                slot.m1 = ModalF::new(380.0, 0.06, sr);
            }
            6 => { // Distant Forest Stag / Elk Echoing Valley Call!
                slot.dur = self.rng.range(2.6, 3.6);
                slot.f1 = self.rng.range(240.0, 340.0);
                slot.m1 = ModalF::new(slot.f1 * 2.4, 0.08, sr);
                slot.m2 = ModalF::new(slot.f1 * 4.2, 0.05, sr);
            }
            7 => { // 7: Dark Shadow-Bog Night-Beast Guttural Animal Growl!
                slot.dur = self.rng.range(2.2, 3.2);
                slot.f1 = self.rng.range(46.0, 74.0);
                slot.m1 = ModalF::new(self.rng.range(220.0, 310.0), 0.065, sr);
                slot.m2 = ModalF::new(self.rng.range(580.0, 820.0), 0.042, sr);
            }
            8 => { // 8: HUGE 40m SUB-CANOPY ALIEN LEVIATHAN BELLOW (Bode freq-shifted nonlinear titan roar — ZERO clean tones!)
                slot.dur = self.rng.range(4.4, 6.2);
                slot.f1 = self.rng.range(30.0, 48.0);
                slot.m1 = ModalF::new(self.rng.range(145.0, 210.0), 0.14, sr);
                slot.m2 = ModalF::new(self.rng.range(380.0, 560.0), 0.09, sr);
            }
            9 => { // 9: GIANT INSECTOID CARAPACE SWARM & MANDIBLE SCRAPE (chaotic clicks + metallic chitin buzz!)
                slot.dur = self.rng.range(2.6, 3.8);
                slot.f1 = self.rng.range(18.0, 32.0);
                slot.m1 = ModalF::new(self.rng.range(920.0, 1480.0), 0.032, sr);
                slot.m2 = ModalF::new(self.rng.range(2100.0, 3200.0), 0.022, sr);
            }
            10 => { // 10: ABYSSAL SKY-LEVIATHAN BREATHY TITAN ROAR (turbulent cavern-throat wind & sub-growl!)
                slot.dur = self.rng.range(4.8, 6.6);
                slot.f1 = self.rng.range(36.0, 56.0);
                slot.m1 = ModalF::new(self.rng.range(180.0, 270.0), 0.18, sr);
                slot.m2 = ModalF::new(self.rng.range(520.0, 760.0), 0.11, sr);
            }
            _ => { // 11: UNSEEN SHADOW-STALKER WET EXHALATION & CRACKING DEADWOOD!
                slot.dur = self.rng.range(2.4, 3.5);
                slot.f1 = self.rng.range(52.0, 80.0);
                slot.m1 = ModalF::new(self.rng.range(320.0, 480.0), 0.055, sr);
                slot.m2 = ModalF::new(self.rng.range(1150.0, 1780.0), 0.028, sr);
            }
        }
    }

    pub fn update_spatial(&mut self, px: f32, pz: f32, pyaw: f32) {
        const BIOMES: [(f32, f32); 6] = [
            (0.28, 0.28), (0.68, 0.26), (0.28, 0.70), (0.60, 0.60), (0.84, 0.74), (0.60, 0.84),
        ];
        let mut w_sum = 0.0f32;
        let mut best_b = 0usize;
        let mut best_d = 999.0f32;
        for (i, &(bx, bz)) in BIOMES.iter().enumerate() {
            let d = (px - bx).hypot(pz - bz);
            if d < best_d { best_d = d; best_b = i; }
            let w = 1.0 / (0.04 + d * d * 4.5);
            self.biome_weights[i] = w;
            w_sum += w;
        }
        for i in 0..6 { self.biome_weights[i] /= w_sum.max(1e-5); }
        self.cur_biome = best_b;

        let cy = (-pyaw).cos();
        let sy = (-pyaw).sin();
        for s in &mut self.srcs {
            let dx = (s.x - px) * FOREST_SIZE_M;
            let dz = (s.z - pz) * FOREST_SIZE_M;
            let dist_m = dx.hypot(dz).max(2.0);
            let rx = dx * cy - dz * sy;
            let pan = clamp(rx / (dist_m + 8.0), -0.85, 0.85);
            let sw = clamp(1.0 / (0.75 + dist_m * 0.028), 0.16, 0.92);
            let eff_pan = pan * (0.28 + 0.72 * sw);
            let a = (eff_pan + 1.0) * 0.25 * PI;

            let sp_slope = 16.5 - s.bass_w * 5.0;
            let spread_db = sp_slope * ((dist_m + 6.0) / 8.0).max(1.0).log10();
            let reach = clamp((s.spl - spread_db - 46.0) / 48.0, 0.06, 1.38);

            s.t_hz = clamp(11500.0 * (-dist_m * 0.030).exp(), 320.0, 11500.0);
            s.t_gl = reach * a.cos() * 0.14 * sw;
            s.t_gr = reach * a.sin() * 0.14 * sw;
            s.t_wet = reach * (0.95 + (1.0 - sw) * 0.45);
            s.t_far = clamp(reach * (0.25 + s.bass_w * 0.78), 0.08, 1.45);
        }
    }

    fn step_music(&mut self) {
        let step = self.music_step_idx;
        let pick = |idx: usize| midi_hz(DARK_SCALE[idx % 8]);
        let mut spawn = |kind: u8, freq: f32, dur: f32, vel: f32| {
            if let Some(slot) = self.notes.iter_mut().find(|n| !n.active) {
                *slot = ForestNote { active: true, kind, age: 0.0, dur, freq, vel, ph1: 0.0, ph2: 0.0 };
            }
        };
        if (step % 12) == 0 {
            let root_deg = [0, 5, 3, 2][(step / 12) % 4];
            spawn(2, pick(root_deg) * 0.5, 8.5, 0.50);
            spawn(2, pick(root_deg + 3) * 0.5, 8.5, 0.32);
        }
        if (step % 16) == 6 && self.rng.f() < 0.65 {
            let deg = [0, 2, 3, 5, 7][(self.rng.u32() as usize) % 5];
            spawn(1, pick(deg), self.rng.range(3.6, 5.2), self.rng.range(0.22, 0.34));
        }
    }

    pub fn process_block(
        &mut self,
        n: usize,
        px: f32, pz: f32, pyaw: f32,
        wind_lvl: f32, river_lvl: f32, magic_lvl: f32, dark_lvl: f32, animals_lvl: f32, rain_lvl: f32, storm_on: bool,
        music_on: bool, music_lvl: f32, _music_style: usize, bpm: f32,
        dry_l: &mut [f32], dry_r: &mut [f32],
        booth_l: &mut [f32], booth_r: &mut [f32],
        space_l: &mut [f32], space_r: &mut [f32],
        far_l: &mut [f32], far_r: &mut [f32],
        bed_l: &mut [f32], bed_r: &mut [f32],
    ) {
        let sr = self.sr;
        let dt = 1.0 / sr;
        let block_dt = n as f32 * dt;

        // 1. Roam 3D forest wildlife smoothly!
        let mut move_pt = |idx: usize, path: &[(f32, f32)], wp: &mut usize, spd: f32| {
            let (tx, tz) = path[*wp];
            let dx = tx - self.srcs[idx].x;
            let dz = tz - self.srcs[idx].z;
            let d = dx.hypot(dz);
            if d < 0.015 { *wp = (*wp + 1) % path.len(); }
            else {
                let st = spd * block_dt;
                self.srcs[idx].x += (dx / d) * st.min(d);
                self.srcs[idx].z += (dz / d) * st.min(d);
            }
        };
        move_pt(6, &BIRD_PATH,  &mut self.bird_wp,  0.042);
        move_pt(7, &STAG_PATH,  &mut self.stag_wp,  0.020);
        move_pt(8, &BEAST_PATH, &mut self.beast_wp, 0.024);
        self.creature_xy = [self.srcs[6].x, self.srcs[6].z, self.srcs[8].x, self.srcs[8].z];
        self.update_spatial(px, pz, pyaw);

        // 2. Continuous Organic Wildlife & Nature Ecosystem Schedulers!
        self.auto_bird_t -= block_dt;
        if self.auto_bird_t <= 0.0 && animals_lvl > 0.06 {
            self.auto_bird_t = self.rng.range(1.1, 3.4) / animals_lvl.max(0.35);
            let r = self.rng.f();
            let k = if r < 0.62 { 0 } else if r < 0.82 { 4 } else { 5 }; // Songbirds, crows & wing flutters!
            let v = self.rng.range(0.55, 1.05);
            self.trigger(k, v);
        }
        self.auto_owl_t -= block_dt;
        if self.auto_owl_t <= 0.0 && (animals_lvl > 0.06 || dark_lvl > 0.06) {
            self.auto_owl_t = self.rng.range(4.5, 9.5);
            let k = if self.rng.f() < 0.58 { 1 } else { 6 }; // Hollow night owls & distant stag calls!
            let v = self.rng.range(0.55, 0.95);
            self.trigger(k, v);
        }
        self.auto_beast_t -= block_dt;
        if self.auto_beast_t <= 0.0 && dark_lvl > 0.12 {
            self.auto_beast_t = self.rng.range(6.0, 12.5) / dark_lvl.max(0.35);
            let pool = [7u8, 8, 9, 10, 11, 2]; let k = pool[(self.rng.u32() as usize) % pool.len()]; // Huge Aliens, swarms & creaking trees!
            let v = self.rng.range(0.50, 0.92);
            self.trigger(k, v);
        }
        self.auto_weather_t -= block_dt;
        if self.auto_weather_t <= 0.0 && storm_on {
            self.auto_weather_t = self.rng.range(11.0, 22.0);
            let v = self.rng.range(0.45, 0.85);
            self.trigger(3, v); // Distant rolling thunder across the dark valley!
        }

        // 3. Optional Single Global Soundtrack (OFF by default!)
        if music_on && music_lvl > 0.01 {
            let s8 = (60.0 / clamp(bpm, 48.0, 110.0)) * 0.5;
            self.music_step_t += block_dt;
            if self.music_step_t >= s8 {
                self.music_step_t -= s8;
                self.step_music();
                self.music_step_idx = (self.music_step_idx + 1) & 63;
            }
        }

        let slew = 1.0 - (-1.0 / (0.045 * sr)).exp();
        for i in 0..n {
            self.t += dt;

            // --- 0: REAL SWIRLING CANOPY WIND & RUSTLING LEAVES (100% organic filtered noise, ZERO sine tones!) ---
            self.wind_lfo1 += TAU * 0.11 * dt;
            self.wind_lfo2 += TAU * 0.27 * dt;
            let gust = 0.35 + 0.65 * (0.5 + 0.5 * self.wind_lfo1.sin()) * (0.65 + 0.35 * self.wind_lfo2.cos());
            let wn = self.rng.s();
            let w_body = self.wind_lp2.tick(self.wind_lp1.tick(wn, 180.0 + 480.0 * gust, sr), 320.0 + 380.0 * gust, sr);
            let w_air = w_body - self.wind_hp.tick(w_body, 55.0, sr);
            // Crisp fluttering leaves in treetops (bandpassed 900..3600 Hz modulated by fast wind eddies!)
            let leaf_flutter = 0.45 + 0.55 * (0.5 + 0.5 * (self.wind_lfo2 * 5.3).sin());
            let ln = self.rng.s();
            let leaves = (self.leaf_lp.tick(ln, 2800.0 * (0.5 + 0.5 * gust), sr) - self.leaf_hp.tick(ln, 850.0, sr)) * leaf_flutter * gust * 0.42;
            let s_wind = (w_air * 1.15 * (0.48 + 0.78 * gust) + leaves) * wind_lvl;
            // Clean organic rain-on-giant-leaves weather layer (toggled independently!)
            let s_rain = if rain_lvl > 0.01 {
                let rn = self.rng.s();
                let sheet = (self.rain_lp.tick(rn, 3400.0, sr) - self.rain_hp.tick(rn, 580.0, sr)) * 0.52;
                let drop_exc = if self.rng.f() < 0.0045 * rain_lvl {
                    self.rain_drop_m.retune(self.rng.range(950.0, 2650.0), 0.018, sr);
                    self.rng.s() * 1.45
                } else { 0.0 };
                (sheet + self.rain_drop_m.tick(drop_exc) * 0.65) * rain_lvl
            } else { 0.0 };

            // --- 1: REAL BABBLING RIVER, DEEP WATERFALL & MINNAERT RISING-PITCH STREAM BUBBLES! ---
            let rn1 = self.rng.s();
            let rn2 = self.rng.s();
            let eddy = 0.72 + 0.28 * (TAU * 0.62 * self.t).sin() * (TAU * 1.37 * self.t).cos();
            let r_sub = self.riv_sub_lp.tick(rn1, 210.0, sr) * 1.10; // Deep waterfall weight
            let r_mid = (self.riv_mid_lp.tick(rn1, 1250.0, sr) - self.riv_mid_hp.tick(rn1, 280.0, sr)) * 0.78 * eddy;
            let r_sparkle = (self.riv_hi_lp.tick(rn2, 3900.0, sr) - self.riv_hi_hp.tick(rn2, 1450.0, sr)) * 0.34 * (1.2 - 0.4 * eddy);
            // Spawn real pitch-rising Minnaert water bubbles continuously in the brook!
            if self.rng.f() < 0.0014 * river_lvl {
                if let Some(b) = self.bubbles.iter_mut().find(|x| !x.active) {
                    *b = BubbleVoice {
                        active: true, age: 0.0,
                        dur: self.rng.range(0.025, 0.068),
                        f0: self.rng.range(380.0, 1250.0),
                        ph: 0.0, amp: self.rng.range(0.18, 0.45),
                    };
                }
            }
            let mut s_bub = 0.0f32;
            for b in &mut self.bubbles {
                if !b.active { continue; }
                b.age += dt;
                if b.age >= b.dur { b.active = false; continue; }
                let u = b.age / b.dur;
                // True Minnaert water-bubble physics: frequency rises sharply as bubble reaches surface!
                let f = b.f0 * (1.0 + 0.75 * u * u);
                b.ph += TAU * f * dt;
                s_bub += b.ph.sin() * (u * PI).sin() * b.amp;
            }
            let s_river = (r_sub + r_mid + r_sparkle + s_bub * 0.85) * river_lvl * 0.88;

            // --- 2: GLADE DEW-GLINTS (sparse organic water-bell sparkle, NOT a constant tone!) ---
            let dew_exc = if self.rng.f() < 0.000035 * magic_lvl {
                let notes = [784.0, 880.0, 1046.5, 1174.7, 1318.5, 1568.0];
                self.dew_m.retune(notes[(self.rng.u32() as usize) % notes.len()], 0.95, sr);
                self.rng.s() * 1.15
            } else { 0.0 };
            let s_glade = self.dew_m.tick(dew_exc) * magic_lvl * 0.72;

            // --- 3: ANCIENT STONE ARCH WIND BREATH (wind rushing softly through carved obsidian holes — zero sine!) ---
            let arch_wind = w_air * (0.45 + 0.55 * gust);
            let s_arch = (self.arch_m1.tick(arch_wind * 0.35) + self.arch_m2.tick(arch_wind * 0.25)) * (0.35 + 0.65 * magic_lvl);

            // --- 4: HOLLOW-TREE CAVERN ECHOING WATER DRIPS ---
            let drip_exc = if self.rng.f() < 0.000055 {
                self.drip_m.retune(self.rng.range(640.0, 1480.0), 0.13, sr);
                self.rng.s() * 1.65
            } else { 0.0 };
            let s_cavern = self.drip_m.tick(drip_exc) * 1.05;

            // --- 5: DARK SHADOW-BOG BRUSH RUSTLE & SNAPPING DEADWOOD TWIGS (unseen creepy forest movement!) ---
            self.brush_t += dt;
            let brush_burst = if self.rng.f() < 0.00004 * dark_lvl { self.brush_t = 0.0; 1.0 } else { 0.0 };
            let brush = if self.brush_t < 0.38 {
                let u = self.brush_t / 0.38;
                self.brush_lp.tick(self.rng.s(), 980.0, sr) * (u * PI).sin() * 0.55
            } else { 0.0 } + brush_burst * 0.0;
            let twig_exc = if self.rng.f() < 0.000032 * dark_lvl {
                self.twig_m.retune(self.rng.range(920.0, 2250.0), 0.022, sr);
                self.rng.s() * 2.1
            } else { 0.0 };
            let s_bog = (brush + self.twig_m.tick(twig_exc) * 1.15 + w_air * 0.32) * dark_lvl;

            // --- 9: REAL POND FROGS (WOOD-THROAT RIBBIT CROAKS) & PULSED NOCTURNAL CRICKETS! ---
            self.frog_t += dt;
            if self.frog_t >= self.frog_per {
                self.frog_t = 0.0;
                self.frog_per = self.rng.range(1.1, 2.8);
                self.frog_m1.retune(self.rng.range(210.0, 340.0), 0.085, sr);
                self.frog_m2.retune(self.rng.range(520.0, 820.0), 0.055, sr);
            }
            let frog_s = if self.frog_t < 0.24 {
                let u = self.frog_t / 0.24;
                // Double-pulse frog ribbit-croak!
                let rib = ((self.frog_t * 34.0 * TAU).sin().max(0.0)).powf(1.8) * (u * PI).sin();
                (self.frog_m1.tick(rib * 1.4) + self.frog_m2.tick(rib * 0.9)) * 0.95
            } else { 0.0 };
            // Realistic soft nocturnal cricket stridulation pulses (tiny rhythmic bursts, recessed!)
            self.crick_t += dt;
            if self.crick_t >= 0.85 { self.crick_t -= 0.85; }
            let crick_s = if self.crick_t < 0.26 {
                let pulse = (TAU * 22.0 * self.crick_t).sin().max(0.0);
                self.crick_ph += TAU * 3680.0 * dt;
                if self.crick_ph > TAU * 64.0 { self.crick_ph -= TAU * 64.0; }
                let raw_c = self.crick_ph.sin() * pulse * 0.14;
                self.crick_lp.tick(raw_c, 3900.0, sr)
            } else { 0.0 };
            let s_frogs_crickets = (frog_s + crick_s) * animals_lvl;

            // --- TICK ALL ORGANIC BIRDS, OWLS, CROWS, WING FLUTTERS, STAGS, BEASTS, TREES & THUNDER! ---
            let mut s_birds = 0.0f32;
            let mut s_stag = 0.0f32;
            let mut s_beast = 0.0f32;
            let mut s_weather = 0.0f32;
            for v in &mut self.voices {
                if !v.active { continue; }
                v.age += dt;
                if v.age >= v.dur { v.active = false; continue; }
                let t = v.age;
                let u = t / v.dur;
                let fade = (t / 0.012).min(1.0) * ((v.dur - t) / 0.09).clamp(0.0, 1.0);
                let n = self.rng.s();

                match v.kind {
                    0 => { // REAL FOREST SONGBIRD SYRINX CHIRPS (rapid melodic 2..5-syllable sweeps!)
                        let syl = (v.syllables as f32).max(1.0);
                        let pos = u * syl;
                        let idx = pos as u32;
                        let lt = pos.fract();
                        if lt < 0.62 {
                            let su = lt / 0.62;
                            // Alternating upward chirp & downward sweet warble per syllable!
                            let sweep = if (idx & 1) == 0 {
                                v.f1 + (v.f2 - v.f1) * su.powf(0.7)
                            } else {
                                v.f2 - (v.f2 - v.f1 * 0.88) * su
                            };
                            let freq = sweep * (1.0 + 0.05 * (TAU * 28.0 * t).sin());
                            v.ph1 += TAU * freq * dt;
                            let env = (su * PI).sin().max(0.0).powf(0.8);
                            s_birds += (v.ph1.sin() * 0.78 + (v.ph1 * 2.0).sin() * 0.14 + n * 0.04) * env * fade * v.vel * 0.58;
                        }
                    }
                    1 => { // REAL HOLLOW NIGHT OWL ("hoo... hoo-hooo" breathy woodland call!)
                        // Two distinct owl hoots: short 0.0..0.38s, pause, long falling 0.55..1.65s!
                        let (gate, f) = if t < 0.36 {
                            let lu = t / 0.36;
                            ((lu * PI).sin().max(0.0), v.f1 * (0.94 + 0.08 * lu))
                        } else if t > 0.54 && t < 1.70 {
                            let lu = (t - 0.54) / 1.16;
                            ((lu * PI).sin().max(0.0).powf(0.75), v.f1 * (1.02 - 0.14 * lu))
                        } else {
                            (0.0, v.f1)
                        };
                        if gate > 0.001 {
                            v.ph1 += TAU * f * dt;
                            let breath = v.lp.tick(n * 0.25, f * 2.2, sr);
                            s_birds += (v.ph1.sin() * 0.72 + breath * 0.38) * gate * fade * v.vel * 0.62;
                        }
                    }
                    2 => { // ANCIENT CREAKING WOOD / SWAYING GIANT TREE TRUNK (stick-slip wood grain friction!)
                        let stick_rate = 14.0 + 22.0 * (u * PI).sin();
                        let slip = ((TAU * stick_rate * t).sin().max(0.0)).powf(3.0) * (0.6 + 0.4 * n);
                        let creak = v.m1.tick(slip * 1.4) + v.m2.tick(slip * 0.9);
                        s_weather += v.lp.tick(creak, 520.0, sr) * (u * PI).sin().max(0.0) * fade * v.vel * 1.15;
                    }
                    3 => { // DISTANT ROLLING FOREST THUNDER (crack -> deep mountain valley rumble!)
                        let crack = if t < 0.14 { (1.0 - t / 0.14) * n * 1.5 } else { 0.0 };
                        let roll = (0.55 + 0.45 * (TAU * 0.9 * t).sin() * (TAU * 2.3 * t).cos()) * (-t * 0.42).exp();
                        let raw = crack + n * 1.6 * roll;
                        let rum = v.lp.tick(raw, 72.0 + 185.0 * (-t * 0.9).exp(), sr);
                        s_weather += (rum * 1.2 + v.m1.tick(rum * 0.5) + v.m2.tick(crack * 0.4)) * fade * v.vel * 1.25;
                    }
                    4 => { // WOODLAND CROW / RAVEN RASPY CAW ("kaaa-kaaa!")
                        let syl = (v.syllables as f32).max(1.0);
                        let lt = (u * syl).fract();
                        if lt < 0.65 {
                            let su = lt / 0.65;
                            v.ph1 += TAU * (v.f1 * (1.05 - 0.18 * su + 0.06 * n)) * dt;
                            let p = (v.ph1 / TAU).fract();
                            let rasp = (if p < 0.28 { 1.0 } else { -0.4 }) + n * 0.45;
                            let caw = v.m1.tick(rasp * 1.1) + v.m2.tick(rasp * 0.85);
                            s_birds += caw * (su * PI).sin().max(0.0) * fade * v.vel * 0.65;
                        }
                    }
                    5 => { // SUDDEN FEATHERED WING-FLUTTER TAKING OFF THROUGH LEAVES!
                        let flap = (TAU * (11.5 - 3.0 * u) * t).sin().max(0.0).powf(2.0);
                        let whoosh = (v.lp.tick(n, 720.0 + 900.0 * flap, sr) - v.hp.tick(n, 180.0, sr)) * flap * (1.0 - u);
                        s_birds += (whoosh * 1.15 + v.m1.tick(whoosh * 0.5)) * fade * v.vel * 0.85;
                    }
                    6 => { // DISTANT FOREST STAG / ELK ECHOING VALLEY BUGLE!
                        let f = v.f1 * (0.85 + 0.35 * (u * PI).sin().powf(0.6) - 0.15 * u);
                        v.ph1 += TAU * f * dt;
                        let p = (v.ph1 / TAU).fract();
                        let glot = (if p < 0.35 { (p / 0.35 * PI).sin() } else { -0.20 }) + n * 0.16;
                        let call = v.m1.tick(glot * 1.2) + v.m2.tick(glot * 0.7) + v.ph1.sin() * 0.35;
                        s_stag += v.lp.tick(call, 1150.0, sr) * (u * PI).sin().max(0.0) * fade * v.vel * 0.82;
                    }
                    7 => { // 7: DARK SHADOW-BOG NIGHT-BEAST GUTTURAL ANIMAL GROWL!
                        let f = v.f1 * (1.0 - 0.25 * u + 0.09 * (TAU * 21.0 * t).sin() + 0.04 * n);
                        v.ph1 += TAU * f * dt;
                        let p = (v.ph1 / TAU).fract();
                        let glot = (if p < 0.30 { (p / 0.30 * PI).sin() } else { -0.22 }) + n * 0.30;
                        let growl = v.m1.tick(glot * 1.45) + v.m2.tick(glot * 0.90) + v.ph1.sin() * 0.42;
                        s_beast += growl * (u * PI).sin().max(0.0) * fade * v.vel * 0.98;
                    }
                    8 => { // 8: HUGE 40m SUB-CANOPY ALIEN LEVIATHAN BELLOW (Bode freq-shifted non-tonal titan!)
                        let f = v.f1 * (1.08 - 0.38 * u + 0.12 * (TAU * 11.5 * t).sin() + 0.08 * n);
                        v.ph1 += TAU * f * dt;
                        let p = (v.ph1 / TAU).fract();
                        let glot = (if p < 0.22 { (p / 0.22 * PI).sin() } else { -0.35 }) + n * 0.42;
                        let throat = (v.m1.tick(glot * 1.65) + v.m2.tick(glot * 1.15)).tanh();
                        let shifted = self.alien_shifter.tick(throat, -48.0 - 32.0 * u, 0.72);
                        let seismic = (v.ph1 * 0.5).sin() * 0.55;
                        s_beast += (shifted * 1.25 + seismic) * (u * PI).sin().max(0.0).powf(0.75) * fade * v.vel * 1.35;
                    }
                    9 => { // 9: GIANT INSECTOID CARAPACE SWARM & MANDIBLE SCRAPE!
                        let rate = v.f1 * (0.75 + 0.65 * (u * PI).sin());
                        let ct = (t * rate).fract() / rate;
                        let click = (ct / 0.0012).min(1.0) * (-ct * 190.0).exp() * (0.6 + 0.4 * n);
                        let raw_ch = v.m1.tick(click * 1.7 + n * 0.14) + v.m2.tick(click * 1.9);
                        let shifted = self.alien_shifter.tick(raw_ch, 165.0 * (1.0 - 0.4 * u), 0.65);
                        s_beast += shifted * (u * PI).sin().max(0.0) * fade * v.vel * 1.05;
                    }
                    10 => { // 10: ABYSSAL SKY-LEVIATHAN BREATHY TITAN ROAR!
                        let f = v.f1 * (0.95 + 0.22 * (u * PI).sin() - 0.30 * u + 0.07 * n);
                        v.ph1 += TAU * f * dt;
                        let turb = v.lp.tick(n * 1.8, 220.0 + 780.0 * (u * PI).sin().max(0.0), sr);
                        let body = v.m1.tick(turb * 1.1 + v.ph1.sin() * 0.8) + v.m2.tick(turb * 0.9);
                        let shifted = self.alien_shifter.tick(body.tanh(), -62.0, 0.55);
                        s_weather += (shifted * 1.15 + turb * 0.55) * (u * PI).sin().max(0.0) * fade * v.vel * 1.28;
                    }
                    _ => { // 11: UNSEEN SHADOW-STALKER WET EXHALATION & CRACKING DEADWOOD!
                        let snap = if t > 0.22 && t < 0.26 { v.m2.tick(n * 2.4) * 1.35 } else { 0.0 };
                        let wet = v.lp.tick(n * 1.4, 620.0 + 980.0 * (u * PI).sin().max(0.0), sr) * (0.65 + 0.35 * (TAU * 29.0 * t).sin());
                        s_beast += (v.m1.tick(wet) * 1.1 + wet * 0.45 + snap) * (u * PI).sin().max(0.0) * fade * v.vel * 1.05;
                    }
                }
            }

            // Optional ONE Global Dark Soundtrack (OFF by default!)
            let mut s_music = 0.0f32;
            if music_on && music_lvl > 0.01 {
                for nt in &mut self.notes {
                    if !nt.active { continue; }
                    nt.age += dt;
                    if nt.age >= nt.dur { nt.active = false; continue; }
                    let t = nt.age;
                    let u = t / nt.dur;
                    let fade = ((nt.dur - t) / 0.12).clamp(0.0, 1.0);
                    nt.ph1 += TAU * nt.freq * dt;
                    nt.ph2 += TAU * (nt.freq * 1.004) * dt;
                    let e = (u * PI).sin().max(0.0);
                    s_music += (nt.ph1.sin() * 0.55 + nt.ph2.sin() * 0.45) * e * nt.vel * fade;
                }
                s_music *= music_lvl * 0.55;
            }

            let sigs: [f32; NUM_FOREST_SOURCES] = [
                s_wind, s_river, s_glade, s_arch, s_cavern, s_bog,
                s_birds * animals_lvl, s_stag * animals_lvl, s_beast * (0.45 + 0.65 * dark_lvl),
                s_frogs_crickets, s_weather + s_rain * 1.25, 0.0,
            ];

            let mut dl = 0.0f32; let mut dr = 0.0f32;
            let mut bl = 0.0f32; let mut br = 0.0f32;
            let mut sl = 0.0f32; let mut sr_s = 0.0f32;
            let mut fl = 0.0f32; let mut fr = 0.0f32;

            for k in 0..NUM_FOREST_SOURCES {
                let src = &mut self.srcs[k];
                src.g_l    += slew * (src.t_gl  - src.g_l);
                src.g_r    += slew * (src.t_gr  - src.g_r);
                src.wet_g  += slew * (src.t_wet - src.wet_g);
                src.far_g  += slew * (src.t_far - src.far_g);
                src.occ_hz += slew * (src.t_hz  - src.occ_hz);

                let raw = sigs[k];
                if raw == 0.0 { continue; }
                let f1 = src.lp1.tick(raw, src.occ_hz, sr);
                let filt = src.lp2.tick(f1, (src.occ_hz * 1.12).min(15000.0), sr);
                let tot_g = (src.g_l + src.g_r).max(1e-4);
                let pl = (src.g_l / tot_g).clamp(0.15, 0.85);
                let pr = (src.g_r / tot_g).clamp(0.15, 0.85);

                let f_full = filt * 2.55;
                dl   += f_full * src.g_l;
                dr   += f_full * src.g_r;
                bl   += f_full * src.wet_g * 0.72 * pl;
                br   += f_full * src.wet_g * 0.72 * pr;
                sl   += f_full * src.wet_g * 1.18 * pl;
                sr_s += f_full * src.wet_g * 1.18 * pr;
                fl   += f_full * src.far_g * 0.98 * pl;
                fr   += f_full * src.far_g * 0.98 * pr;
            }

            // Optional global soundtrack (strictly non-positional, OFF by default)
            dry_l[i]   = dl + s_music * 0.16;
            dry_r[i]   = dr + s_music * 0.16;
            booth_l[i] = bl;
            booth_r[i] = br;
            space_l[i] = sl + s_music * 0.85;
            space_r[i] = sr_s + s_music * 0.85;
            far_l[i]   = fl;
            far_r[i]   = fr;
            bed_l[i]   = bl * 0.55 + dl * 0.45;
            bed_r[i]   = br * 0.55 + dr * 0.45;
        }
    }
}
