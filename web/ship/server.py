#!/usr/bin/env python3
"""Aetherplant Local Studio + ce-net .cell Creative Suite Profile & Telemetry Server (port 4190)."""
import json
import mimetypes
import os
import re
import time
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import parse_qs, urlparse

ROOT = Path(__file__).resolve().parent
TELEMETRY_FILE = ROOT / "telemetry.jsonl"
CELL_DIR = ROOT / "ce-net-profile"
CELL_DIR.mkdir(parents=True, exist_ok=True)

mimetypes.add_type("application/wasm", ".wasm")
mimetypes.add_type("application/javascript", ".js")
mimetypes.add_type("application/json", ".cell")

SAFE_ID_RE = re.compile(r"[^a-zA-Z0-9._-]+")


def sanitize_cell_id(raw: str) -> str:
    s = SAFE_ID_RE.sub("-", (raw or "untitled").strip()).strip("-.")[:64]
    return s or f"cell-{int(time.time())}"


def seed_default_cells():
    """Pre-seed Leif's ce-net profile with versioned .cell instruments & scores for instant loading."""
    seeds = [
        {
            "id": "yamaha-c5-concert-grand",
            "schema": "ce-net.music.cell/v1",
            "kind": "instrument",
            "name": "Yamaha C5 Concert Grand (Berlin Hall)",
            "author": "leif@ce-net",
            "engine_version": "aetherplant-v82",
            "source_app": "studio",
            "tags": ["piano", "real-studio", "orchestra"],
            "instrument": {
                "type": "sample", "bank": "studio", "key": "piano", "sustain": False,
                "release": 1.4, "pan": -0.18, "vol": 0.92, "divisi": 0.0, "vibrato": 0.0, "glide_ms": 0,
            },
            "hall": {"ir": "samples/ir/berlin_tunnel_ir.wav", "wet": 0.48, "pre_ms": 22, "tone": 11800, "width": 1.25},
            "fx_rack": [
                {"kind": "eq3", "enabled": True, "p1": 1.5, "p2": 0.5, "p3": 2.0, "mix": 1.0},
                {"kind": "dist", "enabled": True, "p1": 0.14, "p2": 9500, "p3": 0, "mix": 0.35},
            ],
        },
        {
            "id": "stradivarius-gliding-violin",
            "schema": "ce-net.music.cell/v1",
            "kind": "instrument",
            "name": "Stradivarius Solo Violin (Legato Glide)",
            "author": "leif@ce-net",
            "engine_version": "aetherplant-v82",
            "source_app": "orchestra",
            "tags": ["violin", "strings", "legato", "real-studio"],
            "instrument": {
                "type": "sample", "bank": "studio", "key": "violin", "sustain": True,
                "release": 0.95, "pan": -0.45, "vol": 0.88, "divisi": 0.35, "vibrato": 0.42, "glide_ms": 145,
            },
            "hall": {"ir": "samples/ir/berlin_tunnel_ir.wav", "wet": 0.56, "pre_ms": 26, "tone": 10800, "width": 1.35},
            "fx_rack": [
                {"kind": "eq3", "enabled": True, "p1": 0.5, "p2": 1.8, "p3": 2.4, "mix": 1.0},
                {"kind": "chorus", "enabled": True, "p1": 0.7, "p2": 0.35, "p3": 0, "mix": 0.28},
            ],
        },
        {
            "id": "hollywood-24-strings",
            "schema": "ce-net.music.cell/v1",
            "kind": "instrument",
            "name": "Hollywood 24-Piece String Section",
            "author": "leif@ce-net",
            "engine_version": "aetherplant-v82",
            "source_app": "orchestra",
            "tags": ["strings", "orchestra", "cinematic"],
            "instrument": {
                "type": "sample", "bank": "orchestra", "key": "string_ensemble_1", "sustain": True,
                "release": 1.6, "pan": 0.0, "vol": 0.86, "divisi": 0.92, "vibrato": 0.28, "glide_ms": 110,
            },
            "hall": {"ir": "samples/ir/matrix-reverb3.mp3", "wet": 0.62, "pre_ms": 30, "tone": 9800, "width": 1.55},
            "fx_rack": [
                {"kind": "chorus", "enabled": True, "p1": 0.55, "p2": 0.55, "p3": 0, "mix": 0.42},
                {"kind": "eq3", "enabled": True, "p1": 2.0, "p2": 0.5, "p3": 2.5, "mix": 1.0},
            ],
        },
        {
            "id": "spaceship-lounge-rhodes",
            "schema": "ce-net.music.cell/v1",
            "kind": "instrument",
            "name": "Spaceship Lounge Suitcase Rhodes (1940s Jazz)",
            "author": "leif@ce-net",
            "engine_version": "aetherplant-v82",
            "source_app": "studio",
            "tags": ["jazz", "rhodes", "synth", "spaceship"],
            "instrument": {
                "type": "synth", "synthKind": "rhodes", "sustain": False,
                "release": 1.5, "pan": -0.12, "vol": 0.90, "divisi": 0.0, "vibrato": 0.15, "glide_ms": 0,
                "cutoff": 8800, "detune": 4, "drive": 0.22,
            },
            "hall": {"ir": "samples/ir/spatialized2.mp3", "wet": 0.48, "pre_ms": 18, "tone": 9400, "width": 1.35},
            "fx_rack": [
                {"kind": "dist", "enabled": True, "p1": 0.28, "p2": 6200, "p3": 0, "mix": 0.48},
                {"kind": "delay", "enabled": True, "p1": 340, "p2": 0.36, "p3": 0, "mix": 0.28},
            ],
        },
        {
            "id": "cs80-bladerunner-brass",
            "schema": "ce-net.music.cell/v1",
            "kind": "instrument",
            "name": "Blade Runner CS-80 Brass & Strings Synth",
            "author": "leif@ce-net",
            "engine_version": "aetherplant-v82",
            "source_app": "studio",
            "tags": ["synth", "cs80", "analog", "glide"],
            "instrument": {
                "type": "synth", "synthKind": "cs80", "sustain": True,
                "release": 1.8, "pan": 0.15, "vol": 0.84, "divisi": 0.65, "vibrato": 0.36, "glide_ms": 190,
                "cutoff": 4200, "detune": 14, "drive": 0.26,
            },
            "hall": {"ir": "samples/ir/cosmic-ping-long.mp3", "wet": 0.64, "pre_ms": 34, "tone": 8200, "width": 1.55},
            "fx_rack": [
                {"kind": "chorus", "enabled": True, "p1": 0.45, "p2": 0.62, "p3": 0, "mix": 0.55},
                {"kind": "delay", "enabled": True, "p1": 420, "p2": 0.46, "p3": 0, "mix": 0.38},
            ],
        },
        {
            "id": "moog-orchestral-sub",
            "schema": "ce-net.music.cell/v1",
            "kind": "instrument",
            "name": "Moog Cinema Sub Bass & Contrabass Synth",
            "author": "leif@ce-net",
            "engine_version": "aetherplant-v82",
            "source_app": "studio",
            "tags": ["bass", "sub", "moog", "synth"],
            "instrument": {
                "type": "synth", "synthKind": "moog_sub", "sustain": True,
                "release": 0.55, "pan": 0.0, "vol": 0.90, "divisi": 0.0, "vibrato": 0.0, "glide_ms": 95,
                "cutoff": 620, "detune": 8, "drive": 0.38,
            },
            "hall": {"ir": "samples/ir/spatialized2.mp3", "wet": 0.18, "pre_ms": 12, "tone": 3200, "width": 0.8},
            "fx_rack": [
                {"kind": "dist", "enabled": True, "p1": 0.42, "p2": 1800, "p3": 0, "mix": 0.52},
            ],
        },
        {
            "id": "nordic-requiem-score",
            "schema": "ce-net.music.cell/v1",
            "kind": "score",
            "name": "Nordic Requiem — Full Orchestra + CS-80 Score",
            "author": "leif@ce-net",
            "engine_version": "aetherplant-v82",
            "source_app": "composer",
            "tags": ["score", "orchestra", "piano", "violin", "cs80"],
            "bpm": 76,
            "bars": 8,
            "rootKey": 2,
            "scale": "minor",
            "chords": ["Dm9", "Dm9", "Bbmaj7", "Bbmaj7", "Fmaj7", "Csus4", "Gm9", "A7sus4"],
        },
    ]
    now = time.strftime("%Y-%m-%dT%H:%M:%S%z")
    for item in seeds:
        fp = CELL_DIR / f"{item['id']}.cell.json"
        if not fp.exists():
            item.setdefault("updated_at", now)
            fp.write_text(json.dumps(item, indent=2), encoding="utf-8")


