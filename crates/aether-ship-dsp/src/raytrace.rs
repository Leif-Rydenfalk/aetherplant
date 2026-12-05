//! Real Multi-Bounce (6-Bounce) Geometric Acoustic Raytracer with Per-Material Through-Wall
//! Transmission, 6 Ship Rooms (including Armory Munitions Factory), 7 Open/Sealable Doorways,
//! and 100% Emergent Physical SPL + Bass-Weight + Geometry Propagation (ZERO hardcoded source IDs!).

use core::f32::consts::PI;

const TAU: f32 = 2.0 * PI;
const BASE_SHIP_W_M: f32 = 28.0;
const BASE_SHIP_L_M: f32 = 22.0;
const SPEED_OF_SOUND: f32 = 343.0;

pub const NUM_RAYS: usize = 32;
pub const VIS_BOUNCES: usize = 3;
pub const TRACE_BOUNCES: usize = 6;
pub const NUM_DOORS: usize = 7;
pub const NUM_ROOMS: usize = 6;

#[derive(Clone, Copy)]
pub struct WallSeg {
    pub x1: f32, pub z1: f32, pub x2: f32, pub z2: f32,
    pub absorb: f32,       // Surface absorption (0.08 bare steel .. 0.44 acoustic panels)
    pub transmission: f32, // Airborne energy penetrating THIS wall (0.07 outer armor .. 0.34 canopy)
    pub trans_lp_hz: f32,  // Material low-pass cutoff when sound travels THROUGH this wall
    pub is_door: bool,
}

#[derive(Clone, Copy)]
pub struct DoorPortal {
    pub cx: f32, pub cz: f32,
    pub room_a: usize, pub room_b: usize,
}

/// 7 Real Physical Room Entrances / Bulkhead Doors (connecting all 6 ship rooms)
pub const DOORS: [DoorPortal; NUM_DOORS] = [
    DoorPortal { cx: 0.50, cz: 0.28, room_a: 0, room_b: 1 }, // 0: Bridge <-> Spine
    DoorPortal { cx: 0.38, cz: 0.49, room_a: 2, room_b: 1 }, // 1: Quarters <-> Spine
    DoorPortal { cx: 0.62, cz: 0.40, room_a: 3, room_b: 1 }, // 2: Gun Deck <-> Spine
    DoorPortal { cx: 0.62, cz: 0.59, room_a: 4, room_b: 1 }, // 3: Armory Factory <-> Spine
    DoorPortal { cx: 0.76, cz: 0.50, room_a: 3, room_b: 4 }, // 4: Gun Deck <-> Armory Ammo Feed
    DoorPortal { cx: 0.50, cz: 0.68, room_a: 5, room_b: 1 }, // 5: Reactor <-> Spine
    DoorPortal { cx: 0.24, cz: 0.68, room_a: 2, room_b: 5 }, // 6: Quarters <-> Reactor Hatch
];

