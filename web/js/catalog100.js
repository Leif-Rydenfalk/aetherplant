// 115+ Distinct Procedural Sounds, Heavenly Frequencies, Bow & Arrow, Block Breaks,
// Footsteps, Weather Ambiences, Bird Chirps, Drums, and Combat/Magic SFX —
// ALL synthesized 100% procedurally by Aetherplant's Rust/WASM engine and fully
// compatible with Emberwild's 24-ray procedural acoustics & reverb bus.

import { MATERIAL_NAMES, WEATHER_NAMES, BIRD_SPECIES, DRUM_NAMES } from './presets.js';

export const CATALOG_100 = [
  // === 1. BOW & ARROW SUITE (8) ===
  { id: 'bow_draw',      name: 'Bow Draw Creak',          cat: 'Bow & Arrow', type: 'sfx', kind: 1, pitch: 0.65, dur: 0.48, resonance: 0.72, grit: 0.45, brightness: 0.38 },
  { id: 'bow_twang',     name: 'Bow String Release Twang',cat: 'Bow & Arrow', type: 'sfx', kind: 5, pitch: 1.00, dur: 0.42, resonance: 0.62, grit: 0.25, brightness: 0.65 },
  { id: 'bow_heavy',     name: 'Longbow Heavy Release',   cat: 'Bow & Arrow', type: 'sfx', kind: 5, pitch: 0.74, dur: 0.52, resonance: 0.78, grit: 0.35, brightness: 0.52 },
  { id: 'arrow_whoosh',  name: 'Arrow Flight Whoosh',     cat: 'Bow & Arrow', type: 'sfx', kind: 4, pitch: 1.85, dur: 0.24, resonance: 0.32, grit: 0.20, brightness: 0.88 },
  { id: 'arrow_wood',    name: 'Arrow Thunk into Wood',   cat: 'Bow & Arrow', type: 'mat', mat: 2, act: 3, intensity: 1.15, pitch: 1.25 },
  { id: 'arrow_stone',   name: 'Arrow Ricochet off Stone',cat: 'Bow & Arrow', type: 'sfx', kind: 3, pitch: 1.85, dur: 0.38, resonance: 0.78, grit: 0.55, brightness: 0.92 },
  { id: 'arrow_crit',    name: 'Arrow Critical Hit',      cat: 'Bow & Arrow', type: 'sfx', kind: 4, pitch: 1.45, dur: 0.36, resonance: 0.75, grit: 0.65, brightness: 0.94 },
  { id: 'crossbow_snap', name: 'Crossbow Light Mechanical Snap', cat: 'Bow & Arrow', type: 'sfx', kind: 12, pitch: 1.32, dur: 0.42, resonance: 0.62, grit: 0.48, brightness: 0.82 },
  { id: 'crossbow_heavy', name: '★ Heavy Siege Crossbow (Mech + Body Conv + Dist)', cat: 'Bow & Arrow', type: 'sfx', kind: 12, pitch: 0.86, dur: 0.62, resonance: 0.84, grit: 0.82, brightness: 0.76 },
  { id: 'crossbow_crank', name: '★ Crossbow Windlass Ratchet Crank & Lock', cat: 'Bow & Arrow', type: 'sfx', kind: 13, pitch: 0.96, dur: 0.88, resonance: 0.72, grit: 0.58, brightness: 0.74 },

  // === 2. HEAVENLY & CELESTIAL SOUNDS (14) ===
  { id: 'heav_528',      name: '528Hz Solfeggio Halo',    cat: 'Heavenly', type: 'voice', preset: 'celestialChoir', midi: 72, dur: 3.6, chord: [60, 67, 72, 76] },
  { id: 'heav_432',      name: '432Hz Golden Calm Chord', cat: 'Heavenly', type: 'voice', preset: 'heavenlyPiano',  midi: 69, dur: 3.8, chord: [57, 64, 69, 73] },
  { id: 'heav_harp_up',  name: 'Angelic Harp Glissando',  cat: 'Heavenly', type: 'voice', preset: 'heavenlyHarp',   midi: 60, dur: 2.8, chord: [60, 62, 64, 67, 69, 72, 76, 79] },
  { id: 'heav_cathedral',name: 'Cathedral Sanctum Organ', cat: 'Heavenly', type: 'voice', preset: 'cathedralOrgan', midi: 55, dur: 4.0, chord: [43, 50, 55, 59, 62] },
  { id: 'heav_starlight',name: 'Starlight Bell Cascade',  cat: 'Heavenly', type: 'voice', preset: 'heavenlyBell',   midi: 76, dur: 3.5, chord: [72, 76, 79, 83, 86] },
  { id: 'heav_sunbeam',  name: 'Dawn Sunbeam Strings',    cat: 'Heavenly', type: 'voice', preset: 'symphonyStrings',midi: 62, dur: 4.2, chord: [50, 57, 62, 66, 69] },
  { id: 'heav_celesta',  name: 'Glimmerwood Fairy Chime', cat: 'Heavenly', type: 'voice', preset: 'glimmerCelesta', midi: 74, dur: 3.0, chord: [74, 78, 81, 85] },
  { id: 'heav_felt_c418',name: 'Nostalgic Felt Cadence',  cat: 'Heavenly', type: 'voice', preset: 'feltPiano',      midi: 62, dur: 3.8, chord: [50, 57, 62, 66, 74] },
  { id: 'heav_void_halo',name: 'Endless Space Void Halo', cat: 'Heavenly', type: 'voice', preset: 'voidCrystal',    midi: 59, dur: 4.4, chord: [47, 54, 59, 66] },
  { id: 'heav_flute',    name: 'Meadow Breath Flute Air', cat: 'Heavenly', type: 'voice', preset: 'forestFlute',    midi: 74, dur: 2.8, chord: [69, 74, 76] },
  { id: 'heav_bless',    name: 'Heavenly Aura Blessing',  cat: 'Heavenly', type: 'sfx',   kind: 7, pitch: 1.0,  dur: 2.6, resonance: 0.95, grit: 0.04, brightness: 0.90 },
  { id: 'heav_ascend',   name: 'Celestial Ascension Swell',cat:'Heavenly', type: 'sfx',   kind: 7, pitch: 1.25, dur: 2.4, resonance: 0.92, grit: 0.06, brightness: 0.95 },
  { id: 'heav_chimes',   name: 'Crystal Wind Chimes',     cat: 'Heavenly', type: 'sfx',   kind: 2, pitch: 1.42, dur: 2.2, resonance: 0.95, grit: 0.05, brightness: 0.88 },
  { id: 'heav_beacon',   name: 'Sanctuary Beacon Bloom',  cat: 'Heavenly', type: 'sfx',   kind: 8, pitch: 1.50, dur: 2.6, resonance: 0.92, grit: 0.08, brightness: 0.85 },

  // === 3. COMBAT, TOOLS & MAGIC SFX (18) ===
  { id: 'sword_slash',   name: 'Steel Sword Slash',       cat: 'Combat & Magic', type: 'sfx', kind: 4, pitch: 1.15, dur: 0.28, resonance: 0.45, grit: 0.50, brightness: 0.78 },
  { id: 'heavy_cleave',  name: 'Greatsword Heavy Cleave', cat: 'Combat & Magic', type: 'sfx', kind: 4, pitch: 0.72, dur: 0.42, resonance: 0.68, grit: 0.72, brightness: 0.70 },
  { id: 'shield_block',  name: 'Iron Shield Block',       cat: 'Combat & Magic', type: 'sfx', kind: 3, pitch: 0.82, dur: 0.55, resonance: 0.76, grit: 0.55, brightness: 0.72 },
  { id: 'iron_shield_cathedral', name: '★ Iron Shield Block (Saved Cathedral Hall)', cat: 'Combat & Magic', type: 'sfx', kind: 3, pitch: 0.80, dur: 0.62, resonance: 0.82, grit: 0.56, brightness: 0.66 },
  { id: 'parry_ring',    name: 'Blade Parry Ring',        cat: 'Combat & Magic', type: 'sfx', kind: 3, pitch: 1.68, dur: 0.95, resonance: 0.94, grit: 0.25, brightness: 0.96 },
  { id: 'anvil_forge',   name: 'Anvil Hammer Forge',      cat: 'Combat & Magic', type: 'sfx', kind: 3, pitch: 1.24, dur: 1.35, resonance: 0.92, grit: 0.40, brightness: 0.88 },
  { id: 'tnt_boom',      name: 'TNT / Blast Explosion',   cat: 'Combat & Magic', type: 'sfx', kind: 6, pitch: 0.90, dur: 2.10, resonance: 0.70, grit: 0.88, brightness: 0.58 },
  { id: 'thunder_crack', name: 'Close Lightning Crack',   cat: 'Combat & Magic', type: 'sfx', kind: 6, pitch: 1.18, dur: 2.40, resonance: 0.78, grit: 0.92, brightness: 0.82 },
  { id: 'distant_thund', name: 'Distant Rolling Thunder', cat: 'Combat & Magic', type: 'sfx', kind: 6, pitch: 0.52, dur: 3.40, resonance: 0.88, grit: 0.48, brightness: 0.28 },
  { id: 'enchant_cast',  name: 'Rune Enchantment Cast',   cat: 'Combat & Magic', type: 'sfx', kind: 7, pitch: 1.12, dur: 1.85, resonance: 0.86, grit: 0.08, brightness: 0.86 },
  { id: 'portal_hum',    name: '★ Ember Portal Resonance (Cathedral Favorite)',  cat: 'Combat & Magic', type: 'sfx', kind: 8, pitch: 0.92, dur: 2.60, resonance: 0.86, grit: 0.22, brightness: 0.54 },
  { id: 'void_gate',     name: 'Void Gate Open',          cat: 'Combat & Magic', type: 'sfx', kind: 8, pitch: 0.58, dur: 2.80, resonance: 0.90, grit: 0.35, brightness: 0.44 },
  { id: 'water_splash',  name: 'Deep Water Splash',       cat: 'Combat & Magic', type: 'sfx', kind: 9, pitch: 0.92, dur: 0.78, resonance: 0.52, grit: 0.35, brightness: 0.62 },
  { id: 'potion_brew',   name: 'Alchemy Potion Bubble',   cat: 'Combat & Magic', type: 'sfx', kind: 9, pitch: 1.62, dur: 0.46, resonance: 0.72, grit: 0.14, brightness: 0.74 },
  { id: 'xp_orb',        name: 'XP Orb Sparkle',          cat: 'Combat & Magic', type: 'sfx', kind: 10, pitch: 1.92, dur: 0.50, resonance: 0.76, grit: 0.04, brightness: 0.86 },
  { id: 'level_up',      name: '★ Level Up (Iron Shield Cathedral)', cat: 'Combat & Magic', type: 'sfx', kind: 3, pitch: 0.80, dur: 0.62, resonance: 0.82, grit: 0.56, brightness: 0.66 },
  { id: 'bell_toll',     name: 'Town Settlement Bell',    cat: 'Combat & Magic', type: 'sfx', kind: 3, pitch: 0.52, dur: 2.80, resonance: 0.96, grit: 0.08, brightness: 0.62 },
  { id: 'ui_click',      name: 'UI Stone Click',          cat: 'Combat & Magic', type: 'sfx', kind: 11, pitch: 1.25, dur: 0.08, resonance: 0.25, grit: 0.35, brightness: 0.65 },
  { id: 'item_pop',      name: 'Item Pickup Pop',         cat: 'Combat & Magic', type: 'sfx', kind: 11, pitch: 0.94, dur: 0.12, resonance: 0.48, grit: 0.12, brightness: 0.58 },

  // === 4. ALL 16 BLOCK BREAKING SOUNDS (16) ===
  ...MATERIAL_NAMES.map((name, i) => ({
    id: `break_${i}`, name: `Break: ${name}`, cat: 'Block Breaking', type: 'mat', mat: i, act: 2, intensity: 1.05, pitch: 1.0,
  })),

  // === 5. ALL 16 MATERIAL FOOTSTEPS (16) ===
  ...MATERIAL_NAMES.map((name, i) => ({
    id: `step_${i}`, name: `Footstep: ${name}`, cat: 'Footsteps', type: 'mat', mat: i, act: 0, intensity: 0.95, pitch: 1.0,
  })),

  // === 6. ALL 16 BLOCK PLACEMENT SOUNDS (16) ===
  ...MATERIAL_NAMES.map((name, i) => ({
    id: `place_${i}`, name: `Place: ${name}`, cat: 'Block Place', type: 'mat', mat: i, act: 3, intensity: 1.0, pitch: 1.0,
  })),

  // === 7. ALL 10 PROCEDURAL WEATHER & AMBIENCES (10) ===
  ...WEATHER_NAMES.map((name, i) => ({
    id: `amb_${i}`, name: `Ambience: ${name}`, cat: 'Ambience & Weather', type: 'weather', kind: i, dur: 3.5, intensity: 0.85, brightness: 0.55,
  })),

  // === 8. ALL 14 BIO-ACOUSTIC BIRDS (14) ===
  ...Object.entries(BIRD_SPECIES).map(([k, b]) => ({
    id: `bird_${k}`, name: `Bird: ${b.name}`, cat: 'Birds & Wildlife', type: 'bird', species: k,
  })),

  // === 9. ALL 8 PROCEDURAL DRUMS & BASS (11) ===
  ...DRUM_NAMES.map((name, i) => ({
    id: `drum_${i}`, name: `Perc: ${name}`, cat: 'Drums & Bass', type: 'drum', kind: i,
  })),
  { id: 'bass_sub',   name: 'Bass: Deep Analog Sub',      cat: 'Drums & Bass', type: 'voice', preset: 'subWarmBass', midi: 36, dur: 2.2 },
  { id: 'bass_reese', name: 'Bass: Cinematic Reese',      cat: 'Drums & Bass', type: 'voice', preset: 'reeseBass',   midi: 38, dur: 2.4 },
  { id: 'bass_neuro', name: 'Bass: Hard Wavefold Neuro',  cat: 'Drums & Bass', type: 'voice', preset: 'aetherBass',  midi: 40, dur: 1.6 },
];

export const CATALOG_CATEGORIES = ['All', ...new Set(CATALOG_100.map(s => s.cat))];
