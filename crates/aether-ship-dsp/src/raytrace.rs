//! Real Multi-Bounce (6-Bounce) Geometric Acoustic Raytracer & Physical Room Entrances/Exits.
//!
//! Physics modeled per AAA game-audio architecture (Steam Audio / Dead Space / Alien: Isolation):
//!   1. 32 rays cast 360° from listener x 6 specular bounces each = 192 wall/doorway intersections!
//!   2. True vector reflection R = D - 2(D·N)N off every physical bulkhead segment, shooting straight
//!      through OPEN doorways into adjacent rooms and bouncing inside them!
//!   3. Real Mean Free Path (MFP), real Eyring RT60, and real Left/Right early-reflection arrival
//!      times (ms) accumulated across bounces 1..4!
//!   4. Per-source dynamic stereo-width distance law:
//!      CLOSE sources = WIDE STEREO (enveloping both ears);
//!      FAR sources   = NARROW / MONO collapse + darker air absorption + structural hull shake!
//!   5. Multi-pass source tracing: direct LOS + open-doorway portal diffraction + 2nd-order corridor bounce!

use core::f32::consts::PI;

const TAU: f32 = 2.0 * PI;
const BASE_SHIP_W_M: f32 = 28.0;
const BASE_SHIP_L_M: f32 = 22.0;
const SPEED_OF_SOUND: f32 = 343.0;

pub const NUM_RAYS: usize = 32;
pub const VIS_BOUNCES: usize = 3; // Export 3 bounce vertices per ray (32*3*2 = 192 floats) for live UI rendering!
pub const TRACE_BOUNCES: usize = 6; // Full 6-bounce specular acoustic integration!
pub const NUM_DOORS: usize = 5;

#[derive(Clone, Copy)]
pub struct WallSeg {
    pub x1: f32, pub z1: f32, pub x2: f32, pub z2: f32,
    pub absorb: f32,
    pub is_door: bool,
}

#[derive(Clone, Copy)]
pub struct DoorPortal {
    pub cx: f32, pub cz: f32,
    pub room_a: usize, pub room_b: usize,
}

pub const DOORS: [DoorPortal; NUM_DOORS] = [
    DoorPortal { cx: 0.50, cz: 0.30, room_a: 0, room_b: 1 },
    DoorPortal { cx: 0.36, cz: 0.50, room_a: 2, room_b: 1 },
    DoorPortal { cx: 0.64, cz: 0.50, room_a: 3, room_b: 1 },
    DoorPortal { cx: 0.50, cz: 0.68, room_a: 4, room_b: 1 },
    DoorPortal { cx: 0.215, cz: 0.68, room_a: 2, room_b: 4 },
];

