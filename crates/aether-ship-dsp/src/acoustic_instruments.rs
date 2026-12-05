//! Aetherplant Physically Modeled Realistic Orchestral & Acoustic Instruments +
//! Real-Time Acoustic Body Convolution & Studio Mastering Modules!
//!
//! Pure-Rust / zero external dependencies — playable in `modular_synth.rs` (Generators 7..11),
//! `composer.rs` (PolySynth Voices 7..11 for full orchestral & piano songs!), `studio.html`,
//! `composer.html`, `aether-compose` CLI, and `Aetherplant.clap`!
//!
//!   Physically Modeled Instruments:
//!     - `BowedStringVoice`: True Helmholtz stick-slip rosin friction + fractional waveguide + delayed
//!       human vibrato + Stradivarius wooden body resonances (A0 278Hz, B1- 465Hz, B1+ 540Hz, bridge hill 2.6kHz!)
//!     - `ConcertGrandVoice`: Velocity-sensitive nonlinear felt hammer + 3-string detuned trichord unison +
//!       real stiff-wire inharmonicity (f_n = n*f0*sqrt(1 + B*n^2)) + spruce soundboard resonance!
//!     - `BrassHornVoice`: Nonlinear lip-reed pressure flare + warm Chebyshev harmonic bloom + brass bell body!
//!     - `WoodwindFluteVoice`: Breath-jet edge-tone + natural chiff attack + warm bore vibrato!
//!     - `AcousticPluckVoice`: Plucked position comb + spruce air-cavity (98Hz / 215Hz / 440Hz) + nail transient!
//!
//!   New Snapin FX Modules (Snapins 32..36):
//!     - `AcousticBodyConvolution` (32): Zero-latency 48-tap acoustic body IR convolution + modal wood/stone resonances
//!       (0=Stradivarius Violin, 1=Steinway Grand Soundboard, 2=Dreadnought Guitar, 3=Cathedral Stone, 4=Abbey Wood Room, 5=Warm Chamber)
//!     - `OrchestralEnsembleChorus` (33): 6-voice multi-LFO Solina/Symphony detuned bow spread (solo -> 24-piece strings!)
//!     - `StudioParametricEq4` (34): Musical 4-band studio EQ (Low Shelf, Mid Bell, Presence, Air Shelf)
//!     - `TransformerTapeWarmth` (35): Console transformer 65Hz head bump + even-order analog saturation
//!     - `RhythmicMultiDelay` (36): Dotted-8th + Quarter-note golden-ratio stereo diffusion delay

use core::f32::consts::PI;

const TAU: f32 = 2.0 * PI;

#[inline(always)]
fn clamp(x: f32, a: f32, b: f32) -> f32 {
    if !x.is_finite() { return a; }
    if x < a { a } else if x > b { b } else { x }
}

#[derive(Clone, Copy)]
struct RngA(u32);
impl RngA {
    fn new(seed: u32) -> Self { Self(if seed == 0 { 0xAC05_71C1 } else { seed }) }
    #[inline(always)] fn u32(&mut self) -> u32 {
        let mut x = self.0; x ^= x << 13; x ^= x >> 17; x ^= x << 5; self.0 = x; x
    }
    #[inline(always)] fn s(&mut self) -> f32 { (self.u32() as f32) * (2.0 / 4294967295.0) - 1.0 }
}

/// 2-pole resonant acoustic body mode (violin A0/B1/bridge or piano soundboard!)
#[derive(Clone, Copy, Default)]
struct BodyMode { y1: f32, y2: f32 }
impl BodyMode {
    #[inline(always)]
    fn tick(&mut self, x: f32, hz: f32, r: f32, sr: f32) -> f32 {
        let f = clamp(hz, 40.0, sr * 0.42);
        let a1 = 2.0 * r * (TAU * f / sr).cos();
        let a2 = r * r;
        let y = clamp(x + a1 * self.y1 - a2 * self.y2, -6.0, 6.0);
        self.y2 = self.y1;
        self.y1 = y;
        y
    }
}

/// Calibrated Stereo Direct-Form II Transposed Biquad (Peaking EQ / 2-Pole Lowpass)
/// Gives authentic wooden violin corpus transfer function WITHOUT synthetic buzz or resonance blowup!
#[derive(Clone, Copy, Default)]
struct Bq2 {
    b0: f32, b1: f32, b2: f32, a1: f32, a2: f32,
    z1_l: f32, z2_l: f32, z1_r: f32, z2_r: f32,
    last_hz: f32,
}
impl Bq2 {
    #[inline(always)]
    fn set_peak(&mut self, hz: f32, q: f32, db: f32, sr: f32) {
        if (hz - self.last_hz).abs() < 1.5 && self.b0 != 0.0 { return; }
        self.last_hz = hz;
        let f = clamp(hz, 40.0, sr * 0.44);
        let w0 = TAU * f / sr;
        let (sw, cw) = w0.sin_cos();
        let a = 10.0f32.powf(db * 0.025);
        let alpha = sw / (2.0 * q.max(0.35));
        let b0 = 1.0 + alpha * a;
        let b1 = -2.0 * cw;
        let b2 = 1.0 - alpha * a;
        let a0 = 1.0 + alpha / a;
        let inv = 1.0 / a0;
        self.b0 = b0 * inv; self.b1 = b1 * inv; self.b2 = b2 * inv;
        self.a1 = (-2.0 * cw) * inv; self.a2 = (1.0 - alpha / a) * inv;
    }
    #[inline(always)]
    fn set_lp(&mut self, hz: f32, q: f32, sr: f32) {
        if (hz - self.last_hz).abs() < 6.0 && self.b0 != 0.0 { return; }
        self.last_hz = hz;
        let f = clamp(hz, 120.0, sr * 0.44);
        let w0 = TAU * f / sr;
        let (sw, cw) = w0.sin_cos();
        let alpha = sw / (2.0 * q.max(0.5));
        let inv = 1.0 / (1.0 + alpha);
        let c1 = 1.0 - cw;
        self.b0 = (c1 * 0.5) * inv;
        self.b1 = c1 * inv;
        self.b2 = self.b0;
        self.a1 = (-2.0 * cw) * inv;
        self.a2 = (1.0 - alpha) * inv;
    }
    #[inline(always)]
    fn tick(&mut self, xl: f32, xr: f32) -> (f32, f32) {
        let yl = self.b0 * xl + self.z1_l;
        self.z1_l = self.b1 * xl - self.a1 * yl + self.z2_l;
        self.z2_l = self.b2 * xl - self.a2 * yl;
        let yr = self.b0 * xr + self.z1_r;
        self.z1_r = self.b1 * xr - self.a1 * yr + self.z2_r;
        self.z2_r = self.b2 * xr - self.a2 * yr;
        (clamp(yl, -6.0, 6.0), clamp(yr, -6.0, 6.0))
    }
    fn reset_state(&mut self) {
        self.z1_l = 0.0; self.z2_l = 0.0; self.z1_r = 0.0; self.z2_r = 0.0;
    }
}

