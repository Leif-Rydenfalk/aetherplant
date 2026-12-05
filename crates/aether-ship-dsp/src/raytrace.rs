//! Real Multi-Bounce (6-Bounce) Geometric Acoustic Raytracer with Per-Material Through-Wall
//! Transmission, Open/Sealed Doorways, Fixed Eyring RT60, and 100% NaN-Proof Outside-Ship Safety.

use core::f32::consts::PI;

const TAU: f32 = 2.0 * PI;
const BASE_SHIP_W_M: f32 = 28.0;
const BASE_SHIP_L_M: f32 = 22.0;
const SPEED_OF_SOUND: f32 = 343.0;

pub const NUM_RAYS: usize = 32;
pub const VIS_BOUNCES: usize = 3;
pub const TRACE_BOUNCES: usize = 6;
pub const NUM_DOORS: usize = 5;

#[derive(Clone, Copy)]
pub struct WallSeg {
    pub x1: f32, pub z1: f32, pub x2: f32, pub z2: f32,
    pub absorb: f32,       // Surface absorption (0.08 bare steel .. 0.44 acoustic panels)
    pub transmission: f32, // How much airborne energy penetrates THIS wall (0.07 armor .. 0.52 glass)
    pub trans_lp_hz: f32,  // Material low-pass cutoff when sound travels THROUGH this wall!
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

/// Every wall segment carries physical material properties (Glass, Acoustic Partition, Steel Bulkhead,
/// Armored Outer Hull, and Sealable Titanium Blast Doors)!
pub const WALLS: [WallSeg; 27] = [
    // Bridge: armored panoramic glass canopy (trans=0.42, 2600Hz) + steel sides + aft bulkhead + Door 0
    WallSeg { x1: 0.25, z1: 0.04, x2: 0.75, z2: 0.04, absorb: 0.24, transmission: 0.42, trans_lp_hz: 2600.0, is_door: false },
    WallSeg { x1: 0.25, z1: 0.04, x2: 0.25, z2: 0.30, absorb: 0.22, transmission: 0.14, trans_lp_hz: 460.0,  is_door: false },
    WallSeg { x1: 0.75, z1: 0.04, x2: 0.75, z2: 0.30, absorb: 0.22, transmission: 0.14, trans_lp_hz: 460.0,  is_door: false },
    WallSeg { x1: 0.25, z1: 0.30, x2: 0.43, z2: 0.30, absorb: 0.20, transmission: 0.22, trans_lp_hz: 680.0,  is_door: false },
    WallSeg { x1: 0.57, z1: 0.30, x2: 0.75, z2: 0.30, absorb: 0.20, transmission: 0.22, trans_lp_hz: 680.0,  is_door: false },
    WallSeg { x1: 0.43, z1: 0.30, x2: 0.57, z2: 0.30, absorb: 0.14, transmission: 0.10, trans_lp_hz: 260.0,  is_door: true  },

    // Crew Quarters: soft acoustic partition walls + heavy outer hull + Maintenance Hatch (Door 4)
    WallSeg { x1: 0.04, z1: 0.32, x2: 0.36, z2: 0.32, absorb: 0.42, transmission: 0.28, trans_lp_hz: 920.0,  is_door: false },
    WallSeg { x1: 0.04, z1: 0.32, x2: 0.04, z2: 0.68, absorb: 0.44, transmission: 0.08, trans_lp_hz: 240.0,  is_door: false },
    WallSeg { x1: 0.04, z1: 0.68, x2: 0.18, z2: 0.68, absorb: 0.38, transmission: 0.20, trans_lp_hz: 580.0,  is_door: false },
    WallSeg { x1: 0.25, z1: 0.68, x2: 0.36, z2: 0.68, absorb: 0.38, transmission: 0.20, trans_lp_hz: 580.0,  is_door: false },
    WallSeg { x1: 0.18, z1: 0.68, x2: 0.25, z2: 0.68, absorb: 0.18, transmission: 0.11, trans_lp_hz: 280.0,  is_door: true  },

    // Spine Corridor port bulkhead (Quarters partition + Door 1)
    WallSeg { x1: 0.36, z1: 0.30, x2: 0.36, z2: 0.44, absorb: 0.18, transmission: 0.26, trans_lp_hz: 840.0,  is_door: false },
    WallSeg { x1: 0.36, z1: 0.56, x2: 0.36, z2: 0.68, absorb: 0.18, transmission: 0.26, trans_lp_hz: 840.0,  is_door: false },
    WallSeg { x1: 0.36, z1: 0.44, x2: 0.36, z2: 0.56, absorb: 0.16, transmission: 0.10, trans_lp_hz: 260.0,  is_door: true  },

    // Spine Corridor starboard bulkhead (Heavy Gun-Deck armor + Door 2)
    WallSeg { x1: 0.64, z1: 0.30, x2: 0.64, z2: 0.44, absorb: 0.12, transmission: 0.15, trans_lp_hz: 460.0,  is_door: false },
    WallSeg { x1: 0.64, z1: 0.56, x2: 0.64, z2: 0.68, absorb: 0.12, transmission: 0.15, trans_lp_hz: 460.0,  is_door: false },
    WallSeg { x1: 0.64, z1: 0.44, x2: 0.64, z2: 0.56, absorb: 0.12, transmission: 0.09, trans_lp_hz: 240.0,  is_door: true  },

    // Gun Deck outer heavy armor
    WallSeg { x1: 0.64, z1: 0.32, x2: 0.96, z2: 0.32, absorb: 0.10, transmission: 0.08, trans_lp_hz: 240.0,  is_door: false },
    WallSeg { x1: 0.96, z1: 0.32, x2: 0.96, z2: 0.68, absorb: 0.08, transmission: 0.07, trans_lp_hz: 210.0,  is_door: false },
    WallSeg { x1: 0.64, z1: 0.68, x2: 0.96, z2: 0.68, absorb: 0.10, transmission: 0.08, trans_lp_hz: 240.0,  is_door: false },

    // Reactor Bay bulkheads + Door 3 + heavy aft hull
    WallSeg { x1: 0.14, z1: 0.68, x2: 0.18, z2: 0.68, absorb: 0.14, transmission: 0.12, trans_lp_hz: 360.0,  is_door: false },
    WallSeg { x1: 0.36, z1: 0.68, x2: 0.42, z2: 0.68, absorb: 0.14, transmission: 0.14, trans_lp_hz: 420.0,  is_door: false },
    WallSeg { x1: 0.58, z1: 0.68, x2: 0.64, z2: 0.68, absorb: 0.14, transmission: 0.14, trans_lp_hz: 420.0,  is_door: false },
    WallSeg { x1: 0.42, z1: 0.68, x2: 0.58, z2: 0.68, absorb: 0.14, transmission: 0.09, trans_lp_hz: 240.0,  is_door: true  },
    WallSeg { x1: 0.14, z1: 0.68, x2: 0.14, z2: 0.96, absorb: 0.12, transmission: 0.08, trans_lp_hz: 220.0,  is_door: false },
    WallSeg { x1: 0.86, z1: 0.68, x2: 0.86, z2: 0.96, absorb: 0.12, transmission: 0.08, trans_lp_hz: 220.0,  is_door: false },
    WallSeg { x1: 0.14, z1: 0.96, x2: 0.86, z2: 0.96, absorb: 0.10, transmission: 0.07, trans_lp_hz: 200.0,  is_door: false },
];

#[inline]
fn clamp_safe(x: f32, a: f32, b: f32) -> f32 {
    if !x.is_finite() { return a; }
    if x < a { a } else if x > b { b } else { x }
}

#[inline]
fn ray_seg_intersect(ox: f32, oz: f32, dx: f32, dz: f32, w: &WallSeg) -> Option<f32> {
    let sx = w.x2 - w.x1;
    let sz = w.z2 - w.z1;
    let denom = dx * sz - dz * sx;
    if denom.abs() < 1e-7 || !denom.is_finite() { return None; }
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
                // Cascaded walls absorb highs even more strongly!
                lp_hz = lp_hz.min(w.trans_lp_hz) * if hits > 1 { 0.72 } else { 1.0 };
            }
        }
    }
    (hits, clamp_safe(trans, 0.015, 1.0), clamp_safe(lp_hz, 160.0, 17500.0))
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
    let px = clamp_safe(px_in, 0.02, 0.98);
    let pz = clamp_safe(pz_in, 0.02, 0.98);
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

            let hx = clamp_safe(ox + dx * best_t, 0.02, 0.98);
            let hz = clamp_safe(oz + dz * best_t, 0.02, 0.98);

            if b < VIS_BOUNCES {
                let off = (i * VIS_BOUNCES + b) * 2;
                rf.hit_xy[off] = hx;
                rf.hit_xy[off + 1] = hz;
            }

            let seg_m = (((hx - ox) * sw).hypot((hz - oz) * sl)).max(0.45);
            cum_dist_m += seg_m;
            seg_dist_sum += seg_m;
            seg_count += 1.0;
            if seg_m > 8.5 * scale { long_segs += 1.0; }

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
                ox = clamp_safe(hx + dx * 0.0025, 0.02, 0.98);
                oz = clamp_safe(hz + dz * 0.0025, 0.02, 0.98);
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

    let is_out = missed_first > (NUM_RAYS as u32 / 3);
    let mfp = clamp_safe(seg_dist_sum / seg_count.max(1.0), 1.8, 38.0);
    let avg_a = if hit_count > 0.5 {
        clamp_safe(abs_sum / hit_count, 0.08, 0.52)
    } else {
        0.35
    };
    // FIXED Eyring equation (proper parentheses around unary minus! Produces REAL 0.55s..2.4s room RT60!)
    let neg_ln = (-(1.0 - avg_a).ln()).max(0.08);
    let eyring = clamp_safe(0.058 * mfp / neg_ln, 0.38, 2.65);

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
    pub dry_g: f32,         // ZERO (0.0) for distant sounds, behind walls, or loud outside-hull sounds!
    pub wet_space_g: f32,   // Actual room space reverb energy (strong contrast with distance & loudness!)
    pub far_hull_g: f32,    // Far hull delay & structural shake conduction
    pub stereo_width: f32,  // CLOSE = 1.0 (very stereo), FAR / BEHIND WALL = 0.12 (mono collapse!)
    pub eff_x: f32,
    pub eff_z: f32,
    pub path_dist_m: f32,
    pub occ_hz: f32,        // Combined distance air-absorption + exact crossed-wall material lowpass!
    pub walls_crossed: u32,
    pub wall_trans: f32,    // Exact product of material transmissions of every wall crossed!
}

