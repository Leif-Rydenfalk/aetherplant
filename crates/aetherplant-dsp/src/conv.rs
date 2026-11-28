//! True Radix-2 FFT Overlap-Add Stereo Convolution + Chained Hybrid Frame Convolution
//! + Warm Psychoacoustic Eardrum & Room Distortion + Distance Air-Absorption Filter + ITD Pan.
//!
//! Signal chain (per Leif's acoustic physics spec):
//!   1. Frame Body Convolution #1 (soundwaves flowing through instrument wooden/metal frame)
//!   2. Warm Realistic Eardrum & Room Saturation (asymmetric psychoacoustic soft-clipping BEFORE hall reverb)
//!   3. Hybrid Frame + Early-Reflection Convolution #2 + Gentle Room Saturation
//!   4. True Mathematical FFT Stereo Convolution Reverb (x * IR, dense Cathedral/Space/Cave/Forest IR)
//!   5. Distance Air-Absorption Filter (high-frequency rolloff + wet/dry distance ratio) + ITD Stereo Pan

use core::f32::consts::PI;

const TAU: f32 = 2.0 * PI;

#[inline]
fn clamp(x: f32, a: f32, b: f32) -> f32 {
    if x < a { a } else if x > b { b } else { x }
}

/// In-place iterative Radix-2 Cooley-Tukey FFT (`n` must be a power of 2).
fn fft_in_place(re: &mut [f32], im: &mut [f32], inverse: bool) {
    let n = re.len();
    // Bit-reversal permutation
    let mut j = 0usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }

    let sign = if inverse { 1.0f32 } else { -1.0f32 };
    let mut len = 2usize;
    while len <= n {
        let half = len >> 1;
        let ang = sign * TAU / (len as f32);
        let wlen_re = ang.cos();
        let wlen_im = ang.sin();
        let mut i = 0usize;
        while i < n {
            let mut w_re = 1.0f32;
            let mut w_im = 0.0f32;
            for k in 0..half {
                let u_re = re[i + k];
                let u_im = im[i + k];
                let v_re = re[i + k + half] * w_re - im[i + k + half] * w_im;
                let v_im = re[i + k + half] * w_im + im[i + k + half] * w_re;
                re[i + k] = u_re + v_re;
                im[i + k] = u_im + v_im;
                re[i + k + half] = u_re - v_re;
                im[i + k + half] = u_im - v_im;
                let nw_re = w_re * wlen_re - w_im * wlen_im;
                let nw_im = w_re * wlen_im + w_im * wlen_re;
                w_re = nw_re;
                w_im = nw_im;
            }
            i += len;
        }
        len <<= 1;
    }

    if inverse {
        let inv_n = 1.0 / (n as f32);
        for i in 0..n {
            re[i] *= inv_n;
            im[i] *= inv_n;
        }
    }
}