/// Airtight 6-Room Spaceship Hull & Interior Bulkheads (with clean Exterior Space Perimeter around 0.00..0.10 / 0.90..1.00!)
pub const WALLS: [WallSeg; 31] = [
    // 0: Command Bridge (0.26..0.74, 0.08..0.28)
    WallSeg { x1: 0.26, z1: 0.08, x2: 0.74, z2: 0.08, absorb: 0.24, transmission: 0.34, trans_lp_hz: 1650.0, is_door: false },
    WallSeg { x1: 0.26, z1: 0.08, x2: 0.26, z2: 0.28, absorb: 0.22, transmission: 0.10, trans_lp_hz: 320.0,  is_door: false },
    WallSeg { x1: 0.74, z1: 0.08, x2: 0.74, z2: 0.28, absorb: 0.22, transmission: 0.10, trans_lp_hz: 320.0,  is_door: false },
    WallSeg { x1: 0.26, z1: 0.28, x2: 0.44, z2: 0.28, absorb: 0.20, transmission: 0.20, trans_lp_hz: 620.0,  is_door: false },
    WallSeg { x1: 0.56, z1: 0.28, x2: 0.74, z2: 0.28, absorb: 0.20, transmission: 0.20, trans_lp_hz: 620.0,  is_door: false },
    WallSeg { x1: 0.44, z1: 0.28, x2: 0.56, z2: 0.28, absorb: 0.14, transmission: 0.10, trans_lp_hz: 260.0,  is_door: true  },

    // 2: Crew Quarters (0.10..0.38, 0.30..0.68)
    WallSeg { x1: 0.10, z1: 0.30, x2: 0.38, z2: 0.30, absorb: 0.40, transmission: 0.10, trans_lp_hz: 300.0,  is_door: false },
    WallSeg { x1: 0.10, z1: 0.30, x2: 0.10, z2: 0.68, absorb: 0.44, transmission: 0.08, trans_lp_hz: 230.0,  is_door: false },
    WallSeg { x1: 0.10, z1: 0.68, x2: 0.20, z2: 0.68, absorb: 0.36, transmission: 0.18, trans_lp_hz: 520.0,  is_door: false },
    WallSeg { x1: 0.28, z1: 0.68, x2: 0.38, z2: 0.68, absorb: 0.36, transmission: 0.18, trans_lp_hz: 520.0,  is_door: false },
    WallSeg { x1: 0.20, z1: 0.68, x2: 0.28, z2: 0.68, absorb: 0.18, transmission: 0.11, trans_lp_hz: 280.0,  is_door: true  },

    // 1: Spine Corridor Port Bulkhead (x = 0.38, z = 0.28..0.68)
    WallSeg { x1: 0.38, z1: 0.28, x2: 0.38, z2: 0.43, absorb: 0.18, transmission: 0.24, trans_lp_hz: 780.0,  is_door: false },
    WallSeg { x1: 0.38, z1: 0.43, x2: 0.38, z2: 0.55, absorb: 0.16, transmission: 0.10, trans_lp_hz: 260.0,  is_door: true  },
    WallSeg { x1: 0.38, z1: 0.55, x2: 0.38, z2: 0.68, absorb: 0.18, transmission: 0.24, trans_lp_hz: 780.0,  is_door: false },

    // 1: Spine Corridor Starboard Bulkhead (x = 0.62, z = 0.28..0.68)
    WallSeg { x1: 0.62, z1: 0.28, x2: 0.62, z2: 0.36, absorb: 0.12, transmission: 0.16, trans_lp_hz: 480.0,  is_door: false },
    WallSeg { x1: 0.62, z1: 0.36, x2: 0.62, z2: 0.44, absorb: 0.12, transmission: 0.09, trans_lp_hz: 240.0,  is_door: true  },
    WallSeg { x1: 0.62, z1: 0.44, x2: 0.62, z2: 0.55, absorb: 0.12, transmission: 0.15, trans_lp_hz: 450.0,  is_door: false },
    WallSeg { x1: 0.62, z1: 0.55, x2: 0.62, z2: 0.63, absorb: 0.12, transmission: 0.09, trans_lp_hz: 240.0,  is_door: true  },
    WallSeg { x1: 0.62, z1: 0.63, x2: 0.62, z2: 0.68, absorb: 0.12, transmission: 0.15, trans_lp_hz: 450.0,  is_door: false },

    // 3 & 4: Gun Deck (0.62..0.90, 0.30..0.50) + Armory Factory (0.62..0.90, 0.50..0.68)
    WallSeg { x1: 0.62, z1: 0.30, x2: 0.90, z2: 0.30, absorb: 0.10, transmission: 0.08, trans_lp_hz: 230.0,  is_door: false },
    WallSeg { x1: 0.90, z1: 0.30, x2: 0.90, z2: 0.68, absorb: 0.08, transmission: 0.07, trans_lp_hz: 205.0,  is_door: false },
    WallSeg { x1: 0.62, z1: 0.50, x2: 0.72, z2: 0.50, absorb: 0.11, transmission: 0.18, trans_lp_hz: 520.0,  is_door: false },
    WallSeg { x1: 0.72, z1: 0.50, x2: 0.80, z2: 0.50, absorb: 0.11, transmission: 0.10, trans_lp_hz: 260.0,  is_door: true  },
    WallSeg { x1: 0.80, z1: 0.50, x2: 0.90, z2: 0.50, absorb: 0.11, transmission: 0.18, trans_lp_hz: 520.0,  is_door: false },
    WallSeg { x1: 0.62, z1: 0.68, x2: 0.90, z2: 0.68, absorb: 0.10, transmission: 0.14, trans_lp_hz: 420.0,  is_door: false },

    // 5: Reactor & Engine Bay (0.16..0.84, 0.68..0.90)
    WallSeg { x1: 0.38, z1: 0.68, x2: 0.44, z2: 0.68, absorb: 0.12, transmission: 0.15, trans_lp_hz: 440.0,  is_door: false },
    WallSeg { x1: 0.44, z1: 0.68, x2: 0.56, z2: 0.68, absorb: 0.11, transmission: 0.09, trans_lp_hz: 240.0,  is_door: true  },
    WallSeg { x1: 0.56, z1: 0.68, x2: 0.62, z2: 0.68, absorb: 0.12, transmission: 0.15, trans_lp_hz: 440.0,  is_door: false },
    WallSeg { x1: 0.16, z1: 0.68, x2: 0.16, z2: 0.90, absorb: 0.09, transmission: 0.08, trans_lp_hz: 220.0,  is_door: false },
    WallSeg { x1: 0.84, z1: 0.68, x2: 0.84, z2: 0.90, absorb: 0.09, transmission: 0.08, trans_lp_hz: 220.0,  is_door: false },
    WallSeg { x1: 0.16, z1: 0.90, x2: 0.84, z2: 0.90, absorb: 0.08, transmission: 0.07, trans_lp_hz: 195.0,  is_door: false },
];

