//! Real Geometric Acoustic Raytracer & Physical Room Entrances/Exits (Pure Rust, zero alloc).
//! Supports live Room Size Scaling (0.45x .. 2.50x) and sharp physical Sealed-Bulkhead isolation!

use core::f32::consts::PI;

const TAU: f32 = 2.0 * PI;
const BASE_SHIP_W_M: f32 = 28.0;
const BASE_SHIP_L_M: f32 = 22.0;
const SPEED_OF_SOUND: f32 = 343.0;

pub const NUM_RAYS: usize = 32;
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
    if t > 1e-4 && u >= 0.0 && u <= 1.0 { Some(t) } else { None }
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
    pub hit_xy: [f32; NUM_RAYS * 2],
    pub mfp_m: f32,
    pub ray_rt60: f32,
    pub avg_absorb: f32,
    pub er_ms_l: [f32; 4],
    pub er_ms_r: [f32; 4],
    pub portal_openness: f32,
}

impl Default for ListenerRayField {
    fn default() -> Self {
        Self {
            hit_xy: [0.5; NUM_RAYS * 2],
            mfp_m: 6.5,
            ray_rt60: 0.45,
            avg_absorb: 0.24,
            er_ms_l: [6.5, 13.5, 22.0, 31.0],
            er_ms_r: [8.0, 15.5, 25.0, 35.0],
            portal_openness: 0.25,
        }
    }
}

pub fn trace_listener_space(px: f32, pz: f32, yaw: f32, doors_sealed: bool, room_scale: f32) -> ListenerRayField {
    let scale = clamp(room_scale, 0.45, 2.50);
    let sw = BASE_SHIP_W_M * scale;
    let sl = BASE_SHIP_L_M * scale;
    let mut rf = ListenerRayField::default();
    let mut dist_sum_m = 0.0f32;
    let mut abs_sum = 0.0f32;
    let mut long_rays = 0.0f32;
    let mut l_taps = [56.0f32; 4];
    let mut r_taps = [56.0f32; 4];

    for i in 0..NUM_RAYS {
        let ang = yaw + (i as f32 / NUM_RAYS as f32) * TAU;
        let dx = ang.cos();
        let dz = ang.sin();
        let mut best_t = 0.85f32;
        let mut best_abs = 0.22f32;

        for w in &WALLS {
            if w.is_door && !doors_sealed { continue; }
            if let Some(t) = ray_seg_intersect(px, pz, dx, dz, w) {
                if t < best_t {
                    best_t = t;
                    best_abs = w.absorb;
                }
            }
        }

        let hx = clamp(px + dx * best_t, 0.02, 0.98);
        let hz = clamp(pz + dz * best_t, 0.02, 0.98);
        rf.hit_xy[i * 2] = hx;
        rf.hit_xy[i * 2 + 1] = hz;

        let d_m = ((hx - px) * sw).hypot((hz - pz) * sl).max(0.45);
        dist_sum_m += d_m;
        abs_sum += best_abs;
        if d_m > 9.0 * scale { long_rays += 1.0; }

        let rt_ms = clamp((2.0 * d_m / SPEED_OF_SOUND) * 1000.0, 2.4, 58.0);
        let rel_ang = (i as f32 / NUM_RAYS as f32) * TAU;
        let lateral = rel_ang.sin();
        let bucket = (i / 4) & 3;
        if lateral < 0.0 {
            if rt_ms < l_taps[bucket] { l_taps[bucket] = rt_ms; }
        } else if rt_ms < r_taps[bucket] {
            r_taps[bucket] = rt_ms;
        }
    }

    let mfp = (dist_sum_m / NUM_RAYS as f32).clamp(1.6, 36.0);
    let avg_a = (abs_sum / NUM_RAYS as f32).clamp(0.08, 0.50);
    let eyring = (0.056 * mfp / (-(1.0 - avg_a).ln().max(0.08))).clamp(0.18, 2.80);

    rf.mfp_m = mfp;
    rf.avg_absorb = avg_a;
    rf.ray_rt60 = eyring;
    rf.portal_openness = (long_rays / NUM_RAYS as f32).clamp(0.0, 1.0);
    rf.er_ms_l = l_taps;
    rf.er_ms_r = r_taps;
    rf
}

#[allow(dead_code)]
pub struct SourceRayPath {
    pub airborne_gain: f32, // Clear physical airborne level (drops sharply when sealed behind titanium blast doors!)
    pub direct_vis: f32,    // 1.0 = clear LOS, 0.0 = blocked
    pub portal_vis: f32,    // 0..1 sound pouring cleanly out of an open doorway
    pub shake_send: f32,    // 0..1 structural hull thump/shake conduction (passes through sealed steel!)
    pub eff_x: f32,
    pub eff_z: f32,
    pub path_dist_m: f32,
    pub occ_hz: f32,        // Air + doorway diffraction + dramatic sealed-bulkhead steel lowpass!
    pub stereo_envelop: f32,// 0..1 how strongly source excites 4-layer ultra-stereo short studio reflections
}

