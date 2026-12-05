//! Aetherplant Universal 3D/2D Multi-Track Song & Soundscape Composer (`P_SCENE_MODE = 3` + `aether-compose` CLI!)
//!
//! Unifies EVERY sound generator and effect in Aetherplant into a 12-track multi-engine DAW + 3D/2D spatial
//! soundscaping workstation usable by BOTH humans (`composer.html`) AND AI agents (`aether-compose` CLI + JSON):
//!
//!   Track Engine Families (`engine`):
//!     0 = PolySynth      (6-voice polyphonic Phase-Plant synth: Analog Saw/PWM, Wavetable, Alien Bio-Vocal,
//!                         FM Bell, Warm Rhodes Keys, Reese/Sub Bass, Plucked Harp — with Unison, Cross-FM,
//!                         Filter, Wavefold Drive & ADSR!)
//!     1 = DrumKit        (Procedural studio + industrial drum kit: 36=Sub Kick, 38=Snare, 39=Clap, 42=CHat,
//!                         46=OHat, 49=Crash, 45=LowTom, 48=MidTom, 51=Ride, 56=Armory Anvil, 60=Rim, 64=Boom)
//!     2 = BowedMetal     (All 10 Bowed-Metal presets 0..9 + 10=MetalCollision + 11=SingularityChoir GravityFold!)
//!     3 = ShipFx         (0=155mm Cannon, 1=Railgun, 2=Plasma Laser, 3=Ricochet, 4=Airlock, 5=Alarm,
//!                         6=Droid Emotion, 7=Hull Alien, 8=Armory Factory bed, 9=Thrusters bed, 10=HVAC bed,
//!                         11=30mm Heavy MG burst, 12=Dark Dread Wave)
//!     4 = ForestFx       (0=Clean River bed, 1=Canopy Wind bed, 2=Rain on Leaves bed, 3=Songbird, 4=Night Owl,
//!                         5=Tree Creak, 6=Thunder, 7=Raven, 8=Wings, 9=Stag, 10=Night-Beast,
//!                         11=40m Sub-Canopy Leviathan, 12=Insectoid Swarm, 13=Sky-Leviathan, 14=Stalker Breath)
//!     5 = SampleGranular (Real user-loaded WAV/MP3 buffer / 4-grain Granular Cloud, pitched & 2D/3D spatialized!)
//!
//!   Per-Track Spatialization (`space_3d`):
//!     0 = 2D Studio Stereo (clean constant-power pan -1..+1, ideal for drums, bass, studio mixes)
//!     1 = 3D Spatial Audio (meters x/y/z, inverse-square distance rolloff, air HF absorption, binaural ITD,
//!                           elevation cues + live Motion Trajectories: Static/Orbit/Flyby/Sway/Figure-8!)
//!
//!   Per-Track Snapin FX:
//!     Filter (LP/BP/HP) + Wavefold/Overdrive + 12-Pole Hilbert Bode Frequency Shifter + Real-Time Auto-Tune
//!     + Shared Stereo Ping-Pong Tape Delay + Shared 3x FFT Convolution Reverb + Cosmic Shimmer + 3-Band Auto-Mixer!

use core::f32::consts::PI;
use crate::acoustic_instruments::{AcousticPluckVoice, BowedStringVoice, BrassHornVoice, ConcertGrandVoice, WoodwindFluteVoice};

use crate::combat_ambience::{
    ArmoryFactoryEngine, CombatBank, DarkDreadEngine, RainPlayer, ShipHvacNetwork, ShipThrusterArray,
    NUM_COMBAT_SLOTS, NUM_HVAC, NUM_THRUSTERS,
};
use crate::forest_scene::ForestSoundscape;
use crate::instruments::{BowedMetalRack, Instrument};
use crate::modular_synth::{AutoTuner, BodeFreqShifter, ModularStereoDelay, SampleGranularPlayer};
use crate::weapons_entities::{
    HeavyWeaponExtras, MetalCollisionEngine, RoamingDroidEngine, SingularityChoirEngine, StalkingAlienEngine,
};

const TAU: f32 = 2.0 * PI;
pub const MAX_TRACKS: usize = 12;
pub const MAX_EVENTS: usize = 1024;
const POLY_VOICES: usize = 6;
const ITD_BUF_LEN: usize = 64;

#[inline(always)]
fn clamp(x: f32, a: f32, b: f32) -> f32 {
    if !x.is_finite() { return a; }
    if x < a { a } else if x > b { b } else { x }
}

#[inline(always)]
fn midi_hz(m: f32) -> f32 { 440.0 * 2.0f32.powf((m - 69.0) / 12.0) }

#[derive(Clone, Copy)]
struct RngK(u32);
impl RngK {
    fn new(seed: u32) -> Self { Self(if seed == 0 { 0xC05E_1337 } else { seed }) }
    #[inline(always)] fn u32(&mut self) -> u32 {
        let mut x = self.0; x ^= x << 13; x ^= x >> 17; x ^= x << 5; self.0 = x; x
    }
    #[inline(always)] fn f(&mut self) -> f32 { (self.u32() as f32) * (1.0 / 4294967295.0) }
    #[inline(always)] fn s(&mut self) -> f32 { self.f() * 2.0 - 1.0 }
}

#[derive(Clone, Copy, Default)]
struct Svf1 { lp: f32, bp: f32 }
impl Svf1 {
    #[inline(always)]
    fn tick(&mut self, x: f32, hz: f32, q: f32, sr: f32) -> (f32, f32, f32) {
        let f = clamp(2.0 * (PI * clamp(hz, 24.0, sr * 0.42) / sr).sin(), 0.001, 0.94);
        let damp = clamp(1.0 / clamp(q, 0.5, 14.0), 0.06, 2.0);
        let hp = x - self.lp - damp * self.bp;
        self.bp = clamp(self.bp + f * hp, -6.0, 6.0);
        self.lp = clamp(self.lp + f * self.bp, -6.0, 6.0);
        (self.lp, self.bp, hp)
    }
}

/// 1-Voice Polyphonic Phase-Plant Synth Voice (6 voices per PolySynth track!)
#[derive(Clone, Default)]
struct PolyVoice {
    active: bool,
    midi: f32,
    vel: f32,
    age_s: f32,
    dur_s: f32,
    env: f32,
    ph1: f32,
    ph2: f32,
    ph_m: f32,
    flt: Svf1,
    violin: BowedStringVoice,
    piano: ConcertGrandVoice,
    brass: BrassHornVoice,
    flute: WoodwindFluteVoice,
    guitar: AcousticPluckVoice,
}

impl PolyVoice {
    fn start(&mut self, midi: f32, vel: f32, dur_s: f32) {
        self.active = true;
        self.midi = clamp(midi, 18.0, 112.0);
        self.vel = clamp(vel, 0.05, 1.5);
        self.age_s = 0.0;
        self.dur_s = dur_s.max(0.04);
        self.env = 0.001;
        self.ph1 = 0.0; self.ph2 = 0.17; self.ph_m = 0.0;
        let sd = (midi as u32).wrapping_mul(2654435761);
        self.violin.reset(sd); self.piano.reset(sd); self.brass.reset(); self.flute.reset(); self.guitar.pluck(vel, 0.55, sd);
    }