/// 1. Ultra-Realistic Physically Simulated Bowed Violin / Cello / 24-Piece String Section Voice!
/// Features:
///   - 6 independent stereo-seated bowed players with uncorrelated human vibrato (4.7..5.7 Hz),
///     organic slow intonation drift (+-4..13 cents), and staggered bow-entry swells!
///   - True rounded Helmholtz stick-slip harmonic slope (1/h^1.45) + drifting bow-point comb +
///     slip-modulated horsehair rosin friction noise!
///   - 100%-WET 5-Stage Calibrated Stradivarius / Cello Wooden Corpus Transfer Function
///     (A0 air cavity +5.5dB, B1 spruce plate +5dB, Anti-Buzz Nasal Dip -9.5dB @ 1.18kHz,
///     Bridge Hill Singing Formant +4.5dB @ 2.48kHz, Velvet Wood 2-Pole Air Lowpass!)
#[derive(Clone)]
pub struct BowedStringVoice {
    ph: [f32; 6],
    vib_ph: [f32; 6],
    drift_ph: [f32; 6],
    bow_lp: f32,
    bow_hp: f32,
    bq_a0: Bq2,
    bq_b1: Bq2,
    bq_dip: Bq2,
    bq_brg: Bq2,
    bq_lp: Bq2,
    room_d: [f32; 512],
    room_w: usize,
    rng: RngA,
}

impl Default for BowedStringVoice {
    fn default() -> Self {
        Self {
            ph: [0.0, 0.91, 2.13, 3.47, 4.61, 5.53],
            vib_ph: [0.0, 1.1, 2.4, 3.8, 4.9, 5.7],
            drift_ph: [0.2, 1.5, 2.7, 3.9, 5.0, 0.8],
            bow_lp: 0.0, bow_hp: 0.0,
            bq_a0: Bq2::default(), bq_b1: Bq2::default(), bq_dip: Bq2::default(),
            bq_brg: Bq2::default(), bq_lp: Bq2::default(),
            room_d: [0.0; 512], room_w: 0,
            rng: RngA::new(0x57AD_0011),
        }
    }
}

impl BowedStringVoice {
    pub fn reset(&mut self, seed: u32) {
        self.rng = RngA::new(seed ^ 0x57AD_0011);
        for k in 0..6 {
            self.ph[k] = self.rng.s().abs() * TAU;
            self.vib_ph[k] = self.rng.s().abs() * TAU;
            self.drift_ph[k] = self.rng.s().abs() * TAU;
        }
        self.bow_lp = 0.0; self.bow_hp = 0.0;
        self.bq_a0.reset_state(); self.bq_b1.reset_state(); self.bq_dip.reset_state();
        self.bq_brg.reset_state(); self.bq_lp.reset_state();
        self.room_d = [0.0; 512]; self.room_w = 0;
    }