/// True mathematical linear convolution `y = x * h` via Radix-2 FFT Overlap-Add.
pub fn convolve_fft_mono(x: &[f32], h: &[f32]) -> Vec<f32> {
    if x.is_empty() || h.is_empty() {
        return x.to_vec();
    }
    let nx = x.len();
    let nh = h.len();
    let out_len = nx + nh - 1;
    let mut out = vec![0.0f32; out_len];

    // Partitioned overlap-add for long IRs (block size B = 2048, FFT size = 4096)
    let block = 2048usize;
    let fft_n = 4096usize;
    let num_h_parts = (nh + block - 1) / block;

    // Precompute FFT of each IR partition
    let mut h_re_parts = Vec::with_capacity(num_h_parts);
    let mut h_im_parts = Vec::with_capacity(num_h_parts);
    for p in 0..num_h_parts {
        let mut h_re = vec![0.0f32; fft_n];
        let mut h_im = vec![0.0f32; fft_n];
        let start = p * block;
        let end = (start + block).min(nh);
        for i in start..end {
            h_re[i - start] = h[i];
        }
        fft_in_place(&mut h_re, &mut h_im, false);
        h_re_parts.push(h_re);
        h_im_parts.push(h_im);
    }

    let mut x_re = vec![0.0f32; fft_n];
    let mut x_im = vec![0.0f32; fft_n];
    let mut y_re = vec![0.0f32; fft_n];
    let mut y_im = vec![0.0f32; fft_n];

    let num_x_blocks = (nx + block - 1) / block;
    for xb in 0..num_x_blocks {
        for i in 0..fft_n { x_re[i] = 0.0; x_im[i] = 0.0; }
        let x_start = xb * block;
        let x_end = (x_start + block).min(nx);
        for i in x_start..x_end {
            x_re[i - x_start] = x[i];
        }
        fft_in_place(&mut x_re, &mut x_im, false);

        for p in 0..num_h_parts {
            let hr = &h_re_parts[p];
            let hi = &h_im_parts[p];
            for i in 0..fft_n {
                y_re[i] = x_re[i] * hr[i] - x_im[i] * hi[i];
                y_im[i] = x_re[i] * hi[i] + x_im[i] * hr[i];
            }
            fft_in_place(&mut y_re, &mut y_im, true);

            let out_off = (xb + p) * block;
            let copy_len = fft_n.min(out_len.saturating_sub(out_off));
            for i in 0..copy_len {
                out[out_off + i] += y_re[i];
            }
        }
    }

    out
}

/// Warm realistic psychoacoustic eardrum + room air saturation.
/// Simulates asymmetric tympanic membrane compliance (subtle 2nd harmonic warmth) + smooth compression.
pub fn apply_eardrum_distortion(l: &mut [f32], r: &mut [f32], sr: f32, drive: f32, warmth: f32) {
    let drive = clamp(drive, 0.0, 1.0);
    if drive < 0.005 { return; }
    // Gentle soft-knee psychoacoustic eardrum & warm room saturation (never harsh/fuzzy!)
    let g = 1.0 + drive * 2.1;
    let inv = 1.0 / (g * 0.92).tanh();
    let bias = 0.022 * drive * clamp(warmth, 0.2, 1.0);
    let dc_off = (bias * g).tanh() * inv;

    // Warm psychoacoustic air-smoothing lowpass
    let cut = 11500.0 - drive * 3600.0 * clamp(warmth, 0.2, 1.0);
    let rc = 1.0 / (TAU * clamp(cut, 2600.0, sr * 0.44));
    let alpha = (1.0 / sr) / (rc + 1.0 / sr);
    let mut lp_l = 0.0f32;
    let mut lp_r = 0.0f32;
    // DC blocker (20 Hz highpass)
    let mut prev_in_l = 0.0f32;
    let mut prev_out_l = 0.0f32;
    let mut prev_in_r = 0.0f32;
    let mut prev_out_r = 0.0f32;
    let r_dc = 1.0 - (TAU * 22.0 / sr);

    let wet = clamp(0.16 + drive * 0.44, 0.0, 0.62);
    let dry = 1.0 - wet * 0.45;

    for i in 0..l.len().min(r.len()) {
        let dl = l[i];
        let dr = r[i];
        let sl = ((dl + bias) * g).tanh() * inv - dc_off;
        let srr = ((dr + bias) * g).tanh() * inv - dc_off;
        lp_l += alpha * (sl - lp_l);
        lp_r += alpha * (srr - lp_r);
        let cl = lp_l - prev_in_l + r_dc * prev_out_l;
        prev_in_l = lp_l; prev_out_l = cl;
        let cr = lp_r - prev_in_r + r_dc * prev_out_r;
        prev_in_r = lp_r; prev_out_r = cr;
        l[i] = dl * dry + cl * wet * 0.85;
        r[i] = dr * dry + cr * wet * 0.85;
    }
}

