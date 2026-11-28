//! Built-In Pitch-Tracking Auto-Tune + Formant Vocal & Bio-Acoustic Animal Synthesizer
//!
//! 1. `apply_autotune`: Autocorrelation F0 tracker + scale quantizer (Chromatic, Minor/Moll,
//!    Phrygian, Major, Harmonic Minor, Pentatonic) + smooth overlap-add pitch shifter.
//! 2. `render_vocal_animal`:
//!    - Human Voices (0=Angelic Choir Aah, 1=Dark Choir Ooh, 2=Nordic Throat Chant, 3=Ghost Whisper)
//!    - Animal Bio-Acoustics (4=Wolf Howl, 5=Raven Caw, 6=Owl Hoot, 7=Beast/Bear Growl,
//!      8=Deep Leviathan/Whale Call, 9=Dragon/Warden Roar)

use core::f32::consts::PI;

const TAU: f32 = 2.0 * PI;

#[inline]
fn clamp(x: f32, a: f32, b: f32) -> f32 {
    if x < a { a } else if x > b { b } else { x }
}

#[derive(Clone, Copy)]
struct Rng(u32);
impl Rng {
    #[inline] fn new(seed: u32) -> Self { Self(if seed == 0 { 0x1234_5678 } else { seed }) }
    #[inline] fn next_u32(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13; x ^= x >> 17; x ^= x << 5;
        self.0 = x; x
    }
    #[inline] fn signed(&mut self) -> f32 { (self.next_u32() as f32) * (2.0 / 4294967295.0) - 1.0 }
}

#[derive(Clone, Copy, Default)]
struct Bandpass {
    b0: f32, b2: f32, a1: f32, a2: f32,
    z1: f32, z2: f32,
}

impl Bandpass {
    fn new(sr: f32, freq: f32, q: f32) -> Self {
        let f = clamp(freq, 40.0, sr * 0.44);
        let q = clamp(q, 0.5, 24.0);
        let w0 = TAU * f / sr;
        let alpha = w0.sin() / (2.0 * q);
        let cosw = w0.cos();
        let inv = 1.0 / (1.0 + alpha);
        Self { b0: alpha * inv, b2: -alpha * inv, a1: (-2.0 * cosw) * inv, a2: (1.0 - alpha) * inv, z1: 0.0, z2: 0.0 }
    }

    #[inline]
    fn process(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.z1;
        self.z1 = -self.a1 * y + self.z2;
        self.z2 = self.b2 * x - self.a2 * y;
        y
    }
}

/// Quantize a continuous MIDI pitch to the nearest note in the chosen scale.
/// `scale_kind`: 0=Chromatic, 1=Natural Minor (Moll), 2=Phrygian, 3=Major, 4=Harmonic Minor, 5=Minor Pentatonic
fn quantize_midi(midi: f32, root_pc: u32, scale_kind: u32) -> f32 {
    let intervals: &[i32] = match scale_kind {
        0 => &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        1 => &[0, 2, 3, 5, 7, 8, 10], // Natural Minor (Moll)
        2 => &[0, 1, 3, 5, 7, 8, 10], // Phrygian (dark grim)
        3 => &[0, 2, 4, 5, 7, 9, 11], // Major
        4 => &[0, 2, 3, 5, 7, 8, 11], // Harmonic Minor
        _ => &[0, 3, 5, 7, 10],       // Minor Pentatonic
    };
    let root = (root_pc % 12) as i32;
    let base_oct = ((midi / 12.0).floor() as i32) * 12;
    let mut best = midi;
    let mut best_d = 999.0f32;
    for oct in -1..=1 {
        for &iv in intervals {
            let cand = (base_oct + oct * 12 + root + iv) as f32;
            let d = (cand - midi).abs();
            if d < best_d {
                best_d = d;
                best = cand;
            }
        }
    }
    best
}

/// Detect fundamental frequency via normalized autocorrelation on a short analysis frame.
fn detect_pitch(frame: &[f32], sr: f32) -> Option<f32> {
    let min_lag = ((sr / 900.0) as usize).max(16);
    let max_lag = ((sr / 65.0) as usize).min(frame.len() / 2);
    if max_lag <= min_lag { return None; }

    let energy: f32 = frame.iter().map(|v| v * v).sum();
    if energy < 1e-4 { return None; }

    let mut best_lag = 0usize;
    let mut best_corr = 0.0f32;
    for lag in min_lag..max_lag {
        let mut sum = 0.0f32;
        let mut e1 = 0.0f32;
        let mut e2 = 0.0f32;
        let len = frame.len() - lag;
        for i in 0..len {
            let a = frame[i];
            let b = frame[i + lag];
            sum += a * b;
            e1 += a * a;
            e2 += b * b;
        }
        let corr = sum / (e1 * e2).sqrt().max(1e-7);
        if corr > best_corr {
            best_corr = corr;
            best_lag = lag;
        }
    }
    if best_corr > 0.42 && best_lag > 0 {
        Some(sr / (best_lag as f32))
    } else {
        None
    }
}