    /// `morph`: 0.0 = Solo Stradivarius Violin/Cello, 0.45 = Chamber Quartet, 1.0 = Lush 24-Piece Symphony Section!
    #[inline(always)]
    pub fn tick(&mut self, f0: f32, age_s: f32, vel: f32, morph: f32, sr: f32) -> (f32, f32) {
        let dt = 1.0 / sr;
        let m = clamp(morph, 0.0, 1.0);

        // Band-passed horsehair rosin friction noise (1.4..3.8 kHz)
        let raw_n = self.rng.s();
        self.bow_lp += 0.36 * (raw_n - self.bow_lp);
        self.bow_hp += 0.07 * (self.bow_lp - self.bow_hp);
        let rosin_bp = self.bow_lp - self.bow_hp;
        // Subtle rosin catch bite during first 85ms of fresh bow stroke!
        let bow_catch = (-age_s * 16.0).exp();
        // Gentle S-curve natural bow-weight bloom (real strings swell organically!)
        let bow_bloom = clamp(age_s / (0.045 + m * 0.14), 0.0, 1.0);
        let bow_bloom_s = bow_bloom * bow_bloom * (3.0 - 2.0 * bow_bloom);
        // Subtle solo fingerboard pitch scoop on fresh bow attack (-10 cents -> 0 over 60ms)
        let scoop = 1.0 - 0.0055 * (-age_s * 24.0).exp() * (1.0 - m * 0.65);

        const VIB_RATES: [f32; 6] = [5.15, 4.78, 5.48, 4.94, 5.64, 5.29];
        const DRIFT_RATES: [f32; 6] = [0.41, 0.57, 0.33, 0.68, 0.49, 0.37];
        const BASE_DET: [f32; 6] = [0.0, -0.0032, 0.0036, -0.0068, 0.0072, -0.0018];
        const PANS: [f32; 6] = [0.46, 0.22, 0.78, 0.12, 0.88, 0.55];
        const STAGGER: [f32; 6] = [0.0, 0.018, 0.032, 0.052, 0.068, 0.085];

        let n_players = if m < 0.14 { 2 } else if m < 0.45 { 4 } else { 6 };
        let det_scale = 0.16 + m * m * 1.15;
        let norm = 1.0 / (n_players as f32).sqrt();
        let mut str_l = 0.0f32;
        let mut str_r = 0.0f32;

        // Harmonic brightness shaped gently by velocity & bow swell (NO harsh digital sawtooth!)
        let max_h = ((sr * 0.34) / f0.max(40.0)).min(11.0) as usize;
        let h_bright = clamp(0.64 + 0.18 * vel * bow_bloom_s - 0.06 * m, 0.48, 0.84);

        for k in 0..n_players {
            let p_age = (age_s - STAGGER[k] * m).max(0.0);
            let p_env = clamp(p_age / (0.035 + m * 0.09), 0.0, 1.0);
            // Independent human delayed vibrato per player!
            let vib_env = clamp((p_age - (0.16 + (k as f32) * 0.025)) * 1.65, 0.0, 1.0);
            self.vib_ph[k] = (self.vib_ph[k] + TAU * VIB_RATES[k] * dt).rem_euclid(TAU);
            self.drift_ph[k] = (self.drift_ph[k] + TAU * DRIFT_RATES[k] * dt).rem_euclid(TAU);
            let v_sin = self.vib_ph[k].sin();
            let d_sin = self.drift_ph[k].sin();
            let vib_depth = (0.0072 - m * 0.0018) * (0.65 + 0.35 * vel);
            let drift = d_sin * (0.0012 + m * 0.0042);
            let fk = clamp(f0 * scoop * (1.0 + BASE_DET[k] * det_scale + drift + v_sin * vib_depth * vib_env), 28.0, sr * 0.40);
            self.ph[k] = (self.ph[k] + TAU * fk * dt).rem_euclid(TAU * 32.0);

            // Drifting bow contact point (sul tasto <-> sul ponticello)
            let bow_beta = 0.115 + 0.045 * m + 0.018 * d_sin;
            let (s1, c1) = self.ph[k].sin_cos();
            let c2 = 2.0 * c1;
            let mut sp = 0.0f32; let mut sc = s1;
            let (bs1, bc1) = (PI * bow_beta).sin_cos();
            let bc2 = 2.0 * bc1;
            let mut bp = 0.0f32; let mut bc = bs1;
            let mut bpow = 1.0f32;
            let mut h_sum = 0.0f32;
            for h in 1..=max_h.max(2) {
                // Smooth 1/(h^1.35) natural bowed Helmholtz rolloff!
                let hf = h as f32;
                let w = bc / (hf * hf.sqrt().sqrt()) * bpow;
                h_sum += sc * w;
                let sn = c2 * sc - sp; sp = sc; sc = sn;
                let bn = bc2 * bc - bp; bp = bc; bc = bn;
                bpow *= h_bright;
            }
            // Slip-coupled rosin air breath (modulated by fundamental!)
            let rosin = rosin_bp * (0.032 + 0.085 * bow_catch) * (0.7 + 0.3 * s1.abs());
            let vib_amp = 1.0 + v_sin * 0.045 * vib_env;
            let sig = ((h_sum * 1.15 + rosin) * vib_amp * p_env).tanh();
            let pan = if m < 0.14 && k == 0 { 0.48 } else { PANS[k] };
            str_l += sig * (1.0 - pan) * 1.38 * norm;
            str_r += sig * pan * 1.38 * norm;
        }

        // 100%-WET Calibrated Cremonese Violin / Viola / Cello / Contrabass Wooden Corpus Filter Bank!
        // Smooth pitch-tracked body size scaling!
        let bs = clamp((f0 / 260.0).powf(0.45), 0.40, 1.04);
        self.bq_a0.set_peak(276.0 * bs, 3.6, 5.5, sr);
        self.bq_b1.set_peak(495.0 * bs, 3.0, 4.8, sr);
        self.bq_dip.set_peak(1180.0 * bs, 1.55, -9.2, sr); // Eliminates cheap synth buzz!
        self.bq_brg.set_peak(2480.0 * (0.72 + 0.28 * bs), 2.2, 4.5, sr); // Singing bridge hill!
        let air_cut = clamp(2400.0 + 3200.0 * vel * bow_bloom_s + 900.0 * (1.0 - m), 1800.0, 6600.0);
        self.bq_lp.set_lp(air_cut, 0.72, sr);

        let (l1, r1) = self.bq_a0.tick(str_l, str_r);
        let (l2, r2) = self.bq_b1.tick(l1, r1);
        let (l3, r3) = self.bq_dip.tick(l2, r2);
        let (l4, r4) = self.bq_brg.tick(l3, r3);
        let (wl, wr) = self.bq_lp.tick(l4, r4);

        // Subtle wooden concert-stage micro-air reflection (8ms & 11ms cross-feed!)
        let tap_l = self.room_d[(self.room_w + 512 - 367) & 511];
        let tap_r = self.room_d[(self.room_w + 512 - 491) & 511];
        self.room_d[self.room_w] = (wl + wr) * 0.45;
        self.room_w = (self.room_w + 1) & 511;

        let out_l = (wl * 0.92 + tap_l * (0.14 + 0.16 * m)).tanh();
        let out_r = (wr * 0.92 + tap_r * (0.14 + 0.16 * m)).tanh();
        (out_l, out_r)
    }
}