/// Dynamic per-source acoustic raytrace with UNMISTAKABLE open vs sealed bulkhead physics!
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
        // Outside-of-hull impacts conduct MASSIVELY through steel hull shaking + muffled exterior impact!
        return SourceRayPath {
            airborne_gain: if doors_sealed { 0.36 } else { 0.58 },
            direct_vis: 0.25,
            portal_vis: 0.0,
            shake_send: 1.0,
            eff_x: sx,
            eff_z: sz,
            path_dist_m: direct_m + 3.5,
            occ_hz: if doors_sealed { 380.0 } else { 1850.0 },
            stereo_envelop: 0.85,
        };
    }

    let walls_hit = count_walls_between(sx, sz, px, pz, doors_sealed);
    if walls_hit == 0 {
        // SAME ROOM / CLEAR LINE-OF-SIGHT: crisp, vivid, dynamic, full bandwidth + rich 360° wall bounces!
        let atten = clamp(1.0 / (0.65 + direct_m * 0.075), 0.38, 1.25);
        return SourceRayPath {
            airborne_gain: atten,
            direct_vis: 1.0,
            portal_vis: 0.0,
            shake_send: clamp(0.18 + direct_m * 0.02, 0.15, 0.48),
            eff_x: sx,
            eff_z: sz,
            path_dist_m: direct_m,
            occ_hz: (17500.0 - direct_m * 280.0).clamp(6500.0, 17500.0),
            stereo_envelop: clamp(0.75 + direct_m * 0.03, 0.72, 1.0),
        };
    }

    // Blocked by >= 1 wall -> test REAL OPEN DOORWAY diffraction path!
    let mut best_door_dist = 999.0f32;
    let mut best_dx = sx;
    let mut best_dz = sz;
    let mut found_open_door = false;

    if !doors_sealed {
        for d in &DOORS {
            let h1 = count_walls_between(sx, sz, d.cx, d.cz, false);
            let h2 = count_walls_between(d.cx, d.cz, px, pz, false);
            if h1 == 0 && h2 == 0 {
                let d1 = ((sx - d.cx) * sw).hypot((sz - d.cz) * sl);
                let d2 = ((d.cx - px) * sw).hypot((d.cz - pz) * sl);
                let tot = d1 + d2;
                if tot < best_door_dist {
                    best_door_dist = tot;
                    best_dx = d.cx;
                    best_dz = d.cz;
                    found_open_door = true;
                }
            }
        }
    }

    if found_open_door {
        // OPEN DOORWAY: sound visibly bends & pours cleanly OUT of the real doorway!
        let ex = sx * 0.20 + best_dx * 0.80;
        let ez = sz * 0.20 + best_dz * 0.80;
        let atten = clamp(0.76 / (0.75 + best_door_dist * 0.065), 0.28, 0.86);
        return SourceRayPath {
            airborne_gain: atten,
            direct_vis: 0.25,
            portal_vis: 0.88,
            shake_send: clamp(0.55 + best_door_dist * 0.025, 0.50, 0.95),
            eff_x: ex,
            eff_z: ez,
            path_dist_m: best_door_dist,
            occ_hz: (5600.0 - best_door_dist * 115.0).clamp(1900.0, 5600.0),
            stereo_envelop: 0.82,
        };
    }

    // SEALED ARMORED BULKHEAD (or 2+ solid steel walls away):
    // UNMISTAKABLE PHYSICAL SEAL! Airborne highs vanish (-16..-20 dB, 240-360 Hz steel muffled lowpass),
    // while heavy impacts & bass still shake & thump right through the solid titanium deck plates!
    let sealed_atten = if doors_sealed { 0.18 } else { 0.28 };
    let sealed_hz = if doors_sealed { 280.0 } else { 620.0 };
    SourceRayPath {
        airborne_gain: sealed_atten / (1.0 + (walls_hit.saturating_sub(1)) as f32 * 0.35),
        direct_vis: 0.05,
        portal_vis: 0.0,
        shake_send: 0.92,
        eff_x: sx,
        eff_z: sz,
        path_dist_m: direct_m + (walls_hit as f32) * 5.0,
        occ_hz: (sealed_hz / (1.0 + (walls_hit.saturating_sub(1)) as f32 * 0.25)).clamp(190.0, 720.0),
        stereo_envelop: 0.38,
    }
}