/// Built-in Auto-Tune processor (in-place on `buf_l` / `buf_r`).
pub fn apply_autotune(
    buf_l: &mut [f32],
    buf_r: &mut [f32],
    n: usize,
    sr: f32,
    root_pc: u32,
    scale_kind: u32,
    retune_speed: f32, // 0.0 gentle .. 1.0 hard snap
    mix: f32,
) -> usize {
    let n = n.min(buf_l.len()).min(buf_r.len());
    if n < 512 { return n; }
    let speed = clamp(retune_speed, 0.05, 1.0);
    let mix = clamp(mix, 0.0, 1.0);

    let win = ((0.036 * sr) as usize).clamp(512, 2048);
    let hop = win / 4;
    let mut out_l = vec![0.0f32; n];
    let mut out_r = vec![0.0f32; n];
    let mut norm_w = vec![0.0f32; n];
    let mut smooth_ratio = 1.0f32;

    let mut pos = 0usize;
    while pos + win <= n {
        // Mono sum for pitch detection
        let mut mono = vec![0.0f32; win];
        for i in 0..win { mono[i] = 0.5 * (buf_l[pos + i] + buf_r[pos + i]); }

        let target_ratio = if let Some(f0) = detect_pitch(&mono, sr) {
            let midi = 69.0 + 12.0 * (f0 / 440.0).log2();
            let q_midi = quantize_midi(midi, root_pc, scale_kind);
            clamp(2.0f32.powf((q_midi - midi) / 12.0), 0.72, 1.38)
        } else {
            1.0
        };

        smooth_ratio += (target_ratio - smooth_ratio) * (0.18 + 0.82 * speed);

        // Hann-windowed resampled grain overlap-add
        let half = (win as f32) * 0.5;
        for i in 0..win {
            let w = 0.5 - 0.5 * (TAU * (i as f32) / (win as f32)).cos();
            let src_f = half + ((i as f32) - half) * smooth_ratio;
            let s0 = (src_f.floor() as isize).clamp(0, (win - 2) as isize) as usize;
            let frac = clamp(src_f - (s0 as f32), 0.0, 1.0);
            let vl = buf_l[pos + s0] * (1.0 - frac) + buf_l[pos + s0 + 1] * frac;
            let vr = buf_r[pos + s0] * (1.0 - frac) + buf_r[pos + s0 + 1] * frac;
            out_l[pos + i] += vl * w;
            out_r[pos + i] += vr * w;
            norm_w[pos + i] += w;
        }
        pos += hop;
    }

    for i in 0..n {
        if norm_w[i] > 0.01 {
            let tuned_l = out_l[i] / norm_w[i];
            let tuned_r = out_r[i] / norm_w[i];
            buf_l[i] = buf_l[i] * (1.0 - mix) + tuned_l * mix;
            buf_r[i] = buf_r[i] * (1.0 - mix) + tuned_r * mix;
        }
    }
    n
}