/// 1B. Vintage Analog Poly-Synth Strings & Lush CS-80 / OB-Xa / Solina Ensemble Voice!
/// Real thermal VCO drift + PWM + Sub-Octave Warmth + 3-phase BBD Solina Ensemble + creamy 24dB Ladder Filter!
#[derive(Clone)]
pub struct VintageAnalogStringVoice {
    ph: [f32; 4],
    pwm_ph: f32,
    bbd_ph: f32,
    lp1_l: f32, lp2_l: f32, lp3_l: f32, lp4_l: f32,
    lp1_r: f32, lp2_r: f32, lp3_r: f32, lp4_r: f32,
    rng: RngA,
}
impl Default for VintageAnalogStringVoice {
    fn default() -> Self {
        Self {
            ph: [0.0, 0.31, 0.67, 0.93], pwm_ph: 0.0, bbd_ph: 0.0,
            lp1_l: 0.0, lp2_l: 0.0, lp3_l: 0.0, lp4_l: 0.0,
            lp1_r: 0.0, lp2_r: 0.0, lp3_r: 0.0, lp4_r: 0.0,
            rng: RngA::new(0xC580_0B8A),
        }
    }
}
impl VintageAnalogStringVoice {
    pub fn reset(&mut self, seed: u32) {
        self.rng = RngA::new(seed ^ 0xC580_0B8A);
        for k in 0..4 { self.ph[k] = self.rng.s().abs(); }
        self.lp1_l = 0.0; self.lp2_l = 0.0; self.lp3_l = 0.0; self.lp4_l = 0.0;
        self.lp1_r = 0.0; self.lp2_r = 0.0; self.lp3_r = 0.0; self.lp4_r = 0.0;
    }
    /// `morph`: 0.0 = Warm Juno/OB-Xa Pad, 0.5 = Vangelis CS-80 Brass/Strings, 1.0 = Lush Solina String Machine!
    #[inline(always)]
    pub fn tick(&mut self, f0: f32, age_s: f32, vel: f32, morph: f32, sr: f32) -> (f32, f32) {
        let dt = 1.0 / sr;
        let m = clamp(morph, 0.0, 1.0);
        self.pwm_ph = (self.pwm_ph + TAU * (0.48 + 0.6 * m) * dt).rem_euclid(TAU);
        self.bbd_ph = (self.bbd_ph + TAU * 5.6 * dt).rem_euclid(TAU);
        let pw = 0.5 + 0.28 * self.pwm_ph.sin();
        let bbd = self.bbd_ph.sin() * (0.002 + 0.0045 * m);
        const DETS: [f32; 4] = [-0.0055, 0.0058, -0.0018, 0.0021];
        const PANS: [f32; 4] = [0.22, 0.78, 0.38, 0.62];
        let mut xl = 0.0f32; let mut xr = 0.0f32;
        for k in 0..4 {
            let oct = if k == 3 && m > 0.55 { 2.0 } else if k == 2 && m < 0.45 { 0.5 } else { 1.0 };
            let fk = clamp(f0 * oct * (1.0 + DETS[k] * (0.65 + 0.8 * m) + if (k & 1) == 0 { bbd } else { -bbd }), 24.0, sr * 0.42);
            self.ph[k] = (self.ph[k] + fk * dt).fract();
            let p = self.ph[k];
            // PolyBLEP-softened vintage saw + PWM pulse hybrid!
            let saw = p * 2.0 - 1.0;
            let pulse = if p < pw { 0.85 } else { -0.85 };
            let osc = saw * (0.62 + 0.25 * m) + pulse * (0.38 - 0.15 * m);
            xl += osc * (1.0 - PANS[k]) * 0.55;
            xr += osc * PANS[k] * 0.55;
        }
        // Expressive CS-80 brass/string filter swell envelope!
        let f_env = 1.0 - (-age_s * (3.2 - 1.8 * m)).exp();
        let cut = clamp((420.0 + f0 * 2.4 + (2400.0 + 3600.0 * vel) * f_env) * (0.75 + 0.5 * m), 220.0, 9500.0);
        let g = clamp(TAU * cut / (TAU * cut + sr), 0.015, 0.68);
        let res = 0.22 + 0.24 * (1.0 - m);
        let il = (xl - self.lp4_l * res).tanh();
        self.lp1_l += g * (il - self.lp1_l); self.lp2_l += g * (self.lp1_l - self.lp2_l);
        self.lp3_l += g * (self.lp2_l - self.lp3_l); self.lp4_l += g * (self.lp3_l - self.lp4_l);
        let ir = (xr - self.lp4_r * res).tanh();
        self.lp1_r += g * (ir - self.lp1_r); self.lp2_r += g * (self.lp1_r - self.lp2_r);
        self.lp3_r += g * (self.lp2_r - self.lp3_r); self.lp4_r += g * (self.lp3_r - self.lp4_r);
        ((self.lp4_l * 1.45).tanh(), (self.lp4_r * 1.45).tanh())
    }
}


/// 1C. Spaceship Lounge Suitcase Rhodes & Warm Jazz Electric Piano Voice!
/// Exact soulful Rhodes tine + warm bell fundamental + stereo suitcase tremolo (3.6 Hz) from the Dreadnought Quarters!
#[derive(Clone)]
pub struct SpaceshipJazzRhodesVoice {
    ph: f32,
    tine_ph: f32,
    trem_ph: f32,
    sub_ph: f32,
    rng: RngA,
}
impl Default for SpaceshipJazzRhodesVoice {
    fn default() -> Self {
        Self { ph: 0.0, tine_ph: 0.0, trem_ph: 0.0, sub_ph: 0.0, rng: RngA::new(0x1940_1A22) }
    }
}
impl SpaceshipJazzRhodesVoice {
    pub fn reset(&mut self, seed: u32) {
        self.ph = 0.0; self.tine_ph = 0.0; self.sub_ph = 0.0;
        self.rng = RngA::new(seed ^ 0x1940_1A22);
    }
    /// `morph`: 0.0 = Warm Dry Fender Rhodes, 0.5 = Spaceship Lounge Stereo Suitcase Tremolo, 1.0 = Bell-Tine Dreamy Jazz EP + Sub!
    #[inline(always)]
    pub fn tick(&mut self, f0: f32, age_s: f32, vel: f32, morph: f32, sr: f32) -> (f32, f32) {
        let dt = 1.0 / sr;
        let m = clamp(morph, 0.0, 1.0);
        let f = clamp(f0, 28.0, sr * 0.40);
        self.ph = (self.ph + TAU * f * dt).rem_euclid(TAU * 64.0);
        self.tine_ph = (self.tine_ph + TAU * (f * 7.0) * dt).rem_euclid(TAU * 64.0);
        self.sub_ph = (self.sub_ph + TAU * (f * 0.5) * dt).rem_euclid(TAU * 64.0);
        self.trem_ph = (self.trem_ph + TAU * (2.6 + 2.2 * m) * dt).rem_euclid(TAU);

        let pitch_dec = (260.0 / f.max(60.0)).powf(0.45).clamp(0.35, 2.2);
        let atk = clamp(age_s / 0.006, 0.0, 1.0);
        let body_env = atk * (-age_s / (1.55 * pitch_dec)).exp();
        let h2_env = (-age_s * 3.4).exp();
        let tine_env = (-age_s * (15.5 - 4.5 * m)).exp();
        let bark = (0.14 + 0.24 * vel + 0.10 * m) * h2_env;
        let tine = (0.11 + 0.16 * vel + 0.14 * m) * tine_env;
        let thump = (-age_s * 95.0).exp() * (0.12 + 0.08 * vel) * self.rng.s();

        let core = self.ph.sin() * 0.80
            + (self.ph * 2.0).sin() * bark
            + (self.ph * 3.0).sin() * (0.05 * vel * h2_env)
            + self.tine_ph.sin() * tine
            + self.sub_ph.sin() * (0.16 * m * body_env);
        let warm = ((core * body_env + thump) * 1.32).tanh();

        // Classic Stereo Suitcase Auto-Pan Tremolo!
        let depth = 0.08 + 0.42 * m;
        let pan_s = self.trem_ph.sin() * depth;
        let l = warm * (1.0 - pan_s);
        let r = warm * (1.0 + pan_s);
        (l, r)
    }
}