seed_default_cells()


class AetherHandler(SimpleHTTPRequestHandler):
    def __init__(self, *args, **kwargs):
        super().__init__(*args, directory=str(ROOT), **kwargs)

    def end_headers(self):
        self.send_header("Cache-Control", "no-store, must-revalidate")
        self.send_header("Access-Control-Allow-Origin", "*")
        super().end_headers()

    def _send_json(self, obj, code=200):
        body = json.dumps(obj, separators=(",", ":")).encode("utf-8")
        self.send_response(code)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, fmt, *args):
        if args and str(args[0]).startswith("POST /api/telemetry"):
            return
        super().log_message(fmt, *args)

    def do_OPTIONS(self):
        self.send_response(204)
        self.send_header("Access-Control-Allow-Methods", "GET, POST, DELETE, OPTIONS")
        self.send_header("Access-Control-Allow-Headers", "Content-Type")
        self.end_headers()

    def do_GET(self):
        parsed = urlparse(self.path)
        if parsed.path == "/api/cell/list":
            qs = parse_qs(parsed.query)
            want_kind = qs.get("kind", [""])[0]
            items = []
            for fp in sorted(CELL_DIR.glob("*.cell.json"), key=lambda p: p.stat().st_mtime, reverse=True):
                try:
                    data = json.loads(fp.read_text(encoding="utf-8"))
                    if want_kind and data.get("kind") != want_kind:
                        continue
                    items.append({
                        "id": data.get("id", fp.stem.replace(".cell", "")),
                        "kind": data.get("kind", "instrument"),
                        "name": data.get("name", fp.stem),
                        "author": data.get("author", "leif@ce-net"),
                        "engine_version": data.get("engine_version", "aetherplant-v82"),
                        "source_app": data.get("source_app", "studio"),
                        "tags": data.get("tags", []),
                        "updated_at": data.get("updated_at", ""),
                    })
                except Exception:
                    pass
            self._send_json({"profile": "leif@ce-net", "dir": str(CELL_DIR), "count": len(items), "cells": items})
            return

        if parsed.path == "/api/cell/load":
            qs = parse_qs(parsed.query)
            cid = sanitize_cell_id(qs.get("id", [""])[0])
            fp = CELL_DIR / f"{cid}.cell.json"
            if not fp.exists():
                self._send_json({"ok": False, "error": f"cell not found: {cid}"}, 404)
                return
            try:
                data = json.loads(fp.read_text(encoding="utf-8"))
                self._send_json({"ok": True, "cell": data})
            except Exception as exc:
                self._send_json({"ok": False, "error": str(exc)}, 500)
            return

        if parsed.path == "/api/telemetry":
            qs = parse_qs(parsed.query)
            limit = min(500, max(1, int(qs.get("limit", ["80"])[0])))
            events = []
            if TELEMETRY_FILE.exists():
                lines = TELEMETRY_FILE.read_text(errors="replace").splitlines()
                for ln in lines[-limit:]:
                    try:
                        events.append(json.loads(ln))
                    except Exception:
                        pass
            self._send_json({"count": len(events), "events": events})
            return
        super().do_GET()

    def do_DELETE(self):
        parsed = urlparse(self.path)
        if parsed.path == "/api/cell/delete":
            qs = parse_qs(parsed.query)
            cid = sanitize_cell_id(qs.get("id", [""])[0])
            fp = CELL_DIR / f"{cid}.cell.json"
            if fp.exists():
                fp.unlink()
                self._send_json({"ok": True, "deleted": cid})
            else:
                self._send_json({"ok": False, "error": "not found"}, 404)
            return
        self.send_error(404, "Not found")

    def do_POST(self):
        parsed = urlparse(self.path)
        if parsed.path == "/api/cell/save":
            length = int(self.headers.get("Content-Length", "0"))
            raw = self.rfile.read(min(length, 4 * 1024 * 1024))
            try:
                data = json.loads(raw.decode("utf-8"))
            except Exception as exc:
                self._send_json({"ok": False, "error": f"Invalid JSON: {exc}"}, 400)
                return
            cid = sanitize_cell_id(data.get("id") or data.get("name") or f"patch-{int(time.time())}")
            data["id"] = cid
            data.setdefault("schema", "ce-net.music.cell/v1")
            data.setdefault("kind", "instrument")
            data.setdefault("author", "leif@ce-net")
            data.setdefault("engine_version", "aetherplant-v82")
            data["updated_at"] = time.strftime("%Y-%m-%dT%H:%M:%S%z")
            fp = CELL_DIR / f"{cid}.cell.json"
            fp.write_text(json.dumps(data, indent=2), encoding="utf-8")
            self._send_json({"ok": True, "id": cid, "path": str(fp), "cell": data})
            return

        if parsed.path == "/api/telemetry":
            length = int(self.headers.get("Content-Length", "0"))
            raw = self.rfile.read(min(length, 262144))
            try:
                payload = json.loads(raw.decode("utf-8"))
            except Exception as exc:
                payload = {"kind": "parse_error", "raw": raw[:512].decode("utf-8", errors="replace"), "err": str(exc)}
            items = payload if isinstance(payload, list) else [payload]
            now = time.strftime("%Y-%m-%dT%H:%M:%S%z")
            with TELEMETRY_FILE.open("a", encoding="utf-8") as fh:
                for it in items:
                    if not isinstance(it, dict):
                        it = {"value": it}
                    it.setdefault("ts", now)
                    fh.write(json.dumps(it, separators=(",", ":")) + "\n")
            self._send_json({"ok": True})
            return

        if parsed.path == "/api/telemetry/clear":
            TELEMETRY_FILE.write_text("", encoding="utf-8")
            self._send_json({"ok": True})
            return

        self.send_error(404, "Not found")


if __name__ == "__main__":
    port = int(os.environ.get("PORT", "4190"))
    srv = ThreadingHTTPServer(("127.0.0.1", port), AetherHandler)
    print(f"Aetherplant ce-net .cell studio server listening on http://127.0.0.1:{port} (cells: {CELL_DIR})", flush=True)
    srv.serve_forever()