    #[inline(always)]
    fn tick(
        &mut self,
        voice_type: u32,
        atk: f32,
        rel: f32,
        fm_amt: f32,
        detune: f32,
        morph: f32,
        oct: f32,
        cut_hz: f32,
        q: f32,
        sr: f32,
    ) -> (f32, f32) {
        if !self.active { return (0.0, 0.0); }
        let dt = 1.0 / sr;
        self.age_s += dt;
        let atk_s = clamp(atk, 0.002, 2.5);
        let rel_s = clamp(rel, 0.025, 4.0);
        if self.age_s < self.dur_s {
            if self.age_s < atk_s {
                self.env += (1.0 - self.env) * (1.0 - (-dt / (atk_s * 0.35)).exp());
            } else {
                // Natural percussive/plucked decay for Rhodes/Bell/Harp; sustain for pads/leads!
                let sustain = match voice_type {
                    3 | 6 => 0.12,
                    4 => 0.38,
                    _ => 0.78,
                };
                let dec_tau = match voice_type {
                    6 => 0.28,
                    3 => 0.75,
                    4 => 0.95,
                    _ => 0.55,
                };
                self.env += (sustain - self.env) * (1.0 - (-dt / dec_tau).exp());
            }
        } else {
            self.env *= (-dt / (rel_s * 0.35)).exp();
            if self.env < 0.0004 {
                self.active = false;
                return (0.0, 0.0);
            }
        }

        let f = midi_hz(self.midi + oct * 12.0);
        let det = 1.0 + clamp(detune, 0.0, 1.0) * 0.014;
        self.ph1 = (self.ph1 + TAU * f * dt).rem_euclid(TAU);
        self.ph2 = (self.ph2 + TAU * f * det * dt).rem_euclid(TAU);
        let fm_ratio = match voice_type {
            3 => 2.756, // Inharmonic bell!
            4 => 2.0,   // Warm Rhodes tine!
            2 => 1.414, // Alien bio-vocal!
            _ => 2.0,
        };
        self.ph_m = (self.ph_m + TAU * f * fm_ratio * dt).rem_euclid(TAU);
        let fm = self.ph_m.sin() * clamp(fm_amt, 0.0, 1.5) * 3.6 * (0.35 + 0.65 * self.env);

        let wave = |ph: f32| -> f32 {
            let p = ph + fm;
            let u = (p / TAU).rem_euclid(1.0);
            match voice_type {
                0 => { // Analog Saw -> PWM
                    let saw = 2.0 * u - 1.0;
                    let pw = 0.18 + 0.64 * morph;
                    let sq = if u < pw { 1.0 } else { -1.0 };
                    saw * (1.0 - morph) + sq * morph
                }
                1 => { // Spectral Wavetable Pad/Strings
                    p.sin() * 0.62 + (p * 2.0).sin() * (0.26 + 0.20 * morph)
                        + (p * 3.0).sin() * (0.14 + 0.28 * morph)
                        + (p * 5.0).sin() * (0.20 * morph)
                }
                2 => { // Alien Bio-Vocal / Dark Choir
                    let glot = if u < (0.24 + 0.18 * morph) { (u / (0.24 + 0.18 * morph) * PI).sin() } else { -0.22 };
                    (glot * 0.78 + (p * 1.5).sin() * 0.35).tanh()
                }
                3 => { // Crystalline FM Bell
                    p.sin() * 0.58 + (p * 2.756).sin() * (0.32 + 0.25 * morph) + (p * 5.404).sin() * 0.22
                }
                4 => { // Warm Electric Rhodes / Studio Keys
                    let tine = (p * 3.0).sin() * 0.24 * (-self.age_s * 5.0).exp();
                    let body = p.sin() * 0.75 + (p * 2.0).sin() * 0.18;
                    (body + tine) * 0.92
                }
                5 => { // Deep Reese / Sub Bass
                    let s1 = 2.0 * u - 1.0;
                    let sub = (ph * 0.5).sin() * 0.78;
                    (sub + s1 * (0.25 + 0.45 * morph)).tanh()
                }
                _ => { // Plucked Harp / Arp
                    let bright = (-self.age_s * (4.0 + 6.0 * (1.0 - morph))).exp();
                    p.sin() * 0.65 + (p * 2.0).sin() * 0.28 * bright + (p * 3.0).sin() * 0.20 * bright
                }
            }
        };

        let (raw_l, raw_r) = match voice_type {
            7 => self.violin.tick(f, self.age_s, self.vel, morph, sr),
            8 => self.piano.tick(f, self.age_s, self.vel, morph, sr),
            9 => self.brass.tick(f, self.age_s, self.vel, morph, sr),
            10 => self.flute.tick(f, self.age_s, self.vel, morph, sr),
            11 => self.guitar.tick(f, morph, sr),
            _ => (wave(self.ph1), wave(self.ph2)),
        };
        let dyn_cut = clamp(cut_hz * (0.45 + 0.85 * self.env), 45.0, 16000.0);
        let (lp, _, _) = self.flt.tick(0.5 * (raw_l + raw_r), dyn_cut, q, sr);
        let diff = (raw_l - raw_r) * 0.28;
        let g = self.env * self.vel * 0.38;
        ((lp + diff) * g, (lp - diff) * g)
    }
}

/// Procedural Multi-Element Studio + Industrial Drum Kit!
struct DrumKitEngine {
    kick_env: f32, kick_ph: f32, kick_p_env: f32,
    snare_env: f32, snare_ph: f32,
    clap_env: f32, clap_t: f32,
    hat_env: f32, hat_dec: f32,
    tom_env: f32, tom_ph: f32, tom_hz: f32,
    anvil_env: f32, anvil_ph1: f32, anvil_ph2: f32,
    boom_env: f32, boom_ph: f32,
    flt_hat: Svf1,
    flt_sn: Svf1,
    rng: RngK,
    sr: f32,
}

impl DrumKitEngine {
    fn new(sr: f32) -> Self {
        Self {
            kick_env: 0.0, kick_ph: 0.0, kick_p_env: 0.0,
            snare_env: 0.0, snare_ph: 0.0,
            clap_env: 0.0, clap_t: 0.0,
            hat_env: 0.0, hat_dec: 0.045,
            tom_env: 0.0, tom_ph: 0.0, tom_hz: 110.0,
            anvil_env: 0.0, anvil_ph1: 0.0, anvil_ph2: 0.0,
            boom_env: 0.0, boom_ph: 0.0,
            flt_hat: Svf1::default(), flt_sn: Svf1::default(),
            rng: RngK::new(0xD801_7721), sr: sr.max(8000.0),
        }
    }

    fn trigger(&mut self, note: u32, vel: f32) {
        let v = clamp(vel, 0.1, 1.5);
        match note {
            35 | 36 => { self.kick_env = v * 1.15; self.kick_p_env = 1.0; self.kick_ph = 0.0; }
            38 | 40 => { self.snare_env = v * 1.05; self.snare_ph = 0.0; }
            39 => { self.clap_env = v; self.clap_t = 0.0; }
            42 | 44 => { self.hat_env = v * 0.72; self.hat_dec = 0.045; }
            46 => { self.hat_env = v * 0.85; self.hat_dec = 0.26; }
            49 | 51 => { self.hat_env = v * 0.95; self.hat_dec = 0.75; }
            41 | 43 | 45 => { self.tom_env = v; self.tom_hz = 92.0; self.tom_ph = 0.0; }
            47 | 48 | 50 => { self.tom_env = v; self.tom_hz = 148.0; self.tom_ph = 0.0; }
            56 | 60 => { self.anvil_env = v * 0.95; self.anvil_ph1 = 0.0; self.anvil_ph2 = 0.0; }
            _ => { self.boom_env = v * 1.2; self.boom_ph = 0.0; }
        }
    }

    #[inline(always)]
    fn tick(&mut self) -> (f32, f32) {
        let dt = 1.0 / self.sr;
        let mut l = 0.0f32;
        let mut r = 0.0f32;

        if self.kick_env > 0.0005 {
            let hz = 44.0 + 135.0 * self.kick_p_env * self.kick_p_env;
            self.kick_ph = (self.kick_ph + TAU * hz * dt).rem_euclid(TAU);
            let k = (self.kick_ph.sin() * 1.45).tanh() * self.kick_env;
            self.kick_env *= (-dt / 0.22).exp();
            self.kick_p_env *= (-dt / 0.032).exp();
            l += k * 0.82; r += k * 0.82;
        }
        if self.snare_env > 0.0005 {
            self.snare_ph = (self.snare_ph + TAU * 188.0 * dt).rem_euclid(TAU);
            let (_, bp, hp) = self.flt_sn.tick(self.rng.s(), 1950.0, 1.4, self.sr);
            let sn = (self.snare_ph.sin() * 0.55 + (bp + hp * 0.65) * 0.95) * self.snare_env;
            self.snare_env *= (-dt / 0.115).exp();
            l += sn * 0.62; r += sn * 0.62;
        }
        if self.clap_env > 0.0005 {
            self.clap_t += dt;
            let burst = if self.clap_t < 0.032 { (self.clap_t * 320.0).sin().abs() } else { 1.0 };
            let (_, bp, _) = self.flt_sn.tick(self.rng.s(), 1350.0, 2.2, self.sr);
            let cl = bp * burst * self.clap_env * 0.9;
            self.clap_env *= (-dt / 0.14).exp();
            l += cl * 0.55; r += cl * 0.62;
        }
        if self.hat_env > 0.0005 {
            let (_, _, hp) = self.flt_hat.tick(self.rng.s(), 7400.0, 1.2, self.sr);
            let h = hp * self.hat_env * 0.48;
            self.hat_env *= (-dt / self.hat_dec).exp();
            l += h * 0.72; r += h * 0.58;
        }
        if self.tom_env > 0.0005 {
            self.tom_ph = (self.tom_ph + TAU * self.tom_hz * (1.0 + 0.45 * self.tom_env) * dt).rem_euclid(TAU);
            let t = self.tom_ph.sin() * self.tom_env * 0.65;
            self.tom_env *= (-dt / 0.19).exp();
            l += t * 0.75; r += t * 0.52;
        }
        if self.anvil_env > 0.0005 {
            self.anvil_ph1 = (self.anvil_ph1 + TAU * 542.0 * dt).rem_euclid(TAU);
            self.anvil_ph2 = (self.anvil_ph2 + TAU * 1492.0 * dt).rem_euclid(TAU);
            let a = (self.anvil_ph1.sin() * 0.6 + self.anvil_ph2.sin() * 0.5 + (self.anvil_ph1 * 2.71).sin() * 0.35) * self.anvil_env;
            self.anvil_env *= (-dt / 0.36).exp();
            l += a * 0.42; r += a * 0.55;
        }
        if self.boom_env > 0.0005 {
            self.boom_ph = (self.boom_ph + TAU * (36.0 + 48.0 * self.boom_env) * dt).rem_euclid(TAU);
            let b = (self.boom_ph.sin() * 1.6).tanh() * self.boom_env;
            self.boom_env *= (-dt / 0.95).exp();
            l += b * 0.85; r += b * 0.85;
        }
        (l, r)
    }
}

/// 3D Binaural ITD + Air-Absorption + Inverse-Square Distance Panner!
struct Spatial3DUnit {
    itd_l: [f32; ITD_BUF_LEN],
    itd_r: [f32; ITD_BUF_LEN],
    w: usize,
    air_lp_l: f32,
    air_lp_r: f32,
    sr: f32,
}

impl Spatial3DUnit {
    fn new(sr: f32) -> Self {
        Self { itd_l: [0.0; ITD_BUF_LEN], itd_r: [0.0; ITD_BUF_LEN], w: 0, air_lp_l: 0.0, air_lp_r: 0.0, sr: sr.max(8000.0) }
    }