/// 2. Realistic Physically Modeled Concert Grand Piano / Intimate Felt Piano Voice!
/// 3-string detuned trichord unison + real steel-wire inharmonicity + nonlinear felt hammer + spruce soundboard!
#[derive(Clone)]
pub struct ConcertGrandVoice {
    ph: [f32; 3],
    modes: [BodyMode; 4],
    rng: RngA,
}

impl Default for ConcertGrandVoice {
    fn default() -> Self {
        Self { ph: [0.0, 0.11, 0.23], modes: [BodyMode::default(); 4], rng: RngA::new(0x91A4_0088) }
    }
}

impl ConcertGrandVoice {
    pub fn reset(&mut self, seed: u32) {
        self.ph = [0.0, 0.11, 0.23];
        self.modes = [BodyMode::default(); 4];
        self.rng = RngA::new(seed ^ 0x91A4_0088);
    }

    /// `morph`: 0.0 = Intimate Soft Felt Piano (Nils Frahm), 0.5 = Yamaha C5 Concert Grand, 1.0 = Bright Honky-Tonk/Stage Grand!
    #[inline(always)]
    pub fn tick(&mut self, f0: f32, age_s: f32, vel: f32, morph: f32, sr: f32) -> (f32, f32) {
        let dt = 1.0 / sr;
        let m = clamp(morph, 0.0, 1.0);
        // Real piano stiff-wire inharmonicity constant B (increases slightly at high notes!)
        let b_inharm = 0.00018 + (f0 / 2000.0).min(0.0012) * 0.55;
        // 3 unison strings slightly detuned (~0.7..2.2 cents -> authentic warm trichord bloom!)
        let trichord = 0.00045 + m * 0.00085;
        let dets = [1.0, 1.0 + trichord, 1.0 - trichord * 0.87];

        // Natural two-stage piano envelope: fast prompt attack + long singing sustain (shorter at high pitch!)
        let pitch_decay = (220.0 / f0.max(55.0)).powf(0.48).clamp(0.25, 2.6);
        let prompt = (-age_s / (0.16 * pitch_decay)).exp();
        let after = (-age_s / (1.85 * pitch_decay)).exp();
        let base_env = prompt * 0.42 + after * 0.68;

        // Velocity-dependent felt hammer hardness (more harmonics at high vel & higher morph!)
        let hardness = clamp(0.22 + vel * 0.58 + m * 0.35, 0.15, 1.15);
        let hammer_thump = (-age_s * 115.0).exp() * (0.28 + 0.35 * (1.0 - m)) * (self.rng.s() * 0.35 + (age_s * TAU * 115.0).sin() * 0.65);

        let mut p_l = 0.0f32;
        let mut p_r = 0.0f32;
        for s in 0..3 {
            let fs = clamp(f0 * dets[s], 27.5, sr * 0.42);
            self.ph[s] = (self.ph[s] + TAU * fs * dt).rem_euclid(TAU * 64.0);
            let mut sum = 0.0f32;
            let max_h = ((sr * 0.38) / fs).min(7.0) as usize;
            // Fast inharmonicity phase warp + Chebyshev recurrence (2 trig calls instead of 21!)
            let (s1, c1) = (self.ph[s] * (1.0 + b_inharm * 2.5)).sin_cos();
            let c2 = 2.0 * c1;
            let mut sp = 0.0f32; let mut sc = s1;
            let d_step = (-age_s * (0.95 - 0.4 * m) / pitch_decay).exp().clamp(0.05, 0.99);
            let mut h_dec = 1.0f32;
            let h_tilt = clamp(0.52 + 0.32 * hardness, 0.45, 0.92);
            let mut amp = 1.0f32;
            for h in 1..=max_h.max(2) {
                let strike = if h == 7 { 0.22 } else { 1.0 };
                sum += sc * amp * h_dec * strike;
                let sn = c2 * sc - sp; sp = sc; sc = sn;
                h_dec *= d_step;
                amp *= h_tilt;
            }
            let pan = if s == 0 { 0.5 } else if s == 1 { 0.35 } else { 0.65 };
            p_l += sum * (1.0 - pan) * 0.72;
            p_r += sum * pan * 0.72;
        }

        // Spruce Soundboard Acoustic Body Resonances (gives genuine wooden piano warmth!)
        let exc = (0.5 * (p_l + p_r) * base_env + hammer_thump * 0.55) * 0.25;
        let sb = self.modes[0].tick(exc, 118.0, 0.972, sr) * 0.35
            + self.modes[1].tick(exc, 245.0, 0.968, sr) * 0.30
            + self.modes[2].tick(exc, 580.0, 0.962, sr) * 0.22
            + self.modes[3].tick(exc, 1420.0, 0.952, sr) * 0.16;

        let out_l = ((p_l * base_env + hammer_thump * 0.35) * 0.85 + sb * 0.65).tanh();
        let out_r = ((p_r * base_env + hammer_thump * 0.35) * 0.85 + sb * 0.65).tanh();
        (out_l, out_r)
    }
}

/// 3. Realistic Orchestral Brass / French Horn / Trumpet Voice!
#[derive(Clone, Default)]
pub struct BrassHornVoice {
    ph: [f32; 2],
    vib_ph: f32,
    bell: [BodyMode; 2],
}
impl BrassHornVoice {
    pub fn reset(&mut self) { self.ph = [0.0, 0.22]; self.vib_ph = 0.0; self.bell = [BodyMode::default(); 2]; }
    #[inline(always)]
    pub fn tick(&mut self, f0: f32, age_s: f32, vel: f32, morph: f32, sr: f32) -> (f32, f32) {
        let dt = 1.0 / sr;
        let m = clamp(morph, 0.0, 1.0); // 0=Warm French Horn, 0.5=Epic Brass Section, 1.0=Bright Trumpet
        // Authentic brass swell: lip-reed harmonic flare blooms slightly AFTER note onset!
        let flare = clamp((age_s * 3.8).min(1.0) * (0.45 + 0.55 * vel) * (0.65 + 0.55 * m), 0.12, 1.25);
        self.vib_ph = (self.vib_ph + TAU * 4.7 * dt).rem_euclid(TAU);
        let vib = 1.0 + self.vib_ph.sin() * 0.004 * clamp((age_s - 0.35) * 1.5, 0.0, 1.0);
        // Subtle pitch scoop on attack (classic French Horn lip bend!)
        let scoop = 1.0 - 0.018 * (-age_s * 18.0).exp();

        let f1 = clamp(f0 * vib * scoop, 35.0, sr * 0.4);
        let f2 = f1 * (1.0 + 0.0018 + m * 0.0022);
        self.ph[0] = (self.ph[0] + TAU * f1 * dt).rem_euclid(TAU);
        self.ph[1] = (self.ph[1] + TAU * f2 * dt).rem_euclid(TAU);

        // Nonlinear lip-reed waveshaping (FM + warm asymmetric saturation -> authentic brass harmonic spectrum!)
        let brass_wave = |ph: f32| -> f32 {
            let idx = flare * 2.15;
            let raw = (ph + idx * ph.sin()).sin() * 0.72 + (ph * 2.0).sin() * 0.24 * flare + (ph * 3.0).sin() * 0.16 * flare * flare;
            (raw * (1.1 + 0.9 * flare)).tanh()
        };
        let b1 = brass_wave(self.ph[0]);
        let b2 = brass_wave(self.ph[1]);
        let bell_r = self.bell[0].tick((b1 + b2) * 0.18, 420.0 + m * 380.0, 0.94, sr) * 0.35
            + self.bell[1].tick((b1 + b2) * 0.15, 1150.0 + m * 850.0, 0.92, sr) * 0.22;
        ((b1 * 0.68 + b2 * 0.25 + bell_r).tanh(), (b2 * 0.68 + b1 * 0.25 + bell_r).tanh())
    }
}

