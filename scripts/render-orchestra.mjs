// Render all 5 Hybrid Real-Sample + Rust/WASM Orchestral Tracks to stereo 16-bit WAV in exports/
import fs from 'node:fs/promises';
import path from 'node:path';
import { ORCHESTRA_TRACKS } from '../web/js/orchestra-tracks.js';
import { renderOrchestraTrackOffline } from '../web/js/orchestra-sampler.js';
import { encodeWav } from '../web/js/wasm.js';

const outDir = path.resolve(new URL('../exports', import.meta.url).pathname);
await fs.mkdir(outDir, { recursive: true });

const sr = Number(process.env.SR || 44100);
const filter = process.argv[2] || null;

for (const [key, track] of Object.entries(ORCHESTRA_TRACKS)) {
  if (filter && key !== filter) continue;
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