#[inline(always)]
fn clamp_safe(x: f32, lo: f32, hi: f32) -> f32 {
    if !x.is_finite() { return lo; }
    if x < lo { lo } else if x > hi { hi } else { x }
}

/// Pure geometric room lookup: returns `Some(room_id)` (0..5) if inside the ship hull, or `None` if OUTSIDE in space!
#[inline(always)]
pub fn room_of_point(x: f32, z: f32) -> Option<usize> {
    if !x.is_finite() || !z.is_finite() { return None; }
    if x >= 0.26 && x <= 0.74 && z >= 0.08 && z <= 0.28 { return Some(0); } // Bridge
    if x >= 0.38 && x <= 0.62 && z >= 0.28 && z <= 0.68 { return Some(1); } // Spine Corridor
    if x >= 0.10 && x <= 0.38 && z >= 0.30 && z <= 0.68 { return Some(2); } // Crew Quarters
    if x >= 0.62 && x <= 0.90 && z >= 0.30 && z <= 0.50 { return Some(3); } // Gun Deck
    if x >= 0.62 && x <= 0.90 && z >= 0.50 && z <= 0.68 { return Some(4); } // Armory Factory
    if x >= 0.16 && x <= 0.84 && z >= 0.68 && z <= 0.90 { return Some(5); } // Reactor & Engine Bay
    None
}

#[inline(always)]
fn ray_seg_intersect(ox: f32, oz: f32, dx: f32, dz: f32, w: &WallSeg) -> Option<f32> {
    let sx = w.x2 - w.x1;
    let sz = w.z2 - w.z1;
    let denom = dx * sz - dz * sx;
    if denom.abs() < 1e-7 { return None; }
    let qx = w.x1 - ox;
    let qz = w.z1 - oz;
    let t = (qx * sz - qz * sx) / denom;
    let u = (qx * dz - qz * dx) / denom;
    if t.is_finite() && u.is_finite() && t > 5e-4 && u >= 0.0 && u <= 1.0 { Some(t) } else { None }
}

