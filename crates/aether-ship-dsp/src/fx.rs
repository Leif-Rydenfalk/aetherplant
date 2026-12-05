//! Pure-Rust Modular Effects Rack & 3D Binaural / Cosmic Shimmer / Living Hull Ambience.
//! Zero external crates, zero per-block heap allocations, branch-friendly SIMD-ready loops.

use core::f32::consts::PI;

const TAU: f32 = 2.0 * PI;

#[inline(always)]
fn clamp(x: f32, a: f32, b: f32) -> f32 {
    if !x.is_finite() { return a; }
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
        let env = (u * PI).sin().max(0.0).powf(1.5);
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

/// Module 7: Ultra-Stereo 4-Layer Short Studio Reverb & Ray-Traced Early Reflections Stack
/// Gives real 360° all-around-you studio envelopment with fully decorrelated Left & Right reflections!
pub struct StereoStudioStack {
    // Ray-traced early reflection delay line (up to 64ms)
    er_l: Vec<f32>,
    er_r: Vec<f32>,
    er_w: usize,
    // Short Studio Chamber A (0.20s ultra-stereo, 4 decorrelated L + 4 decorrelated R lines)
    st_a_l: [Vec<f32>; 4],
    st_a_r: [Vec<f32>; 4],
    idx_a_l: [usize; 4],
    idx_a_r: [usize; 4],
    lp_a_l: [f32; 4],
    lp_a_r: [f32; 4],
    // Short Studio Chamber B (0.36s wide envelopment, 4 decorrelated L + 4 decorrelated R lines)
    st_b_l: [Vec<f32>; 4],
    st_b_r: [Vec<f32>; 4],
    idx_b_l: [usize; 4],
    idx_b_r: [usize; 4],
    lp_b_l: [f32; 4],
    lp_b_r: [f32; 4],
    // Stereo allpass diffusers for silky studio smoothness (zero metallic ringing!)
    ap_l: [Vec<f32>; 2],
    ap_r: [Vec<f32>; 2],
    ap_i_l: [usize; 2],
    ap_i_r: [usize; 2],
    sr: f32,
}

impl StereoStudioStack {
    pub fn new(sr: f32) -> Self {
        let s = sr.max(8000.0);
        let ms = |m: f32| ((m * 0.001 * s) as usize).max(12);
        Self {
            er_l: vec![0.0; ms(64.0)],
            er_r: vec![0.0; ms(64.0)],
            er_w: 0,
            // Mutually prime, deliberately asymmetric L/R short times -> massive natural stereo width!
            st_a_l: [vec![0.0; ms(17.3)], vec![0.0; ms(25.9)], vec![0.0; ms(34.7)], vec![0.0; ms(44.1)]],
            st_a_r: [vec![0.0; ms(19.1)], vec![0.0; ms(28.3)], vec![0.0; ms(37.9)], vec![0.0; ms(48.7)]],
            idx_a_l: [0; 4], idx_a_r: [0; 4],
            lp_a_l: [0.0; 4], lp_a_r: [0.0; 4],
            st_b_l: [vec![0.0; ms(31.1)], vec![0.0; ms(43.3)], vec![0.0; ms(56.9)], vec![0.0; ms(68.3)]],
            st_b_r: [vec![0.0; ms(33.7)], vec![0.0; ms(46.7)], vec![0.0; ms(61.3)], vec![0.0; ms(73.9)]],
            idx_b_l: [0; 4], idx_b_r: [0; 4],
            lp_b_l: [0.0; 4], lp_b_r: [0.0; 4],
            ap_l: [vec![0.0; ms(4.7)], vec![0.0; ms(8.3)]],
            ap_r: [vec![0.0; ms(5.3)], vec![0.0; ms(9.7)]],
            ap_i_l: [0; 2], ap_i_r: [0; 2],
            sr: s,
        }
    }

    #[inline(always)]
    fn read_er(buf: &[f32], w: usize, delay_samps: usize) -> f32 {
        let len = buf.len();
        let d = delay_samps.min(len - 1);
        buf[(w + len - d) % len]
    }

    /// Process 1 stereo sample through Ray-Traced Haas Early Reflections + Dual Ultra-Stereo Short Studio Chambers!
    #[inline(always)]
    pub fn process(
        &mut self,
        in_l: f32,
        in_r: f32,
        er_ms_l: &[f32; 4],
        er_ms_r: &[f32; 4],
        damp: f32,
    ) -> (f32, f32) {
        let ms_k = self.sr * 0.001;
        // 1. Ray-Traced Stereo Early Reflections (actual wall distances around listener!)
        self.er_l[self.er_w] = in_l;
        self.er_r[self.er_w] = in_r;
        let mut erl = 0.0f32;
        let mut err = 0.0f32;
        for k in 0..4 {
            let dl = (er_ms_l[k] * ms_k) as usize;
            let dr = (er_ms_r[k] * ms_k) as usize;
            let w = 0.30 / (1.0 + k as f32 * 0.32);
            // Cross-wall reflection polarity alternation for natural 3D spaciousness!
            let sgn = if (k & 1) == 0 { 1.0 } else { -1.0 };
            erl += (Self::read_er(&self.er_l, self.er_w, dl) * 0.72 + Self::read_er(&self.er_r, self.er_w, dr + 19) * 0.28) * w * sgn;
            err += (Self::read_er(&self.er_r, self.er_w, dr) * 0.72 + Self::read_er(&self.er_l, self.er_w, dl + 23) * 0.28) * w * (-sgn);
        }
        self.er_w = (self.er_w + 1) % self.er_l.len();

        // 2. Short Studio Chamber A (tight 0.20s, high stereo decorrelation)
        let d_a = clamp(0.28 + damp * 0.30, 0.18, 0.62);
        let mut al = 0.0f32;
        let mut ar = 0.0f32;
        for k in 0..4 {
            let len_l = self.st_a_l[k].len();
            let il = self.idx_a_l[k];
            let ol = self.st_a_l[k][il];
            self.lp_a_l[k] += d_a * (ol - self.lp_a_l[k]);
            let inj_l = if (k & 1) == 0 { in_l + erl * 0.55 } else { in_r * 0.75 + in_l * 0.25 + erl * 0.45 };
            self.st_a_l[k][il] = inj_l * 0.28 + self.lp_a_l[k] * 0.70;
            self.idx_a_l[k] = (il + 1) % len_l;
            al += if (k & 1) == 0 { ol } else { -ol * 0.85 };

            let len_r = self.st_a_r[k].len();
            let ir = self.idx_a_r[k];
            let or = self.st_a_r[k][ir];
            self.lp_a_r[k] += d_a * (or - self.lp_a_r[k]);
            let inj_r = if (k & 1) == 0 { in_r + err * 0.55 } else { in_l * 0.75 + in_r * 0.25 + err * 0.45 };
            self.st_a_r[k][ir] = inj_r * 0.28 + self.lp_a_r[k] * 0.70;
            self.idx_a_r[k] = (ir + 1) % len_r;
            ar += if (k & 1) == 0 { or } else { -or * 0.85 };
        }

        // 3. Short Studio Chamber B (0.36s silky all-around-you stereo envelopment)
        let d_b = clamp(0.22 + damp * 0.28, 0.14, 0.56);
        let mut bl = 0.0f32;
        let mut br = 0.0f32;
        for k in 0..4 {
            let len_l = self.st_b_l[k].len();
            let il = self.idx_b_l[k];
            let ol = self.st_b_l[k][il];
            self.lp_b_l[k] += d_b * (ol - self.lp_b_l[k]);
            self.st_b_l[k][il] = (in_l * 0.65 + in_r * 0.35 + al * 0.22) * 0.26 + self.lp_b_l[k] * 0.80;
            self.idx_b_l[k] = (il + 1) % len_l;
            bl += if (k & 1) == 0 { ol } else { -ol * 0.90 };

            let len_r = self.st_b_r[k].len();
            let ir = self.idx_b_r[k];
            let or = self.st_b_r[k][ir];
            self.lp_b_r[k] += d_b * (or - self.lp_b_r[k]);
            self.st_b_r[k][ir] = (in_r * 0.65 + in_l * 0.35 + ar * 0.22) * 0.26 + self.lp_b_r[k] * 0.80;
            self.idx_b_r[k] = (ir + 1) % len_r;
            br += if (k & 1) == 0 { or } else { -or * 0.90 };
        }

        // 4. Stereo Allpass Diffusion (turns raw comb taps into liquid studio air!)
        let mut yl = erl * 0.58 + al * 0.42 + bl * 0.36;
        let mut yr = err * 0.58 + ar * 0.42 + br * 0.36;
        for s in 0..2 {
            let g = if s == 0 { 0.52 } else { 0.44 };
            let len_l = self.ap_l[s].len();
            let il = self.ap_i_l[s];
            let dl = self.ap_l[s][il];
            let vl = yl - g * dl;
            self.ap_l[s][il] = vl;
            self.ap_i_l[s] = (il + 1) % len_l;
            yl = dl + g * vl;

            let len_r = self.ap_r[s].len();
            let ir = self.ap_i_r[s];
            let dr = self.ap_r[s][ir];
            let vr = yr - g * dr;
            self.ap_r[s][ir] = vr;
            self.ap_i_r[s] = (ir + 1) % len_r;
            yr = dr + g * vr;
        }

        // Slight stereo Side boost (+28%) so the short studio reverb wraps unmistakably around both ears!
        let mid = 0.5 * (yl + yr);
        let side = 0.5 * (yl - yr) * 1.42;
        (mid + side, mid - side)
    }
}

/// Module 8: Clean High-Headroom Studio Glue Compressor + Zero-Distortion Transparent Peak Limiter
/// Replaces harsh/fuzzy `tanh` clipping so loud artillery & full orchestra stay CRYSTAL-CLEAR!
pub struct CleanMasterDynamics {
    dc_l: f32,
    dc_r: f32,
    auto_rms_sq: f32, // Slow auto-compressor / LUFS leveler over time!
    auto_gain: f32,
    glue_env: f32,    // Fast/mid musical bus compressor
    lim_env: f32,     // True 16-sample lookahead peak limiter!
    lim_gain: f32,
    la_l: [f32; 16],
    la_r: [f32; 16],
    la_w: usize,
    sr: f32,
}

impl CleanMasterDynamics {
    pub fn new(sr: f32) -> Self {
        Self {
            dc_l: 0.0, dc_r: 0.0,
            auto_rms_sq: 0.03, auto_gain: 1.0,
            glue_env: 0.08, lim_env: 0.0, lim_gain: 1.0,
            la_l: [0.0; 16], la_r: [0.0; 16], la_w: 0,
            sr: sr.max(8000.0),
        }
    }

    /// 3-Stage Pro Mastering Dynamics:
    ///   1. 26 Hz Sub-Sonic DC Blocker (prevents low-end hull rumble from ever choking/destroying audio)
    ///   2. Slow Auto-Compressor / Auto-Leveler (adjusts smoothly over time so every room/event stays realistic!)
    ///   3. Musical Bus Compressor + 16-Sample Lookahead Transparent Brickwall Limiter (ceiling 0.89, ZERO clip!)
    #[inline(always)]
    pub fn process(&mut self, raw_l: f32, raw_r: f32, comp_strength: f32) -> (f32, f32) {
        let raw_l = if raw_l.is_finite() { raw_l } else { 0.0 };
        let raw_r = if raw_r.is_finite() { raw_r } else { 0.0 };
        let sr = self.sr;
        // 1. 26 Hz DC-Blocker HPF
        let c_dc = 1.0 - (-TAU * 26.0 / sr).exp();
        self.dc_l += c_dc * (raw_l - self.dc_l);
        self.dc_r += c_dc * (raw_r - self.dc_r);
        let in_l = raw_l - self.dc_l;
        let in_r = raw_r - self.dc_r;

        let cs = clamp(comp_strength, 0.0, 1.0);

        // 2. Slow Auto-Compressor / Auto-Leveler (adapts smoothly over ~450ms to maintain realistic target level!)
        let pwr = 0.5 * (in_l * in_l + in_r * in_r);
        let c_rms = 1.0 - (-1.0 / (0.38 * sr)).exp();
        self.auto_rms_sq += c_rms * (pwr - self.auto_rms_sq);
        let rms = self.auto_rms_sq.sqrt().max(0.028);
        let target_auto = clamp((0.20 / rms).powf(0.42 * (0.35 + cs * 0.65)), 0.45, 2.15);
        let c_ag = 1.0 - (-1.0 / (0.55 * sr)).exp();
        self.auto_gain += c_ag * (target_auto - self.auto_gain);

        let al = in_l * self.auto_gain;
        let ar = in_r * self.auto_gain;

        // 3. Musical Bus Compressor (12ms attack, 140ms release)
        let peak = al.abs().max(ar.abs());
        let atk_g = 1.0 - (-1.0 / (0.012 * sr)).exp();
        let rel_g = 1.0 - (-1.0 / (0.140 * sr)).exp();
        let cg = if peak > self.glue_env { atk_g } else { rel_g };
        self.glue_env += cg * (peak - self.glue_env);

        let thresh = 0.24f32;
        let makeup = 1.12 + cs * 0.58;
        let glue_gain = if self.glue_env > thresh && cs > 0.01 {
            (self.glue_env / thresh).powf(-0.52 * cs) * makeup
        } else {
            makeup
        };
        let gl = al * glue_gain;
        let gr = ar * glue_gain;

        // 4. True 16-Sample Lookahead Transparent Peak Limiter (detects peak BEFORE audio arrives!)
        let det_p = gl.abs().max(gr.abs());
        let del_l = self.la_l[self.la_w];
        let del_r = self.la_r[self.la_w];
        self.la_l[self.la_w] = gl;
        self.la_r[self.la_w] = gr;
        self.la_w = (self.la_w + 1) & 15;

        let atk_l = 1.0 - (-1.0 / (0.00028 * sr)).exp();
        let rel_l = 1.0 - (-1.0 / (0.095 * sr)).exp();
        let cl = if det_p > self.lim_env { atk_l } else { rel_l };
        self.lim_env += cl * (det_p - self.lim_env);

        let ceiling = 0.89f32;
        let target_lim = if self.lim_env > ceiling { ceiling / self.lim_env } else { 1.0 };
        let lg_c = if target_lim < self.lim_gain { atk_l } else { rel_l };
        self.lim_gain += lg_c * (target_lim - self.lim_gain);

        let mut ol = del_l * self.lim_gain;
        let mut or = del_r * self.lim_gain;
        // Real-world smooth exponential loudness ceiling (1 - e^-x above 0.55): NEVER harsh brick-clip!
        let exp_ceil = |x: f32| -> f32 {
            let ax = x.abs();
            if ax <= 0.55 { x } else { x.signum() * (0.55 + 0.35 * (1.0 - (-(ax - 0.55) / 0.35).exp())) }
        };
        ol = exp_ceil(ol);
        or = exp_ceil(or);
        (ol, or)
    }
}
