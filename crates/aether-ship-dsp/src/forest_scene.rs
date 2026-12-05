//! Alien Magical & Dark Creepy Forest 3D Soundscape Engine (`forest.html` via `P_SCENE_MODE = 1`)!
//!
//! Pure procedural Rust DSP (zero WAVs, zero heap allocations per block) plugging cleanly into
//! Aetherplant's shared 3x FFT Convolution, Ultra-Stereo Reverb, Cosmic Shimmer & 3-Band Auto-Mixer!
//!
//! Features:
//!   - 6 Real Walkable 3D Forest Biomes (180m x 180m enchanted alien woodland):
//!       0: Bioluminescent Glade       (crystal chimes, warm luminous breeze)
//!       1: Whispering Crystal Canopy  (giant glass-bark trees singing in wind gusts)
//!       2: Singing River & Waterfall  (rushing brook, waterfall roar, resonant water-stone bubbles)
//!       3: Ancient Hollow Cavern      (woody chamber drips, living root sighs)
//!       4: Dark Shadow-Bog Thicket    (creeping mist-wind, snapping twigs, hollow cries, eerie dread)
//!       5: Astral Monolith Clearing   (floating obsidian stones humming harmonic chords)
//!   - 3 Autonomous Roaming 3D Creatures (Sky-Moths/Songbirds, Astral Stag, Shadow-Bog Night-Beast)
//!   - Magical Spell & Nature Triggers (Fairy Cascade, Ley-Line Portal, World-Tree Groan, Biotic Thunder, Shadow Swell)
//!   - Built-In 3-Mode Procedural Forest Music Player (Fairy-Harp & Glass-Flute / Dark Creepy Nocturne / 360° Forest Symphony)

use core::f32::consts::PI;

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

#[derive(Clone, Copy)]
struct MagicVoice {
    active: bool,
    kind: u8, // 0=FairyChime, 1=LeyLinePortal, 2=WorldTreeGroan, 3=BioticThunder, 4=ShadowTerror, 5=Songbird, 6=AstralStag, 7=ShadowBeast
    age: f32,
    dur: f32,
    vel: f32,
    f1: f32,
    f2: f32,
    ph1: f32,
    ph2: f32,
    #[allow(dead_code)]
    ph3: f32,
    lp: Lp1,
    m1: ModalF,
    m2: ModalF,
}

impl MagicVoice {
    fn empty() -> Self {
        Self {
            active: false, kind: 0, age: 0.0, dur: 2.0, vel: 1.0,
            f1: 440.0, f2: 660.0, ph1: 0.0, ph2: 0.0, ph3: 0.0,
            lp: Lp1::default(),
            m1: ModalF::new(440.0, 0.9, 48000.0),
            m2: ModalF::new(880.0, 0.6, 48000.0),
        }
    }
}

#[derive(Clone, Copy)]
struct ForestNote {
    active: bool,
    kind: u8, // 0=FairyHarp, 1=GlassFlute, 2=RootCello, 3=HandDrum
    age: f32,
    dur: f32,
    freq: f32,
    vel: f32,
    ph1: f32,
    ph2: f32,
}

impl ForestNote {
    fn empty() -> Self {
        Self { active: false, kind: 0, age: 0.0, dur: 1.5, freq: 220.0, vel: 0.0, ph1: 0.0, ph2: 0.0 }
    }
}

#[derive(Clone, Copy)]
struct ForestSource {
    x: f32, z: f32,
    spl: f32,
    bass_w: f32,
    g_l: f32, g_r: f32, wet_g: f32, far_g: f32, occ_hz: f32,
    t_gl: f32, t_gr: f32, t_wet: f32, t_far: f32, t_hz: f32,
    lp1: Lp1, lp2: Lp1,
}

impl ForestSource {
    fn new(x: f32, z: f32, spl: f32, bass_w: f32) -> Self {
        Self {
            x, z, spl, bass_w,
            g_l: 0.2, g_r: 0.2, wet_g: 0.6, far_g: 0.2, occ_hz: 3600.0,
            t_gl: 0.2, t_gr: 0.2, t_wet: 0.6, t_far: 0.2, t_hz: 3600.0,
            lp1: Lp1::default(), lp2: Lp1::default(),
        }
    }
}

pub const NUM_FOREST_SOURCES: usize = 12;

