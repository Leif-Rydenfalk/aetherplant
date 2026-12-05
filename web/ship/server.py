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
        # 6 Pre-Seeded Expressive .cell Melodies with True 0-127 MIDI Velocity Dynamics!
        {
            "id": "melody-nordic-violin",
            "schema": "ce-net.music.cell/v1",
            "kind": "melody",
            "name": "Nordic Requiem Solo Violin Theme",
            "author": "leif@ce-net",
            "engine_version": "aetherplant-v82",
            "source_app": "melody",
            "bpm": 76, "bars": 4, "rootKey": 2, "scale": "minor",
            "tags": ["violin", "melody", "emotional"],
            "notes": [
                {"b":0.0,"d":2.4,"n":69,"vel":88},{"b":2.5,"d":1.4,"n":70,"vel":96},
                {"b":4.0,"d":2.4,"n":74,"vel":114},{"b":6.5,"d":1.4,"n":72,"vel":102},
                {"b":8.0,"d":3.2,"n":70,"vel":92},{"b":11.5,"d":0.5,"n":69,"vel":76},
                {"b":12.0,"d":1.8,"n":67,"vel":84},{"b":14.0,"d":1.9,"n":65,"vel":74},
            ],
        },
        {
            "id": "melody-interstellar-piano",
            "schema": "ce-net.music.cell/v1",
            "kind": "melody",
            "name": "Interstellar Yamaha C5 Grand Arp",
            "author": "leif@ce-net",
            "engine_version": "aetherplant-v82",
            "source_app": "melody",
            "bpm": 88, "bars": 4, "rootKey": 1, "scale": "minor",
            "tags": ["piano", "arpeggio", "cinema"],
            "notes": [
                {"b":0.0,"d":3.8,"n":45,"vel":94},{"b":0.0,"d":0.6,"n":69,"vel":86},{"b":0.5,"d":0.6,"n":76,"vel":64},{"b":1.0,"d":0.6,"n":69,"vel":82},{"b":1.5,"d":0.6,"n":76,"vel":62},{"b":2.0,"d":0.6,"n":69,"vel":90},{"b":2.5,"d":0.6,"n":76,"vel":68},{"b":3.0,"d":0.6,"n":69,"vel":84},{"b":3.5,"d":0.5,"n":76,"vel":60},
                {"b":4.0,"d":3.8,"n":47,"vel":98},{"b":4.0,"d":0.6,"n":71,"vel":92},{"b":4.5,"d":0.6,"n":76,"vel":68},{"b":5.0,"d":0.6,"n":71,"vel":88},{"b":5.5,"d":0.6,"n":76,"vel":64},{"b":6.0,"d":0.6,"n":71,"vel":96},{"b":6.5,"d":0.6,"n":76,"vel":70},{"b":7.0,"d":0.6,"n":71,"vel":86},{"b":7.5,"d":0.5,"n":76,"vel":62},
                {"b":8.0,"d":3.8,"n":49,"vel":108},{"b":8.0,"d":0.6,"n":73,"vel":104},{"b":8.5,"d":0.6,"n":76,"vel":74},{"b":9.0,"d":0.6,"n":73,"vel":96},{"b":9.5,"d":0.6,"n":76,"vel":70},{"b":10.0,"d":0.6,"n":73,"vel":102},{"b":10.5,"d":0.6,"n":76,"vel":72},{"b":11.0,"d":0.6,"n":73,"vel":92},{"b":11.5,"d":0.5,"n":76,"vel":66},
                {"b":12.0,"d":3.8,"n":47,"vel":90},{"b":12.0,"d":0.6,"n":71,"vel":88},{"b":12.5,"d":0.6,"n":76,"vel":62},{"b":13.0,"d":0.6,"n":71,"vel":80},{"b":13.5,"d":0.6,"n":76,"vel":58},{"b":14.0,"d":0.6,"n":71,"vel":76},{"b":14.5,"d":0.6,"n":76,"vel":54},{"b":15.0,"d":0.9,"n":71,"vel":70},
            ],
        },
        {
            "id": "melody-spaceship-jazz",
            "schema": "ce-net.music.cell/v1",
            "kind": "melody",
            "name": "Spaceship Lounge Jazz (Dm9-G13-Cmaj9)",
            "author": "leif@ce-net",
            "engine_version": "aetherplant-v82",
            "source_app": "melody",
            "bpm": 86, "bars": 4, "rootKey": 2, "scale": "dorian",
            "tags": ["jazz", "rhodes", "chords"],
            "notes": [
                {"b":0.0,"d":1.8,"n":53,"vel":78},{"b":0.05,"d":1.8,"n":57,"vel":74},{"b":0.1,"d":1.8,"n":60,"vel":82},{"b":0.15,"d":1.8,"n":64,"vel":86},{"b":2.5,"d":1.2,"n":67,"vel":92},
                {"b":4.0,"d":1.8,"n":53,"vel":80},{"b":4.05,"d":1.8,"n":57,"vel":76},{"b":4.1,"d":1.8,"n":59,"vel":84},{"b":4.15,"d":1.8,"n":64,"vel":90},{"b":6.5,"d":1.2,"n":69,"vel":96},
                {"b":8.0,"d":1.8,"n":52,"vel":82},{"b":8.05,"d":1.8,"n":55,"vel":74},{"b":8.1,"d":1.8,"n":59,"vel":86},{"b":8.15,"d":1.8,"n":62,"vel":88},{"b":10.5,"d":1.2,"n":67,"vel":84},
                {"b":12.0,"d":2.8,"n":55,"vel":76},{"b":12.05,"d":2.8,"n":58,"vel":72},{"b":12.1,"d":2.8,"n":61,"vel":82},{"b":12.15,"d":2.8,"n":64,"vel":88},
            ],
        },
        {
            "id": "melody-dark-cinema-bass",
            "schema": "ce-net.music.cell/v1",
            "kind": "melody",
            "name": "Dark Cinema Sub & Bass Ostinato",
            "author": "leif@ce-net",
            "engine_version": "aetherplant-v82",
            "source_app": "melody",
            "bpm": 96, "bars": 4, "rootKey": 2, "scale": "minor",
            "tags": ["bass", "synth", "sub", "ostinato"],
            "notes": [
                {"b":0.0,"d":1.4,"n":38,"vel":118},{"b":1.5,"d":0.5,"n":38,"vel":92},{"b":2.0,"d":1.0,"n":45,"vel":106},{"b":3.0,"d":0.9,"n":41,"vel":98},
                {"b":4.0,"d":1.4,"n":34,"vel":120},{"b":5.5,"d":0.5,"n":34,"vel":90},{"b":6.0,"d":1.0,"n":41,"vel":104},{"b":7.0,"d":0.9,"n":38,"vel":96},
                {"b":8.0,"d":1.4,"n":36,"vel":116},{"b":9.5,"d":0.5,"n":36,"vel":88},{"b":10.0,"d":1.0,"n":43,"vel":108},{"b":11.0,"d":0.9,"n":40,"vel":96},
                {"b":12.0,"d":1.8,"n":33,"vel":122},{"b":14.0,"d":1.0,"n":36,"vel":104},{"b":15.0,"d":0.9,"n":37,"vel":112},
            ],
        },
        {
            "id": "melody-midnight-cello",
            "schema": "ce-net.music.cell/v1",
            "kind": "melody",
            "name": "Midnight Singing Solo Cello Adagio",
            "author": "leif@ce-net",
            "engine_version": "aetherplant-v82",
            "source_app": "melody",
            "bpm": 68, "bars": 4, "rootKey": 9, "scale": "minor",
            "tags": ["cello", "legato", "strings"],
            "notes": [
                {"b":0.0,"d":2.0,"n":45,"vel":82},{"b":2.0,"d":2.0,"n":48,"vel":96},
                {"b":4.0,"d":2.5,"n":52,"vel":114},{"b":6.5,"d":1.5,"n":50,"vel":94},
                {"b":8.0,"d":2.0,"n":48,"vel":88},{"b":10.0,"d":2.0,"n":45,"vel":76},
                {"b":12.0,"d":2.0,"n":43,"vel":72},{"b":14.0,"d":2.0,"n":45,"vel":86},
            ],
        },
        {
            "id": "melody-gliding-lead-hook",
            "schema": "ce-net.music.cell/v1",
            "kind": "melody",
            "name": "Blade Runner Gliding Synth Lead Hook",
            "author": "leif@ce-net",
            "engine_version": "aetherplant-v82",
            "source_app": "melody",
            "bpm": 84, "bars": 4, "rootKey": 2, "scale": "minor",
            "tags": ["synth", "lead", "glide", "cs80"],
            "notes": [
                {"b":0.0,"d":1.8,"n":62,"vel":96},{"b":1.8,"d":0.7,"n":65,"vel":104},{"b":2.5,"d":1.5,"n":69,"vel":118},
                {"b":4.0,"d":2.2,"n":67,"vel":102},{"b":6.2,"d":1.8,"n":65,"vel":88},
                {"b":8.0,"d":1.5,"n":64,"vel":98},{"b":9.5,"d":1.5,"n":67,"vel":110},{"b":11.0,"d":1.0,"n":65,"vel":92},
                {"b":12.0,"d":3.8,"n":62,"vel":84},
            ],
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
        if parsed.path == "/api/daw/project":
            pf = CELL_DIR / "active-project.cell.json"
            if pf.exists():
                try:
                    self._send_json({"ok": True, "project": json.loads(pf.read_text(encoding="utf-8"))})
                    return
                except Exception:
                    pass
            self._send_json({"ok": True, "project": None})
            return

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
        if parsed.path == "/api/daw/save-project":
            length = int(self.headers.get("Content-Length", "0"))
            raw = self.rfile.read(min(length, 6 * 1024 * 1024))
            try:
                proj = json.loads(raw.decode("utf-8"))
            except Exception as exc:
                self._send_json({"ok": False, "error": str(exc)}, 400)
                return
            proj["id"] = "active-project"
            proj.setdefault("schema", "ce-net.music.cell/v1")
            proj["kind"] = "project"
            proj.setdefault("author", "leif@ce-net")
            proj["updated_at"] = time.strftime("%Y-%m-%dT%H:%M:%S%z")
            pf = CELL_DIR / "active-project.cell.json"
            pf.write_text(json.dumps(proj, indent=2), encoding="utf-8")
            self._send_json({"ok": True, "trackCount": len(proj.get("tracks", [])), "project": proj})
            return

        if parsed.path == "/api/daw/add-track":
            length = int(self.headers.get("Content-Length", "0"))
            raw = self.rfile.read(min(length, 4 * 1024 * 1024))
            try:
                payload = json.loads(raw.decode("utf-8"))
            except Exception as exc:
                self._send_json({"ok": False, "error": str(exc)}, 400)
                return
            pf = CELL_DIR / "active-project.cell.json"
            if pf.exists():
                try:
                    proj = json.loads(pf.read_text(encoding="utf-8"))
                except Exception:
                    proj = None
            else:
                proj = None
            if not proj:
                proj = {
                    "id": "active-project",
                    "schema": "ce-net.music.cell/v1",
                    "kind": "project",
                    "name": "ce-net Live DAW Project",
                    "author": "leif@ce-net",
                    "engine_version": "aetherplant-v82",
                    "bpm": payload.get("bpm", 84),
                    "bars": payload.get("bars", 8),
                    "rootKey": payload.get("rootKey", 2),
                    "scale": payload.get("scale", "minor"),
                    "barDegrees": [0, 0, 5, 5, 2, 6, 3, 4],
                    "tracks": [],
                }
            tr = payload.get("track") or payload
            tr.setdefault("uid", f"tr_{int(time.time()*1000) % 1000000}")
            proj.setdefault("tracks", []).append(tr)
            if payload.get("spatial"):
                proj["spatial"] = payload["spatial"]
            if payload.get("fx_rack"):
                proj["fx_rack"] = payload["fx_rack"]
            proj["updated_at"] = time.strftime("%Y-%m-%dT%H:%M:%S%z")
            pf.write_text(json.dumps(proj, indent=2), encoding="utf-8")
            self._send_json({"ok": True, "trackCount": len(proj["tracks"]), "track": tr, "project": proj})
            return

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