    #[inline(always)]
    fn process(&mut self, in_l: f32, in_r: f32, x: f32, y: f32, z: f32) -> (f32, f32, f32) {
        let dist = (x * x + y * y + z * z).sqrt().max(0.8);
        let az = x.atan2(z.abs().max(0.15)); // -PI/2 .. +PI/2
        let pan = clamp(az / (PI * 0.5), -1.0, 1.0);
        let gain_dist = clamp(2.8 / (2.0 + dist * 0.65), 0.14, 1.25);

        // Air HF absorption over distance (highs attenuate faster than lows!)
        let air_hz = clamp(15000.0 / (1.0 + dist * 0.16), 950.0, 15000.0);
        let a = clamp(TAU * air_hz / (TAU * air_hz + self.sr), 0.02, 0.96);
        let mono = 0.5 * (in_l + in_r);
        let spread = clamp(1.0 / (1.0 + dist * 0.25), 0.15, 1.0);
        let sl = mono * (1.0 - spread) + in_l * spread;
        let sr_sig = mono * (1.0 - spread) + in_r * spread;
        self.air_lp_l += a * (sl - self.air_lp_l);
        self.air_lp_r += a * (sr_sig - self.air_lp_r);

        // Constant-power stereo pan + head-shadow ILD + binaural ITD (up to 0.62ms!)
        let angle = (pan + 1.0) * 0.25 * PI;
        let gl = angle.cos() * gain_dist;
        let gr = angle.sin() * gain_dist;

        self.itd_l[self.w] = self.air_lp_l * gl;
        self.itd_r[self.w] = self.air_lp_r * gr;
        let itd_s = (pan.abs() * 0.00062 * self.sr).min((ITD_BUF_LEN - 2) as f32) as usize;
        let dl = if pan > 0.0 { itd_s } else { 0 };
        let dr = if pan < 0.0 { itd_s } else { 0 };
        let out_l = self.itd_l[(self.w + ITD_BUF_LEN - dl) % ITD_BUF_LEN];
        let out_r = self.itd_r[(self.w + ITD_BUF_LEN - dr) % ITD_BUF_LEN];
        self.w = (self.w + 1) % ITD_BUF_LEN;
        // Distance-proportional reverb send boost (far sources live deeper in space!)
        let dist_rev = clamp(0.25 + dist * 0.045, 0.25, 1.2);
        (out_l, out_r, dist_rev)
    }
}

#[derive(Clone, Copy)]
pub struct ComposerEvent {
    pub track: u8,
    pub beat: f32,
    pub dur: f32,
    pub note: f32, // MIDI note for PolySynth/DrumKit/Sample, OR preset/trigger kind for Bowed/Ship/Forest!
    pub vel: f32,
}

pub struct ComposerTrack {
    pub active: bool,
    pub engine: u8,       // 0=PolySynth, 1=DrumKit, 2=BowedMetal, 3=ShipFx, 4=ForestFx, 5=SampleGranular
    pub voice: u8,        // Sub-preset / voice archetype
    pub vol: f32,
    pub pan: f32,         // 2D pan (-1..+1)
    pub space_3d: bool,   // false=2D Studio, true=3D Spatial
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub motion: u8,       // 0=Static, 1=Orbit, 2=Flyby, 3=Sway, 4=Figure-8
    pub motion_spd: f32,
    pub motion_rad: f32,
    pub cur_x: f32,
    pub cur_z: f32,
    // Synth/Env params
    pub atk: f32,
    pub rel: f32,
    pub fm: f32,
    pub detune: f32,
    pub morph: f32,
    pub oct: f32,
    // Per-Track Snapin FX
    pub cutoff: f32,
    pub q: f32,
    pub drive: f32,
    pub bode_hz: f32,
    pub bode_mix: f32,
    pub autotune_amt: f32,
    pub autotune_scale: u8,
    pub delay_send: f32,
    pub rev_send: f32,
    pub mute: bool,
    pub solo: bool,
    // Internal DSP state
    voices: Vec<PolyVoice>,
    next_v: usize,
    drums: DrumKitEngine,
    flt_l: Svf1,
    flt_r: Svf1,
    bode_l: BodeFreqShifter,
    bode_r: BodeFreqShifter,
    autotune: AutoTuner,
    spatial: Spatial3DUnit,
    sample_pitch: f32,
    bed_level: f32,
    bed_kind: u8,
    mg_timer: f32,
}

impl ComposerTrack {
    fn new(sr: f32) -> Self {
        Self {
            active: false, engine: 0, voice: 0, vol: 0.78, pan: 0.0,
            space_3d: false, x: 0.0, y: 0.0, z: 3.0,
            motion: 0, motion_spd: 0.35, motion_rad: 5.0, cur_x: 0.0, cur_z: 3.0,
            atk: 0.02, rel: 0.65, fm: 0.18, detune: 0.22, morph: 0.42, oct: 0.0,
            cutoff: 4800.0, q: 1.2, drive: 0.12, bode_hz: 0.0, bode_mix: 0.0,
            autotune_amt: 0.0, autotune_scale: 1, delay_send: 0.20, rev_send: 0.42,
            mute: false, solo: false,
            voices: vec![PolyVoice::default(); POLY_VOICES], next_v: 0,
            drums: DrumKitEngine::new(sr),
            flt_l: Svf1::default(), flt_r: Svf1::default(),
            bode_l: BodeFreqShifter::new(sr), bode_r: BodeFreqShifter::new(sr),
            autotune: AutoTuner::new(sr),
            spatial: Spatial3DUnit::new(sr),
            sample_pitch: 1.0, bed_level: 0.0, bed_kind: 0, mg_timer: 0.0,
        }
    }

    fn trigger_note(&mut self, note: f32, vel: f32, dur_s: f32) {
        match self.engine {
            0 => {
                let v = self.next_v;
                self.next_v = (self.next_v + 1) % POLY_VOICES;
                self.voices[v].start(note, vel, dur_s);
            }
            1 => self.drums.trigger(note.round() as u32, vel),
            5 => {
                self.sample_pitch = 2.0f32.powf((note - 60.0) / 12.0);
                self.bed_level = clamp(vel, 0.1, 1.5);
            }
            _ => {}
        }
    }
}

pub struct ComposerEngine {
    pub bpm: f32,
    pub loop_beats: f32,
    pub playing: bool,
    pub cur_beat: f32,
    pub time_s: f32,
    pub tracks: Vec<ComposerTrack>,
    pub events: Vec<ComposerEvent>,
    pub track_pos_xy: [f32; MAX_TRACKS * 2], // Normalized 0..1 stage coords for UI!
    // Shared Ship, Forest, Bowed-Metal & Delay engines callable from ANY track!
    pub bowed_rack: BowedMetalRack,
    pub metal_col: MetalCollisionEngine,
    pub gravity_fold: SingularityChoirEngine,
    pub combat: CombatBank,
    pub weapon_x: HeavyWeaponExtras,
    pub droid: RoamingDroidEngine,
    pub alien: StalkingAlienEngine,
    pub armory: ArmoryFactoryEngine,
    pub thrusters: ShipThrusterArray,
    pub hvac: ShipHvacNetwork,
    pub dread: DarkDreadEngine,
    pub rain: RainPlayer,
    pub forest: ForestSoundscape,
    pub delay: ModularStereoDelay,
    pub delay_time_ms: f32,
    pub delay_fb: f32,
    pub sr: f32,
}

impl ComposerEngine {
    pub fn new(sr: f32) -> Self {
        let s = sr.max(8000.0);
        let mut tracks = Vec::with_capacity(MAX_TRACKS);
        for _ in 0..MAX_TRACKS { tracks.push(ComposerTrack::new(s)); }
        let mut eng = Self {
            bpm: 112.0, loop_beats: 32.0, playing: true, cur_beat: 0.0, time_s: 0.0,
            tracks, events: Vec::with_capacity(256),
            track_pos_xy: [0.5; MAX_TRACKS * 2],
            bowed_rack: BowedMetalRack::new(s),
            metal_col: MetalCollisionEngine::new(s),
            gravity_fold: SingularityChoirEngine::new(s),
            combat: CombatBank::new(s),
            weapon_x: HeavyWeaponExtras::new(s),
            droid: RoamingDroidEngine::new(s),
            alien: StalkingAlienEngine::new(s),
            armory: ArmoryFactoryEngine::new(s),
            thrusters: ShipThrusterArray::new(s),
            hvac: ShipHvacNetwork::new(s),
            dread: DarkDreadEngine::new(s),
            rain: RainPlayer::new(s),
            forest: ForestSoundscape::new(s),
            delay: ModularStereoDelay::new(s),
            delay_time_ms: 360.0, delay_fb: 0.44, sr: s,
        };
        eng.load_preset(0); // Ready to play immediately!
        eng
    }

    pub fn reset(&mut self, bpm: f32, loop_beats: f32) {
        self.bpm = clamp(bpm, 30.0, 240.0);
        self.loop_beats = clamp(loop_beats, 4.0, 512.0);
        self.cur_beat = 0.0;
        self.time_s = 0.0;
        self.events.clear();
        for t in &mut self.tracks {
            t.active = false;
            t.mute = false;
            t.solo = false;
            t.bed_level = 0.0;
            t.mg_timer = 0.0;
            for v in &mut t.voices { v.active = false; }
        }
    }