/// Synthesize realistic Human Voices & Bio-Acoustic Animal Sounds using a glottal pulse +
/// 4-formant vocal tract resonator + breath/roar turbulence + optional Auto-Tune snap!
/// `kind`:
///   0 = Angelic Choir Aah, 1 = Dark Choir Ooh, 2 = Nordic Throat Chant, 3 = Ghost Whisper,
///   4 = Wolf Howl, 5 = Raven / Crow Caw, 6 = Owl Hoot, 7 = Bear / Beast Growl,
///   8 = Deep Leviathan / Whale Call, 9 = Dragon / Warden Roar
pub fn render_vocal_animal(
    out_l: &mut Vec<f32>,
    out_r: &mut Vec<f32>,
    sr: f32,
    kind: u32,
    base_freq: f32,
    dur: f32,
    grit: f32,
    autotune_amt: f32,
    root_pc: u32,
    scale_kind: u32,
    seed: u32,
) -> usize {
    let sr = clamp(sr, 8000.0, 96000.0);
    let dur = clamp(dur, 0.25, 10.0);
    let n = (dur * sr) as usize;
    if out_l.len() < n { out_l.resize(n, 0.0); }
    if out_r.len() < n { out_r.resize(n, 0.0); }
    for i in 0..n { out_l[i] = 0.0; out_r[i] = 0.0; }

    let mut rng = Rng::new(seed ^ (kind.wrapping_mul(0x9E3779B9)));

    // 4-formant vocal tract (F1, F2, F3, F4) per human voice or animal species
    let formants: [(f32, f32, f32); 4] = match kind {
        0 => [(720.0, 7.0, 1.0), (1180.0, 8.0, 0.72), (2550.0, 10.0, 0.45), (3400.0, 12.0, 0.25)], // Choir Aah
        1 => [(340.0, 7.0, 1.0), (760.0, 8.0, 0.65),  (2350.0, 10.0, 0.30), (3100.0, 12.0, 0.16)], // Dark Choir Ooh
        2 => [(480.0, 9.0, 1.0), (1050.0, 12.0, 0.85),(1850.0, 14.0, 0.75), (2750.0, 14.0, 0.45)], // Nordic Throat Chant
        3 => [(620.0, 5.0, 0.6), (1450.0, 6.0, 0.90), (2650.0, 8.0, 0.80),  (4200.0, 8.0, 0.55)],  // Ghost Whisper
        4 => [(420.0, 8.0, 1.0), (920.0, 9.0, 0.78),  (1950.0, 10.0, 0.32), (3100.0, 10.0, 0.14)], // Wolf Howl
        5 => [(780.0, 6.0, 0.9), (1650.0, 7.0, 1.0),  (2680.0, 8.0, 0.72),  (3900.0, 8.0, 0.35)],  // Raven Caw
        6 => [(380.0, 12.0, 1.0),(760.0, 12.0, 0.35), (1500.0, 10.0, 0.12), (2400.0, 10.0, 0.06)], // Owl Hoot
        7 => [(220.0, 5.0, 1.0), (540.0, 6.0, 0.85),  (1120.0, 7.0, 0.55),  (2100.0, 8.0, 0.30)],  // Bear / Beast Growl
        8 => [(180.0, 9.0, 1.0), (460.0, 10.0, 0.75), (980.0, 12.0, 0.45),  (1750.0, 12.0, 0.22)], // Whale / Leviathan
        _ => [(160.0, 4.5, 1.0), (420.0, 5.5, 0.92),  (1080.0, 6.5, 0.68),  (2350.0, 7.5, 0.45)],  // Dragon / Warden Roar
    };

    let mut fl: [Bandpass; 4] = [
        Bandpass::new(sr, formants[0].0, formants[0].1),
        Bandpass::new(sr, formants[1].0, formants[1].1),
        Bandpass::new(sr, formants[2].0, formants[2].1),
        Bandpass::new(sr, formants[3].0, formants[3].1),
    ];
    let mut fr: [Bandpass; 4] = [
        Bandpass::new(sr, formants[0].0 * 1.015, formants[0].1),
        Bandpass::new(sr, formants[1].0 * 0.988, formants[1].1),
        Bandpass::new(sr, formants[2].0 * 1.012, formants[2].1),
        Bandpass::new(sr, formants[3].0 * 0.992, formants[3].1),
    ];

    let f0_base = clamp(base_freq, 38.0, 1400.0);
    let mut ph1 = 0.0f32;
    let mut ph2 = 0.25f32;
    let mut sub_ph = 0.0f32;

    for i in 0..n {
        let t = i as f32 / sr;
        let u = t / dur;

        // Species/voice-specific pitch contour & amplitude envelope
        let (f_mult, env, breath_amt, growl_hz) = match kind {
            0 | 1 | 2 => { // Choir / Chant
                let vib = 1.0 + 0.014 * (t * 5.2 * TAU).sin() * clamp(t / 0.35, 0.0, 1.0);
                let e = clamp(t / 0.28, 0.0, 1.0) * clamp((1.0 - u) / 0.24, 0.0, 1.0);
                (vib, e, if kind == 2 { 0.14 } else { 0.10 }, if kind == 2 { 28.0 } else { 0.0 })
            }
            3 => { // Ghost Whisper
                let e = (u * PI).sin();
                (1.0 + 0.03 * (t * 2.1 * TAU).sin(), e, 0.88, 0.0)
            }
            4 => { // Wolf Howl (rises into mournful sustained pitch then glides down)
                let contour = if u < 0.22 { 0.65 + 0.35 * (u / 0.22) }
                              else if u < 0.72 { 1.0 + 0.018 * (t * 4.8 * TAU).sin() }
                              else { 1.0 - 0.28 * ((u - 0.72) / 0.28) };
                let e = clamp(u / 0.18, 0.0, 1.0) * clamp((1.0 - u) / 0.25, 0.0, 1.0);
                (contour, e, 0.16, 0.0)
            }
            5 => { // Raven Caw (harsh downward rasp)
                let contour = 1.15 - 0.38 * u;
                let e = clamp(u / 0.08, 0.0, 1.0) * (1.0 - u).powf(0.8);
                (contour, e, 0.32, 42.0)
            }
            6 => { // Owl Hoot (pure hollow coo with gentle rise-fall)
                let contour = 0.92 + 0.12 * (u * PI).sin();
                let e = (u * PI).sin().powf(1.2);
                (contour, e, 0.12, 0.0)
            }
            7 | 9 => { // Bear Growl / Dragon Warden Roar
                let contour = 1.08 - 0.32 * u + 0.06 * (t * 7.5 * TAU).sin();
                let e = clamp(u / 0.10, 0.0, 1.0) * clamp((1.0 - u) / 0.28, 0.0, 1.0);
                (contour, e, 0.42 + grit * 0.25, if kind == 9 { 24.0 } else { 32.0 })
            }
            _ => { // Whale / Leviathan deep haunting glide
                let contour = 0.72 + 0.48 * (u * PI * 1.15).sin();
                let e = (u * PI).sin();
                (contour, e, 0.10, 0.0)
            }
        };

        let f = f0_base * f_mult;
        ph1 = (ph1 + f / sr).fract();
        ph2 = (ph2 + (f * 1.006) / sr).fract();
        sub_ph = (sub_ph + (f * 0.5) / sr).fract();

        // Rosenberg-style glottal pulse (rich harmonic buzz)
        let glot1 = if ph1 < 0.45 { (ph1 / 0.45 * PI).sin() } else { -0.25 * ((ph1 - 0.45) / 0.55 * PI).sin() };
        let glot2 = if ph2 < 0.45 { (ph2 / 0.45 * PI).sin() } else { -0.25 * ((ph2 - 0.45) / 0.55 * PI).sin() };
        let growl_mod = if growl_hz > 0.1 { 0.65 + 0.35 * (t * growl_hz * TAU).sin() } else { 1.0 };
        let noise = rng.signed() * breath_amt;

        let exc_l = ((glot1 * 0.65 + glot2 * 0.35 + (sub_ph * TAU).sin() * (0.28 * grit)) * growl_mod + noise) * env;
        let exc_r = ((glot2 * 0.65 + glot1 * 0.35 + (sub_ph * TAU).sin() * (0.28 * grit)) * growl_mod + rng.signed() * breath_amt) * env;

        let mut sl = 0.0f32;
        let mut srr = 0.0f32;
        for k in 0..4 {
            sl += fl[k].process(exc_l) * formants[k].2;
            srr += fr[k].process(exc_r) * formants[k].2;
        }
        let drive_g = 1.0 + grit * 4.5;
        out_l[i] = (sl * drive_g * 0.55).tanh() * 0.85;
        out_r[i] = (srr * drive_g * 0.55).tanh() * 0.85;
    }

    if autotune_amt > 0.02 {
        apply_autotune(out_l, out_r, n, sr, root_pc, scale_kind, autotune_amt, clamp(autotune_amt, 0.0, 1.0));
    }

    n
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn autotune_runs_cleanly_on_detuned_voice() {
        let sr = 22050.0;
        let n = 11025;
        // 452 Hz (between A4=440 and Bb4=466) -> should snap cleanly without NaNs
        let mut l: Vec<f32> = (0..n).map(|i| (i as f32 * 452.0 * TAU / sr).sin() * 0.6).collect();
        let mut r = l.clone();
        let out_n = apply_autotune(&mut l, &mut r, n, sr, 9, 1, 0.9, 1.0);
        assert_eq!(out_n, n);
        let peak = l.iter().fold(0.0f32, |a, &b| a.max(b.abs()));
        assert!(peak > 0.1 && peak.is_finite());
    }

    #[test]
    fn vocal_and_animal_engines_render_audible_finite_audio() {
        let mut l = Vec::new();
        let mut r = Vec::new();
        for kind in 0..10 {
            let f = if kind >= 7 { 95.0 } else { 260.0 };
            let n = render_vocal_animal(&mut l, &mut r, 22050.0, kind, f, 0.7, 0.4, 0.5, 2, 1, 77 + kind);
            assert!(n > 8000);
            let peak = l[..n].iter().fold(0.0f32, |a, &b| a.max(b.abs()));
            assert!(peak > 0.02 && peak.is_finite(), "kind {kind} bad peak {peak}");
        }
    }
}