pub const WALLS: [WallSeg; 27] = [
    WallSeg { x1: 0.25, z1: 0.04, x2: 0.75, z2: 0.04, absorb: 0.24, is_door: false },
    WallSeg { x1: 0.25, z1: 0.04, x2: 0.25, z2: 0.30, absorb: 0.22, is_door: false },
    WallSeg { x1: 0.75, z1: 0.04, x2: 0.75, z2: 0.30, absorb: 0.22, is_door: false },
    WallSeg { x1: 0.25, z1: 0.30, x2: 0.43, z2: 0.30, absorb: 0.20, is_door: false },
    WallSeg { x1: 0.57, z1: 0.30, x2: 0.75, z2: 0.30, absorb: 0.20, is_door: false },
    WallSeg { x1: 0.43, z1: 0.30, x2: 0.57, z2: 0.30, absorb: 0.14, is_door: true  },

    WallSeg { x1: 0.04, z1: 0.32, x2: 0.36, z2: 0.32, absorb: 0.42, is_door: false },
    WallSeg { x1: 0.04, z1: 0.32, x2: 0.04, z2: 0.68, absorb: 0.44, is_door: false },
    WallSeg { x1: 0.04, z1: 0.68, x2: 0.18, z2: 0.68, absorb: 0.38, is_door: false },
    WallSeg { x1: 0.25, z1: 0.68, x2: 0.36, z2: 0.68, absorb: 0.38, is_door: false },
    WallSeg { x1: 0.18, z1: 0.68, x2: 0.25, z2: 0.68, absorb: 0.18, is_door: true  },

    WallSeg { x1: 0.36, z1: 0.30, x2: 0.36, z2: 0.44, absorb: 0.16, is_door: false },
    WallSeg { x1: 0.36, z1: 0.56, x2: 0.36, z2: 0.68, absorb: 0.16, is_door: false },
    WallSeg { x1: 0.36, z1: 0.44, x2: 0.36, z2: 0.56, absorb: 0.16, is_door: true  },

    WallSeg { x1: 0.64, z1: 0.30, x2: 0.64, z2: 0.44, absorb: 0.12, is_door: false },
    WallSeg { x1: 0.64, z1: 0.56, x2: 0.64, z2: 0.68, absorb: 0.12, is_door: false },
    WallSeg { x1: 0.64, z1: 0.44, x2: 0.64, z2: 0.56, absorb: 0.12, is_door: true  },

    WallSeg { x1: 0.64, z1: 0.32, x2: 0.96, z2: 0.32, absorb: 0.10, is_door: false },
    WallSeg { x1: 0.96, z1: 0.32, x2: 0.96, z2: 0.68, absorb: 0.08, is_door: false },
    WallSeg { x1: 0.64, z1: 0.68, x2: 0.96, z2: 0.68, absorb: 0.10, is_door: false },

    WallSeg { x1: 0.14, z1: 0.68, x2: 0.18, z2: 0.68, absorb: 0.14, is_door: false },
    WallSeg { x1: 0.36, z1: 0.68, x2: 0.42, z2: 0.68, absorb: 0.14, is_door: false },
    WallSeg { x1: 0.58, z1: 0.68, x2: 0.64, z2: 0.68, absorb: 0.14, is_door: false },
    WallSeg { x1: 0.42, z1: 0.68, x2: 0.58, z2: 0.68, absorb: 0.14, is_door: true  },
    WallSeg { x1: 0.14, z1: 0.68, x2: 0.14, z2: 0.96, absorb: 0.12, is_door: false },
    WallSeg { x1: 0.86, z1: 0.68, x2: 0.86, z2: 0.96, absorb: 0.12, is_door: false },
    WallSeg { x1: 0.14, z1: 0.96, x2: 0.86, z2: 0.96, absorb: 0.10, is_door: false },
];

#[inline]
fn clamp(x: f32, a: f32, b: f32) -> f32 {
    if x < a { a } else if x > b { b } else { x }
}

#[inline]
fn ray_seg_intersect(ox: f32, oz: f32, dx: f32, dz: f32, w: &WallSeg) -> Option<f32> {
    let sx = w.x2 - w.x1;
    let sz = w.z2 - w.z1;
    let denom = dx * sz - dz * sx;
    if denom.abs() < 1e-7 { return None; }
    let qx = w.x1 - ox;
    let qz = w.z1 - oz;
    let t = (qx * sz - qz * sx) / denom;
    let u = (qx * dz - qz * dx) / denom;
    if t > 5e-4 && u >= 0.0 && u <= 1.0 { Some(t) } else { None }
}

pub fn count_walls_between(ax: f32, az: f32, bx: f32, bz: f32, doors_sealed: bool) -> u32 {
    let dx = bx - ax;
    let dz = bz - az;
    let mut hits = 0u32;
    for w in &WALLS {
        if w.is_door && !doors_sealed { continue; }
        if let Some(t) = ray_seg_intersect(ax, az, dx, dz, w) {
            if t < 0.999 { hits += 1; }
        }
    }
    hits
}

pub struct ListenerRayField {
    /// Multi-bounce ray vertices for UI: for each ray i in 0..32, stores 3 bounce hit points (x,z) -> 192 floats!
    pub hit_xy: [f32; NUM_RAYS * VIS_BOUNCES * 2],
    pub mfp_m: f32,
    pub ray_rt60: f32,
    pub avg_absorb: f32,
    pub er_ms_l: [f32; 4],
    pub er_ms_r: [f32; 4],
    pub portal_openness: f32,
    pub bounce_energy: f32, // Surviving energy after 6 bounces (measures live room brightness!)
}