/// 3 Autonomous Roaming Forest Creature Patrol Routes!
const MOTH_PATH: [(f32, f32); 6] = [(0.24, 0.24), (0.44, 0.20), (0.68, 0.26), (0.58, 0.42), (0.34, 0.40), (0.18, 0.34)];
const STAG_PATH: [(f32, f32); 6] = [(0.30, 0.32), (0.28, 0.60), (0.42, 0.72), (0.60, 0.82), (0.52, 0.56), (0.36, 0.42)];
const BEAST_PATH: [(f32, f32); 6] = [(0.82, 0.62), (0.86, 0.82), (0.72, 0.86), (0.60, 0.62), (0.76, 0.54), (0.88, 0.70)];

// 3 Enchanted Forest Musical Scales / Progressions (Lydian Fairy, Dark Phrygian Nocturne, Alien Celtic Odyssey)
const FOREST_SCALES: [[f32; 8]; 3] = [
    [50.0, 52.0, 54.0, 56.0, 57.0, 59.0, 61.0, 62.0], // 0: D Lydian (Shimmering Ethereal Fairy!)
    [48.0, 49.0, 51.0, 55.0, 56.0, 58.0, 60.0, 63.0], // 1: C Phrygian (Dark Creepy Forest Nocturne!)
    [45.0, 48.0, 50.0, 52.0, 55.0, 57.0, 60.0, 64.0], // 2: A Minor Pentatonic / Celtic Alien Odyssey!
];

pub struct ForestSoundscape {
    sr: f32,
    t: f32,
    rng: RngF,
    srcs: [ForestSource; NUM_FOREST_SOURCES],
    // Biome & creature tracking
    pub cur_biome: usize,
    pub biome_weights: [f32; 6],
    pub creature_xy: [f32; 4], // [moth_x, moth_z, beast_x, beast_z] (exported via entity_xy!)
    moth_wp: usize,
    stag_wp: usize,
    beast_wp: usize,
    // Continuous procedural forest generators
    wind_lfo: f32,
    wind_lp1: Lp1, wind_lp2: Lp1, wind_hp: Lp1,
    crystal_m: [ModalF; 3],
    river_lp1: Lp1, river_lp2: Lp1, river_hp: Lp1,
    bubble_m: ModalF,
    mono_ph1: f32, mono_ph2: f32, mono_ph3: f32,
    drip_m: ModalF,
    bog_ph1: f32, bog_ph2: f32, bog_lp: Lp1,
    twig_m: ModalF,
    frog_t: f32, frog_m1: ModalF, frog_m2: ModalF,
    auto_magic_t: f32,
    auto_animal_t: f32,
    auto_dark_t: f32,
    // Event voices & built-in Forest Music Player
    voices: [MagicVoice; 12],
    notes: [ForestNote; 24],
    music_step_t: f32,
    music_step_idx: usize,
}