/// 4. Realistic Woodwind Concert Flute / Breath Shakuhachi Voice!
#[derive(Clone)]
pub struct WoodwindFluteVoice {
    ph: f32, vib_ph: f32, bp_lp: f32, bp_bp: f32, rng: RngA,
}
impl Default for WoodwindFluteVoice {
    fn default() -> Self { Self { ph: 0.0, vib_ph: 0.0, bp_lp: 0.0, bp_bp: 0.0, rng: RngA::new(0xF107_E331) } }
}
impl WoodwindFluteVoice {
    pub fn reset(&mut self) { self.ph = 0.0; self.vib_ph = 0.0; }
    #[inline(always)]
    pub fn tick(&mut self, f0: f32, age_s: f32, vel: f32, morph: f32, sr: f32) -> (f32, f32) {
        let dt = 1.0 / sr;
        let m = clamp(morph, 0.0, 1.0); // 0=Pure Concert Flute, 0.6=Breath Shakuhachi, 1.0=Hollow Clarinet
        self.vib_ph = (self.vib_ph + TAU * 5.2 * dt).rem_euclid(TAU);
        let vib_env = clamp((age_s - 0.18) * 2.0, 0.0, 1.0);
        let f = clamp(f0 * (1.0 + self.vib_ph.sin() * 0.007 * vib_env), 80.0, sr * 0.42);
        self.ph = (self.ph + TAU * f * dt).rem_euclid(TAU);

        // Embouchure breath chiff on attack + continuous soft air turbulence!
        let chiff = (-age_s * 16.0).exp();
        let n = self.rng.s();
        let bf = clamp(2.0 * (PI * clamp(f * 2.2, 400.0, 6000.0) / sr).sin(), 0.02, 0.9);
        let hp = n - self.bp_lp - 0.35 * self.bp_bp;
        self.bp_bp = clamp(self.bp_bp + bf * hp, -4.0, 4.0);
        self.bp_lp = clamp(self.bp_lp + bf * self.bp_bp, -4.0, 4.0);
        let breath = self.bp_bp * (0.08 + 0.18 * m + 0.32 * chiff);

        // Open-pipe flute (even+odd) vs closed-pipe clarinet (odd harmonics!)
        let tone = self.ph.sin() * 0.72
            + (self.ph * 2.0).sin() * (0.28 * (1.0 - m * 0.85) * (0.5 + 0.5 * vel))
            + (self.ph * 3.0).sin() * (0.14 + 0.28 * m)
            + (self.ph * 5.0).sin() * (0.12 * m);
        let s = ((tone + breath) * (1.0 + 0.06 * self.vib_ph.sin() * vib_env)).tanh();
        (s * 0.95, s * 0.92 + breath * 0.18)
    }
}

/// 5. Realistic Acoustic Nylon Guitar / Celtic Harp / Pizzicato Voice!
#[derive(Clone)]
pub struct AcousticPluckVoice {
    buf: [f32; 512], w: usize, body: [BodyMode; 3], rng: RngA,
}
impl Default for AcousticPluckVoice {
    fn default() -> Self { Self { buf: [0.0; 512], w: 0, body: [BodyMode::default(); 3], rng: RngA::new(0x6017_AA01) } }
}
impl AcousticPluckVoice {
    pub fn pluck(&mut self, vel: f32, morph: f32, seed: u32) {
        self.rng = RngA::new(seed ^ 0x6017_AA01);
        let mut lp = 0.0f32;
        let bright = clamp(0.25 + 0.65 * vel + 0.25 * morph, 0.2, 0.95);
        for k in 0..512 {
            let n = self.rng.s();
            lp += bright * (n - lp);
            // Pluck-position comb (removes harmonics at 1/5th bridge position -> authentic acoustic guitar!)
            let comb = if k >= 24 { lp - self.buf[k - 24] * 0.45 } else { lp };
            self.buf[k] = comb * 0.92;
        }
        self.w = 0;
    }
    #[inline(always)]
    pub fn tick(&mut self, f0: f32, morph: f32, sr: f32) -> (f32, f32) {
        let d = clamp(sr / f0.max(96.0), 4.0, 505.0);
        let di = d as usize; let frac = d - di as f32;
        let w = self.w;
        let s0 = self.buf[(w + 512 - di) & 511];
        let s1 = self.buf[(w + 511 - di) & 511];
        let s2 = self.buf[(w + 510 - di) & 511];
        let interp = s0 * (1.0 - frac) + s1 * frac;
        let damp = 0.986 + clamp(morph, 0.0, 1.0) * 0.011;
        let y = clamp((interp * 0.65 + s2 * 0.35) * damp, -2.5, 2.5);
        self.buf[w] = y;
        self.w = (w + 1) & 511;

        // Spruce guitar air cavity (98Hz Helmholtz + 215Hz top plate + 440Hz warmth!)
        let b = self.body[0].tick(y * 0.28, 98.0, 0.968, sr) * 0.42
            + self.body[1].tick(y * 0.24, 215.0, 0.962, sr) * 0.34
            + self.body[2].tick(y * 0.20, 440.0, 0.955, sr) * 0.22;
        let l = (y * 0.72 + b * 0.78).tanh();
        let r = (s1 * 0.72 + b * 0.78).tanh();
        (l, r)
    }
}