/// Build a short physical wooden/stone/metal frame impulse response (~45ms) for chained body convolution.
fn build_frame_ir(sr: f32, frame_kind: u32) -> Vec<f32> {
    let n = ((0.045 * sr) as usize).clamp(256, 2048);
    let mut ir = vec![0.0f32; n];
    // Direct impulse + resonant frame modes (simulating soundwaves traveling through the body frame)
    ir[0] = 0.55;
    let modes: [(f32, f32, f32); 6] = match frame_kind {
        0 => [ // Spruce/Maple Violin & Piano Soundboard Frame
            (185.0, 26.0, 0.22), (278.0, 32.0, 0.25), (465.0, 38.0, 0.20),
            (920.0, 52.0, 0.14), (2450.0, 75.0, 0.16), (4800.0, 110.0, 0.08),
        ],
        1 => [ // Stone Cathedral / Vault Wall Frame
            (112.0, 18.0, 0.26), (240.0, 24.0, 0.22), (510.0, 34.0, 0.18),
            (1180.0, 48.0, 0.14), (2150.0, 68.0, 0.10), (3900.0, 95.0, 0.06),
        ],
        _ => [ // Metallic / Iron Nether Resonator Frame
            (142.0, 20.0, 0.24), (368.0, 28.0, 0.22), (795.0, 36.0, 0.19),
            (1640.0, 44.0, 0.16), (3120.0, 60.0, 0.13), (5600.0, 88.0, 0.09),
        ],
    };
    let mut energy = 0.0f32;
    for i in 1..n {
        let t = i as f32 / sr;
        let mut s = 0.0f32;
        for &(freq, decay, amp) in &modes {
            s += (TAU * freq * t).sin() * (-t * decay).exp() * amp;
        }
        // Early micro-reflections inside the frame cavity
        if i == (0.0042 * sr) as usize { s += 0.24; }
        if i == (0.0087 * sr) as usize { s -= 0.18; }
        if i == (0.0151 * sr) as usize { s += 0.14; }
        if i == (0.0238 * sr) as usize { s -= 0.10; }
        ir[i] = s;
        energy += s * s;
    }
    let norm = 1.0 / (ir[0] * ir[0] + energy).sqrt().max(0.001);
    for v in &mut ir { *v *= norm; }
    ir
}

/// Build a true dense stereo room/cathedral/space convolution IR for mathematical FFT convolution.
fn build_stereo_hall_ir(sr: f32, dur_sec: f32, damp_hz: f32, shimmer: f32, seed: u32) -> (Vec<f32>, Vec<f32>) {
    let dur = clamp(dur_sec, 0.8, 7.5);
    let n = (dur * sr) as usize;
    let mut ir_l = vec![0.0f32; n];
    let mut ir_r = vec![0.0f32; n];

    let mut x = if seed == 0 { 0xCAFE_BABE } else { seed };
    let mut next_signed = || -> f32 {
        x ^= x << 13; x ^= x >> 17; x ^= x << 5;
        (x as f32) * (2.0 / 4294967295.0) - 1.0
    };

    // Distinct stereo early reflections (real concert hall / cathedral geometry)
    let er_l: [(f32, f32); 8] = [
        (0.011, 0.58), (0.019, -0.46), (0.031, 0.39), (0.047, -0.32),
        (0.067, 0.28), (0.089, -0.24), (0.113, 0.20), (0.149, -0.16),
    ];
    let er_r: [(f32, f32); 8] = [
        (0.013, 0.56), (0.023, -0.44), (0.037, 0.37), (0.053, -0.31),
        (0.071, 0.27), (0.097, -0.22), (0.127, 0.18), (0.157, -0.15),
    ];
    for &(dt, g) in &er_l { let idx = (dt * sr) as usize; if idx < n { ir_l[idx] += g; } }
    for &(dt, g) in &er_r { let idx = (dt * sr) as usize; if idx < n { ir_r[idx] += g; } }

    // Dense diffused stereo velvet noise tail with progressive frequency-dependent damping
    let rc = 1.0 / (TAU * clamp(damp_hz, 800.0, sr * 0.42));
    let alpha = (1.0 / sr) / (rc + 1.0 / sr);
    let mut lp_l = 0.0f32;
    let mut lp_r = 0.0f32;
    let tau = dur / 6.91; // -60 dB at dur

    for i in 0..n {
        let t = i as f32 / sr;
        let bloom = clamp(t / 0.055, 0.0, 1.0);
        let env = bloom * (-t / tau).exp();
        let nl = next_signed() * env;
        let nr = next_signed() * env;
        lp_l += alpha * (nl - lp_l);
        lp_r += alpha * (nr - lp_r);
        let mut s_l = lp_l;
        let mut s_r = lp_r;
        if shimmer > 0.02 {
            // Subtle cathedral resonant harmonic sheen
            let sheen = ((TAU * 528.0 * t).sin() * 0.025 + (TAU * 792.0 * t).sin() * 0.018) * env * shimmer;
            s_l += sheen;
            s_r -= sheen * 0.85;
        }
        ir_l[i] += s_l * 0.55;
        ir_r[i] += s_r * 0.55;
    }

    // Energy normalize IR so convolution gain stays predictable & musical
    let e_l: f32 = ir_l.iter().map(|v| v * v).sum();
    let e_r: f32 = ir_r.iter().map(|v| v * v).sum();
    let norm = 1.0 / ((e_l + e_r) * 0.5).sqrt().max(0.001);
    for i in 0..n {
        ir_l[i] *= norm;
        ir_r[i] *= norm;
    }
    (ir_l, ir_r)
}