/// Trace a straight line THROUGH EVERY WALL IT CROSSES, accumulating real per-material transmission & cutoff!
pub fn trace_through_walls(ax: f32, az: f32, bx: f32, bz: f32, doors_sealed: bool) -> (u32, f32, f32) {
    let dx = bx - ax;
    let dz = bz - az;
    let mut hits = 0u32;
    let mut trans = 1.0f32;
    let mut lp_hz = 17500.0f32;
    for w in &WALLS {
        if w.is_door && !doors_sealed { continue; }
        if let Some(t) = ray_seg_intersect(ax, az, dx, dz, w) {
            if t < 0.999 {
                hits += 1;
                trans *= w.transmission;
                lp_hz = lp_hz.min(w.trans_lp_hz) * if hits > 1 { 0.72 } else { 1.0 };
            }
        }
    }
    (hits, clamp_safe(trans, 0.012, 1.0), clamp_safe(lp_hz, 155.0, 17500.0))
}

pub fn count_walls_between(ax: f32, az: f32, bx: f32, bz: f32, doors_sealed: bool) -> u32 {
    trace_through_walls(ax, az, bx, bz, doors_sealed).0
}

pub struct ListenerRayField {
    pub hit_xy: [f32; NUM_RAYS * VIS_BOUNCES * 2],
    pub mfp_m: f32,
    pub ray_rt60: f32,
    pub avg_absorb: f32,
    pub er_ms_l: [f32; 4],
    pub er_ms_r: [f32; 4],
    pub portal_openness: f32,
    pub bounce_energy: f32,
    pub is_outside: bool,
}

impl Default for ListenerRayField {
    fn default() -> Self {
        Self {
            hit_xy: [0.5; NUM_RAYS * VIS_BOUNCES * 2],
            mfp_m: 7.5,
            ray_rt60: 0.92,
            avg_absorb: 0.22,
            er_ms_l: [8.0, 16.0, 26.0, 38.0],
            er_ms_r: [9.5, 18.5, 29.0, 42.0],
            portal_openness: 0.25,
            bounce_energy: 0.50,
            is_outside: false,
        }
    }
}

