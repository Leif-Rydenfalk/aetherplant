// Render all 12 Real-Studio Orchestra & Realm Tracks to stereo 16-bit WAV in exports/
// Usage:
//   node scripts/render-orchestra.mjs                  (all 12 tracks)
//   node scripts/render-orchestra.mjs astrumMoll       (single track by id)
//   node scripts/render-orchestra.mjs biome:nether     (all tracks for biome)
import fs from 'node:fs/promises';
import path from 'node:path';
import { ALL_TRACKS, getTracksByBiome } from '../web/js/aether-api.js';
import { renderOrchestraTrackOffline } from '../web/js/orchestra-sampler.js';
import { encodeWav } from '../web/js/wasm.js';

const outDir = path.resolve(new URL('../exports', import.meta.url).pathname);
await fs.mkdir(outDir, { recursive: true });

const sr = Number(process.env.SR || 32000);
const arg = process.argv[2] || null;
const list = arg && arg.startsWith('biome:')
  ? getTracksByBiome(arg.slice(6))
  : arg
    ? [ALL_TRACKS[arg]].filter(Boolean)
    : Object.values(ALL_TRACKS);

for (const track of list) {
  const t0 = Date.now();
  process.stdout.write(`Rendering ${track.name} @ ${sr}Hz ... `);
  const res = await renderOrchestraTrackOffline(track, { sr });
  const blob = encodeWav(res.left, res.right, sr);
  const buf = Buffer.from(await blob.arrayBuffer());
  const dst = path.join(outDir, track.exportFile);
  await fs.writeFile(dst, buf);
  const dt = ((Date.now() - t0) / 1000).toFixed(1);
  console.log(`OK (${res.durationSec.toFixed(1)}s, ${(buf.length / 1024 / 1024).toFixed(2)} MB, ${dt}s) -> ${track.exportFile}`);
}