    pub fn set_track(
        &mut self,
        idx: usize,
        engine: u8,
        voice: u8,
        vol: f32,
        pan: f32,
        space_3d: bool,
        x: f32,
        y: f32,
        z: f32,
        motion: u8,
        motion_spd: f32,
        motion_rad: f32,
    ) {
        if idx >= MAX_TRACKS { return; }
        let t = &mut self.tracks[idx];
        t.active = true;
        t.engine = engine;
        t.voice = voice;
        t.vol = clamp(vol, 0.0, 1.8);
        t.pan = clamp(pan, -1.0, 1.0);
        t.space_3d = space_3d;
        t.x = clamp(x, -30.0, 30.0);
        t.y = clamp(y, -15.0, 15.0);
        t.z = clamp(z, -30.0, 30.0);
        t.motion = motion;
        t.motion_spd = clamp(motion_spd, 0.02, 4.0);
        t.motion_rad = clamp(motion_rad, 0.5, 20.0);
        // Continuous ambience beds auto-engage when their voice is a bed!
        if engine == 3 && (voice == 8 || voice == 9 || voice == 10 || voice == 12) {
            t.bed_level = t.vol; t.bed_kind = voice;
        } else if engine == 4 && voice <= 2 {
            t.bed_level = t.vol; t.bed_kind = voice;
        } else if engine == 5 {
            t.bed_level = t.vol;
        } else {
            t.bed_level = 0.0;
        }
    }

    pub fn set_track_fx(
        &mut self,
        idx: usize,
        cutoff: f32,
        q: f32,
        drive: f32,
        bode_hz: f32,
        bode_mix: f32,
        autotune_amt: f32,
        autotune_scale: u8,
        delay_send: f32,
        rev_send: f32,
        mute: bool,
        solo: bool,
    ) {
        if idx >= MAX_TRACKS { return; }
        let t = &mut self.tracks[idx];
        t.cutoff = clamp(cutoff, 45.0, 16000.0);
        t.q = clamp(q, 0.5, 12.0);
        t.drive = clamp(drive, 0.0, 1.0);
        t.bode_hz = clamp(bode_hz, -1500.0, 1500.0);
        t.bode_mix = clamp(bode_mix, 0.0, 1.0);
        t.autotune_amt = clamp(autotune_amt, 0.0, 1.0);
        t.autotune_scale = autotune_scale % 7;
        t.delay_send = clamp(delay_send, 0.0, 1.2);
        t.rev_send = clamp(rev_send, 0.0, 1.5);
        t.mute = mute;
        t.solo = solo;
    }

    pub fn set_track_env(&mut self, idx: usize, atk: f32, rel: f32, fm: f32, detune: f32, morph: f32, oct: f32) {
        if idx >= MAX_TRACKS { return; }
        let t = &mut self.tracks[idx];
        t.atk = clamp(atk, 0.002, 2.5);
        t.rel = clamp(rel, 0.02, 4.0);
        t.fm = clamp(fm, 0.0, 1.5);
        t.detune = clamp(detune, 0.0, 1.0);
        t.morph = clamp(morph, 0.0, 1.0);
        t.oct = clamp(oct, -3.0, 3.0);
    }

    pub fn add_event(&mut self, track: u8, beat: f32, dur: f32, note: f32, vel: f32) {
        if (track as usize) >= MAX_TRACKS || self.events.len() >= MAX_EVENTS { return; }
        self.events.push(ComposerEvent {
            track,
            beat: beat.max(0.0),
            dur: dur.max(0.05),
            note,
            vel: clamp(vel, 0.05, 1.5),
        });
    }

    pub fn trigger_track_event(&mut self, track_idx: usize, note: f32, vel: f32, dur_beats: f32) {
        if track_idx >= MAX_TRACKS { return; }
        let eng = self.tracks[track_idx].engine;
        let dur_s = dur_beats * (60.0 / self.bpm.max(30.0));
        match eng {
            0 | 1 | 5 => self.tracks[track_idx].trigger_note(note, vel, dur_s),
            2 => {
                let k = note.round() as usize;
                if k < 10 {
                    self.bowed_rack.trigger_preset(k, vel, 0.85);
                } else if k == 10 {
                    let p10 = [0.78, 72.0, 0.72, 0.62, 0.78, 0.65, 0.78, 0.55, 0.72, 0.55];
                    self.metal_col.trigger(vel, Some(0.82), &p10);
                } else {
                    self.gravity_fold.trigger(vel);
                }
            }
            3 => {
                let k = note.round() as u8;
                match k {
                    0 => { self.combat.trigger(0, vel); self.weapon_x.trigger_reload(0); }
                    1 => { self.combat.trigger(4, vel); self.weapon_x.trigger_reload(1); }
                    2 => { self.combat.trigger(1, vel); self.weapon_x.trigger_plasma_lance(vel); }
                    3 => self.combat.trigger(2, vel),
                    4 => self.combat.trigger(3, vel),
                    5 => self.combat.trigger(5, vel),
                    6 => self.droid.trigger_emotion(None),
                    7 => self.alien.trigger_vocal(None),
                    11 => self.tracks[track_idx].mg_timer = dur_s.max(0.35),
                    _ => self.combat.trigger(0, vel),
                }
            }
            4 => {
                let k = note.round() as u8;
                if k >= 3 {
                    // Maps 3..14 -> forest_scene trigger kinds 0..11 (including Huge Alien Leviathans 8..11!)
                    self.forest.trigger(k - 3, vel);
                }
            }
            _ => {}
        }
    }

