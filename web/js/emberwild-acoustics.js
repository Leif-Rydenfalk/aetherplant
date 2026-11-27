// Emberwild-Compatible Procedural 24-Ray Fibonacci Acoustic Engine
// Mirrors emberwild/src/audio/acoustics.js exactly so every Aetherplant sound,
// bow/arrow, footstep, block break, ambience, and heavenly symphony integrates
// seamlessly with Emberwild's real-time raytraced reverb system.

export const ABSORB = {
  stone: 0.08, duskstone: 0.06, cinder: 0.15, brick: 0.1, ice: 0.04, glass: 0.05, metal: 0.07, crystal: 0.05, bone: 0.15, cloudstone: 0.5,
  wood: 0.3, planks: 0.32, bamboo: 0.3,
  dirt: 0.55, sand: 0.6, gravel: 0.5, mud: 0.5, soulsilt: 0.6, fungal: 0.6,
  wool: 0.9, leaves: 0.8, moss: 0.8, snow: 0.85, grass: 0.6, plant: 0.7,
  water: 0.05, lava: 0.2, fire: 0.5,
};

const MAX = 24;
// 24 directions spread evenly over the unit sphere (Fibonacci lattice)
export const RAYS = Array.from({ length: 24 }, (_, i) => {
  const y = 1 - (i + 0.5) / 12;
  const r = Math.sqrt(Math.max(0, 1 - y * y));
  const a = i * 2.399963;
  return [Math.cos(a) * r, y, Math.sin(a) * r];
});

// Cast 24 rays into any voxel world implementing get(x,y,z) -> material family string or null
export function probe(world, x, y, z) {
  let hits = 0, dsum = 0, asum = 0, upHits = 0, ups = 0;
  for (const [dx, dy, dz] of RAYS) {
    let hit = 0;
    for (let s = 1; s <= MAX * 2; s++) {
      const t = s * 0.5;
      const mat = world.get(x + dx * t, y + dy * t, z + dz * t);
      if (mat === undefined) break; // unloaded
      if (mat) { hit = t; asum += ABSORB[mat] ?? 0.3; break; }
    }
    if (dy > 0.3) { ups++; if (hit) upHits++; }
    if (hit) { hits++; dsum += hit; } else dsum += MAX;
  }
  const n = RAYS.length;
  let open = ups ? 1 - upHits / ups : 0;
  if (world.skyExposed) open = Math.max(open * 0.7, world.skyExposed(x, y, z) ? Math.max(open, 0.6) : 0);
  return { enclosure: hits / n, free: dsum / n, open, absorb: hits ? asum / hits : 1 };
}

// Sabine-like probe -> reverb parameters (matches Emberwild acoustics.js)
export function reverbParams(p, { deep = 0 } = {}) {
  const size = Math.max(1, p.free), refl = 1 - p.absorb;
  let decay = 0.15 + size * 0.16 * (0.25 + refl * refl * 1.6);
  decay *= 1 - p.open * 0.8;
  decay = Math.min(8.5, Math.max(0.15, decay * (1 + deep * 0.7)));
  const wet = Math.min(0.85, Math.pow(p.enclosure, 1.6) * (1 - p.open * 0.9) * (0.25 + refl * 0.75) * 0.65 + deep * 0.16);
  const predelay = Math.min(0.11, size * 2 / 340);
  const damp = Math.max(700, 800 + 9000 * Math.pow(refl, 1.4) / (1 + size / 8) * (1 - deep * 0.5));
  return { decay, wet, predelay, damp };
}

// Built-in 3D Voxel Room Geometries for live raytracing experiments & testing
function boxWorld(mat, w, h, d, sky = false) {
  return {
    get(x, y, z) {
      x = Math.floor(x); y = Math.floor(y); z = Math.floor(z);
      if (y <= 60) return mat;
      if (!sky && y >= 60 + h) return mat;
      if (x <= -w || x >= w || z <= -d || z >= d) return mat;
      return null;
    },
    skyExposed: () => sky,
  };
}

// Procedural 3D Voxel Forest geometry: mossy grass floor, scattered oak trunks every ~5 blocks,
// leafy canopy overhead (y = 68..71) with dappled sky openings.
function forestWorld() {
  return {
    get(x, y, z) {
      const ix = Math.floor(x), iy = Math.floor(y), iz = Math.floor(z);
      if (iy <= 60) return (ix + iz) % 3 === 0 ? 'moss' : 'grass';
      // Scattered wooden tree trunks (spacing ~5 blocks, never right on listener at 0,0)
      const tx = ((ix % 5) + 5) % 5, tz = ((iz % 5) + 5) % 5;
      const isTrunk = tx === 2 && tz === 2 && (Math.abs(ix) > 1 || Math.abs(iz) > 1);
      if (isTrunk && iy > 60 && iy <= 70) return 'wood';
      // Dense leafy canopy overhead with small sky gaps
      if (iy >= 68 && iy <= 71 && ((ix * 7 + iz * 13) & 7) !== 0) return 'leaves';
      return null;
    },
    skyExposed: () => false, // dappled canopy overhead
  };
}

export const ACOUSTIC_ROOMS = {
  deepForest: {
    name: 'Deep Northern Forest (Trunks & Canopy)',
    desc: 'Moss floor, oak trunks every 5m, leafy canopy overhead — warm woody scatter & leaf damping',
    irPreset: 5, deep: 0, shimmer: 0.0,
    world: forestWorld(),
  },
  openMeadow: {
    name: 'Open Meadow (Outdoors)',
    desc: 'Open sky, soft grass floor — crisp & natural dry field',
    irPreset: 5, deep: 0, shimmer: 0.12,
    world: { get: (_x, y) => (Math.floor(y) <= 60 ? 'grass' : null), skyExposed: () => true },
  },
  woodCabin: {
    name: 'Wooden Cabin (Small)',
    desc: '6×4×6 oak planks — warm, intimate early reflections',
    irPreset: 3, deep: 0, shimmer: 0.08,
    world: boxWorld('planks', 3, 4, 3, false),
  },
  woolSanctuary: {
    name: 'Wool Sanctuary (Damped)',
    desc: 'Soft wool walls — absorbs highs, quiet & cozy',
    irPreset: 3, deep: 0, shimmer: 0.04,
    world: boxWorld('wool', 3, 4, 3, false),
  },
  stoneCavern: {
    name: 'Vast Stone Cavern',
    desc: '24×16×24 reflective stone — long, dark underground tail',
    irPreset: 4, deep: 0, shimmer: 0.15,
    world: boxWorld('stone', 12, 16, 12, false),
  },
  grandCathedral: {
    name: 'Grand Stone & Crystal Cathedral',
    desc: '36×28×36 marble/crystal hall — soaring heavenly acoustics',
    irPreset: 1, deep: 0.35, shimmer: 0.68,
    world: boxWorld('crystal', 18, 28, 18, false),
  },
  deepVault: {
    name: 'Deep Sealed Vault (Endless Space)',
    desc: 'Ancient duskstone abyss — vast 8s+ dark cosmic tail',
    irPreset: 0, deep: 1.0, shimmer: 0.82,
    world: boxWorld('duskstone', 16, 20, 16, false),
  },
};

export function measureRoom(roomKey) {
  const r = ACOUSTIC_ROOMS[roomKey] || ACOUSTIC_ROOMS.openMeadow;
  const p = probe(r.world, 0.5, 62.6, 0.5);
  const rp = reverbParams(p, { deep: r.deep });
  return { ...r, probe: p, reverb: rp };
}