/// Convolve stereo signal `buf_l`/`buf_r` (length `n_sig`) with a REAL recorded stereo Impulse Response
/// `ir_l`/`ir_r` (length `n_ir`) using exact Radix-2 FFT overlap-add convolution, with clean RMS-matched
/// wet blend and gentle warm lowpass on the reverb tail (zero synthetic noise, zero harsh clipping).
pub fn convolve_with_real_ir(
    buf_l: &mut Vec<f32>,
    buf_r: &mut Vec<f32>,
    n_sig: usize,
    ir_l: &[f32],
    ir_r: &[f32],
    sr: f32,
    wet: f32,
    dry: f32,
    damp_hz: f32,
) -> usize {
    if n_sig == 0 || ir_l.is_empty() || buf_l.len() < n_sig || buf_r.len() < n_sig {
        return n_sig;
    }
    let sig_l = buf_l[..n_sig].to_vec();
    let sig_r = buf_r[..n_sig].to_vec();

    let mut wl = convolve_fft_mono(&sig_l, ir_l);
    let mut wr = convolve_fft_mono(&sig_r, ir_r);

    // Gentle warm lowpass on the wet hall tail only (keeps piano & violin crisp and natural)
    let rc = 1.0 / (TAU * clamp(damp_hz, 1200.0, sr * 0.44));
    let alpha = (1.0 / sr) / (rc + 1.0 / sr);
    let mut lp_l = 0.0f32;
    let mut lp_r = 0.0f32;
    for i in 0..wl.len() {
        lp_l += alpha * (wl[i] - lp_l);
        lp_r += alpha * (wr[i] - lp_r);
        wl[i] = lp_l;
        wr[i] = lp_r;
    }

    // Match wet RMS to dry RMS so reverb level is always musical and predictable
    let dry_rms = (sig_l.iter().chain(sig_r.iter()).map(|v| v * v).sum::<f32>() / (n_sig as f32 * 2.0)).sqrt().max(1e-6);
    let wet_rms = (wl[..n_sig].iter().chain(wr[..n_sig].iter()).map(|v| v * v).sum::<f32>() / (n_sig as f32 * 2.0)).sqrt().max(1e-6);
    let match_g = clamp(dry_rms / wet_rms, 0.05, 4.0);

    let out_len = wl.len();
    if buf_l.len() < out_len { buf_l.resize(out_len, 0.0); }
    if buf_r.len() < out_len { buf_r.resize(out_len, 0.0); }
    let w = clamp(wet, 0.0, 1.0) * match_g;
    let d = clamp(dry, 0.0, 1.2);
    for i in 0..out_len {
        let dl = if i < n_sig { sig_l[i] } else { 0.0 };
        let dr = if i < n_sig { sig_r[i] } else { 0.0 };
        buf_l[i] = dl * d + wl[i] * w;
        buf_r[i] = dr * d + wr[i] * w;
    }
    out_len
}