    /// 5 Built-In Full Songs & 3D/2D Soundscapes Showcasing ALL Engine Capabilities!
    pub fn load_preset(&mut self, id: u32) {
        match id {
            0 => {
                // 0: DREADNOUGHT ORBITAL BATTLE (3D Hybrid Song + Spacegame Combat!)
                self.reset(116.0, 32.0);
                // Track 0: 2D Punchy Drum Kit
                self.set_track(0, 1, 0, 0.92, 0.0, false, 0.0, 0.0, 2.0, 0, 0.2, 3.0);
                self.set_track_fx(0, 12000.0, 0.9, 0.22, 0.0, 0.0, 0.0, 1, 0.08, 0.24, false, false);
                // Track 1: 2D Deep Reese Sub Bass
                self.set_track(1, 0, 5, 0.85, 0.0, false, 0.0, 0.0, 2.0, 0, 0.2, 3.0);
                self.set_track_env(1, 0.015, 0.45, 0.25, 0.28, 0.55, 0.0);
                self.set_track_fx(1, 780.0, 1.8, 0.32, 0.0, 0.0, 0.0, 1, 0.06, 0.18, false, false);
                // Track 2: 3D Orbiting Dark Spectral Choir Pad
                self.set_track(2, 0, 1, 0.65, 0.0, true, 0.0, 1.2, 5.5, 1, 0.22, 6.5);
                self.set_track_env(2, 0.35, 1.8, 0.18, 0.35, 0.62, 0.0);
                self.set_track_fx(2, 2800.0, 1.4, 0.14, 0.0, 0.0, 0.0, 1, 0.35, 0.92, false, false);
                // Track 3: 3D Swaying Crystalline FM Arp Lead
                self.set_track(3, 0, 3, 0.62, 0.25, true, 2.5, 0.8, 3.5, 3, 0.55, 4.5);
                self.set_track_env(3, 0.008, 0.72, 0.42, 0.18, 0.58, 0.0);
                self.set_track_fx(3, 6200.0, 1.6, 0.15, 14.0, 0.18, 0.0, 1, 0.48, 0.78, false, false);
                // Track 4: 3D Bowed Titanium Hull Collision & Gravity Fold Drops!
                self.set_track(4, 2, 0, 0.85, 0.0, true, -4.5, -0.5, 6.0, 1, 0.16, 7.0);
                self.set_track_fx(4, 5200.0, 1.1, 0.28, -22.0, 0.24, 0.0, 1, 0.22, 0.95, false, false);
                // Track 5: 3D Orbiting Ship Railguns, Plasma Lasers & Droid Beeps!
                self.set_track(5, 3, 1, 0.78, 0.0, true, 5.0, 1.0, 5.0, 2, 0.30, 8.0);
                self.set_track_fx(5, 7800.0, 1.0, 0.18, 0.0, 0.0, 0.0, 1, 0.25, 0.82, false, false);

                // 32-beat Drum groove + Industrial Anvils
                for bar in 0..8 {
                    let b = (bar * 4) as f32;
                    self.add_event(0, b + 0.0, 0.25, 36.0, 1.0);
                    self.add_event(0, b + 1.5, 0.25, 36.0, 0.78);
                    self.add_event(0, b + 2.0, 0.25, 38.0, 0.95);
                    self.add_event(0, b + 3.0, 0.25, 36.0, 0.85);
                    if bar % 2 == 1 { self.add_event(0, b + 3.5, 0.25, 56.0, 0.80); }
                    for s in 0..8 {
                        self.add_event(0, b + s as f32 * 0.5, 0.15, if s % 4 == 2 { 46.0 } else { 42.0 }, if s % 2 == 0 { 0.65 } else { 0.38 });
                    }
                }
                // Dark D-Phrygian Bassline + Chords
                let roots = [38.0, 38.0, 39.0, 36.0, 38.0, 38.0, 41.0, 39.0];
                for (bar, &rt) in roots.iter().enumerate() {
                    let b = (bar * 4) as f32;
                    self.add_event(1, b, 1.8, rt, 0.95);
                    self.add_event(1, b + 2.0, 1.8, rt, 0.85);
                    // Pad triad
                    self.add_event(2, b, 3.8, rt + 12.0, 0.72);
                    self.add_event(2, b, 3.8, rt + 19.0, 0.68);
                    self.add_event(2, b, 3.8, rt + 22.0, 0.62);
                    // FM Arp motif
                    let arp = [rt + 24.0, rt + 27.0, rt + 31.0, rt + 29.0, rt + 31.0, rt + 34.0, rt + 31.0, rt + 27.0];
                    for (k, &n) in arp.iter().enumerate() {
                        self.add_event(3, b + k as f32 * 0.5, 0.4, n, 0.68);
                    }
                }
                // Dramatic Ship Combat + Bowed Collision + Gravity Fold Events!
                self.add_event(4, 0.0, 2.0, 10.0, 0.92);  // Huge Metal Collision on bar 1
                self.add_event(4, 16.0, 2.0, 11.0, 1.0);  // Singularity Gravity Fold on bar 5
                self.add_event(4, 24.0, 2.0, 2.0, 0.88);  // Bowed-Metal Dread Horn
                self.add_event(5, 4.0, 1.0, 1.0, 0.90);   // Railgun + Sabot
                self.add_event(5, 12.0, 1.0, 2.0, 0.88);  // Plasma Laser
                self.add_event(5, 20.0, 1.0, 0.0, 0.95);  // 155mm Cannon + Autoloader
                self.add_event(5, 28.0, 1.0, 6.0, 0.85);  // Droid Beep
            }
            1 => {
                // 1: ENCHANTED DARK ALIEN FOREST SYMPHONY (3D Organic Ambience + Auto-Tuned Choir + Huge Leviathan!)
                self.reset(74.0, 32.0);
                // Track 0: 3D Clean Babbling River
                self.set_track(0, 4, 0, 0.82, 0.0, true, -4.2, -0.5, 3.2, 0, 0.1, 2.0);
                self.set_track_fx(0, 11000.0, 0.8, 0.0, 0.0, 0.0, 0.0, 1, 0.12, 0.58, false, false);
                // Track 1: 3D Canopy Wind & Leaves
                self.set_track(1, 4, 1, 0.76, 0.0, true, 3.8, 2.5, 4.5, 3, 0.14, 5.0);
                self.set_track_fx(1, 8500.0, 0.8, 0.0, 0.0, 0.0, 0.0, 1, 0.10, 0.72, false, false);
                // Track 2: 3D Roaming Birds, Owls, Frogs & 40m Huge Alien Leviathans!
                self.set_track(2, 4, 11, 0.92, 0.0, true, 5.5, 1.2, 6.0, 1, 0.18, 8.5);
                self.set_track_fx(2, 9200.0, 0.9, 0.08, 0.0, 0.0, 0.0, 1, 0.25, 0.95, false, false);
                // Track 3: 3D Ethereal Auto-Tuned Alien Choir (Phrygian!)
                self.set_track(3, 0, 2, 0.68, 0.0, true, 0.0, 1.8, 5.0, 4, 0.15, 5.0);
                self.set_track_env(3, 0.55, 2.4, 0.16, 0.30, 0.45, 0.0);
                self.set_track_fx(3, 3200.0, 1.5, 0.10, 0.0, 0.0, 0.82, 4, 0.42, 1.15, false, false);
                // Track 4: 2D/3D Plucked Harp Melody
                self.set_track(4, 0, 6, 0.64, -0.25, true, -2.2, 0.5, 3.0, 3, 0.25, 3.5);
                self.set_track_env(4, 0.008, 1.6, 0.12, 0.15, 0.65, 0.0);
                self.set_track_fx(4, 7200.0, 1.0, 0.05, 0.0, 0.0, 0.0, 1, 0.52, 1.05, false, false);
                // Track 5: Deep Sub-Bass Earth Drone
                self.set_track(5, 0, 5, 0.62, 0.0, false, 0.0, 0.0, 2.0, 0, 0.1, 2.0);
                self.set_track_env(5, 0.8, 2.8, 0.08, 0.22, 0.20, 0.0);
                self.set_track_fx(5, 420.0, 1.2, 0.12, 0.0, 0.0, 0.0, 1, 0.10, 0.65, false, false);

                let chords = [[50.0, 57.0, 61.0], [48.0, 55.0, 60.0], [46.0, 53.0, 57.0], [45.0, 52.0, 57.0]];
                for (i, ch) in chords.iter().enumerate() {
                    let b = (i * 8) as f32;
                    self.add_event(5, b, 7.6, ch[0] - 12.0, 0.85);
                    for &n in ch { self.add_event(3, b, 7.4, n, 0.65); }
                    let mel = [ch[2] + 12.0, ch[1] + 12.0, ch[2] + 12.0, ch[0] + 24.0, ch[1] + 12.0, ch[2] + 12.0];
                    for (k, &m) in mel.iter().enumerate() {
                        self.add_event(4, b + k as f32 * 1.25, 1.2, m, 0.72);
                    }
                }
                // Organic Forest Wildlife + 40m Huge Alien Leviathans!
                self.add_event(2, 1.0, 1.0, 3.0, 0.90);   // Songbird
                self.add_event(2, 6.0, 1.0, 4.0, 0.88);   // Night Owl
                self.add_event(2, 10.0, 2.0, 11.0, 0.98); // 40m Sub-Canopy Leviathan!
                self.add_event(2, 16.0, 1.0, 6.0, 0.85);  // Rolling Forest Thunder
                self.add_event(2, 20.0, 1.5, 12.0, 0.88); // Insectoid Carapace Swarm
                self.add_event(2, 25.0, 2.0, 13.0, 0.95); // Abyssal Sky-Leviathan!
                self.add_event(2, 29.0, 1.0, 8.0, 0.85);  // Wing Flutter
            }
            2 => {
                // 2: CYBERPUNK HYPER-FM GROOVE (2D Studio Track!)
                self.reset(128.0, 16.0);
                self.set_track(0, 1, 0, 0.98, 0.0, false, 0.0, 0.0, 2.0, 0, 0.2, 2.0);
                self.set_track_fx(0, 14000.0, 0.9, 0.26, 0.0, 0.0, 0.0, 1, 0.06, 0.18, false, false);
                self.set_track(1, 0, 0, 0.88, 0.0, false, 0.0, 0.0, 2.0, 0, 0.2, 2.0);
                self.set_track_env(1, 0.004, 0.22, 0.72, 0.16, 0.35, 0.0);
                self.set_track_fx(1, 1450.0, 5.2, 0.58, 0.0, 0.0, 0.0, 1, 0.14, 0.16, false, false);
                self.set_track(2, 0, 3, 0.68, -0.45, false, 0.0, 0.0, 2.0, 0, 0.2, 2.0);
                self.set_track_env(2, 0.005, 0.35, 0.48, 0.22, 0.72, 0.0);
                self.set_track_fx(2, 8200.0, 1.8, 0.18, 28.0, 0.22, 0.0, 1, 0.45, 0.52, false, false);
                self.set_track(3, 0, 2, 0.72, 0.38, false, 0.0, 0.0, 2.0, 0, 0.2, 2.0);
                self.set_track_env(3, 0.02, 0.48, 0.30, 0.24, 0.58, 0.0);
                self.set_track_fx(3, 4200.0, 2.2, 0.32, 0.0, 0.0, 0.90, 1, 0.38, 0.55, false, false);

                let bass = [36.0, 36.0, 48.0, 36.0, 39.0, 36.0, 43.0, 41.0];
                let lead = [60.0, 63.0, 67.0, 70.0, 67.0, 65.0, 63.0, 62.0];
                for bar in 0..4 {
                    let b = (bar * 4) as f32;
                    for s in 0..4 {
                        self.add_event(0, b + s as f32, 0.2, 36.0, 1.0);
                        if s == 1 || s == 3 { self.add_event(0, b + s as f32, 0.2, 38.0, 0.92); self.add_event(0, b + s as f32, 0.2, 39.0, 0.65); }
                        self.add_event(0, b + s as f32 + 0.5, 0.15, 46.0, 0.70);
                    }
                    for k in 0..8 {
                        self.add_event(1, b + k as f32 * 0.5, 0.38, bass[(k + bar) % 8], 0.90);
                        self.add_event(2, b + k as f32 * 0.5, 0.30, lead[k] + 12.0, 0.62);
                    }
                    self.add_event(3, b + 0.5, 1.2, lead[bar * 2], 0.82);
                    self.add_event(3, b + 2.5, 1.2, lead[bar * 2 + 1], 0.78);
                }
            }
            3 => {
                // 3: MIDNIGHT RAIN & COSMIC RHODES (2D/3D Hybrid Chill!)
                self.reset(82.0, 16.0);
                // Track 0: 3D Organic Rain on Leaves
                self.set_track(0, 4, 2, 0.85, 0.0, true, 0.0, 3.0, 3.5, 0, 0.1, 2.0);
                self.set_track_fx(0, 9500.0, 0.7, 0.0, 0.0, 0.0, 0.0, 1, 0.10, 0.65, false, false);
                // Track 1: 2D Warm Electric Rhodes Chords
                self.set_track(1, 0, 4, 0.82, -0.15, false, 0.0, 0.0, 2.0, 0, 0.2, 2.0);
                self.set_track_env(1, 0.012, 1.8, 0.16, 0.14, 0.35, 0.0);
                self.set_track_fx(1, 3800.0, 1.0, 0.14, 0.0, 0.0, 0.0, 1, 0.36, 0.82, false, false);
                // Track 2: 2D Soft Lo-Fi Beat
                self.set_track(2, 1, 0, 0.65, 0.0, false, 0.0, 0.0, 2.0, 0, 0.2, 2.0);
                self.set_track_fx(2, 4600.0, 0.8, 0.12, 0.0, 0.0, 0.0, 1, 0.08, 0.35, false, false);
                // Track 3: 3D Distant Thunder & Owl
                self.set_track(3, 4, 6, 0.78, 0.0, true, 7.0, 3.5, 8.0, 3, 0.12, 6.0);
                self.set_track_fx(3, 3500.0, 0.8, 0.0, 0.0, 0.0, 0.0, 1, 0.20, 1.10, false, false);

                let jazz = [
                    [53.0, 57.0, 60.0, 64.0], // Fmaj7
                    [52.0, 55.0, 59.0, 62.0], // Em7
                    [50.0, 53.0, 57.0, 60.0], // Dm7
                    [48.0, 52.0, 55.0, 59.0], // Cmaj7
                ];
                for (bar, ch) in jazz.iter().enumerate() {
                    let b = (bar * 4) as f32;
                    for (j, &n) in ch.iter().enumerate() {
                        self.add_event(1, b + j as f32 * 0.06, 3.6, n, 0.72);
                    }
                    self.add_event(2, b, 0.25, 36.0, 0.85);
                    self.add_event(2, b + 2.0, 0.25, 38.0, 0.68);
                    self.add_event(2, b + 2.75, 0.25, 36.0, 0.62);
                    for s in 0..8 { self.add_event(2, b + s as f32 * 0.5, 0.12, 42.0, 0.38); }
                }
                self.add_event(3, 2.0, 2.0, 6.0, 0.85); // Rolling Thunder
                self.add_event(3, 11.0, 1.5, 4.0, 0.72); // Night Owl
            }
            5 => {
                // 5: NORDIC REQUIEM — Concert Grand Piano, Stradivarius Solo Violin, Deep Cello & 3D String Section!
                self.reset(76.0, 32.0);
                // Track 0: Concert Grand Piano (Arpeggio & Chords)
                self.set_track(0, 0, 8, 0.92, -0.18, true, -2.2, 0.2, 3.2, 0, 0.1, 2.0);
                self.set_track_env(0, 0.004, 2.4, 0.0, 0.1, 0.45, 0.0);
                self.set_track_fx(0, 12500.0, 0.8, 0.04, 0.0, 0.0, 0.0, 1, 0.18, 0.95, false, false);
                // Track 1: Stradivarius Solo Violin (Soaring Melody!)
                self.set_track(1, 0, 7, 0.88, 0.22, true, 1.8, 0.5, 2.6, 3, 0.12, 1.5);
                self.set_track_env(1, 0.18, 1.2, 0.0, 0.1, 0.12, 0.0);
                self.set_track_fx(1, 11500.0, 0.8, 0.02, 0.0, 0.0, 0.0, 1, 0.22, 1.15, false, false);
                // Track 2: 3D Lush 24-Piece String Section
                self.set_track(2, 0, 7, 0.72, 0.0, true, 0.0, 1.0, 6.2, 3, 0.08, 3.0);
                self.set_track_env(2, 0.55, 2.2, 0.0, 0.2, 0.95, 0.0);
                self.set_track_fx(2, 8500.0, 0.8, 0.02, 0.0, 0.0, 0.0, 1, 0.20, 1.25, false, false);
                // Track 3: Deep Expressive Solo Cello Bassline
                self.set_track(3, 0, 7, 0.85, -0.25, true, -2.5, -0.4, 4.0, 0, 0.1, 2.0);
                self.set_track_env(3, 0.24, 1.6, 0.0, 0.1, 0.42, 0.0);
                self.set_track_fx(3, 4200.0, 0.8, 0.04, 0.0, 0.0, 0.0, 1, 0.08, 0.82, false, false);
                // Track 4: Gentle Concert Flute Counter-Melody
                self.set_track(4, 0, 10, 0.55, 0.35, true, 3.2, 1.2, 4.5, 3, 0.14, 2.5);
                self.set_track_env(4, 0.12, 0.9, 0.0, 0.1, 0.22, 0.0);
                self.set_track_fx(4, 9800.0, 0.8, 0.0, 0.0, 0.0, 0.0, 1, 0.28, 1.10, false, false);

                // D Minor -> Bb Major -> F Major -> C Major -> Gm -> Dm -> A7 -> Dm
                let prog: [(f32, [f32; 4]); 8] = [
                    (38.0, [50.0, 57.0, 62.0, 65.0]), // Dm
                    (34.0, [46.0, 53.0, 58.0, 62.0]), // Bb
                    (41.0, [48.0, 53.0, 57.0, 60.0]), // F
                    (36.0, [48.0, 55.0, 60.0, 64.0]), // C
                    (43.0, [50.0, 55.0, 58.0, 62.0]), // Gm
                    (38.0, [50.0, 57.0, 62.0, 65.0]), // Dm
                    (33.0, [45.0, 52.0, 57.0, 61.0]), // A
                    (38.0, [50.0, 57.0, 62.0, 65.0]), // Dm
                ];
                let v_mel = [
                    (0.5, 2.5, 69.0), (3.0, 1.0, 70.0), (4.0, 2.5, 74.0), (6.5, 1.5, 72.0),
                    (8.0, 2.5, 69.0), (10.5, 1.5, 67.0), (12.0, 3.5, 64.0),
                    (16.0, 2.0, 70.0), (18.0, 2.0, 74.0), (20.0, 2.5, 77.0), (22.5, 1.5, 76.0),
                    (24.0, 2.0, 73.0), (26.0, 2.0, 76.0), (28.0, 3.8, 74.0),
                ];
                for (bar, (bass, arp)) in prog.iter().enumerate() {
                    let b = (bar * 4) as f32;
                    self.add_event(3, b, 3.7, *bass, 0.88);
                    self.add_event(2, b, 3.8, arp[0], 0.58);
                    self.add_event(2, b, 3.8, arp[1], 0.55);
                    self.add_event(2, b, 3.8, arp[2], 0.52);
                    // Flowing Concert Grand arpeggios (8th notes!)
                    let seq = [arp[0], arp[1], arp[2], arp[3], arp[2], arp[1], arp[3], arp[2]];
                    for (k, &n) in seq.iter().enumerate() {
                        self.add_event(0, b + k as f32 * 0.5, 1.4, n, if k == 0 { 0.82 } else { 0.64 });
                    }
                    if bar % 2 == 1 { self.add_event(4, b + 1.5, 2.2, arp[3] + 12.0, 0.55); }
                }
                for &(bt, dur, n) in &v_mel { self.add_event(1, bt, dur, n, 0.90); }
            }
            6 => {
                // 6: MIDNIGHT FELT PIANO & RAIN NOCTURNE (Intimate Nils-Frahm Felt Grand + Organic 3D Rain + Cello!)
                self.reset(66.0, 32.0);
                // Track 0: Intimate Soft Felt Grand Piano
                self.set_track(0, 0, 8, 0.96, 0.0, false, 0.0, 0.0, 2.0, 0, 0.1, 2.0);
                self.set_track_env(0, 0.006, 2.8, 0.0, 0.08, 0.12, 0.0); // Morph 0.12 = Soft Felt Piano!
                self.set_track_fx(0, 6800.0, 0.7, 0.04, 0.0, 0.0, 0.0, 1, 0.22, 0.95, false, false);
                // Track 1: 3D Organic Rain on Leaves
                self.set_track(1, 4, 2, 0.72, 0.0, true, 0.0, 3.0, 3.5, 0, 0.1, 2.0);
                self.set_track_fx(1, 8200.0, 0.7, 0.0, 0.0, 0.0, 0.0, 1, 0.08, 0.62, false, false);
                // Track 2: Warm Solo Cello Swells
                self.set_track(2, 0, 7, 0.76, -0.25, true, -2.5, -0.2, 3.8, 3, 0.1, 2.0);
                self.set_track_env(2, 0.45, 2.2, 0.0, 0.12, 0.45, 0.0);
                self.set_track_fx(2, 4600.0, 0.8, 0.02, 0.0, 0.0, 0.0, 1, 0.15, 1.05, false, false);
                // Track 3: Delicate Acoustic Guitar Harmonics
                self.set_track(3, 0, 11, 0.62, 0.30, true, 2.8, 0.3, 3.2, 0, 0.1, 2.0);
                self.set_track_env(3, 0.003, 2.2, 0.0, 0.05, 0.72, 0.0);
                self.set_track_fx(3, 8800.0, 0.8, 0.0, 0.0, 0.0, 0.0, 1, 0.30, 1.0, false, false);

                let chords = [
                    [45.0, 52.0, 57.0, 60.0, 64.0], // Am9
                    [41.0, 48.0, 53.0, 57.0, 60.0], // Fmaj7
                    [48.0, 55.0, 60.0, 64.0, 67.0], // Cmaj7
                    [43.0, 50.0, 55.0, 59.0, 62.0], // G6
                ];
                for rep in 0..2 {
                    for (ci, ch) in chords.iter().enumerate() {
                        let b = ((rep * 4 + ci) * 4) as f32;
                        for (j, &n) in ch.iter().enumerate() {
                            self.add_event(0, b + j as f32 * 0.12, 3.6, n, 0.68);
                        }
                        self.add_event(0, b + 2.0, 1.5, ch[4] + 5.0, 0.72);
                        self.add_event(0, b + 3.0, 1.2, ch[3] + 12.0, 0.62);
                        self.add_event(2, b + 0.5, 3.3, ch[0], 0.78);
                        self.add_event(3, b + 1.5, 1.8, ch[2] + 12.0, 0.65);
                        self.add_event(3, b + 2.5, 1.6, ch[4] + 12.0, 0.58);
                    }
                }
            }
            7 => {
                // 7: STARFALL SYMPHONY — Full 3D Orchestra, Epic French Horns, Violin Ostinato & Concert Grand!
                self.reset(108.0, 32.0);
                // Track 0: Driving Violin/String Ostinato (16th/8th energy!)
                self.set_track(0, 0, 7, 0.85, -0.30, true, -3.5, 0.4, 4.2, 0, 0.1, 2.0);
                self.set_track_env(0, 0.025, 0.35, 0.0, 0.15, 0.85, 0.0);
                self.set_track_fx(0, 9500.0, 0.9, 0.08, 0.0, 0.0, 0.0, 1, 0.18, 0.95, false, false);
                // Track 1: Heroic French Horn Brass Fanfare!
                self.set_track(1, 0, 9, 0.92, 0.25, true, 3.2, 0.8, 5.2, 3, 0.12, 2.5);
                self.set_track_env(1, 0.14, 1.2, 0.0, 0.12, 0.55, 0.0);
                self.set_track_fx(1, 7800.0, 0.9, 0.12, 0.0, 0.0, 0.0, 1, 0.22, 1.18, false, false);
                // Track 2: Concert Grand Piano Epic Chords
                self.set_track(2, 0, 8, 0.86, 0.0, false, 0.0, 0.0, 2.5, 0, 0.1, 2.0);
                self.set_track_env(2, 0.004, 1.8, 0.0, 0.1, 0.62, 0.0);
                self.set_track_fx(2, 11500.0, 0.8, 0.06, 0.0, 0.0, 0.0, 1, 0.18, 0.92, false, false);
                // Track 3: Cinematic Sub-Timpani & Anvil Percussion
                self.set_track(3, 1, 0, 0.92, 0.0, false, 0.0, 0.0, 2.0, 0, 0.1, 2.0);
                self.set_track_fx(3, 9500.0, 0.8, 0.18, 0.0, 0.0, 0.0, 1, 0.10, 0.68, false, false);
                // Track 4: Soaring High Solo Violin + Flute Octave
                self.set_track(4, 0, 7, 0.82, 0.15, true, 1.5, 1.2, 3.5, 3, 0.15, 2.0);
                self.set_track_env(4, 0.12, 1.1, 0.0, 0.1, 0.15, 0.0);
                self.set_track_fx(4, 12000.0, 0.8, 0.02, 0.0, 0.0, 0.0, 1, 0.26, 1.15, false, false);

                let roots = [38.0, 38.0, 34.0, 34.0, 36.0, 36.0, 33.0, 38.0];
                let brass_mel = [(0.0, 3.5, 50.0), (4.0, 2.0, 57.0), (6.0, 2.0, 55.0), (8.0, 3.5, 53.0), (12.0, 3.5, 58.0), (16.0, 2.5, 60.0), (18.5, 1.5, 55.0), (20.0, 3.5, 57.0), (24.0, 3.5, 61.0), (28.0, 3.8, 62.0)];
                for (bar, &rt) in roots.iter().enumerate() {
                    let b = (bar * 4) as f32;
                    // Driving 8th-note orchestral string ostinato!
                    for s in 0..8 {
                        let n = if s % 2 == 0 { rt + 12.0 } else { rt + 19.0 };
                        self.add_event(0, b + s as f32 * 0.5, 0.36, n, if s % 4 == 0 { 0.88 } else { 0.62 });
                    }
                    // Piano bold chords
                    self.add_event(2, b, 3.5, rt, 0.90);
                    self.add_event(2, b, 3.5, rt + 12.0, 0.78);
                    self.add_event(2, b, 3.5, rt + 19.0, 0.72);
                    // Timpani booms + industrial taiko accents
                    self.add_event(3, b, 0.4, 64.0, 0.95);
                    self.add_event(3, b + 1.5, 0.25, 45.0, 0.72);
                    self.add_event(3, b + 2.5, 0.25, 48.0, 0.78);
                    if bar % 2 == 1 { self.add_event(3, b + 3.5, 0.25, 56.0, 0.62); }
                }
                for &(bt, dur, n) in &brass_mel {
                    self.add_event(1, bt, dur, n, 0.92);
                    self.add_event(4, bt, dur, n + 12.0, 0.75);
                }
            }
            _ => {
                // 4: LEVIATHAN ABYSS HORRORSCAPE (Pure 3D Soundscape!)
                self.reset(64.0, 32.0);
                // Track 0: 3D Dark Wind + Shadow-Bog
                self.set_track(0, 4, 1, 0.85, 0.0, true, 0.0, 2.0, 4.0, 1, 0.12, 6.0);
                self.set_track_fx(0, 5200.0, 0.9, 0.08, -12.0, 0.25, 0.0, 1, 0.22, 1.15, false, false);
                // Track 1: 3D Orbiting 40m Alien Leviathans + Insectoid Swarm + Stalker Breath!
                self.set_track(1, 4, 11, 1.05, 0.0, true, 6.0, 0.5, 5.5, 1, 0.16, 9.0);
                self.set_track_fx(1, 6800.0, 1.1, 0.18, -38.0, 0.35, 0.0, 1, 0.32, 1.25, false, false);
                // Track 2: 3D Bowed Titanium Hull Scrapes & Gravity Fold!
                self.set_track(2, 2, 0, 0.95, 0.0, true, -6.5, -1.0, 5.0, 4, 0.14, 8.0);
                self.set_track_fx(2, 4200.0, 1.4, 0.34, -55.0, 0.42, 0.0, 1, 0.28, 1.30, false, false);
                // Track 3: 3D Deep Space Dread Bed + Stalking Ship Alien!
                self.set_track(3, 3, 12, 0.72, 0.0, true, 0.0, -2.0, 4.5, 3, 0.10, 5.0);
                self.set_track_fx(3, 1800.0, 1.2, 0.20, 0.0, 0.0, 0.0, 1, 0.20, 1.10, false, false);

                self.add_event(1, 0.5, 2.0, 11.0, 1.0);  // 40m Leviathan Bellow
                self.add_event(2, 4.0, 2.0, 10.0, 0.95); // Huge Metal Scrape Collision
                self.add_event(1, 9.0, 2.0, 12.0, 0.92); // Insectoid Carapace Swarm
                self.add_event(2, 14.0, 2.0, 11.0, 1.0); // Singularity Gravity Fold
                self.add_event(1, 18.0, 2.0, 14.0, 0.95);// Shadow-Stalker Breath & Branch Snap
                self.add_event(3, 22.0, 2.0, 7.0, 0.95); // Hull Alien Growl
                self.add_event(1, 25.0, 2.0, 13.0, 1.0); // Abyssal Sky-Leviathan Roar
                self.add_event(2, 29.0, 2.0, 6.0, 0.92); // Abyssal Gong
            }
        }
    }

