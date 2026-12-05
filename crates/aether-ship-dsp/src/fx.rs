//! Pure-Rust Modular Effects Rack & 3D Binaural / Cosmic Shimmer / Living Hull Ambience.
//! Zero external crates, zero per-block heap allocations, branch-friendly SIMD-ready loops.

use core::f32::consts::PI;

const TAU: f32 = 2.0 * PI;

#[inline(always)]
fn clamp(x: f32, a: f32, b: f32) -> f32 {
    if x < a { a } else if x > b { b } else { x }
}

#[inline(always)]
fn fast_tanh(x: f32) -> f32 {
    let x = clamp(x, -4.5, 4.5);
    let x2 = x * x;
    x * (27.0 + x2) / (27.0 + 9.0 * x2)
}

/// Module 1: Warm Asymmetric Eardrum & Console Tape Saturation
/// Adds subtle 2nd-harmonic warmth and rounds harsh transients before space/convolution.
#[inline(always)]
pub fn warm_tape_sat(x: f32, drive: f32) -> f32 {
    if drive < 0.01 { return x; }
    let g = 1.0 + drive * 2.4;
    let biased = x * g + 0.055 * drive * x * x;
    let y = fast_tanh(biased) - 0.055 * drive * (x * x * 0.4);
    y / (1.0 + drive * 0.52)
}

/// Module 2: Lush Dual-Voice Granular Space Shimmer (+12st Octave & +7st Fifth)
/// Feeds gently into the 360° FDN space tail for deep cosmic Revelation Space atmosphere.
pub struct ShimmerHalo {
    buf_l: Vec<f32>,
    buf_r: Vec<f32>,
    w: usize,
    ph_oct: f32,
    ph_fifth: f32,
    lp_l: f32,
    lp_r: f32,
    hp_l: f32,
    hp_r: f32,
    sr: f32,
}

impl ShimmerHalo {
    pub fn new(sr: f32) -> Self {
        Self {
            buf_l: vec![0.0; 8192],
            buf_r: vec![0.0; 8192],
            w: 0,
            ph_oct: 0.0,
            ph_fifth: 0.35,
            lp_l: 0.0, lp_r: 0.0,
            hp_l: 0.0, hp_r: 0.0,
            sr: sr.max(8000.0),
        }
    }

    #[inline(always)]
    fn read_frac(buf: &[f32], pos: f32) -> f32 {
        let len = buf.len();
        let mask = len - 1;
        let p = pos.rem_euclid(len as f32);
        let i0 = (p as usize) & mask;
        let i1 = (i0 + 1) & mask;
        let frac = p - (i0 as f32);
        buf[i0] + (buf[i1] - buf[i0]) * frac
    }

