# Aetherplant Composer, Instrument & Preset API (`web/js/aether-api.js`)

Zero-dependency JavaScript + Rust/WASM API for **1:1 real studio-recorded acoustic instruments** (Salamander Yamaha C5 Concert Grand Piano, Studio Solo Violin, Solo Cello, Contrabass, French Horn, Concert Harp, Viola, String Section, Pizzicato, Timpani) with **analog tube/tape distortion**, **stereo ping-pong delay**, and **Rust/WASM 8-line Hadamard FDN Cathedral & Space Reverb**.

Works in **both Browser (Web Audio API) and Node.js (offline WAV rendering)**.

## Quick Start: Compose a Track in 8 Lines

```js
import { createComposition } from './web/js/aether-api.js';

const song = createComposition({
  id: 'myDarkSpace',
  name: 'My Dark Space Elegy',
  biome: 'end',          // 'overworld' | 'cave' | 'nether' | 'end'
  bpm: 42,
  reverbRt60: 13.0,      // 13-second cosmic space hall
  reverbWet: 0.68,
  delayWet: 0.38,
  busDrive: 0.28,        // warm analog tape/tube grit
});

song.spaceChord('grandPianoSpace', 0, 4.5, ['C#2', 'G#2', 'E3', 'B3', 'D#4']);
song.drone('contrabassNether', 0, 4.5, 'C#1', { drive: 0.55 });
song.melody('soloViolinGrim', 0.5, [['G#5', 2], ['A5', 1], ['G#5', 1], ['E5', 2]]);

const audio = await song.render({ sr: 44100 });
const wavBlob = audio.toWav();
```

## 16 Built-In 1:1 Studio Presets (`STUDIO_PRESETS`)
- **Piano:** `grandPianoRaw`, `grandPianoSpace`, `grandPianoCharred`
- **Strings:** `soloViolin`, `soloViolinGrim`, `soloCello`, `celloOverdriven`, `contrabassSub`, `contrabassNether`, `violaDark`, `stringSectionLush`, `pizzicatoChamber`
- **Brass, Harp & Percussion:** `frenchHornEpic`, `frenchHornDoom`, `concertHarpSpace`, `timpaniThunder`

Single-note rendering:
```js
import { renderPresetNote } from './web/js/aether-api.js';
const stereo = await renderPresetNote('grandPianoSpace', 'F#4', 2.4, { sr: 44100, drive: 0.2 });
```

## Biome Soundtrack Registry (`getTracksByBiome`)
```js
import { getTracksByBiome } from './web/js/aether-api.js';
const netherTracks = getTracksByBiome('nether');   // Ash & Iron, Obsidian Cathedral
const endTracks    = getTracksByBiome('end');      // Void Horizon
const caveTracks   = getTracksByBiome('cave');     // Velvet Abyss
const overworld    = getTracksByBiome('overworld');// Astrum Moll, Nordic Requiem, Shattered Cathedral, ...
```

## CLI Rendering
```bash
npm run render:orchestra                       # Render all 12 tracks to exports/
node scripts/render-orchestra.mjs astrumMoll   # Render one track
node scripts/render-orchestra.mjs biome:nether # Render all Nether tracks
```
