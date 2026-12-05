//! Real Geometric Acoustic Raytracer & Physical Room Entrances/Exits (Pure Rust, zero alloc).
//!
//! Models the exact physical ship wall segments and openable/sealable doorways:
//!   - Bridge <-> Spine Corridor doorway   : z = 0.30, x in [0.43, 0.57]
//!   - Quarters <-> Spine Corridor doorway : x = 0.36, z in [0.44, 0.56]
//!   - Gun Deck <-> Spine Corridor doorway : x = 0.64, z in [0.44, 0.56]
//!   - Reactor Bay <-> Spine doorway       : z = 0.68, x in [0.42, 0.58]
//!   - Quarters <-> Reactor hatch          : z = 0.68, x in [0.18, 0.25]

use core::f32::consts::PI;

const TAU: f32 = 2.0 * PI;
const SHIP_W_M: f32 = 28.0;
const SHIP_L_M: f32 = 22.0;
const SPEED_OF_SOUND: f32 = 343.0;

pub const NUM_RAYS: usize = 32;
pub const NUM_DOORS: usize = 5;

#[derive(Clone, Copy)]
pub struct WallSeg {
    pub x1: f32,
    pub z1: f32,
    pub x2: f32,
    pub z2: f32,
    pub absorb: f32,
    pub is_door: bool,
}

#[derive(Clone, Copy)]
pub struct DoorPortal {
    pub cx: f32,
    pub cz: f32,
    pub room_a: usize,
    pub room_b: usize,
}

pub const DOORS: [DoorPortal; NUM_DOORS] = [
    DoorPortal { cx: 0.50, cz: 0.30, room_a: 0, room_b: 1 },
    DoorPortal { cx: 0.36, cz: 0.50, room_a: 2, room_b: 1 },
    DoorPortal { cx: 0.64, cz: 0.50, room_a: 3, room_b: 1 },
    DoorPortal { cx: 0.50, cz: 0.68, room_a: 4, room_b: 1 },
    DoorPortal { cx: 0.215, cz: 0.68, room_a: 2, room_b: 4 },
];

pub const WALLS: [WallSeg; 27] = [
    // Bridge outer walls + Bridge<->Spine doorway
    WallSeg { x1: 0.25, z1: 0.04, x2: 0.75, z2: 0.04, absorb: 0.24, is_door: false },
    WallSeg { x1: 0.25, z1: 0.04, x2: 0.25, z2: 0.30, absorb: 0.22, is_door: false },
    WallSeg { x1: 0.75, z1: 0.04, x2: 0.75, z2: 0.30, absorb: 0.22, is_door: false },
    WallSeg { x1: 0.25, z1: 0.30, x2: 0.43, z2: 0.30, absorb: 0.20, is_door: false },
    WallSeg { x1: 0.57, z1: 0.30, x2: 0.75, z2: 0.30, absorb: 0.20, is_door: false },
    WallSeg { x1: 0.43, z1: 0.30, x2: 0.57, z2: 0.30, absorb: 0.14, is_door: true  },

    // Crew Quarters outer walls + Quarters<->Reactor hatch
    WallSeg { x1: 0.04, z1: 0.32, x2: 0.36, z2: 0.32, absorb: 0.42, is_door: false },
    WallSeg { x1: 0.04, z1: 0.32, x2: 0.04, z2: 0.68, absorb: 0.44, is_door: false },
    WallSeg { x1: 0.04, z1: 0.68, x2: 0.18, z2: 0.68, absorb: 0.38, is_door: false },
    WallSeg { x1: 0.25, z1: 0.68, x2: 0.36, z2: 0.68, absorb: 0.38, is_door: false },
    WallSeg { x1: 0.18, z1: 0.68, x2: 0.25, z2: 0.68, absorb: 0.18, is_door: true  },

    // Spine Corridor port & starboard bulkheads + Quarters & Gun Deck doorways
    WallSeg { x1: 0.36, z1: 0.30, x2: 0.36, z2: 0.44, absorb: 0.16, is_door: false },
    WallSeg { x1: 0.36, z1: 0.56, x2: 0.36, z2: 0.68, absorb: 0.16, is_door: false },
    WallSeg { x1: 0.36, z1: 0.44, x2: 0.36, z2: 0.56, absorb: 0.16, is_door: true  },

    WallSeg { x1: 0.64, z1: 0.30, x2: 0.64, z2: 0.44, absorb: 0.12, is_door: false },
    WallSeg { x1: 0.64, z1: 0.56, x2: 0.64, z2: 0.68, absorb: 0.12, is_door: false },
    WallSeg { x1: 0.64, z1: 0.44, x2: 0.64, z2: 0.56, absorb: 0.12, is_door: true  },

    // Gun Deck outer walls
    WallSeg { x1: 0.64, z1: 0.32, x2: 0.96, z2: 0.32, absorb: 0.10, is_door: false },
    WallSeg { x1: 0.96, z1: 0.32, x2: 0.96, z2: 0.68, absorb: 0.08, is_door: false },
    WallSeg { x1: 0.64, z1: 0.68, x2: 0.96, z2: 0.68, absorb: 0.10, is_door: false },

    // Reactor Bay walls + Spine<->Reactor doorway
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
            ray_rt60: 0.68,
            avg_absorb: 0.24,
            er_ms_l: [6.5, 13.5, 22.0, 31.0],
            er_ms_r: [8.0, 15.5, 25.0, 35.0],
            portal_openness: 0.25,
        }
    }
}