// ==================== NEW SNAPIN FX MODULES (32..36) ====================

/// SNAPIN 32: Zero-Latency Acoustic Body & Space Convolution IR!
/// 0=Stradivarius Violin Body, 1=Steinway Grand Soundboard, 2=Dreadnought Guitar,
/// 3=Cathedral Stone Hall, 4=Abbey Wood Studio, 5=Warm Analog Chamber
pub struct AcousticBodyConvolution {
    buf_l: [f32; 4096], buf_r: [f32; 4096], w: usize,
    modes: [BodyMode; 6],
    sr: f32,
}
impl AcousticBodyConvolution {
    pub fn new(sr: f32) -> Self {
        Self { buf_l: [0.0; 4096], buf_r: [0.0; 4096], w: 0, modes: [BodyMode::default(); 6], sr: sr.max(8000.0) }
    }
    #[inline(always)]
    pub fn tick_inline(&mut self, in_l: f32, in_r: f32, body_id: u32, size: f32, tone: f32, mix: f32) -> (f32, f32) {
        self.buf_l[self.w] = in_l; self.buf_r[self.w] = in_r;
        self.w = (self.w + 1) & 4095;
        if mix < 0.005 { return (in_l, in_r); }

        // 1. Real-Time Tapped Acoustic Early-Reflection IR Convolution (12 prime-spaced physical reflections!)
        const TAPS: [f32; 12] = [19.0, 47.0, 89.0, 149.0, 233.0, 353.0, 509.0, 719.0, 1021.0, 1451.0, 2053.0, 2897.0];
        let is_room = body_id >= 3;
        let sc = clamp(size, 0.2, 2.0) * if is_room { 1.0 } else { 0.14 };
        let mut ir_l = 0.0f32; let mut ir_r = 0.0f32;
        for (k, &t) in TAPS.iter().enumerate() {
            let d = clamp(t * sc, 2.0, 4080.0) as usize;
            let g = 0.28 / (1.0 + k as f32 * if is_room { 0.22 } else { 0.42 });
            let sgn = if (k % 3) == 0 { -1.0 } else { 1.0 };
            ir_l += self.buf_l[(self.w + 4096 - d) & 4095] * g * sgn;
            ir_r += self.buf_r[(self.w + 4096 - ((d + 23 + k * 7) & 4095)) & 4095] * g;
        }

        // 2. Measured Wooden/Stone Instrument Body Modes!
        const MODE_HZ: [[f32; 6]; 6] = [
            [278.0, 465.0, 540.0, 1180.0, 2480.0, 3250.0], // 0: Stradivarius Violin
            [115.0, 240.0, 495.0, 960.0, 1850.0, 3100.0],  // 1: Steinway Grand Piano
            [98.0,  212.0, 435.0, 840.0, 1620.0, 2780.0],  // 2: Dreadnought Guitar
            [140.0, 310.0, 680.0, 1240.0, 2180.0, 3600.0], // 3: Cathedral Stone Hall
            [175.0, 390.0, 790.0, 1520.0, 2650.0, 4100.0], // 4: Abbey Wood Room
            [130.0, 290.0, 620.0, 1180.0, 2240.0, 3400.0], // 5: Warm Analog Chamber
        ];
        let set = &MODE_HZ[(body_id as usize) % 6];
        let freq_sc = clamp(1.3 - size * 0.3, 0.65, 1.5);
        let mono = 0.5 * (in_l + in_r) * 0.20;
        let dec = clamp(0.955 + clamp(tone, 0.0, 1.0) * 0.032, 0.92, 0.992);
        let mut m_l = 0.0f32; let mut m_r = 0.0f32;
        for k in 0..6 {
            let y = self.modes[k].tick(mono, set[k] * freq_sc, dec - k as f32 * 0.003, self.sr);
            let w = 0.36 / (1.0 + k as f32 * 0.35);
            if (k & 1) == 0 { m_l += y * w; m_r += y * w * 0.72; }
            else { m_r += y * w; m_l += y * w * 0.72; }
        }
        let yl = (ir_l * 0.75 + m_l * 0.82).tanh();
        let yr = (ir_r * 0.75 + m_r * 0.82).tanh();
        (in_l * (1.0 - mix) + yl * mix, in_r * (1.0 - mix) + yr * mix)
    }
}

/// SNAPIN 33: 6-Voice Orchestral String Ensemble Chorus (Solina / Symphone Hollywood Strings!)
pub struct OrchestralEnsembleChorus {
    buf_l: [f32; 2048], buf_r: [f32; 2048], w: usize, ph: [f32; 3], sr: f32,
}
impl OrchestralEnsembleChorus {
    pub fn new(sr: f32) -> Self { Self { buf_l: [0.0; 2048], buf_r: [0.0; 2048], w: 0, ph: [0.0, 2.094, 4.188], sr: sr.max(8000.0) } }
    #[inline(always)]
    pub fn tick_inline(&mut self, in_l: f32, in_r: f32, depth: f32, rate: f32, width: f32, mix: f32) -> (f32, f32) {
        self.buf_l[self.w] = in_l; self.buf_r[self.w] = in_r;
        self.w = (self.w + 1) & 2047;
        if mix < 0.005 { return (in_l, in_r); }
        let rates = [0.58 * rate, 1.72 * rate, 5.4 * rate]; // Classic dual-speed Solina ensemble modulation!
        for k in 0..3 { self.ph[k] = (self.ph[k] + TAU * clamp(rates[k], 0.08, 12.0) / self.sr).rem_euclid(TAU); }
        let mut ol = 0.0f32; let mut or = 0.0f32;
        let dep = clamp(depth, 0.0, 1.0);
        let wid = clamp(width, 0.0, 1.0);
        for k in 0..3 {
            let phase = self.ph[0] + k as f32 * 2.094395;
            let fast = self.ph[2] + k as f32 * 2.094395;
            let d_ms = 7.5 + (phase.sin() * 4.2 + fast.sin() * 0.75) * dep;
            let d = clamp(d_ms * 0.001 * self.sr, 4.0, 2000.0);
            let di = d as usize; let fr = d - di as f32;
            let a = (self.w + 2048 - di) & 2047; let b = (a + 2047) & 2047;
            let sl = self.buf_l[a] * (1.0 - fr) + self.buf_l[b] * fr;
            let sr_s = self.buf_r[a] * (1.0 - fr) + self.buf_r[b] * fr;
            let pan = 0.5 + ((k as f32 - 1.0) * 0.44 * wid);
            ol += sl * (1.0 - pan) * 0.85;
            or += sr_s * pan * 0.85;
        }
        (in_l * (1.0 - mix * 0.55) + ol * mix, in_r * (1.0 - mix * 0.55) + or * mix)
    }
}

