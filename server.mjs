// Zero-dependency local dev server for Aetherplant Studio & Music Library
// Run: npm run dev  ->  http://localhost:8787/  &  http://localhost:8787/library.html
import http from 'node:http';
import fs from 'node:fs';
import path from 'node:path';
import { ALL_TRACKS } from './web/js/aether-api.js';

const root = path.resolve(new URL('./web', import.meta.url).pathname);
const exportsDir = path.resolve(new URL('./exports', import.meta.url).pathname);
const port = +(process.env.PORT || 8787);
const host = process.env.HOST || '0.0.0.0';

const TYPES = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.mjs': 'text/javascript; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.json': 'application/json',
  '.wasm': 'application/wasm',
  '.wav': 'audio/wav',
  '.mp3': 'audio/mpeg',
  '.ogg': 'audio/ogg',
  '.svg': 'image/svg+xml',
  '.png': 'image/png',
};

function readWavDurationSec(filePath) {
  try {
    const fd = fs.openSync(filePath, 'r');
    const hdr = Buffer.alloc(44);
    fs.readSync(fd, hdr, 0, 44, 0);
    fs.closeSync(fd);
    const byteRate = hdr.readUInt32LE(28);
    const dataSize = hdr.readUInt32LE(40);
    return byteRate > 0 ? dataSize / byteRate : 0;
  } catch {
    return 0;
  }
}

function buildLibraryPayload() {
  const byFile = new Map();
  for (const t of Object.values(ALL_TRACKS)) {
    if (t.exportFile) byFile.set(t.exportFile, t);
  }
  let files = [];
  try {
    files = fs.readdirSync(exportsDir).filter(f => /\.(wav|mp3|ogg)$/i.test(f));
  } catch {}

  const items = files.map(file => {
    const full = path.join(exportsDir, file);
    const st = fs.statSync(full);
    const meta = byFile.get(file);
    const dur = file.endsWith('.wav') ? readWavDurationSec(full) : 0;
    const isFullSong = file.startsWith('song-');
    const isRealm = file.startsWith('realm-');
    const isOrch = file.startsWith('orchestra-');
    const biome = meta?.biome || (
      file.includes('nether') ? 'nether' :
      file.includes('end-') ? 'end' :
      file.includes('cave') ? 'cave' :
      (isFullSong || isRealm || isOrch) ? 'overworld' : 'sfx'
    );
    const group = isFullSong ? 'full' : isRealm ? 'realm' : isOrch ? 'orchestra' : 'sfx';
    const fallbackTitle = file.replace(/\.(wav|mp3|ogg)$/i, '').replace(/[-_]+/g, ' ')
      .replace(/\b\w/g, c => c.toUpperCase());
    return {
      file,
      url: `/exports/${encodeURIComponent(file)}`,
      title: meta?.name || fallbackTitle,
      genre: meta?.genre || (group === 'sfx' ? 'Cathedral SFX Showcase' : 'Orchestral'),
      biome,
      group,
      bpm: meta?.bpm || null,
      key: meta?.key || null,
      durationSec: Math.round(dur * 10) / 10,
      sizeBytes: st.size,
      mtimeMs: st.mtimeMs,
    };
  });

  const groupRank = { full: 0, realm: 1, orchestra: 2, sfx: 3 };
  items.sort((a, b) => (groupRank[a.group] - groupRank[b.group]) || a.file.localeCompare(b.file));
  return items;
}

function serveFileWithRange(req, res, filePath) {
  fs.stat(filePath, (err, st) => {
    if (err || !st.isFile()) { res.writeHead(404, { 'Content-Type': 'text/plain' }); res.end('Not found'); return; }
    const ext = path.extname(filePath).toLowerCase();
    const ct = TYPES[ext] || 'application/octet-stream';
    const range = req.headers.range;
    if (range) {
      const m = /bytes=(\d*)-(\d*)/.exec(range);
      const start = m && m[1] ? parseInt(m[1], 10) : 0;
      const end = m && m[2] ? Math.min(st.size - 1, parseInt(m[2], 10)) : st.size - 1;
      res.writeHead(206, {
        'Content-Type': ct,
        'Content-Range': `bytes ${start}-${end}/${st.size}`,
        'Accept-Ranges': 'bytes',
        'Content-Length': (end - start) + 1,
        'Cache-Control': 'no-store',
      });
      fs.createReadStream(filePath, { start, end }).pipe(res);
    } else {
      res.writeHead(200, {
        'Content-Type': ct,
        'Accept-Ranges': 'bytes',
        'Content-Length': st.size,
        'Cache-Control': 'no-store',
      });
      fs.createReadStream(filePath).pipe(res);
    }
  });
}

const server = http.createServer((req, res) => {
  const url = new URL(req.url, 'http://x');
  const pathname = decodeURIComponent(url.pathname);

  if (pathname === '/api/library') {
    const body = JSON.stringify({ tracks: buildLibraryPayload() });
    res.writeHead(200, { 'Content-Type': 'application/json', 'Cache-Control': 'no-store' });
    res.end(body);
    return;
  }

  if (pathname.startsWith('/exports/')) {
    const rel = pathname.slice('/exports/'.length);
    const p = path.normalize(path.join(exportsDir, rel));
    if (!p.startsWith(exportsDir)) { res.writeHead(403); res.end(); return; }
    serveFileWithRange(req, res, p);
    return;
  }

  const p = path.normalize(path.join(root, pathname === '/' ? '/index.html' : pathname));
  if (!p.startsWith(root)) { res.writeHead(403); res.end(); return; }
  serveFileWithRange(req, res, p);
});

server.listen(port, host, () => {
  console.log(`[aetherplant] Studio: http://localhost:${port}/  |  Music Library: http://localhost:${port}/library.html`);
});