/// Unified physical acoustic law driven by:
///   1. Real through-wall material raytracing (`trace_through_walls` — every crossed wall's material!)
///   2. 1-Doorway & 2-Doorway open portal diffraction
///   3. Distance (`dist_m`), Wall properties (`wall_trans`, `wall_lp`), and Source Loudness (`src_loudness`)
///   -> Outputs exact Dry, Wet Space, Far Hull Delay, Stereo Width (Close=Stereo / Far=Mono), and HF Cutoff!
pub fn trace_source_to_listener(
    sx: f32,
    sz: f32,
    px: f32,
    pz: f32,
    doors_sealed: bool,
    is_outside_hull: bool,
    room_scale: f32,
    src_loudness: f32, // 0.3 quiet panel .. 1.5 loud artillery/combat (louder sounds excite MORE reverb!)
) -> SourceRayPath {
    let scale = clamp_safe(room_scale, 0.45, 2.50);
    let sw = BASE_SHIP_W_M * scale;
    let sl = BASE_SHIP_L_M * scale;
    let direct_m = (((sx - px) * sw).hypot((sz - pz) * sl)).max(0.40);
    let loud = clamp_safe(src_loudness, 0.2, 2.0);

    // 1. Always raytrace STRAIGHT THROUGH EVERY WALL between source & listener to get real material attenuation!
    let (walls_hit, wall_trans, wall_lp_hz) = trace_through_walls(sx, sz, px, pz, doors_sealed);

    // Exterior / outside-of-hull loud sounds: ZERO DRY! 100% WET through Far Hull Delay + Room Space!
    if is_outside_hull {
        // OUTSIDE THE SHIP: ZERO DRY! Deep BASS-ONLY through-hull penetration (<240 Hz) + HUGE dragged-out wet far-hull tail!
        let dist_atten = clamp_safe(1.0 / (0.80 + direct_m * 0.035), 0.38, 1.05);
        let bass_hz = if doors_sealed { 155.0 } else { clamp_safe(260.0 * (-direct_m * 0.04).exp(), 150.0, 250.0) };
        return SourceRayPath {
            dry_g: 0.0, // STRICTLY ZERO DRY!
            wet_space_g: dist_atten * (0.55 + loud * 0.35),
            far_hull_g: dist_atten * (1.25 + loud * 0.55),
            stereo_width: 0.16, // Distant outside-hull thunder collapses wide -> deep omnidirectional bass!
            eff_x: sx,
            eff_z: sz,
            path_dist_m: direct_m + 5.0,
            occ_hz: bass_hz,
            walls_crossed: walls_hit.max(1),
            wall_trans,
        };
    }

    // 2. SAME ROOM / CLEAR LINE-OF-SIGHT (0 walls crossed!):
    //    Big, vivid contrast as you move closer vs further across the room!
    if walls_hit == 0 {
        // Steep realistic inverse-distance contrast so moving across a room feels HUGE!
        let dist_atten = clamp_safe(1.0 / (0.55 + direct_m * 0.115), 0.24, 1.35);
        // Dry vanishes smoothly by ~7.5m -> distant sounds even in a huge room have ZERO dry!
        let dry_frac = clamp_safe((1.0 - direct_m / 7.5).powf(1.65) * (1.05 - loud * 0.22), 0.0, 0.68);
        // Actual space reverb is ALWAYS substantial (>= 0.48 even close) and rises with distance & loudness!
        let wet_frac = clamp_safe(0.52 + (1.0 - dry_frac) * 0.65 + (loud - 0.6).max(0.0) * 0.28, 0.50, 1.35);
        // CLOSE = VERY STEREO (1.0), FAR = NARROW / MONO (0.18)!
        let stereo_w = clamp_safe(1.0 / (0.72 + direct_m * 0.15), 0.18, 1.0);
        let air_hz = clamp_safe(16500.0 * (-direct_m * 0.14).exp(), 1200.0, 16500.0);
        return SourceRayPath {
            dry_g: dist_atten * dry_frac,
            wet_space_g: dist_atten * wet_frac,
            far_hull_g: clamp_safe((direct_m - 4.0).max(0.0) * 0.06 + (loud - 0.8).max(0.0) * 0.35, 0.0, 0.75),
            stereo_width: stereo_w,
            eff_x: sx,
            eff_z: sz,
            path_dist_m: direct_m,
            occ_hz: air_hz,
            walls_crossed: 0,
            wall_trans: 1.0,
        };
    }

    // 3. BLOCKED BY >= 1 WALL: Combine REAL THROUGH-WALL transmission WITH any Open-Doorway diffraction path!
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

    // Through-wall transmitted energy (governed by EXACT material properties of every wall crossed!)
    let thru_atten = clamp_safe(wall_trans / (0.65 + direct_m * 0.08), 0.04, 0.72);

    if found_portal {
        let portal_atten = clamp_safe(0.75 / (0.75 + best_door_dist * 0.085), 0.14, 0.78);
        let total_atten = (portal_atten + thru_atten * 0.45).min(0.88);
        let ex = sx * 0.20 + best_dx * 0.80;
        let ez = sz * 0.20 + best_dz * 0.80;
        let portal_hz = clamp_safe(3400.0 * (-best_door_dist * 0.11).exp(), 550.0, 3000.0);
        let eff_hz = portal_hz.max(wall_lp_hz);
        // Through a doorway = ZERO dry (100% spatialized through room + far delay), narrow distant stereo!
        let stereo_w = clamp_safe(0.45 / (0.90 + best_door_dist * 0.12), 0.12, 0.40);
        return SourceRayPath {
            dry_g: 0.0, // ZERO DRY once behind a wall / in another room!
            wet_space_g: total_atten * (0.92 + loud * 0.22),
            far_hull_g: clamp_safe(total_atten * (0.65 + loud * 0.45), 0.18, 1.15),
            stereo_width: stereo_w,
            eff_x: ex,
            eff_z: ez,
            path_dist_m: best_door_dist,
            occ_hz: eff_hz,
            walls_crossed: walls_hit,
            wall_trans,
        };
    }

    // PURE THROUGH-WALL (Sealed Bulkheads OR Listener Outside Hull!):
    // Sound ONLY penetrates via exact wall material transmission & lowpass + structural hull conduction!
    let eff_hz = clamp_safe(wall_lp_hz * (-direct_m * 0.04).exp(), 160.0, 2600.0);
    SourceRayPath {
        dry_g: 0.0, // ZERO DRY behind sealed walls!
        wet_space_g: thru_atten * (0.85 + loud * 0.25),
        far_hull_g: clamp_safe((0.28 + thru_atten * 1.1) * (0.75 + loud * 0.45), 0.15, 1.15),
        stereo_width: 0.12, // Distant / behind sealed steel = MONO!
        eff_x: sx,
        eff_z: sz,
        path_dist_m: direct_m + (walls_hit as f32) * 3.5,
        occ_hz: eff_hz,
        walls_crossed: walls_hit,
        wall_trans,
    }
}