impl Default for ListenerRayField {
    fn default() -> Self {
        Self {
            hit_xy: [0.5; NUM_RAYS * VIS_BOUNCES * 2],
            mfp_m: 6.5,
            ray_rt60: 0.45,
            avg_absorb: 0.24,
            er_ms_l: [6.5, 13.5, 22.0, 31.0],
            er_ms_r: [8.0, 15.5, 25.0, 35.0],
            portal_openness: 0.25,
            bounce_energy: 0.45,
        }
    }
}

/// Cast 32 rays x 6 TRUE SPECULAR BOUNCES (192 geometric reflections) across the entire ship!
pub fn trace_listener_space(px: f32, pz: f32, yaw: f32, doors_sealed: bool, room_scale: f32) -> ListenerRayField {
    let scale = clamp(room_scale, 0.45, 2.50);
    let sw = BASE_SHIP_W_M * scale;
    let sl = BASE_SHIP_L_M * scale;
    let mut rf = ListenerRayField::default();

    let mut seg_dist_sum = 0.0f32;
    let mut seg_count = 0.0f32;
    let mut abs_sum = 0.0f32;
    let mut long_segs = 0.0f32;
    let mut energy_surv = 0.0f32;

    let mut l_taps = [56.0f32; 4];
    let mut r_taps = [56.0f32; 4];

    for i in 0..NUM_RAYS {
        let ang = yaw + (i as f32 / NUM_RAYS as f32) * TAU;
        let mut ox = px;
        let mut oz = pz;
        let mut dx = ang.cos();
        let mut dz = ang.sin();
        let mut cum_dist_m = 0.0f32;
        let mut ray_e = 1.0f32;

        let rel_ang = (i as f32 / NUM_RAYS as f32) * TAU;
        let is_left = rel_ang.sin() < 0.0;

        for b in 0..TRACE_BOUNCES {
            let mut best_t = 0.90f32;
            let mut hit_idx: Option<usize> = None;

            for (wi, w) in WALLS.iter().enumerate() {
                if w.is_door && !doors_sealed { continue; }
                if let Some(t) = ray_seg_intersect(ox, oz, dx, dz, w) {
                    if t < best_t {
                        best_t = t;
                        hit_idx = Some(wi);
                    }
                }
            }

            let hx = clamp(ox + dx * best_t, 0.02, 0.98);
            let hz = clamp(oz + dz * best_t, 0.02, 0.98);

            if b < VIS_BOUNCES {
                let off = (i * VIS_BOUNCES + b) * 2;
                rf.hit_xy[off] = hx;
                rf.hit_xy[off + 1] = hz;
            }

            let seg_m = ((hx - ox) * sw).hypot((hz - oz) * sl).max(0.35);
            cum_dist_m += seg_m;
            seg_dist_sum += seg_m;
            seg_count += 1.0;
            if seg_m > 8.5 * scale { long_segs += 1.0; }

            // Accumulate real Left/Right early reflection arrival times for bounces 0..3!
            if b < 4 {
                let arr_ms = clamp((cum_dist_m / SPEED_OF_SOUND) * 1000.0, 2.6, 58.0);
                if is_left {
                    if arr_ms < l_taps[b] { l_taps[b] = arr_ms; }
                } else if arr_ms < r_taps[b] {
                    r_taps[b] = arr_ms;
                }
            }

            if let Some(wi) = hit_idx {
                let w = WALLS[wi];
                abs_sum += w.absorb;
                ray_e *= 1.0 - w.absorb;

                // True specular reflection vector R = D - 2(D·N)N off wall segment!
                let sx = w.x2 - w.x1;
                let sz = w.z2 - w.z1;
                let slen = sx.hypot(sz).max(1e-6);
                let nx = -sz / slen;
                let nz = sx / slen;
                let dot = dx * nx + dz * nz;
                dx -= 2.0 * dot * nx;
                dz -= 2.0 * dot * nz;
                let dlen = dx.hypot(dz).max(1e-6);
                dx /= dlen;
                dz /= dlen;
                // Step slightly off the wall to prevent self-intersection on next bounce
                ox = hx + dx * 0.0025;
                oz = hz + dz * 0.0025;
            } else {
                // Fill remaining visual bounce vertices with endpoint
                for rb in (b + 1)..VIS_BOUNCES {
                    let off = (i * VIS_BOUNCES + rb) * 2;
                    rf.hit_xy[off] = hx;
                    rf.hit_xy[off + 1] = hz;
                }
                break;
            }
        }
        energy_surv += ray_e;
    }

    let mfp = (seg_dist_sum / seg_count.max(1.0)).clamp(1.6, 36.0);
    let avg_a = (abs_sum / seg_count.max(1.0)).clamp(0.08, 0.50);
    let eyring = (0.056 * mfp / (-(1.0 - avg_a).ln().max(0.08))).clamp(0.18, 2.80);

    rf.mfp_m = mfp;
    rf.avg_absorb = avg_a;
    rf.ray_rt60 = eyring;
    rf.portal_openness = (long_segs / seg_count.max(1.0)).clamp(0.0, 1.0);
    rf.bounce_energy = (energy_surv / NUM_RAYS as f32).clamp(0.05, 0.95);
    rf.er_ms_l = l_taps;
    rf.er_ms_r = r_taps;
    rf
}