    /// Process 1 stereo sample through dual-grain pitch-up shimmer (+12st & +7st).
    #[inline(always)]
    pub fn process(&mut self, in_l: f32, in_r: f32, amount: f32) -> (f32, f32) {
        let len = self.buf_l.len();
        let mask = len - 1;
        self.buf_l[self.w] = in_l;
        self.buf_r[self.w] = in_r;

        if amount < 0.005 {
            self.w = (self.w + 1) & mask;
            return (0.0, 0.0);
        }

        // Grain window length ~92ms (4416 samples at 48kHz)
        let grain = 4096.0f32;
        // Advance phases: octave (+12st -> +1.0 speed diff), fifth (+7st -> +0.4983 speed diff)
        self.ph_oct += 1.0 / grain;
        if self.ph_oct >= 1.0 { self.ph_oct -= 1.0; }
        self.ph_fifth += 0.4983 / grain;
        if self.ph_fifth >= 1.0 { self.ph_fifth -= 1.0; }

        let wf = self.w as f32;
        // Two 180°-overlapping Hann grains for click-free octave up
        let p1 = self.ph_oct;
        let p2 = (p1 + 0.5) % 1.0;
        let w1 = 0.5 - 0.5 * (TAU * p1).cos();
        let w2 = 0.5 - 0.5 * (TAU * p2).cos();
        let d1 = 64.0 + (1.0 - p1) * grain;
        let d2 = 64.0 + (1.0 - p2) * grain;
        let oct_l = Self::read_frac(&self.buf_l, wf - d1) * w1 + Self::read_frac(&self.buf_l, wf - d2) * w2;
        let oct_r = Self::read_frac(&self.buf_r, wf - d1) * w1 + Self::read_frac(&self.buf_r, wf - d2) * w2;

        // Two overlapping Hann grains for silky fifth (+7st)
        let q1 = self.ph_fifth;
        let q2 = (q1 + 0.5) % 1.0;
        let v1 = 0.5 - 0.5 * (TAU * q1).cos();
        let v2 = 0.5 - 0.5 * (TAU * q2).cos();
        let e1 = 128.0 + (1.0 - q1) * grain * 0.85;
        let e2 = 128.0 + (1.0 - q2) * grain * 0.85;
        let fif_l = Self::read_frac(&self.buf_r, wf - e1) * v1 + Self::read_frac(&self.buf_r, wf - e2) * v2;
        let fif_r = Self::read_frac(&self.buf_l, wf - e1) * v1 + Self::read_frac(&self.buf_l, wf - e2) * v2;

        // Band-limit shimmer (high-pass 320Hz, low-pass 5200Hz) so it stays angelic, never muddy or shrill!
        let c_hp = 1.0 - (-TAU * 320.0 / self.sr).exp();
        let c_lp = 1.0 - (-TAU * 5200.0 / self.sr).exp();
        let raw_l = oct_l * 0.68 + fif_l * 0.34;
        let raw_r = oct_r * 0.68 + fif_r * 0.34;
        self.hp_l += c_hp * (raw_l - self.hp_l);
        self.hp_r += c_hp * (raw_r - self.hp_r);
        self.lp_l += c_lp * ((raw_l - self.hp_l) - self.lp_l);
        self.lp_r += c_lp * ((raw_r - self.hp_r) - self.lp_r);

        self.w = (self.w + 1) & mask;
        (self.lp_l * amount * 0.65, self.lp_r * amount * 0.65)
    }
}

/// Module 3: 360° Space Diffusion Chorus (gentle breathing modulation on ambience & reverb tails)
pub struct SpaceChorus {
    buf_l: [f32; 2048],
    buf_r: [f32; 2048],
    w: usize,
    lfo1: f32,
    lfo2: f32,
    sr: f32,
}

impl SpaceChorus {
    pub fn new(sr: f32) -> Self {
        Self { buf_l: [0.0; 2048], buf_r: [0.0; 2048], w: 0, lfo1: 0.0, lfo2: 1.57, sr: sr.max(8000.0) }
    }

    #[inline(always)]
    fn read_lin(buf: &[f32; 2048], pos: f32) -> f32 {
        let p = pos.rem_euclid(2048.0);
        let i0 = (p as usize) & 2047;
        let i1 = (i0 + 1) & 2047;
        let f = p - i0 as f32;
        buf[i0] + (buf[i1] - buf[i0]) * f
    }

    #[inline(always)]
    pub fn process(&mut self, in_l: f32, in_r: f32, depth: f32) -> (f32, f32) {
        self.buf_l[self.w] = in_l;
        self.buf_r[self.w] = in_r;
        if depth < 0.01 {
            self.w = (self.w + 1) & 2047;
            return (in_l, in_r);
        }
        self.lfo1 += TAU * 0.27 / self.sr;
        self.lfo2 += TAU * 0.41 / self.sr;
        if self.lfo1 > TAU { self.lfo1 -= TAU; }
        if self.lfo2 > TAU { self.lfo2 -= TAU; }

        let wf = self.w as f32;
        let ms = self.sr * 0.001;
        let d_l = (9.5 + self.lfo1.sin() * (3.2 * depth)) * ms;
        let d_r = (11.2 + self.lfo2.sin() * (3.4 * depth)) * ms;
        let tap_l = Self::read_lin(&self.buf_l, wf - d_l);
        let tap_r = Self::read_lin(&self.buf_r, wf - d_r);
        self.w = (self.w + 1) & 2047;

        let mix = (depth * 0.34).min(0.42);
        (in_l * (1.0 - mix * 0.45) + tap_l * mix, in_r * (1.0 - mix * 0.45) + tap_r * mix)
    }
}