pub fn trace_listener_space(px: f32, pz: f32, yaw: f32, doors_sealed: bool) -> ListenerRayField {
    let mut rf = ListenerRayField::default();
    let mut dist_sum_m = 0.0f32;
    let mut abs_sum = 0.0f32;
    let mut long_rays = 0.0f32;
    let mut l_taps = [42.0f32; 4];
    let mut r_taps = [42.0f32; 4];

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

        let d_m = ((hx - px) * SHIP_W_M).hypot((hz - pz) * SHIP_L_M).max(0.6);
        dist_sum_m += d_m;
        abs_sum += best_abs;
        if d_m > 9.0 { long_rays += 1.0; }

        let rt_ms = clamp((2.0 * d_m / SPEED_OF_SOUND) * 1000.0, 3.0, 46.0);
        let rel_ang = (i as f32 / NUM_RAYS as f32) * TAU;
        let lateral = rel_ang.sin();
        let bucket = (i / 4) & 3;
        if lateral < 0.0 {
            if rt_ms < l_taps[bucket] { l_taps[bucket] = rt_ms; }
        } else if rt_ms < r_taps[bucket] {
            r_taps[bucket] = rt_ms;
        }
    }

    let mfp = (dist_sum_m / NUM_RAYS as f32).clamp(2.5, 16.0);
    let avg_a = (abs_sum / NUM_RAYS as f32).clamp(0.08, 0.50);
    let eyring = (0.068 * mfp / (-(1.0 - avg_a).ln().max(0.08))).clamp(0.26, 2.35);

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
    pub direct_vis: f32,
    pub portal_vis: f32,
    pub far_send: f32,
    pub eff_x: f32,
    pub eff_z: f32,
    pub path_dist_m: f32,
    pub occ_hz: f32,
    pub wall_bounce_l: f32,
    pub wall_bounce_r: f32,
}

pub fn trace_source_to_listener(
    sx: f32,
    sz: f32,
    px: f32,
    pz: f32,
    doors_sealed: bool,
    is_outside_hull: bool,
) -> SourceRayPath {
    let direct_m = ((sx - px) * SHIP_W_M).hypot((sz - pz) * SHIP_L_M).max(0.5);

    if is_outside_hull {
        return SourceRayPath {
            direct_vis: 0.14,
            portal_vis: 0.0,
            far_send: 1.0,
            eff_x: sx,
            eff_z: sz,
            path_dist_m: direct_m + 6.0,
            occ_hz: if doors_sealed { 920.0 } else { 2600.0 },
            wall_bounce_l: 0.90,
            wall_bounce_r: 0.90,
        };
    }

    let walls_hit = count_walls_between(sx, sz, px, pz, doors_sealed);
    if walls_hit == 0 {
        let room_spread = clamp(direct_m / 8.5, 0.35, 0.95);
        return SourceRayPath {
            direct_vis: 1.0,
            portal_vis: 0.0,
            far_send: clamp((direct_m - 5.0) / 14.0, 0.0, 0.30),
            eff_x: sx,
            eff_z: sz,
            path_dist_m: direct_m,
            occ_hz: (16500.0 - direct_m * 350.0).clamp(6000.0, 16500.0),
            wall_bounce_l: 0.72 + room_spread * 0.28,
            wall_bounce_r: 0.72 + room_spread * 0.28,
        };
    }

    let mut best_door_dist = 999.0f32;
    let mut best_dx = sx;
    let mut best_dz = sz;
    let mut found_open_door = false;

    if !doors_sealed {
        for d in &DOORS {
            let h1 = count_walls_between(sx, sz, d.cx, d.cz, false);
            let h2 = count_walls_between(d.cx, d.cz, px, pz, false);
            if h1 == 0 && h2 == 0 {
                let d1 = ((sx - d.cx) * SHIP_W_M).hypot((sz - d.cz) * SHIP_L_M);
                let d2 = ((d.cx - px) * SHIP_W_M).hypot((d.cz - pz) * SHIP_L_M);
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
        let ex = sx * 0.25 + best_dx * 0.75;
        let ez = sz * 0.25 + best_dz * 0.75;
        return SourceRayPath {
            direct_vis: 0.22,
            portal_vis: 0.88,
            far_send: clamp(0.72 + best_door_dist * 0.025, 0.70, 1.0),
            eff_x: ex,
            eff_z: ez,
            path_dist_m: best_door_dist,
            occ_hz: (5000.0 - best_door_dist * 110.0).clamp(1700.0, 5000.0),
            wall_bounce_l: 0.82,
            wall_bounce_r: 0.82,
        };
    }

    let pen_hz = if doors_sealed { 680.0 } else { 1400.0 };
    SourceRayPath {
        direct_vis: 0.08,
        portal_vis: 0.14,
        far_send: 1.0,
        eff_x: sx,
        eff_z: sz,
        path_dist_m: direct_m + (walls_hit as f32) * 4.5,
        occ_hz: (pen_hz / (1.0 + (walls_hit.saturating_sub(1)) as f32 * 0.35)).clamp(420.0, 1650.0),
        wall_bounce_l: 0.88,
        wall_bounce_r: 0.88,
    }
}