#[allow(dead_code)]
pub struct SourceRayPath {
    pub airborne_gain: f32,
    pub direct_vis: f32,
    pub portal_vis: f32,
    pub shake_send: f32,
    pub eff_x: f32,
    pub eff_z: f32,
    pub path_dist_m: f32,
    pub occ_hz: f32,
    /// Per-source psychoacoustic stereo closeness (1.0 = CLOSE & VERY STEREO, 0.12 = FAR & NARROW/MONO!)
    pub stereo_closeness: f32,
}

/// Multi-pass source-to-listener raytrace:
///   Pass 1: Direct Line-of-Sight
///   Pass 2: 1-Doorway Portal Diffraction
///   Pass 3: 2-Doorway Multi-Room Corridor Bounce (e.g. Bridge -> Spine -> Quarters!)
/// Plus psychoacoustic Stereo = Close / Mono = Far width computation!
pub fn trace_source_to_listener(
    sx: f32,
    sz: f32,
    px: f32,
    pz: f32,
    doors_sealed: bool,
    is_outside_hull: bool,
    room_scale: f32,
) -> SourceRayPath {
    let scale = clamp(room_scale, 0.45, 2.50);
    let sw = BASE_SHIP_W_M * scale;
    let sl = BASE_SHIP_L_M * scale;
    let direct_m = ((sx - px) * sw).hypot((sz - pz) * sl).max(0.45);

    if is_outside_hull {
        // Exterior hull impacts shake the WHOLE ship; stereo closeness depends on hull distance!
        let close = clamp(1.0 / (1.0 + direct_m * 0.14), 0.18, 0.72);
        return SourceRayPath {
            airborne_gain: if doors_sealed { 0.58 } else { 0.85 },
            direct_vis: 0.35,
            portal_vis: 0.0,
            shake_send: 1.0,
            eff_x: sx,
            eff_z: sz,
            path_dist_m: direct_m + 2.5,
            occ_hz: if doors_sealed { 290.0 } else { (1450.0 / (1.0 + direct_m * 0.08)).clamp(520.0, 1450.0) },
            stereo_closeness: close,
        };
    }

    // PASS 1: Clear Same-Room Line-of-Sight!
    let walls_hit = count_walls_between(sx, sz, px, pz, doors_sealed);
    if walls_hit == 0 {
        let atten = clamp(1.0 / (0.60 + direct_m * 0.070), 0.42, 1.30);
        // CLOSE = VERY STEREO (1.0), moving further across a large room smoothly narrows!
        let close = clamp(1.0 / (0.78 + direct_m * 0.095), 0.35, 1.0);
        return SourceRayPath {
            airborne_gain: atten,
            direct_vis: 1.0,
            portal_vis: 0.0,
            shake_send: clamp(0.18 + direct_m * 0.02, 0.15, 0.48),
            eff_x: sx,
            eff_z: sz,
            path_dist_m: direct_m,
            occ_hz: (16500.0 * (-direct_m * 0.14).exp()).clamp(1350.0, 16500.0),
            stereo_closeness: close,
        };
    }

    // PASS 2: 1-Doorway Open Portal Diffraction
    let mut best_dist = 999.0f32;
    let mut best_dx = sx;
    let mut best_dz = sz;
    let mut found_portal = false;

    if !doors_sealed {
        for d in &DOORS {
            if count_walls_between(sx, sz, d.cx, d.cz, false) == 0
                && count_walls_between(d.cx, d.cz, px, pz, false) == 0
            {
                let tot = ((sx - d.cx) * sw).hypot((sz - d.cz) * sl)
                    + ((d.cx - px) * sw).hypot((d.cz - pz) * sl);
                if tot < best_dist {
                    best_dist = tot;
                    best_dx = d.cx;
                    best_dz = d.cz;
                    found_portal = true;
                }
            }
        }
        // PASS 3: 2-Doorway Multi-Room Corridor Bounce (e.g., Quarters -> Spine -> Bridge!)
        if !found_portal {
            for da in &DOORS {
                if count_walls_between(sx, sz, da.cx, da.cz, false) != 0 { continue; }
                for db in &DOORS {
                    if count_walls_between(db.cx, db.cz, px, pz, false) != 0 { continue; }
                    if count_walls_between(da.cx, da.cz, db.cx, db.cz, false) == 0 {
                        let tot = ((sx - da.cx) * sw).hypot((sz - da.cz) * sl)
                            + ((da.cx - db.cx) * sw).hypot((da.cz - db.cz) * sl)
                            + ((db.cx - px) * sw).hypot((db.cz - pz) * sl);
                        if tot < best_dist {
                            best_dist = tot;
                            best_dx = db.cx; // Sound pours out of the doorway closest to listener!
                            best_dz = db.cz;
                            found_portal = true;
                        }
                    }
                }
            }
        }
    }

    if found_portal {
        let ex = sx * 0.18 + best_dx * 0.82;
        let ez = sz * 0.18 + best_dz * 0.82;
        let atten = clamp(0.78 / (0.75 + best_dist * 0.060), 0.24, 0.85);
        // Through a doorway -> narrower stereo (feels genuinely further away!)
        let close = clamp(0.55 / (0.85 + best_dist * 0.09), 0.14, 0.52);
        return SourceRayPath {
            airborne_gain: atten,
            direct_vis: 0.22,
            portal_vis: 0.88,
            shake_send: clamp(0.55 + best_dist * 0.025, 0.50, 0.96),
            eff_x: ex,
            eff_z: ez,
            path_dist_m: best_dist,
            occ_hz: (3200.0 * (-best_dist * 0.11).exp()).clamp(580.0, 2600.0),
            stereo_closeness: close,
        };
    }

    // SEALED ARMORED BULKHEAD: sharp airborne isolation (-18 dB, 250Hz steel lowpass), near-MONO distant collapse!
    let sealed_atten = if doors_sealed { 0.16 } else { 0.25 };
    let sealed_hz = if doors_sealed { 220.0 } else { 440.0 };
    SourceRayPath {
        airborne_gain: sealed_atten / (1.0 + (walls_hit.saturating_sub(1)) as f32 * 0.35),
        direct_vis: 0.04,
        portal_vis: 0.0,
        shake_send: 0.95,
        eff_x: sx,
        eff_z: sz,
        path_dist_m: direct_m + (walls_hit as f32) * 5.0,
        occ_hz: (sealed_hz / (1.0 + (walls_hit.saturating_sub(1)) as f32 * 0.25)).clamp(180.0, 660.0),
        stereo_closeness: 0.12, // Distant / behind sealed steel = MONO / narrow!
    }
}