    /// Process one audio block of `n` frames -> returns `(dry_l, dry_r, wet_l, wet_r)` slices!
    pub fn process_block(
        &mut self,
        n: usize,
        sampler: &mut SampleGranularPlayer,
        out_dry_l: &mut [f32],
        out_dry_r: &mut [f32],
        out_wet_l: &mut [f32],
        out_wet_r: &mut [f32],
    ) {
        let sr = self.sr;
        let dt = 1.0 / sr;
        let block_dt = n as f32 * dt;
        self.time_s += block_dt;

        // 1. Advance Sequencer Timeline & Trigger Events cleanly!
        if self.playing {
            let prev_beat = self.cur_beat;
            let beats_per_sec = self.bpm / 60.0;
            let next_beat = prev_beat + block_dt * beats_per_sec;
            let wrapped = next_beat >= self.loop_beats;
            let cur_b = if wrapped { next_beat - self.loop_beats } else { next_beat };

            // Collect matching events (zero heap alloc via small stack buffer!)
            let mut trig_buf = [(0usize, 0.0f32, 0.0f32, 0.25f32); 32];
            let mut n_trig = 0usize;
            for ev in &self.events {
                let hit = if !wrapped {
                    ev.beat >= prev_beat && ev.beat < next_beat
                } else {
                    ev.beat >= prev_beat || ev.beat < cur_b
                };
                if hit && n_trig < trig_buf.len() {
                    trig_buf[n_trig] = (ev.track as usize, ev.note, ev.vel, ev.dur);
                    n_trig += 1;
                }
            }
            self.cur_beat = cur_b;
            for k in 0..n_trig {
                let (tr, note, vel, dur) = trig_buf[k];
                self.trigger_track_event(tr, note, vel, dur);
            }
        }

        // 2. Update 3D Motion Trajectories for all tracks + populate normalized stage telemetry!
        let any_solo = self.tracks.iter().any(|t| t.active && t.solo);
        for (i, t) in self.tracks.iter_mut().enumerate() {
            let ph = self.time_s * t.motion_spd * TAU;
            let (cx, cz) = match t.motion {
                1 => (ph.cos() * t.motion_rad, ph.sin() * t.motion_rad),                        // Orbit
                2 => (((self.time_s * t.motion_spd * 2.0) % 2.0 - 1.0) * t.motion_rad * 1.5, t.z), // Flyby
                3 => (t.x + ph.sin() * t.motion_rad * 0.65, t.z + (ph * 0.5).cos() * 1.2),     // Sway
                4 => (ph.sin() * t.motion_rad, (ph * 2.0).sin() * t.motion_rad * 0.55),        // Figure-8
                _ => (t.x, t.z),
            };
            t.cur_x = cx;
            t.cur_z = cz;
            self.track_pos_xy[i * 2] = clamp(0.5 + cx / 28.0, 0.04, 0.96);
            self.track_pos_xy[i * 2 + 1] = clamp(0.5 + cz / 28.0, 0.04, 0.96);
        }

        // 3. Pre-render Shared Forest Block if any active track uses Engine 4 (ForestFx)!
        let mut f_dry_l = [0.0f32; 256];
        let mut f_dry_r = [0.0f32; 256];
        let mut f_b_l = [0.0f32; 256];
        let mut f_b_r = [0.0f32; 256];
        let mut f_wet_l = [0.0f32; 256];
        let mut f_wet_r = [0.0f32; 256];
        let mut f_far_l = [0.0f32; 256];
        let mut f_far_r = [0.0f32; 256];
        let mut f_bed_l = [0.0f32; 256];
        let mut f_bed_r = [0.0f32; 256];
        let mut f_river = 0.0f32;
        let mut f_wind = 0.0f32;
        let mut f_rain = 0.0f32;
        let mut has_forest = false;
        for t in &self.tracks {
            if !t.active || t.mute || (any_solo && !t.solo) { continue; }
            if t.engine == 4 {
                has_forest = true;
                if t.voice == 0 { f_river = f_river.max(t.vol); }
                if t.voice == 1 { f_wind = f_wind.max(t.vol); }
                if t.voice == 2 { f_rain = f_rain.max(t.vol); }
            }
        }
        if has_forest {
            let nf = n.min(256);
            self.forest.process_block(
                nf, 0.35, 0.35, 0.0,
                f_wind, f_river, 0.32, 0.28, 0.72, f_rain, false,
                false, 0.0, 0, self.bpm,
                &mut f_dry_l[..nf], &mut f_dry_r[..nf],
                &mut f_b_l[..nf], &mut f_b_r[..nf],
                &mut f_wet_l[..nf], &mut f_wet_r[..nf],
                &mut f_far_l[..nf], &mut f_far_r[..nf],
                &mut f_bed_l[..nf], &mut f_bed_r[..nf],
            );
        }

        // 4. Sample-by-sample Track Synthesis + Per-Track Snapin FX + 2D/3D Spatialization + Shared Delay!
        let mut comb_out = [0.0f32; NUM_COMBAT_SLOTS];
        let mut thr_out = [0.0f32; NUM_THRUSTERS];
        let mut hvac_out = [0.0f32; NUM_HVAC];

        for i in 0..n {
            let mut sum_dl = 0.0f32;
            let mut sum_dr = 0.0f32;
            let mut sum_wl = 0.0f32;
            let mut sum_wr = 0.0f32;
            let mut del_in_l = 0.0f32;
            let mut del_in_r = 0.0f32;

            // Tick shared specialty engines once per sample only if used
            let mut ticked_bowed = false;
            let mut bowed_val = 0.0f32;
            let mut ticked_ship = false;
            let mut ship_val = 0.0f32;
            let mut forest_used_sample = false;

            for t in &mut self.tracks {
                if !t.active || t.mute || (any_solo && !t.solo) { continue; }

                let (mut sl, mut sr_s) = match t.engine {
                    0 => {
                        let mut al = 0.0f32;
                        let mut ar = 0.0f32;
                        for v in &mut t.voices {
                            if v.active {
                                let (vl, vr) = v.tick(t.voice as u32, t.atk, t.rel, t.fm, t.detune, t.morph, t.oct, t.cutoff, t.q, sr);
                                al += vl; ar += vr;
                            }
                        }
                        (al, ar)
                    }
                    1 => t.drums.tick(),
                    2 => {
                        if !ticked_bowed {
                            ticked_bowed = true;
                            let r = self.bowed_rack.tick(sr) * 0.95
                                + self.metal_col.tick() * 1.10
                                + self.gravity_fold.tick() * 1.05;
                            bowed_val = r;
                        }
                        (bowed_val, bowed_val)
                    }
                    3 => {
                        if !ticked_ship {
                            ticked_ship = true;
                            self.combat.tick_all(&mut comb_out);
                            let mut cs = 0.0f32;
                            for k in 0..NUM_COMBAT_SLOTS { cs += comb_out[k]; }
                            let mg_on = t.mg_timer > 0.0;
                            if t.mg_timer > 0.0 { t.mg_timer = (t.mg_timer - dt).max(0.0); }
                            let (mg, rel_s, pl) = self.weapon_x.tick(mg_on, 600.0, 0.9);
                            let dr_s = self.droid.tick(0.95);
                            let al_s = self.alien.tick(1.05);
                            let mut bed = 0.0f32;
                            if t.bed_level > 0.01 {
                                match t.bed_kind {
                                    8 => bed = self.armory.tick(t.bed_level),
                                    9 => {
                                        self.thrusters.tick_all(t.bed_level.min(1.0), 0, &mut thr_out);
                                        for k in 0..NUM_THRUSTERS { bed += thr_out[k] * 0.22; }
                                    }
                                    10 => {
                                        self.hvac.tick_all(t.bed_level, 2200.0, &mut hvac_out);
                                        for k in 0..NUM_HVAC { bed += hvac_out[k] * 0.25; }
                                    }
                                    12 => {
                                        let (dl, dr) = self.dread.process(t.bed_level);
                                        bed = 0.5 * (dl + dr);
                                    }
                                    _ => {}
                                }
                            }
                            ship_val = (cs * 0.85 + mg + rel_s + pl + dr_s + al_s + bed) * 0.65;
                        }
                        (ship_val, ship_val)
                    }
                    4 => {
                        if !forest_used_sample {
                            forest_used_sample = true;
                            (f_dry_l[i] * 0.95, f_dry_r[i] * 0.95)
                        } else {
                            (0.0, 0.0)
                        }
                    }
                    5 => {
                        let s = sampler.tick(t.sample_pitch, clamp(t.morph, 0.0, 1.0), 0.14, 0.35) * t.bed_level.max(t.vol);
                        (s, s)
                    }
                    _ => (0.0, 0.0),
                };

                // Per-Track Filter (for non-PolySynth engines; PolySynth already filters per voice!)
                if t.engine != 0 && t.cutoff < 15000.0 {
                    let (fl, _, _) = t.flt_l.tick(sl, t.cutoff, t.q, sr);
                    let (fr, _, _) = t.flt_r.tick(sr_s, t.cutoff, t.q, sr);
                    sl = fl; sr_s = fr;
                }

                // Per-Track Auto-Tune Snapin!
                if t.autotune_amt > 0.01 {
                    let tuned = t.autotune.tick(0.5 * (sl + sr_s), t.autotune_amt, 0.90, t.autotune_scale as usize, 0.0);
                    sl = sl * (1.0 - t.autotune_amt) + tuned * t.autotune_amt;
                    sr_s = sr_s * (1.0 - t.autotune_amt) + tuned * t.autotune_amt;
                }

                // Per-Track 12-Pole Hilbert Bode Frequency Shifter Snapin!
                if t.bode_mix > 0.005 && t.bode_hz.abs() > 0.5 {
                    sl = t.bode_l.tick(sl, t.bode_hz, t.bode_mix);
                    sr_s = t.bode_r.tick(sr_s, t.bode_hz * 1.007, t.bode_mix);
                }

                // Per-Track Wavefold / Warm Drive!
                if t.drive > 0.01 {
                    let g = 1.0 + t.drive * 4.2;
                    sl = (sl * g).tanh() * 0.88;
                    sr_s = (sr_s * g).tanh() * 0.88;
                }

                sl *= t.vol;
                sr_s *= t.vol;

                // 2D Stereo Pan OR Full 3D Spatial Acoustics!
                let (pl, pr, rev_boost) = if t.space_3d {
                    t.spatial.process(sl, sr_s, t.cur_x, t.y, t.cur_z)
                } else {
                    let ang = (t.pan + 1.0) * 0.25 * PI;
                    (sl * ang.cos() * 1.414, sr_s * ang.sin() * 1.414, 1.0)
                };

                sum_dl += pl;
                sum_dr += pr;
                del_in_l += pl * t.delay_send;
                del_in_r += pr * t.delay_send;
                sum_wl += pl * t.rev_send * rev_boost;
                sum_wr += pr * t.rev_send * rev_boost;
            }

            // Shared Stereo Ping-Pong Tape Delay!
            let (dl, dr) = self.delay.process(
                del_in_l, del_in_r,
                clamp(self.delay_time_ms * 0.001, 0.02, 1.3),
                self.delay_fb, 0.78, 0.40, 0.72,
            );
            out_dry_l[i] = (sum_dl + dl * 0.55) * 0.78;
            out_dry_r[i] = (sum_dr + dr * 0.55) * 0.78;
            out_wet_l[i] = (sum_wl + dl * 0.35 + if has_forest { f_wet_l[i] * 0.45 } else { 0.0 }) * 0.65;
            out_wet_r[i] = (sum_wr + dr * 0.35 + if has_forest { f_wet_r[i] * 0.45 } else { 0.0 }) * 0.65;
        }
    }
}