/// Full Chained Hybrid Convolution + Warm Eardrum/Room Distortion + Distance Filter + ITD Pan!
/// Runs in-place on `buf_l` / `buf_r` (grows buffer to hold the full convolution reverb tail).
pub fn process_chained_convolution(
    buf_l: &mut Vec<f32>,
    buf_r: &mut Vec<f32>,
    n: usize,
    sr: f32,
    frame_kind: u32,
    eardrum_drive: f32,
    chain_stages: u32,
    reverb_dur: f32,
    reverb_wet: f32,
    distance: f32, // 0.0 (close) .. 1.0 (far away)
    pan: f32,      // -1.0 (left) .. +1.0 (right)
    seed: u32,
) -> usize {
    if n == 0 || buf_l.len() < n || buf_r.len() < n { return 0; }
    let sr = clamp(sr, 8000.0, 96000.0);
    let dist = clamp(distance, 0.0, 1.0);
    let pan = clamp(pan, -1.0, 1.0);
    let stages = chain_stages.clamp(1, 3);

    // 0. Pre-normalize input headroom to -9 dBFS (peak = 0.35) so soft saturation NEVER hard-clips!
    let mut in_peak = 0.0f32;
    for i in 0..n {
        in_peak = in_peak.max(buf_l[i].abs()).max(buf_r[i].abs());
    }
    let pre_scale = if in_peak > 0.35 { 0.35 / in_peak } else { 1.0 };
    let mut cur_l: Vec<f32> = buf_l[..n].iter().map(|&v| v * pre_scale).collect();
    let mut cur_r: Vec<f32> = buf_r[..n].iter().map(|&v| v * pre_scale).collect();

    // 1. Chained Hybrid Frame Convolution + Gentle Warm Eardrum/Room Saturation
    //    (Simulates soundwaves flowing through the instrument frame & ear canal with full dynamics!)
    let frame_ir = build_frame_ir(sr, frame_kind);
    for st in 0..stages {
        let conv_l = convolve_fft_mono(&cur_l, &frame_ir);
        let conv_r = convolve_fft_mono(&cur_r, &frame_ir);
        let mix = 0.28 / ((st + 1) as f32).sqrt();
        for i in 0..cur_l.len() {
            cur_l[i] = cur_l[i] * (1.0 - mix * 0.35) + conv_l[i] * mix;
            cur_r[i] = cur_r[i] * (1.0 - mix * 0.35) + conv_r[i] * mix;
        }
        let stage_drive = eardrum_drive * (if st == 0 { 0.65 } else { 0.25 });
        apply_eardrum_distortion(&mut cur_l, &mut cur_r, sr, stage_drive, 0.75);
    }

    // 2. Distance Air-Absorption Filter on the direct path (ISO-9613 inspired HF rolloff)
    let dry_cut = 17000.0 * (1.0 - dist * 0.84) + 1200.0;
    let rc_d = 1.0 / (TAU * clamp(dry_cut, 800.0, sr * 0.44));
    let alpha_d = (1.0 / sr) / (rc_d + 1.0 / sr);
    let mut dlp_l = 0.0f32;
    let mut dlp_r = 0.0f32;
    let mut dir_l = vec![0.0f32; cur_l.len()];
    let mut dir_r = vec![0.0f32; cur_r.len()];
    for i in 0..cur_l.len() {
        dlp_l += alpha_d * (cur_l[i] - dlp_l);
        dlp_r += alpha_d * (cur_r[i] - dlp_r);
        dir_l[i] = dlp_l;
        dir_r[i] = dlp_r;
    }

    // 3. True Mathematical FFT Stereo Convolution Reverb (x * IR)
    let damp_hz = 5200.0 - dist * 2200.0;
    let (ir_l, ir_r) = build_stereo_hall_ir(sr, reverb_dur, damp_hz, 0.12, seed);
    let mut wet_l = convolve_fft_mono(&cur_l, &ir_l);
    let mut wet_r = convolve_fft_mono(&cur_r, &ir_r);

    // Match wet RMS to dry RMS so the reverb tail sits naturally behind the real instruments (never clips!)
    let dry_rms = (dir_l.iter().chain(dir_r.iter()).map(|v| v * v).sum::<f32>() / (dir_l.len() as f32 * 2.0)).sqrt().max(1e-5);
    let wet_rms = (wet_l[..n].iter().chain(wet_r[..n].iter()).map(|v| v * v).sum::<f32>() / (n as f32 * 2.0)).sqrt().max(1e-5);
    let wet_match = clamp(dry_rms / wet_rms, 0.05, 1.5);
    for i in 0..wet_l.len() {
        wet_l[i] *= wet_match;
        wet_r[i] *= wet_match;
    }

    // 4. Distance-aware Dry/Wet blend + Equal-Power Stereo Pan + Subtle ITD (NO harsh clipping!)
    let out_len = wet_l.len();
    if buf_l.len() < out_len { buf_l.resize(out_len, 0.0); }
    if buf_r.len() < out_len { buf_r.resize(out_len, 0.0); }

    let eff_wet = clamp(reverb_wet + dist * 0.25, 0.0, 0.90);
    let eff_dry = (1.0 - dist * 0.45) * (1.0 - eff_wet * 0.35);
    let pan_ang = (pan + 1.0) * 0.25 * PI;
    let p_l = pan_ang.cos() * 1.414;
    let p_r = pan_ang.sin() * 1.414;
    let itd_samps = ((pan.abs() * 0.00065) * sr) as usize;

    for i in 0..out_len {
        let dl = if i < dir_l.len() {
            let idx = if pan > 0.0 { i.saturating_sub(itd_samps) } else { i };
            dir_l[idx] * p_l
        } else { 0.0 };
        let dr = if i < dir_r.len() {
            let idx = if pan < 0.0 { i.saturating_sub(itd_samps) } else { i };
            dir_r[idx] * p_r
        } else { 0.0 };
        buf_l[i] = dl * eff_dry + wet_l[i] * eff_wet;
        buf_r[i] = dr * eff_dry + wet_r[i] * eff_wet;
    }

    out_len
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fft_convolution_matches_impulse_response() {
        let mut x = vec![0.0f32; 512];
        x[10] = 1.0;
        let h = vec![0.5f32, -0.25, 0.125];
        let y = convolve_fft_mono(&x, &h);
        assert!((y[10] - 0.5).abs() < 1e-4, "y[10]={}", y[10]);
        assert!((y[11] + 0.25).abs() < 1e-4, "y[11]={}", y[11]);
        assert!((y[12] - 0.125).abs() < 1e-4, "y[12]={}", y[12]);
    }

    #[test]
    fn chained_convolution_with_eardrum_distortion_produces_lush_tail() {
        let sr = 22050.0;
        let n = 4096;
        let mut l: Vec<f32> = (0..n).map(|i| (i as f32 * 220.0 * TAU / sr).sin() * 0.5 * (-(i as f32) / 1500.0).exp()).collect();
        let mut r = l.clone();
        let out_n = process_chained_convolution(&mut l, &mut r, n, sr, 0, 0.45, 2, 1.5, 0.55, 0.35, -0.25, 42);
        assert!(out_n > n + 20000, "expected real convolution reverb tail, got {out_n}");
        let tail_rms: f32 = l[n + 4000..n + 12000].iter().map(|v| v * v).sum::<f32>().sqrt();
        assert!(tail_rms > 0.01, "convolution tail too quiet: {tail_rms}");
    }
}