impl ForestSoundscape {
    pub fn new(sr: f32) -> Self {
        let s = sr.max(8000.0);
        let srcs = [
            ForestSource::new(0.65, 0.25, 86.0, 0.45), // 0: Canopy Wind & Glass-Leaf Gusts
            ForestSource::new(0.26, 0.70, 96.0, 0.72), // 1: Singing River & Waterfall Basin
            ForestSource::new(0.28, 0.26, 84.0, 0.25), // 2: Bioluminescent Glade Chimes
            ForestSource::new(0.60, 0.84, 102.0, 0.90),// 3: Astral Monolith Clearing Hum
            ForestSource::new(0.60, 0.60, 90.0, 0.65), // 4: Ancient Hollow-Tree Cavern
            ForestSource::new(0.84, 0.74, 98.0, 0.88), // 5: Dark Shadow-Bog Creepy Ambience
            ForestSource::new(0.24, 0.24, 82.0, 0.18), // 6: Roaming Luminous Sky-Moths / Songbirds
            ForestSource::new(0.30, 0.32, 92.0, 0.68), // 7: Roaming Astral Stag
            ForestSource::new(0.82, 0.62, 96.0, 0.76), // 8: Stalking Shadow-Bog Night-Beast
            ForestSource::new(0.46, 0.78, 84.0, 0.35), // 9: Glass-Frog & Spore-Pop Swamp Choir
            ForestSource::new(0.50, 0.50, 114.0, 0.82),// 10: Magical Spells, World-Tree & Biotic Thunder
            ForestSource::new(0.45, 0.45, 98.0, 0.55), // 11: 3D Enchanted Forest Music Player
        ];
        Self {
            sr: s, t: 0.0, rng: RngF::new(0xF08E_5777), srcs,
            cur_biome: 0, biome_weights: [1.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            creature_xy: [0.24, 0.24, 0.82, 0.62],
            moth_wp: 1, stag_wp: 1, beast_wp: 1,
            wind_lfo: 0.0, wind_lp1: Lp1::default(), wind_lp2: Lp1::default(), wind_hp: Lp1::default(),
            crystal_m: [ModalF::new(587.33, 1.4, s), ModalF::new(880.0, 1.1, s), ModalF::new(1318.5, 0.85, s)],
            river_lp1: Lp1::default(), river_lp2: Lp1::default(), river_hp: Lp1::default(),
            bubble_m: ModalF::new(640.0, 0.09, s),
            mono_ph1: 0.0, mono_ph2: 0.8, mono_ph3: 1.7,
            drip_m: ModalF::new(920.0, 0.14, s),
            bog_ph1: 0.0, bog_ph2: 1.2, bog_lp: Lp1::default(),
            twig_m: ModalF::new(1240.0, 0.035, s),
            frog_t: 0.0, frog_m1: ModalF::new(420.0, 0.14, s), frog_m2: ModalF::new(780.0, 0.10, s),
            auto_magic_t: 2.2, auto_animal_t: 1.8, auto_dark_t: 3.4,
            voices: [MagicVoice::empty(); 12],
            notes: [ForestNote::empty(); 24],
            music_step_t: 0.0, music_step_idx: 0,
        }
    }

    /// Trigger any magical or alien forest sound (0..7)!
    ///   0: Fairy Chime Cascade      1: Ley-Line Portal Bloom    2: Ancient World-Tree Groan
    ///   3: Biotic Thunder & Spores  4: Shadow-Fog Terror Swell  5: Luminous Songbird Trill
    ///   6: Astral Stag Horn Call    7: Shadow-Beast Night Growl
    pub fn trigger(&mut self, kind: u8, vel: f32) {
        let sr = self.sr;
        let slot = match self.voices.iter_mut().find(|v| !v.active) {
            Some(s) => s,
            None => &mut self.voices[0],
        };
        *slot = MagicVoice::empty();
        slot.active = true;
        slot.kind = kind % 8;
        slot.vel = clamp(vel, 0.25, 1.5);
        match slot.kind {
            0 => { // Fairy Chime Cascade (shimmering Lydian crystal bells!)
                slot.dur = self.rng.range(2.8, 3.8);
                let notes = [587.33, 659.25, 739.99, 880.0, 987.77, 1174.66];
                slot.f1 = notes[(self.rng.u32() as usize) % notes.len()];
                slot.f2 = slot.f1 * 1.498;
                slot.m1 = ModalF::new(slot.f1, 1.6, sr);
                slot.m2 = ModalF::new(slot.f2 * 1.5, 1.2, sr);
            }
            1 => { // Ley-Line Portal Bloom (warm mystical sub-swell + swirling crystalline harmonics!)
                slot.dur = 5.0;
                slot.f1 = self.rng.range(65.4, 82.4);
                slot.f2 = slot.f1 * 2.996;
                slot.m1 = ModalF::new(slot.f1 * 4.0, 2.2, sr);
                slot.m2 = ModalF::new(slot.f1 * 6.0, 1.8, sr);
            }
            2 => { // Ancient World-Tree Groan (deep bowed living-wood resonance!)
                slot.dur = 4.6;
                slot.f1 = self.rng.range(54.0, 74.0);
                slot.f2 = slot.f1 * 1.26;
                slot.m1 = ModalF::new(slot.f1 * 2.0, 1.5, sr);
                slot.m2 = ModalF::new(slot.f1 * 3.8, 1.0, sr);
            }
            3 => { // Biotic Thunder & Distant Magical Storm Roll
                slot.dur = 5.4;
                slot.f1 = self.rng.range(34.0, 52.0);
                slot.f2 = slot.f1 * 2.1;
                slot.m1 = ModalF::new(42.0, 2.0, sr);
                slot.m2 = ModalF::new(96.0, 1.2, sr);
            }
            4 => { // Shadow-Fog Creepy Terror Swell (eerie dark forest dread!)
                slot.dur = 4.8;
                slot.f1 = self.rng.range(62.0, 78.0);
                slot.f2 = slot.f1 * 1.414; // Dark tritone!
                slot.m1 = ModalF::new(146.8, 1.8, sr);
                slot.m2 = ModalF::new(311.1, 1.4, sr);
            }
            5 => { // Luminous Sky-Moth / Alien Crystal Songbird Trill!
                slot.dur = self.rng.range(1.2, 2.0);
                slot.f1 = self.rng.range(920.0, 1580.0);
                slot.f2 = slot.f1 * self.rng.range(1.25, 1.50);
                slot.m1 = ModalF::new(slot.f1, 0.45, sr);
                slot.m2 = ModalF::new(slot.f2, 0.35, sr);
            }
            6 => { // Astral Stag / Bioluminescent Elk Haunting Resonant Antler-Horn Call!
                slot.dur = 3.6;
                slot.f1 = self.rng.range(138.0, 185.0);
                slot.f2 = slot.f1 * 1.498;
                slot.m1 = ModalF::new(slot.f1 * 2.0, 1.4, sr);
                slot.m2 = ModalF::new(slot.f1 * 3.0, 1.0, sr);
            }
            _ => { // 7: Shadow-Bog Night-Beast Guttural Forest Growl & Snarl!
                slot.dur = 2.8;
                slot.f1 = self.rng.range(48.0, 74.0);
                slot.f2 = self.rng.range(240.0, 360.0);
                slot.m1 = ModalF::new(260.0, 0.08, sr);
                slot.m2 = ModalF::new(680.0, 0.05, sr);
            }
        }
    }

    pub fn update_spatial(&mut self, px: f32, pz: f32, pyaw: f32) {
        // 6 Biome centers for smooth continuous crossfading (ZERO 0-1 jumps!)
        const BIOMES: [(f32, f32); 6] = [
            (0.28, 0.28), // 0: Bioluminescent Glade
            (0.68, 0.26), // 1: Whispering Crystal Canopy
            (0.28, 0.70), // 2: Singing River & Waterfall
            (0.60, 0.60), // 3: Ancient Hollow Cavern
            (0.84, 0.74), // 4: Dark Shadow-Bog
            (0.60, 0.84), // 5: Astral Monolith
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

            // Foliage & distance HF rolloff (distant forest sounds naturally warm & lush!)
            s.t_hz = clamp(11500.0 * (-dist_m * 0.032).exp(), 280.0, 11500.0);
            s.t_gl = reach * a.cos() * 0.16 * sw; // Subtle close presence, NEVER dry!
            s.t_gr = reach * a.sin() * 0.16 * sw;
            s.t_wet = reach * (0.95 + (1.0 - sw) * 0.45);
            s.t_far = clamp(reach * (0.25 + s.bass_w * 0.78), 0.08, 1.45);
        }
    }

    fn step_music(&mut self, style: usize) {
        let sc = FOREST_SCALES[style % 3];
        let step = self.music_step_idx;
        let pick = |idx: usize| midi_hz(sc[idx % 8]);
        let mut spawn = |kind: u8, freq: f32, dur: f32, vel: f32| {
            if let Some(slot) = self.notes.iter_mut().find(|n| !n.active) {
                *slot = ForestNote { active: true, kind, age: 0.0, dur, freq, vel, ph1: 0.0, ph2: 0.0 };
            }
        };
        // Fairy Harp / Wooden Marimba shimmering arpeggios
        if (step % 2) == 0 || self.rng.f() < 0.42 {
            let oct = if style == 1 { 1.0 } else { 2.0 };
            let deg = (step * 3 + (self.rng.u32() as usize % 3)) % 8;
            spawn(0, pick(deg) * oct, if style == 1 { 1.8 } else { 2.6 }, self.rng.range(0.45, 0.78));
        }
        // Deep Root-Cello / Forest Pad drone every 8 steps
        if (step % 8) == 0 {
            let root_deg = [0, 3, 4, 2][(step / 8) % 4];
            spawn(2, pick(root_deg) * 0.5, 4.2, 0.72);
            spawn(2, pick(root_deg + 4) * 0.5, 4.2, 0.42);
        }
        // Alien Glass-Flute / Ethereal Woodwind soaring melody
        if (step % 4) == 0 && self.rng.f() < 0.72 {
            let deg = (self.rng.u32() as usize) % 8;
            spawn(1, pick(deg) * 2.0, self.rng.range(1.6, 3.2), self.rng.range(0.42, 0.68));
        }
        // Organic Woodland Hand-Drum pulse in Symphony mode (style == 2)
        if style == 2 && (step % 4 == 0 || step % 8 == 6) {
            spawn(3, if step % 8 == 0 { 68.0 } else { 98.0 }, 0.35, if step % 8 == 0 { 0.62 } else { 0.40 });
        }
    }

    /// Process 1 block of the 3D Alien Magical & Dark Forest Soundscape!
    /// Writes directly into Aetherplant's shared stereo spatial buses (`dry`, `booth`, `space`, `far`, `bed`).
    pub fn process_block(
        &mut self,
        n: usize,
        px: f32, pz: f32, pyaw: f32,
        wind_lvl: f32, river_lvl: f32, magic_lvl: f32, dark_lvl: f32, animals_lvl: f32,
        music_on: bool, music_lvl: f32, music_style: usize, bpm: f32,
        dry_l: &mut [f32], dry_r: &mut [f32],
        booth_l: &mut [f32], booth_r: &mut [f32],
        space_l: &mut [f32], space_r: &mut [f32],
        far_l: &mut [f32], far_r: &mut [f32],
        bed_l: &mut [f32], bed_r: &mut [f32],
    ) {
        let sr = self.sr;
        let dt = 1.0 / sr;
        let block_dt = n as f32 * dt;

        // 1. Advance 3 autonomous roaming magical forest creatures smoothly!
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
        move_pt(6, &MOTH_PATH,  &mut self.moth_wp,  0.032);
        move_pt(7, &STAG_PATH,  &mut self.stag_wp,  0.018);
        move_pt(8, &BEAST_PATH, &mut self.beast_wp, 0.022);
        self.creature_xy = [self.srcs[6].x, self.srcs[6].z, self.srcs[8].x, self.srcs[8].z];
        self.update_spatial(px, pz, pyaw);

        // 2. Autonomous living forest events (chimes, alien animals, creepy dark bog sounds!)
        self.auto_magic_t -= block_dt;
        if self.auto_magic_t <= 0.0 && magic_lvl > 0.08 {
            self.auto_magic_t = self.rng.range(2.6, 6.2) / magic_lvl.max(0.3);
            let k = if self.rng.f() < 0.65 { 0 } else if self.rng.f() < 0.55 { 1 } else { 2 };
            let v = self.rng.range(0.55, 0.95); self.trigger(k, v);
        }
        self.auto_animal_t -= block_dt;
        if self.auto_animal_t <= 0.0 && animals_lvl > 0.08 {
            self.auto_animal_t = self.rng.range(2.4, 5.8) / animals_lvl.max(0.3);
            let k = if self.rng.f() < 0.52 { 5 } else if self.rng.f() < 0.72 { 6 } else { 7 };
            let v = self.rng.range(0.55, 1.0); self.trigger(k, v);
        }
        self.auto_dark_t -= block_dt;
        if self.auto_dark_t <= 0.0 && dark_lvl > 0.12 {
            self.auto_dark_t = self.rng.range(5.5, 11.5) / dark_lvl.max(0.3);
            let k = if self.rng.f() < 0.65 { 4 } else { 7 }; let v = self.rng.range(0.50, 0.90); self.trigger(k, v);
        }

        // 3. Built-In Procedural Enchanted Forest Music Sequencer
        if music_on && music_lvl > 0.01 {
            let s8 = (60.0 / clamp(bpm, 48.0, 140.0)) * 0.5;
            self.music_step_t += block_dt;
            if self.music_step_t >= s8 {
                self.music_step_t -= s8;
                self.step_music(music_style);
                self.music_step_idx = (self.music_step_idx + 1) & 63;
            }
        }

        let slew = 1.0 - (-1.0 / (0.045 * sr)).exp();
        for i in 0..n {
            self.t += dt;

            // --- Synthesize all 12 rich procedural alien forest sources! ---
            // 0: Canopy Wind & Singing Crystal Leaves
            self.wind_lfo += TAU * 0.14 * dt;
            let gust = 0.45 + 0.55 * (0.5 + 0.5 * self.wind_lfo.sin()) * (0.7 + 0.3 * (self.wind_lfo * 2.31).cos());
            let wn = self.rng.s();
            let w_lp = self.wind_lp2.tick(self.wind_lp1.tick(wn, 260.0 + 680.0 * gust, sr), 420.0 + 520.0 * gust, sr);
            let w_air = w_lp - self.wind_hp.tick(w_lp, 85.0, sr);
            let glass_leaves = (self.crystal_m[0].tick(w_air * 0.14) + self.crystal_m[1].tick(w_air * 0.11) + self.crystal_m[2].tick(w_air * 0.08)) * magic_lvl * 0.75;
            let s_wind = (w_air * 0.95 * (0.55 + 0.75 * gust) + glass_leaves) * wind_lvl;

            // 1: Singing River, Deep Waterfall & Resonant Water-Stone Bubbles
            let rn = self.rng.s();
            let r_lo = self.river_lp1.tick(rn, 340.0, sr) * 0.95;
            let r_hi = self.river_lp2.tick(rn, 1650.0, sr) - self.river_hp.tick(rn, 420.0, sr);
            let bub_exc = if self.rng.f() < 0.00055 {
                self.bubble_m.retune(self.rng.range(480.0, 1280.0), 0.065, sr);
                self.rng.s() * 0.75
            } else { 0.0 };
            let s_river = (r_lo * 0.65 + r_hi * 0.48 + self.bubble_m.tick(bub_exc) * 0.55) * river_lvl * 0.92;

            // 2: Bioluminescent Glade Crystalline Pollen Chimes
            let chime_exc = if self.rng.f() < 0.00009 * magic_lvl { self.rng.s() * 0.9 } else { 0.0 };
            let s_glade = (self.crystal_m[0].tick(chime_exc) + self.crystal_m[2].tick(chime_exc * 0.7)) * magic_lvl * 0.85;

            // 3: Astral Monolith Obsidian Resonant Chord Hum
            self.mono_ph1 += TAU * 55.0 * dt;
            self.mono_ph2 += TAU * 82.41 * dt;
            self.mono_ph3 += TAU * 123.47 * dt;
            if self.mono_ph1 > TAU * 64.0 { self.mono_ph1 -= TAU * 64.0; }
            if self.mono_ph2 > TAU * 64.0 { self.mono_ph2 -= TAU * 64.0; }
            if self.mono_ph3 > TAU * 64.0 { self.mono_ph3 -= TAU * 64.0; }
            let mono_br = 0.68 + 0.32 * (TAU * 0.11 * self.t).sin();
            let s_monolith = (self.mono_ph1.sin() * 0.48 + self.mono_ph2.sin() * 0.32 + self.mono_ph3.sin() * 0.22) * mono_br * (0.45 + 0.65 * magic_lvl);

            // 4: Ancient Hollow-Tree Cavern Echoing Water Drips
            let drip_exc = if self.rng.f() < 0.000045 {
                self.drip_m.retune(self.rng.range(680.0, 1420.0), 0.14, sr);
                self.rng.s() * 1.4
            } else { 0.0 };
            let s_cavern = self.drip_m.tick(drip_exc) * 0.95;

            // 5: Dark Shadow-Bog Creepy Fog Groan & Snapping Deadwood Twigs!
            self.bog_ph1 += TAU * (38.0 + 3.0 * (self.t * 0.19).sin()) * dt;
            self.bog_ph2 += TAU * (53.7 + 2.0 * (self.t * 0.13).cos()) * dt; // Eerie tritone!
            if self.bog_ph1 > TAU * 64.0 { self.bog_ph1 -= TAU * 64.0; }
            if self.bog_ph2 > TAU * 64.0 { self.bog_ph2 -= TAU * 64.0; }
            let bog_fog = self.bog_lp.tick(self.rng.s() * 0.45 + self.bog_ph1.sin() * 0.55 + self.bog_ph2.sin() * 0.34, 210.0, sr);
            let twig_exc = if self.rng.f() < 0.000025 * dark_lvl {
                self.twig_m.retune(self.rng.range(920.0, 2100.0), 0.025, sr);
                self.rng.s() * 1.8
            } else { 0.0 };
            let s_bog = (bog_fog * 0.72 + self.twig_m.tick(twig_exc) * 0.85) * dark_lvl;

            // 9: Harmonic Glass-Frog & Spore-Pop Swamp Choir
            self.frog_t += dt;
            if self.frog_t >= 1.35 {
                self.frog_t = 0.0;
                self.frog_m1.retune(self.rng.range(340.0, 520.0), 0.12, sr);
                self.frog_m2.retune(self.rng.range(640.0, 960.0), 0.09, sr);
            }
            let f_pulse = if self.frog_t < 0.18 {
                let u = self.frog_t / 0.18;
                (TAU * 42.0 * self.frog_t).sin() * (u * PI).sin() * 0.65
            } else { 0.0 };
            let s_frogs = (self.frog_m1.tick(f_pulse) * 0.75 + self.frog_m2.tick(f_pulse * 0.6) * 0.55) * animals_lvl * 0.88;

            // Tick event voices routed to their physical sources (6:Moth, 7:Stag, 8:Beast, 10:Magic/Thunder!)
            let mut s_moth = 0.0f32;
            let mut s_stag = 0.0f32;
            let mut s_beast = 0.0f32;
            let mut s_magic = 0.0f32;
            for v in &mut self.voices {
                if !v.active { continue; }
                v.age += dt;
                if v.age >= v.dur { v.active = false; continue; }
                let t = v.age;
                let u = t / v.dur;
                let fade = (t / 0.02).min(1.0) * ((v.dur - t) / 0.15).clamp(0.0, 1.0);
                let n = self.rng.s();
                match v.kind {
                    0 => { // Fairy Chime Cascade
                        let step = ((u * 5.0) as usize).min(4);
                        let lt = (u * 5.0).fract();
                        let imp = if lt < 0.008 { 1.0 - lt / 0.008 } else { 0.0 };
                        let r = [1.0, 1.125, 1.26, 1.5, 2.0][step];
                        v.ph1 += TAU * v.f1 * r * dt;
                        s_magic += (v.ph1.sin() * 0.52 * (-lt * 4.5).exp() + v.m1.tick(imp) * 0.65 + v.m2.tick(imp * 0.5) * 0.45) * fade * v.vel * 0.72;
                    }
                    1 => { // Ley-Line Portal Bloom
                        v.ph1 += TAU * v.f1 * (1.0 + 0.06 * (u * PI).sin()) * dt;
                        v.ph2 += TAU * v.f2 * (1.0 - 0.04 * u) * dt;
                        let sw = (u * PI).sin().max(0.0);
                        let raw = v.ph1.sin() * 0.65 + v.ph2.sin() * 0.35 + (v.ph2 * 1.5).sin() * 0.22;
                        s_magic += (raw * 0.55 + v.m1.tick(raw * 0.7) + v.m2.tick(n * 0.15 * sw)) * sw * fade * v.vel * 0.92;
                    }
                    2 => { // Ancient World-Tree Groan
                        let f = v.f1 * (1.0 - 0.18 * u + 0.03 * (TAU * 1.4 * t).sin());
                        v.ph1 += TAU * f * dt;
                        v.ph2 += TAU * (v.f2 * (1.0 - 0.12 * u)) * dt;
                        let bow = (v.ph1.sin() * 0.55 + (v.ph1 * 2.0).sin() * 0.35 + v.ph2.sin() * 0.30) * (u * PI).sin().max(0.0);
                        s_magic += (v.lp.tick(bow, 220.0 + 460.0 * (u * PI).sin().max(0.0), sr) + v.m1.tick(bow * 0.8)) * fade * v.vel * 1.15;
                    }
                    3 => { // Biotic Thunder Roll
                        v.ph1 += TAU * (28.0 + 38.0 * (-t * 1.8).exp()) * dt;
                        let th = v.lp.tick(n * 1.6, 85.0 + 180.0 * (-t * 0.8).exp(), sr) + v.ph1.sin() * 0.75 * (-t * 0.55).exp();
                        s_magic += (th + v.m1.tick(th * 0.5)) * fade * v.vel * 1.15;
                    }
                    4 => { // Shadow-Fog Creepy Dread Swell
                        let f = v.f1 * (1.0 - 0.12 * u);
                        v.ph1 += TAU * f * dt;
                        v.ph2 += TAU * (v.f2 * (1.0 - 0.08 * u)) * dt;
                        let sw = (u * PI).sin().max(0.0);
                        let raw = (v.ph1.sin() * 0.45 + (v.ph1 * 2.0).sin() * 0.38 + (v.ph1 * 3.0).sin() * 0.28 + v.ph2.sin() * 0.35) * sw;
                        s_beast += (v.lp.tick(raw + n * 0.16 * sw, 260.0 + 620.0 * sw, sr) + v.m1.tick(raw * 0.8) + v.m2.tick(raw * 0.6)) * fade * v.vel * 0.95;
                    }
                    5 => { // Luminous Sky-Moth / Alien Songbird Trill!
                        let trill = v.f1 * (1.0 + 0.14 * (TAU * 13.0 * t).sin() - 0.18 * u);
                        v.ph1 += TAU * trill * dt;
                        v.ph2 += TAU * (trill * 1.503) * dt;
                        let env = (u * PI).sin().max(0.0);
                        s_moth += ((v.ph1 + 0.6 * v.ph2.sin()).sin() * 0.55 + v.m1.tick(n * 0.06 * env)) * env * fade * v.vel * 0.68;
                    }
                    6 => { // Astral Stag Resonant Antler-Horn Call!
                        let f = v.f1 * (0.94 + 0.12 * (u * PI).sin() + 0.012 * (TAU * 5.2 * t).sin());
                        v.ph1 += TAU * f * dt;
                        v.ph2 += TAU * (f * 2.0) * dt;
                        let horn = (v.ph1.sin() * 0.55 + v.ph2.sin() * 0.35 + (v.ph1 * 3.0).sin() * 0.22) * (u * PI).sin().max(0.0);
                        s_stag += (v.lp.tick(horn, 780.0, sr) + v.m1.tick(horn * 0.6) + v.m2.tick(horn * 0.4)) * fade * v.vel * 0.92;
                    }
                    _ => { // 7: Shadow-Bog Night-Beast Guttural Forest Growl!
                        let f = v.f1 * (1.0 - 0.25 * u + 0.08 * (TAU * 22.0 * t).sin());
                        v.ph1 += TAU * f * dt;
                        let p = (v.ph1 / TAU).fract();
                        let glot = if p < 0.30 { (p / 0.30 * PI).sin() } else { -0.22 };
                        let rasp = glot + n * 0.28;
                        s_beast += (v.m1.tick(rasp * 1.4) + v.m2.tick(rasp * 0.9) + v.ph1.sin() * 0.45) * (u * PI).sin().max(0.0) * fade * v.vel * 0.95;
                    }
                }
            }

            // 11: Built-in Enchanted Forest Music Synthesizer
            let mut s_music = 0.0f32;
            if music_on && music_lvl > 0.01 {
                for nt in &mut self.notes {
                    if !nt.active { continue; }
                    nt.age += dt;
                    if nt.age >= nt.dur { nt.active = false; continue; }
                    let t = nt.age;
                    let u = t / nt.dur;
                    let fade = ((nt.dur - t) / 0.08).clamp(0.0, 1.0);
                    let sig = match nt.kind {
                        0 => { // Fairy Harp / Crystalline Pluck
                            nt.ph1 += TAU * nt.freq * dt;
                            nt.ph2 += TAU * (nt.freq * 2.002) * dt;
                            let e = (t / 0.008).min(1.0) * (-t * 1.8).exp();
                            (nt.ph1.sin() * 0.72 + nt.ph2.sin() * 0.26 * (-t * 4.0).exp()) * e
                        }
                        1 => { // Ethereal Alien Glass-Flute (breathy vibrato!)
                            let vib = 1.0 + 0.010 * (t * 2.0).min(1.0) * (TAU * 5.2 * t).sin();
                            nt.ph1 += TAU * nt.freq * vib * dt;
                            let e = (t / 0.16).min(1.0) * (1.0 - u).max(0.0).powf(0.65);
                            (nt.ph1.sin() * 0.75 + (nt.ph1 * 2.0).sin() * 0.18 + self.rng.s() * 0.05) * e
                        }
                        2 => { // Deep Root-Cello / Lush Forest Pad
                            nt.ph1 += TAU * nt.freq * dt;
                            nt.ph2 += TAU * (nt.freq * 1.004) * dt;
                            let e = (u * PI).sin().max(0.0);
                            (nt.ph1.sin() * 0.55 + nt.ph2.sin() * 0.45 + (nt.ph1 * 2.0).sin() * 0.20) * e
                        }
                        _ => { // Organic Woodland Hand-Drum
                            nt.ph1 += TAU * (nt.freq * (0.65 + 0.85 * (-t * 24.0).exp())) * dt;
                            nt.ph1.sin() * (t / 0.004).min(1.0) * (-t * 11.0).exp()
                        }
                    };
                    s_music += sig * nt.vel * fade;
                }
                s_music *= music_lvl * 0.85;
            }

            let sigs: [f32; NUM_FOREST_SOURCES] = [
                s_wind, s_river, s_glade, s_monolith, s_cavern, s_bog,
                s_moth * animals_lvl, s_stag * animals_lvl, s_beast * (0.5 + 0.5 * dark_lvl),
                s_frogs, s_magic * (0.6 + 0.6 * magic_lvl), s_music,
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

                dl   += filt * src.g_l;
                dr   += filt * src.g_r;
                bl   += filt * src.wet_g * 0.65 * pl;
                br   += filt * src.wet_g * 0.65 * pr;
                sl   += filt * src.wet_g * 1.08 * pl;
                sr_s += filt * src.wet_g * 1.08 * pr;
                fl   += filt * src.far_g * 0.92 * pl;
                fr   += filt * src.far_g * 0.92 * pr;
            }

            dry_l[i]   = dl;
            dry_r[i]   = dr;
            booth_l[i] = bl;
            booth_r[i] = br;
            space_l[i] = sl;
            space_r[i] = sr_s;
            far_l[i]   = fl;
            far_r[i]   = fr;
            bed_l[i]   = bl * 0.55 + dl * 0.45;
            bed_r[i]   = br * 0.55 + dr * 0.45;
        }
    }
}