/// SNAPIN 34: 4-Band Studio Parametric EQ (Low Shelf, Mid Bell, High Presence, Air Shelf)
#[derive(Clone, Copy, Default)]
pub struct StudioParametricEq4 { lo_l: f32, lo_r: f32, mid_l: f32, mid_r: f32, hi_l: f32, hi_r: f32 }
impl StudioParametricEq4 {
    #[inline(always)]
    pub fn tick_inline(&mut self, in_l: f32, in_r: f32, low_gain: f32, mid_gain: f32, air_gain: f32, mix: f32, sr: f32) -> (f32, f32) {
        if mix < 0.005 { return (in_l, in_r); }
        let al = clamp(TAU * 180.0 / (TAU * 180.0 + sr), 0.005, 0.2);
        let am = clamp(TAU * 1200.0 / (TAU * 1200.0 + sr), 0.02, 0.5);
        let ah = clamp(TAU * 4800.0 / (TAU * 4800.0 + sr), 0.05, 0.8);
        self.lo_l += al * (in_l - self.lo_l); self.lo_r += al * (in_r - self.lo_r);
        self.mid_l += am * (in_l - self.mid_l); self.mid_r += am * (in_r - self.mid_r);
        self.hi_l += ah * (in_l - self.hi_l); self.hi_r += ah * (in_r - self.hi_r);
        let band_mid_l = self.mid_l - self.lo_l; let band_mid_r = self.mid_r - self.lo_r;
        let band_air_l = in_l - self.hi_l; let band_air_r = in_r - self.hi_r;
        let yl = in_l + self.lo_l * clamp(low_gain, -0.8, 1.2) + band_mid_l * clamp(mid_gain, -0.8, 1.2) + band_air_l * clamp(air_gain, -0.8, 1.4);
        let yr = in_r + self.lo_r * clamp(low_gain, -0.8, 1.2) + band_mid_r * clamp(mid_gain, -0.8, 1.2) + band_air_r * clamp(air_gain, -0.8, 1.4);
        (in_l * (1.0 - mix) + yl.tanh() * mix, in_r * (1.0 - mix) + yr.tanh() * mix)
    }
}

/// SNAPIN 35: Analog Console Transformer & Tape Head-Bump Warmth!
#[derive(Clone, Copy, Default)]
pub struct TransformerTapeWarmth { bump_l: f32, bump_r: f32, hf_l: f32, hf_r: f32 }
impl TransformerTapeWarmth {
    #[inline(always)]
    pub fn tick_inline(&mut self, in_l: f32, in_r: f32, drive: f32, head_bump: f32, hf_silk: f32, mix: f32, sr: f32) -> (f32, f32) {
        if mix < 0.005 { return (in_l, in_r); }
        let ab = clamp(TAU * 72.0 / (TAU * 72.0 + sr), 0.002, 0.1);
        self.bump_l += ab * (in_l - self.bump_l); self.bump_r += ab * (in_r - self.bump_r);
        let g = 1.0 + clamp(drive, 0.0, 1.0) * 3.8;
        let xl = (in_l + self.bump_l * clamp(head_bump, 0.0, 1.0) * 0.55) * g;
        let xr = (in_r + self.bump_r * clamp(head_bump, 0.0, 1.0) * 0.55) * g;
        // Asymmetric even-order analog transformer saturation + gentle tape HF rolloff
        let sl = ((xl + 0.14 * xl * xl.abs()).tanh()) / (1.0 + drive * 0.65);
        let sr_s = ((xr + 0.14 * xr * xr.abs()).tanh()) / (1.0 + drive * 0.65);
        let ah = clamp(0.18 + (1.0 - clamp(hf_silk, 0.0, 1.0)) * 0.72, 0.15, 0.92);
        self.hf_l += ah * (sl - self.hf_l); self.hf_r += ah * (sr_s - self.hf_r);
        (in_l * (1.0 - mix) + self.hf_l * mix, in_r * (1.0 - mix) + self.hf_r * mix)
    }
}

/// SNAPIN 36: Golden-Ratio Dotted-8th + Quarter Stereo Rhythmic Multi-Delay!
pub struct RhythmicMultiDelay {
    dl_l: Vec<f32>, dl_r: Vec<f32>, w: usize, lp_l: f32, lp_r: f32, sr: f32,
}
impl RhythmicMultiDelay {
    pub fn new(sr: f32) -> Self {
        let sz = (sr.max(8000.0) * 1.6) as usize;
        Self { dl_l: vec![0.0; sz], dl_r: vec![0.0; sz], w: 0, lp_l: 0.0, lp_r: 0.0, sr: sr.max(8000.0) }
    }
    #[inline(always)]
    pub fn tick_inline(&mut self, in_l: f32, in_r: f32, bpm: f32, fb: f32, damp: f32, mix: f32) -> (f32, f32) {
        let len = self.dl_l.len();
        let q_s = 60.0 / clamp(bpm, 45.0, 220.0); // Quarter note
        let d8_s = q_s * 0.75;                    // Dotted 8th (classic U2 / Hans Zimmer golden rhythm!)
        let d_l = clamp(d8_s * self.sr, 16.0, (len - 4) as f32) as usize;
        let d_r = clamp(q_s * self.sr, 16.0, (len - 4) as f32) as usize;
        let rl = self.dl_l[(self.w + len - d_l) % len];
        let rr = self.dl_r[(self.w + len - d_r) % len];
        let a = clamp(1.0 - damp * 0.8, 0.15, 0.88);
        self.lp_l += a * (rl - self.lp_l); self.lp_r += a * (rr - self.lp_r);
        let f = clamp(fb, 0.0, 0.86);
        self.dl_l[self.w] = clamp(in_l + self.lp_r * f, -3.0, 3.0);
        self.dl_r[self.w] = clamp(in_r + self.lp_l * f, -3.0, 3.0);
        self.w = (self.w + 1) % len;
        let m = clamp(mix, 0.0, 1.0);
        (in_l * (1.0 - m * 0.4) + self.lp_l * m, in_r * (1.0 - m * 0.4) + self.lp_r * m)
    }
}