/// 100% NaN-proof 32-ray x 6-bounce geometric acoustic raytracer (works cleanly both INSIDE & OUTSIDE the ship!).
pub fn trace_listener_space(px_in: f32, pz_in: f32, yaw_in: f32, doors_sealed: bool, room_scale: f32) -> ListenerRayField {
    let px = clamp_safe(px_in, 0.01, 0.99);
    let pz = clamp_safe(pz_in, 0.01, 0.99);
    let yaw = if yaw_in.is_finite() { yaw_in } else { 0.0 };
    let scale = clamp_safe(room_scale, 0.45, 2.50);
    let sw = BASE_SHIP_W_M * scale;
    let sl = BASE_SHIP_L_M * scale;
    let mut rf = ListenerRayField::default();

    let mut seg_dist_sum = 0.0f32;
    let mut seg_count = 0.0f32;
    let mut abs_sum = 0.0f32;
    let mut hit_count = 0.0f32;
    let mut missed_first = 0u32;
    let mut long_segs = 0.0f32;
    let mut energy_surv = 0.0f32;

    let mut l_taps = [54.0f32; 4];
    let mut r_taps = [54.0f32; 4];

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
            let mut best_t = 0.85f32;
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

            let hx = clamp_safe(ox + dx * best_t, 0.01, 0.99);
            let hz = clamp_safe(oz + dz * best_t, 0.01, 0.99);

            if b < VIS_BOUNCES {
                let off = (i * VIS_BOUNCES + b) * 2;
                rf.hit_xy[off] = hx;
                rf.hit_xy[off + 1] = hz;
            }

            let seg_m = (((hx - ox) * sw).hypot((hz - oz) * sl)).max(0.45);
            cum_dist_m += seg_m;
            seg_dist_sum += seg_m;
            seg_count += 1.0;
            if seg_m > 8.0 * scale { long_segs += 1.0; }

            if b < 4 {
                let arr_ms = clamp_safe((cum_dist_m / SPEED_OF_SOUND) * 1000.0, 3.2, 56.0);
                if is_left {
                    if arr_ms < l_taps[b] { l_taps[b] = arr_ms; }
                } else if arr_ms < r_taps[b] {
                    r_taps[b] = arr_ms;
                }
            }

            if let Some(wi) = hit_idx {
                let w = WALLS[wi];
                abs_sum += w.absorb;
                hit_count += 1.0;
                ray_e *= 1.0 - w.absorb;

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
                ox = clamp_safe(hx + dx * 0.0025, 0.01, 0.99);
                oz = clamp_safe(hz + dz * 0.0025, 0.01, 0.99);
            } else {
                if b == 0 { missed_first += 1; }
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

    let is_out = room_of_point(px, pz).is_none() || missed_first > (NUM_RAYS as u32 / 3);
    let mfp = clamp_safe(seg_dist_sum / seg_count.max(1.0), 1.8, 38.0);
    let avg_a = if hit_count > 0.5 {
        clamp_safe(abs_sum / hit_count, 0.08, 0.52)
    } else {
        0.35
    };
    let neg_ln = (-(1.0 - avg_a).ln()).max(0.08);
    let eyring = clamp_safe(0.058 * mfp / neg_ln, 0.42, 2.75);

    rf.mfp_m = mfp;
    rf.avg_absorb = avg_a;
    rf.ray_rt60 = eyring;
    rf.portal_openness = clamp_safe(long_segs / seg_count.max(1.0), 0.0, 1.0);
    rf.bounce_energy = clamp_safe(energy_surv / NUM_RAYS as f32, 0.05, 0.95);
    rf.er_ms_l = l_taps;
    rf.er_ms_r = r_taps;
    rf.is_outside = is_out;
    rf
}

#[allow(dead_code)]
pub struct SourceRayPath {
    pub dry_g: f32,         // Strictly 0.0 if not in same room, across hull, behind wall, or far; small even close (NO dry sounds!)
    pub wet_space_g: f32,   // Lush room space reverb energy (emergent from SPL + room geometry!)
    pub far_hull_g: f32,    // Dragged-out wet bass tail & structural hull conduction (emergent from SPL + bass_weight!)
    pub stereo_width: f32,  // CLOSE = wide stereo, FAR / BEHIND WALL / OUTSIDE = mono collapse!
    pub eff_x: f32,
    pub eff_z: f32,
    pub path_dist_m: f32,
    pub occ_hz: f32,        // Emergent air absorption + crossed wall lowpass + bass-weight hull law!
    pub walls_crossed: u32,
    pub wall_trans: f32,
    pub ear_overload: f32,  // Emergent near-field extreme-SPL overload (>125 dB at <3.5m on same side of hull!)
}

/// 100% EMERGENT UNIVERSAL PHYSICAL ACOUSTIC LAW (ZERO HARDCODED SOURCE IDs!)
///
/// Every single sound on or outside the ship is governed strictly by:
///   - Its 3D position `(sx, sz)` relative to the 6-room ship hull geometry
///   - Its physical Sound Pressure Level `spl_db` at 1m (64 dB console .. 108 dB reactor/armory .. 145 dB artillery)
///   - Its low-frequency structural coupling `bass_weight` (`0.0..1.0`)
///   - Its physical radiator radius `size_m`
pub fn trace_source_to_listener(
    sx_in: f32, sz_in: f32,
    px_in: f32, pz_in: f32,
    doors_sealed: bool,
    room_scale: f32,
    spl_db: f32,
    bass_weight: f32,
    size_m: f32,
) -> SourceRayPath {
    let sx = clamp_safe(sx_in, 0.01, 0.99);
    let sz = clamp_safe(sz_in, 0.01, 0.99);
    let px = clamp_safe(px_in, 0.01, 0.99);
    let pz = clamp_safe(pz_in, 0.01, 0.99);
    let scale = clamp_safe(room_scale, 0.45, 2.50);
    let sw = BASE_SHIP_W_M * scale;
    let sl = BASE_SHIP_L_M * scale;
    let spl = clamp_safe(spl_db, 50.0, 155.0);
    let bw = clamp_safe(bass_weight, 0.0, 1.0);
    let sz_m = clamp_safe(size_m, 0.3, 25.0);

    let direct_m = (((sx - px) * sw).hypot((sz - pz) * sl)).max(0.35);
    let (walls_hit, wall_trans, wall_lp_hz) = trace_through_walls(sx, sz, px, pz, doors_sealed);

    let src_room = room_of_point(sx, sz);
    let lis_room = room_of_point(px, pz);
    let across_hull = src_room.is_none() != lis_room.is_none();
    let both_outside = src_room.is_none() && lis_room.is_none();
    let same_room = src_room.is_some() && src_room == lis_room && walls_hit == 0;

    // Loudness factor normalized around 90 dB SPL (quiet 64 dB -> ~0.25, loud 108 dB -> ~1.1, artillery 142 dB -> ~1.9)
    let loud_energy = clamp_safe((spl - 56.0) / 48.0, 0.12, 2.2);

    // 1. ACROSS OUTER ARMOR HULL (e.g., Weapons / Ricochet / Shield / Torpedo / Thrusters outside while you're inside!)
    //    STRICTLY ZERO DRY. Massive outer-hull LPF -> only deep resonant bass & steel vibration penetrates,
    //    driving a huge, dragged-out wet bass reverb tail!
    if across_hull {
        // Simple stable high-vs-low physics:
        //   - HIGHS die sharply at the outer armor wall (heavily muffled 135..235 Hz through 4-pole LPF!)
        //   - LOWS carry massive energy through steel -> VERY loud & bassy in the adjacent Gun Deck (~2x!)
        //     AND still loud & rolling far away across the whole ship!
        let spread_db = 8.5 * ((direct_m + sz_m * 0.55) / (1.4 + sz_m * 0.55)).max(1.0).log10();
        let hull_loss_db = 18.0 - bw * 15.0; // Low-bass sources lose ~3 dB; high-only sources lose ~18 dB!
        let eff_db = spl - spread_db - hull_loss_db;
        // Close to exterior battery (e.g. inside Gun Deck, direct_m < 8m) -> HUGE proximity bass boost!
        let near_wall_boost = 1.0 + 0.65 * (1.0 - direct_m / 9.5).clamp(0.0, 1.0);
        let reach = clamp_safe((eff_db - 58.0) / 38.0, 0.0, 2.35) * near_wall_boost;

        // Heavily muffled outside-wall cutoff: 140..225 Hz (NO dry high-end screech through steel armor!)
        let hull_hz = clamp_safe(
            (255.0 - bw * 105.0) * (-direct_m * 0.030).exp(),
            125.0,
            245.0,
        );
        return SourceRayPath {
            dry_g: 0.0, // ZERO DRY across ship hull!
            wet_space_g: clamp_safe(reach * (0.72 + bw * 0.52), 0.0, 2.15),
            far_hull_g: clamp_safe(reach * (1.28 + bw * 1.10), 0.0, 3.10),
            stereo_width: clamp_safe(0.14 - direct_m * 0.003, 0.06, 0.16),
            eff_x: sx,
            eff_z: sz,
            path_dist_m: direct_m + 6.5,
            occ_hz: hull_hz,
            walls_crossed: walls_hit.max(1),
            wall_trans: wall_trans.min(0.08),
            ear_overload: 0.0,
        };
    }

    // 2. BOTH OUTSIDE IN SPACE (e.g., Listener walked outside next to a cannon or thruster!)
    if both_outside {
        let spread_db = 15.0 * ((direct_m + sz_m * 0.35) / (1.0 + sz_m * 0.35)).max(1.0).log10();
        let eff_db = spl - spread_db;
        let reach = clamp_safe((eff_db - 54.0) / 46.0, 0.0, 1.65);
        // Right next to a 135+ dB cannon or thruster outside -> intense hearing-protection overload!
        let overload = clamp_safe(((eff_db - 118.0) / 22.0) * (1.0 - direct_m / 6.0).max(0.0), 0.0, 1.0);
        let dry_frac = clamp_safe((1.0 - direct_m / 4.2).max(0.0).powf(1.8) * 0.18, 0.0, 0.18);
        let stereo_w = clamp_safe(1.0 / (0.80 + direct_m * 0.18), 0.14, 0.95);
        let air_hz = clamp_safe(9500.0 * (-direct_m * 0.16).exp() * (1.0 - overload * 0.55), 320.0, 9500.0);
        return SourceRayPath {
            dry_g: reach * dry_frac,
            wet_space_g: reach * (0.78 + bw * 0.32),
            far_hull_g: clamp_safe(reach * (0.72 + bw * 0.78), 0.0, 1.85),
            stereo_width: stereo_w,
            eff_x: sx,
            eff_z: sz,
            path_dist_m: direct_m,
            occ_hz: air_hz,
            walls_crossed: walls_hit,
            wall_trans,
            ear_overload: overload,
        };
    }

    // 3. SAME INTERIOR ROOM (Direct Line of Sight, 0 walls crossed)
    //    NO DRY SOUNDS AT ALL: even right next to a source, max dry is tiny (<= 0.18) and lush room reverb dominates!
    if same_room {
        let spread_db = 13.5 * ((direct_m + sz_m * 0.30) / (1.0 + sz_m * 0.30)).max(1.0).log10();
        let eff_db = spl - spread_db;
        // In-room natural audibility (64 dB console at 2m -> ~0.78; 108 dB reactor at 3m -> ~1.35)
        let atten = clamp_safe((eff_db - 44.0) / 48.0, 0.08, 1.45);
        // Tiny dry presence only very close (<3.2m), NEVER bone-dry!
        let dry_frac = clamp_safe((1.0 - direct_m / 2.8).max(0.0).powf(2.0) * 0.14 * (1.0 - bw * 0.55), 0.0, 0.12);
        // Lush, unmistakable room reverb ALWAYS dominates!
        let wet_frac = clamp_safe(0.86 + (1.0 - dry_frac) * 0.48 + (loud_energy - 0.5).max(0.0) * 0.26, 0.85, 1.55);
        // Bass/loud sources inside the room (Reactor, Armory Factory, Dread Wave) also excite the deep bass reverb tail!
        let far_g = clamp_safe(atten * (0.14 + bw * 0.72 + (loud_energy - 0.65).max(0.0) * 0.42), 0.06, 1.45);
        let stereo_w = clamp_safe(1.0 / (0.72 + direct_m * 0.16), 0.22, 1.0);
        let air_hz = clamp_safe(11500.0 * (-direct_m * 0.22).exp(), 850.0, 11500.0);
        return SourceRayPath {
            dry_g: atten * dry_frac,
            wet_space_g: atten * wet_frac,
            far_hull_g: far_g,
            stereo_width: stereo_w,
            eff_x: sx,
            eff_z: sz,
            path_dist_m: direct_m,
            occ_hz: air_hz,
            walls_crossed: 0,
            wall_trans: 1.0,
            ear_overload: 0.0,
        };
    }

    // 4. DIFFERENT INTERIOR ROOM (Walls crossed OR another room — NEVER DRY!)
    //    Quiet sources (low SPL, low bass_weight, e.g. consoles) naturally die out & lowpass sharply!
    //    Loud bassy sources (Armory Factory, Reactor, Music) carry through doorways & steel bulkheads!
    let mut best_door_dist = 999.0f32;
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
                if tot < best_door_dist {
                    best_door_dist = tot;
                    best_dx = d.cx;
                    best_dz = d.cz;
                    found_portal = true;
                }
            }
        }
        if !found_portal {
            for da in &DOORS {
                if count_walls_between(sx, sz, da.cx, da.cz, false) != 0 { continue; }
                for db in &DOORS {
                    if count_walls_between(db.cx, db.cz, px, pz, false) != 0 { continue; }
                    if count_walls_between(da.cx, da.cz, db.cx, db.cz, false) == 0 {
                        let tot = ((sx - da.cx) * sw).hypot((sz - da.cz) * sl)
                            + ((da.cx - db.cx) * sw).hypot((da.cz - db.cz) * sl)
                            + ((db.cx - px) * sw).hypot((db.cz - pz) * sl);
                        if tot < best_door_dist {
                            best_door_dist = tot;
                            best_dx = db.cx;
                            best_dz = db.cz;
                            found_portal = true;
                        }
                    }
                }
            }
        }
    }

    let eff_dist = if found_portal { best_door_dist } else { direct_m + (walls_hit as f32) * 3.0 };
    let spread_db = 15.0 * ((eff_dist + sz_m * 0.30) / (1.0 + sz_m * 0.30)).max(1.0).log10();

    // Frequency-dependent wall/room attenuation (emergent!)
    // Quiet non-bass sounds (consoles 64 dB, bw=0.06) lose 14..28 dB -> drop below floor_db!
    // Loud bassy rooms (Armory 106 dB, Reactor 108 dB, bw=0.90) lose much less structurally -> still clearly heard!
    let wall_loss_db = if found_portal {
        11.0 - bw * 5.0
    } else {
        (16.0 + (walls_hit.max(1) as f32 - 1.0) * 9.0) * (1.0 - bw * 0.62)
    };
    let eff_db = spl - spread_db - wall_loss_db;

    // Smooth audibility threshold at 52 dB -> consoles in another room (~36-46 dB) fade almost completely away!
    let reach = clamp_safe((eff_db - 50.0) / 46.0, 0.0, 1.38);

    // Discrete room lowpass: sharper darkening for quiet/other-room sounds, deeper bass bleed for sealed bulkheads
    let room_hz = if found_portal {
        // Simple high-vs-low rule: highs fall off steeply through corridors/doorways!
        let p_hz = clamp_safe(1550.0 * (-best_door_dist * 0.17).exp(), 240.0, 1450.0);
        let quiet_damp = clamp_safe((spl - 60.0) / 35.0, 0.40, 1.0);
        clamp_safe(p_hz.max(wall_lp_hz * 0.65) * quiet_damp, 210.0, 1450.0)
    } else {
        // Behind a solid wall -> heavily muffled highs, lows carry through!
        clamp_safe(wall_lp_hz * 0.58 * (-direct_m * 0.06).exp(), 135.0, 480.0)
    };

    let (ex, ez) = if found_portal {
        (sx * 0.22 + best_dx * 0.78, sz * 0.22 + best_dz * 0.78)
    } else {
        (sx, sz)
    };

    SourceRayPath {
        dry_g: 0.0, // NEVER DRY when not in the same room!
        wet_space_g: reach * (0.95 + bw * 0.25),
        far_hull_g: clamp_safe(reach * (0.45 + bw * 0.95), 0.0, 1.65),
        stereo_width: if found_portal { clamp_safe(0.38 / (0.95 + best_door_dist * 0.12), 0.12, 0.34) } else { 0.10 },
        eff_x: ex,
        eff_z: ez,
        path_dist_m: eff_dist,
        occ_hz: room_hz,
        walls_crossed: walls_hit.max(1),
        wall_trans,
        ear_overload: 0.0,
    }
}