/// Module 4: 3D Binaural ITD + Elevation Floor/Ceiling Reflection Engine
/// Gives real spatial presence when walking, raising/lowering Ear Y, or turning Head Yaw in 3D!
pub struct Binaural3D {
    dl_l: [f32; 512],
    dl_r: [f32; 512],
    w: usize,
    elev_lp_l: f32,
    elev_lp_r: f32,
    sr: f32,
}

impl Binaural3D {
    pub fn new(sr: f32) -> Self {
        Self { dl_l: [0.0; 512], dl_r: [0.0; 512], w: 0, elev_lp_l: 0.0, elev_lp_r: 0.0, sr: sr.max(8000.0) }
    }

    #[inline(always)]
    fn read_frac(buf: &[f32; 512], pos: f32) -> f32 {
        let p = pos.rem_euclid(512.0);
        let i0 = (p as usize) & 511;
        let i1 = (i0 + 1) & 511;
        let f = p - i0 as f32;
        buf[i0] + (buf[i1] - buf[i0]) * f
    }

    /// Applies 3D floor/ceiling early bounce based on listener Ear Height `py` (0..1)
    /// and subtle binaural cross-delay ITD based on dominant lateral energy + strength.
    #[inline(always)]
    pub fn process(&mut self, in_l: f32, in_r: f32, py: f32, is_3d: bool, strength: f32) -> (f32, f32) {
        self.dl_l[self.w] = in_l;
        self.dl_r[self.w] = in_r;
        if !is_3d || strength < 0.01 {
            self.w = (self.w + 1) & 511;
            return (in_l, in_r);
        }

        let wf = self.w as f32;
        let ms = self.sr * 0.001;
        // Floor bounce delay scales with listener height (0.4m .. 3.0m -> 2.3ms .. 9.5ms)
        let floor_ms = 2.2 + clamp(py, 0.08, 0.92) * 7.2;
        // Ceiling bounce delay inversely scales with listener height
        let ceil_ms = 2.2 + (1.0 - clamp(py, 0.08, 0.92)) * 7.2;

        // Subtle head-width ITD crossfeed (0.52 ms = ~18cm human head shadow!)
        let itd_samp = 0.52 * ms;
        let xfeed_l = Self::read_frac(&self.dl_r, wf - itd_samp);
        let xfeed_r = Self::read_frac(&self.dl_l, wf - itd_samp);

        // Floor & ceiling micro-reflections (inverted subtle comb + HF absorption)
        let fl_l = Self::read_frac(&self.dl_l, wf - floor_ms * ms);
        let fl_r = Self::read_frac(&self.dl_r, wf - floor_ms * ms);
        let cl_l = Self::read_frac(&self.dl_l, wf - ceil_ms * ms);
        let cl_r = Self::read_frac(&self.dl_r, wf - ceil_ms * ms);

        let c = 1.0 - (-TAU * (2600.0 + py * 3200.0) / self.sr).exp();
        self.elev_lp_l += c * ((fl_l * 0.55 + cl_l * 0.45) - self.elev_lp_l);
        self.elev_lp_r += c * ((fl_r * 0.55 + cl_r * 0.45) - self.elev_lp_r);

        self.w = (self.w + 1) & 511;
        let s = clamp(strength, 0.0, 1.0);
        let out_l = in_l + self.elev_lp_l * (0.14 * s) + (xfeed_l - in_l * 0.04) * (0.06 * s);
        let out_r = in_r + self.elev_lp_r * (0.14 * s) + (xfeed_r - in_r * 0.04) * (0.06 * s);
        (out_l, out_r)
    }
}

/// Module 5: Living Deep-Space Hull Creaks & Structural Thermal Groans
/// Generates subtle, realistic low-frequency metal hull flexes and distant bulkhead tension ticks.
pub struct HullLife {
    rng: u32,
    timer: f32,
    active: bool,
    age: f32,
    dur: f32,
    f0: f32,
    f1: f32,
    ph1: f32,
    ph2: f32,
    pan: f32,
    lp: f32,
    sr: f32,
}

impl HullLife {
    pub fn new(sr: f32) -> Self {
        Self {
            rng: 0x51A7_E291, timer: 2.2, active: false, age: 0.0, dur: 1.8,
            f0: 68.0, f1: 52.0, ph1: 0.0, ph2: 0.0, pan: 0.0, lp: 0.0, sr: sr.max(8000.0),
        }
    }

    #[inline]
    fn rand(&mut self) -> f32 {
        let mut x = self.rng;
        x ^= x << 13; x ^= x >> 17; x ^= x << 5;
        self.rng = x;
        (x as f32) * (1.0 / 4294967295.0)
    }

    #[inline(always)]
    pub fn process(&mut self, amount: f32) -> (f32, f32) {
        if amount < 0.01 { return (0.0, 0.0); }
        let dt = 1.0 / self.sr;
        self.timer -= dt;
        if self.timer <= 0.0 && !self.active {
            self.active = true;
            self.age = 0.0;
            self.dur = 1.2 + self.rand() * 2.4;
            self.f0 = 54.0 + self.rand() * 78.0;
            self.f1 = self.f0 * (0.72 + self.rand() * 0.22);
            self.pan = self.rand() * 2.0 - 1.0;
            self.timer = 2.8 + self.rand() * (6.5 / (0.35 + amount));
        }
        if !self.active { return (0.0, 0.0); }
        self.age += dt;
        if self.age >= self.dur {
            self.active = false;
            return (0.0, 0.0);
        }
        let u = self.age / self.dur;
        let env = (u * PI).sin().powf(1.5);
        // Slow stick-slip groan sweep (like submarine/space-station titanium hull thermal flex)
        let f = self.f0 + (self.f1 - self.f0) * u + (u * 19.0).sin() * 2.4;
        self.ph1 += TAU * f * dt;
        self.ph2 += TAU * (f * 2.71) * dt;
        let stick = (self.ph1.sin() + 0.35 * self.ph2.sin()).tanh();
        let grit = (self.rand() * 2.0 - 1.0) * 0.14 * env;
        let raw = (stick * 0.65 + grit) * env;
        let c = 1.0 - (-TAU * 420.0 / self.sr).exp();
        self.lp += c * (raw - self.lp);
        let s = self.lp * amount * 0.11;
        let lg = ((1.0 - self.pan) * 0.5).max(0.0).sqrt();
        let rg = ((1.0 + self.pan) * 0.5).max(0.0).sqrt();
        (s * lg, s * rg)
    }
}

/// Module 6: Cinema Ambience Tilt EQ (Sub-Warmth + Air-Silk) & Mid/Side Stereo Width
pub struct CinemaEqWidth {
    low_l: f32, low_r: f32,
    hi_l: f32, hi_r: f32,
    c_low: f32,
    c_hi: f32,
}

impl CinemaEqWidth {
    pub fn new(sr: f32) -> Self {
        let s = sr.max(8000.0);
        Self {
            low_l: 0.0, low_r: 0.0, hi_l: 0.0, hi_r: 0.0,
            c_low: 1.0 - (-TAU * 135.0 / s).exp(),
            c_hi: 1.0 - (-TAU * 5800.0 / s).exp(),
        }
    }

    #[inline(always)]
    pub fn process(&mut self, in_l: f32, in_r: f32, sub_warmth: f32, air_silk: f32, width: f32) -> (f32, f32) {
        self.low_l += self.c_low * (in_l - self.low_l);
        self.low_r += self.c_low * (in_r - self.low_r);
        self.hi_l += self.c_hi * (in_l - self.hi_l);
        self.hi_r += self.c_hi * (in_r - self.hi_r);

        let sub_g = (sub_warmth - 0.5) * 0.95; // -0.47 .. +0.47
        let air_g = (air_silk - 0.5) * 0.85;
        let l = in_l + self.low_l * sub_g + (in_l - self.hi_l) * air_g;
        let r = in_r + self.low_r * sub_g + (in_r - self.hi_r) * air_g;

        // Mid/Side Stereo Width
        let w = clamp(width, 0.35, 1.85);
        let mid = 0.5 * (l + r);
        let side = 0.5 * (l - r) * w;
        (mid + side, mid - side)
    }
}
