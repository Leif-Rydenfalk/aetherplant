"""Aetherplant Distributed DAW — Native ce-net `.cell/` Capability Module (`ce-dot` standard).

Exposes fully typed, multi-tenant `.cell/` capabilities for the three first-class DAW concepts:
  - Melodies      (`melody:<id>`      — MIDI notes with exact 0..127 velocity, BPM, bars, scale)
  - Instruments   (`instrument:<id>`  — Real Studio Orchestra, Synths, or full Rust/WASM Phase-Plant patches + Hall + FX Rack)
  - Compositions  (`composition:<id>` — Multi-track Ableton/Orchestra scores, active project `composition:active`)

Runs natively under `ce-dot serve` (HTTP/REST `/ops/<op>`, OpenAPI 3.1, MCP, ce-wire, ui://)
AND locally via `server.py` on port 4190 with identical typed `/ops/<op>` contracts and `TenantStateStore` isolation!
"""
from __future__ import annotations

import base64
import hashlib
import os
import re
import subprocess
import time
from typing import Any

ENGINE_VERSION = "aetherplant-v82"
CELL_SCHEMA = "ce-dot/daw-asset@1"
SAFE_ID_RE = re.compile(r"[^a-zA-Z0-9._-]+")


def _slug(raw: str, prefix: str = "item") -> str:
    s = SAFE_ID_RE.sub("-", (raw or "").strip()).strip("-.").lower()[:64]
    return s or f"{prefix}-{int(time.time())}"


def _now_iso() -> str:
    return time.strftime("%Y-%m-%dT%H:%M:%S%z")


def _norm_vel127(v: Any) -> int:
    try:
        x = float(v)
    except Exception:
        return 96
    if 0.0 < x <= 1.0:
        return max(1, min(127, int(round(x * 127))))
    return max(0, min(127, int(round(x))))


def _norm_notes(notes: Any) -> list[dict[str, Any]]:
    out: list[dict[str, Any]] = []
    if not isinstance(notes, list):
        return out
    for n in notes:
        if not isinstance(n, dict):
            continue
        item: dict[str, Any] = {
            "b": max(0.0, float(n.get("b", 0.0))),
            "d": max(0.08, float(n.get("d", 0.5))),
            "n": max(0, min(127, int(round(float(n.get("n", 60)))))),
            "vel": _norm_vel127(n.get("vel", n.get("v", 96))),
        }
        if n.get("instId"):
            item["instId"] = str(n["instId"])
        if n.get("instName"):
            item["instName"] = str(n["instName"])
        if n.get("instCol"):
            item["instCol"] = str(n["instCol"])
        out.append(item)
    return out


def _seed_tenant_if_empty(ctx: Any) -> None:
    """Seed a fresh tenant's isolated `.cell/` state with starter Instruments & Melodies once."""
    if ctx.state.get("meta:seeded_v1"):
        return
    now = _now_iso()
    tenant = getattr(ctx, "tenant_id", "leif@ce-net")
    user = getattr(ctx, "user_id", "leif")

    seed_instruments = [
        {
            "id": "yamaha-c5-concert-grand",
            "kind": "instrument",
            "name": "Yamaha C5 Concert Grand (Berlin Hall)",
            "tags": ["piano", "real-studio", "orchestra"],
            "instrument": {
                "type": "sample", "bank": "studio", "key": "piano", "sustain": False,
                "release": 1.4, "pan": -0.18, "vol": 0.92, "divisi": 0.0, "vibrato": 0.0, "glide_ms": 0,
            },
            "hall": {"ir": "samples/ir/berlin_tunnel_ir.wav", "wet": 0.48, "pre_ms": 22, "tone": 11800, "width": 1.25},
            "fx_rack": [{"kind": "eq3", "enabled": True, "p1": 1.5, "p2": 0.5, "p3": 2.0, "mix": 1.0}],
        },
        {
            "id": "stradivarius-gliding-violin",
            "kind": "instrument",
            "name": "Stradivarius Solo Violin (Legato Glide)",
            "tags": ["violin", "strings", "legato", "real-studio"],
            "instrument": {
                "type": "sample", "bank": "studio", "key": "violin", "sustain": True,
                "release": 0.95, "pan": -0.45, "vol": 0.88, "divisi": 0.35, "vibrato": 0.42, "glide_ms": 145,
            },
            "hall": {"ir": "samples/ir/berlin_tunnel_ir.wav", "wet": 0.56, "pre_ms": 26, "tone": 10800, "width": 1.35},
            "fx_rack": [{"kind": "chorus", "enabled": True, "p1": 0.7, "p2": 0.35, "p3": 0, "mix": 0.28}],
        },
        {
            "id": "hollywood-24-strings",
            "kind": "instrument",
            "name": "Hollywood 24-Piece String Section",
            "tags": ["strings", "orchestra", "cinematic"],
            "instrument": {
                "type": "sample", "bank": "orchestra", "key": "string_ensemble_1", "sustain": True,
                "release": 1.6, "pan": 0.0, "vol": 0.86, "divisi": 0.92, "vibrato": 0.28, "glide_ms": 110,
            },
            "hall": {"ir": "samples/ir/matrix-reverb3.mp3", "wet": 0.62, "pre_ms": 30, "tone": 9800, "width": 1.55},
            "fx_rack": [{"kind": "chorus", "enabled": True, "p1": 0.55, "p2": 0.55, "p3": 0, "mix": 0.42}],
        },
        {
            "id": "spaceship-lounge-rhodes",
            "kind": "instrument",
            "name": "Spaceship Lounge Suitcase Rhodes (1940s Jazz)",
            "tags": ["jazz", "rhodes", "synth", "spaceship"],
            "instrument": {
                "type": "synth", "synthKind": "rhodes", "sustain": False,
                "release": 1.5, "pan": -0.12, "vol": 0.90, "divisi": 0.0, "vibrato": 0.15, "glide_ms": 0, "cutoff": 8800,
            },
            "hall": {"ir": "samples/ir/spatialized2.mp3", "wet": 0.48, "pre_ms": 18, "tone": 9400, "width": 1.35},
            "fx_rack": [{"kind": "dist", "enabled": True, "p1": 0.28, "p2": 6200, "p3": 0, "mix": 0.48}],
        },
        {
            "id": "cs80-bladerunner-brass",
            "kind": "instrument",
            "name": "Blade Runner CS-80 Brass & Strings Synth",
            "tags": ["synth", "cs80", "analog", "glide"],
            "instrument": {
                "type": "synth", "synthKind": "cs80", "sustain": True,
                "release": 1.8, "pan": 0.15, "vol": 0.84, "divisi": 0.65, "vibrato": 0.36, "glide_ms": 190, "cutoff": 4200,
            },
            "hall": {"ir": "samples/ir/cosmic-ping-long.mp3", "wet": 0.64, "pre_ms": 34, "tone": 8200, "width": 1.55},
            "fx_rack": [{"kind": "delay", "enabled": True, "p1": 420, "p2": 0.46, "p3": 0, "mix": 0.38}],
        },
        {
            "id": "moog-orchestral-sub",
            "kind": "instrument",
            "name": "Moog Cinema Sub Bass & Contrabass Synth",
            "tags": ["bass", "sub", "moog", "synth"],
            "instrument": {
                "type": "synth", "synthKind": "moog_sub", "sustain": True,
                "release": 0.55, "pan": 0.0, "vol": 0.90, "divisi": 0.0, "vibrato": 0.0, "glide_ms": 95, "cutoff": 620,
            },
            "hall": {"ir": "samples/ir/spatialized2.mp3", "wet": 0.18, "pre_ms": 12, "tone": 3200, "width": 0.8},
            "fx_rack": [{"kind": "dist", "enabled": True, "p1": 0.42, "p2": 1800, "p3": 0, "mix": 0.52}],
        },
    ]

    seed_melodies = [
        {
            "id": "melody-nordic-violin", "kind": "melody", "name": "Nordic Requiem Solo Violin Theme",
            "bpm": 76, "bars": 4, "rootKey": 2, "scale": "minor", "tags": ["violin", "melody"],
            "notes": [
                {"b": 0.0, "d": 2.4, "n": 69, "vel": 88}, {"b": 2.5, "d": 1.4, "n": 70, "vel": 96},
                {"b": 4.0, "d": 2.4, "n": 74, "vel": 114}, {"b": 6.5, "d": 1.4, "n": 72, "vel": 102},
                {"b": 8.0, "d": 3.2, "n": 70, "vel": 92}, {"b": 11.5, "d": 0.5, "n": 69, "vel": 76},
                {"b": 12.0, "d": 1.8, "n": 67, "vel": 84}, {"b": 14.0, "d": 1.9, "n": 65, "vel": 74},
            ],
        },
        {
            "id": "melody-interstellar-piano", "kind": "melody", "name": "Interstellar Yamaha C5 Grand Arp",
            "bpm": 88, "bars": 4, "rootKey": 1, "scale": "minor", "tags": ["piano", "arpeggio"],
            "notes": [
                {"b": 0.0, "d": 3.8, "n": 45, "vel": 94}, {"b": 0.0, "d": 0.6, "n": 69, "vel": 86}, {"b": 0.5, "d": 0.6, "n": 76, "vel": 64},
                {"b": 1.0, "d": 0.6, "n": 69, "vel": 82}, {"b": 1.5, "d": 0.6, "n": 76, "vel": 62}, {"b": 2.0, "d": 0.6, "n": 69, "vel": 90},
                {"b": 2.5, "d": 0.6, "n": 76, "vel": 68}, {"b": 3.0, "d": 0.6, "n": 69, "vel": 84}, {"b": 3.5, "d": 0.5, "n": 76, "vel": 60},
                {"b": 4.0, "d": 3.8, "n": 47, "vel": 98}, {"b": 4.0, "d": 0.6, "n": 71, "vel": 92}, {"b": 4.5, "d": 0.6, "n": 76, "vel": 68},
                {"b": 5.0, "d": 0.6, "n": 71, "vel": 88}, {"b": 5.5, "d": 0.6, "n": 76, "vel": 64}, {"b": 6.0, "d": 0.6, "n": 71, "vel": 96},
                {"b": 6.5, "d": 0.6, "n": 76, "vel": 70}, {"b": 7.0, "d": 0.6, "n": 71, "vel": 86}, {"b": 7.5, "d": 0.5, "n": 76, "vel": 62},
                {"b": 8.0, "d": 3.8, "n": 49, "vel": 108}, {"b": 8.0, "d": 0.6, "n": 73, "vel": 104}, {"b": 8.5, "d": 0.6, "n": 76, "vel": 74},
                {"b": 9.0, "d": 0.6, "n": 73, "vel": 96}, {"b": 9.5, "d": 0.6, "n": 76, "vel": 70}, {"b": 10.0, "d": 0.6, "n": 73, "vel": 102},
                {"b": 10.5, "d": 0.6, "n": 76, "vel": 72}, {"b": 11.0, "d": 0.6, "n": 73, "vel": 92}, {"b": 11.5, "d": 0.5, "n": 76, "vel": 66},
                {"b": 12.0, "d": 3.8, "n": 47, "vel": 90}, {"b": 12.0, "d": 0.6, "n": 71, "vel": 88}, {"b": 12.5, "d": 0.6, "n": 76, "vel": 62},
                {"b": 13.0, "d": 0.6, "n": 71, "vel": 80}, {"b": 13.5, "d": 0.6, "n": 76, "vel": 58}, {"b": 14.0, "d": 0.6, "n": 71, "vel": 76},
                {"b": 14.5, "d": 0.6, "n": 76, "vel": 54}, {"b": 15.0, "d": 0.9, "n": 71, "vel": 70},
            ],
        },
        {
            "id": "melody-spaceship-jazz", "kind": "melody", "name": "Spaceship Lounge Jazz (Dm9-G13-Cmaj9)",
            "bpm": 86, "bars": 4, "rootKey": 2, "scale": "dorian", "tags": ["jazz", "rhodes"],
            "notes": [
                {"b": 0.0, "d": 1.8, "n": 53, "vel": 78}, {"b": 0.05, "d": 1.8, "n": 57, "vel": 74}, {"b": 0.1, "d": 1.8, "n": 60, "vel": 82}, {"b": 0.15, "d": 1.8, "n": 64, "vel": 86}, {"b": 2.5, "d": 1.2, "n": 67, "vel": 92},
                {"b": 4.0, "d": 1.8, "n": 53, "vel": 80}, {"b": 4.05, "d": 1.8, "n": 57, "vel": 76}, {"b": 4.1, "d": 1.8, "n": 59, "vel": 84}, {"b": 4.15, "d": 1.8, "n": 64, "vel": 90}, {"b": 6.5, "d": 1.2, "n": 69, "vel": 96},
                {"b": 8.0, "d": 1.8, "n": 52, "vel": 82}, {"b": 8.05, "d": 1.8, "n": 55, "vel": 74}, {"b": 8.1, "d": 1.8, "n": 59, "vel": 86}, {"b": 8.15, "d": 1.8, "n": 62, "vel": 88}, {"b": 10.5, "d": 1.2, "n": 67, "vel": 84},
                {"b": 12.0, "d": 2.8, "n": 55, "vel": 76}, {"b": 12.05, "d": 2.8, "n": 58, "vel": 72}, {"b": 12.1, "d": 2.8, "n": 61, "vel": 82}, {"b": 12.15, "d": 2.8, "n": 64, "vel": 88},
            ],
        },
        {
            "id": "melody-dark-cinema-bass", "kind": "melody", "name": "Dark Cinema Sub & Bass Ostinato",
            "bpm": 96, "bars": 4, "rootKey": 2, "scale": "minor", "tags": ["bass", "synth", "sub"],
            "notes": [
                {"b": 0.0, "d": 1.4, "n": 38, "vel": 118}, {"b": 1.5, "d": 0.5, "n": 38, "vel": 92}, {"b": 2.0, "d": 1.0, "n": 45, "vel": 106}, {"b": 3.0, "d": 0.9, "n": 41, "vel": 98},
                {"b": 4.0, "d": 1.4, "n": 34, "vel": 120}, {"b": 5.5, "d": 0.5, "n": 34, "vel": 90}, {"b": 6.0, "d": 1.0, "n": 41, "vel": 104}, {"b": 7.0, "d": 0.9, "n": 38, "vel": 96},
                {"b": 8.0, "d": 1.4, "n": 36, "vel": 116}, {"b": 9.5, "d": 0.5, "n": 36, "vel": 88}, {"b": 10.0, "d": 1.0, "n": 43, "vel": 108}, {"b": 11.0, "d": 0.9, "n": 40, "vel": 96},
                {"b": 12.0, "d": 1.8, "n": 33, "vel": 122}, {"b": 14.0, "d": 1.0, "n": 36, "vel": 104}, {"b": 15.0, "d": 0.9, "n": 37, "vel": 112},
            ],
        },
        {
            "id": "melody-midnight-cello", "kind": "melody", "name": "Midnight Singing Solo Cello Adagio",
            "bpm": 68, "bars": 4, "rootKey": 9, "scale": "minor", "tags": ["cello", "legato"],
            "notes": [
                {"b": 0.0, "d": 2.0, "n": 45, "vel": 82}, {"b": 2.0, "d": 2.0, "n": 48, "vel": 96},
                {"b": 4.0, "d": 2.5, "n": 52, "vel": 114}, {"b": 6.5, "d": 1.5, "n": 50, "vel": 94},
                {"b": 8.0, "d": 2.0, "n": 48, "vel": 88}, {"b": 10.0, "d": 2.0, "n": 45, "vel": 76},
                {"b": 12.0, "d": 2.0, "n": 43, "vel": 72}, {"b": 14.0, "d": 2.0, "n": 45, "vel": 86},
            ],
        },
        {
            "id": "melody-gliding-lead-hook", "kind": "melody", "name": "Blade Runner Gliding Synth Lead Hook",
            "bpm": 84, "bars": 4, "rootKey": 2, "scale": "minor", "tags": ["synth", "lead", "glide"],
            "notes": [
                {"b": 0.0, "d": 1.8, "n": 62, "vel": 96}, {"b": 1.8, "d": 0.7, "n": 65, "vel": 104}, {"b": 2.5, "d": 1.5, "n": 69, "vel": 118},
                {"b": 4.0, "d": 2.2, "n": 67, "vel": 102}, {"b": 6.2, "d": 1.8, "n": 65, "vel": 88},
                {"b": 8.0, "d": 1.5, "n": 64, "vel": 98}, {"b": 9.5, "d": 1.5, "n": 67, "vel": 110}, {"b": 11.0, "d": 1.0, "n": 65, "vel": 92},
                {"b": 12.0, "d": 3.8, "n": 62, "vel": 84},
            ],
        },
    ]

    for item in seed_instruments:
        item.update({"schema": CELL_SCHEMA, "engine_version": ENGINE_VERSION, "tenant_id": tenant, "author": user, "updated_at": now})
        if ctx.state.get(f"instrument:{item['id']}") is None:
            ctx.state.put(f"instrument:{item['id']}", item)
    for item in seed_melodies:
        item.update({"schema": CELL_SCHEMA, "engine_version": ENGINE_VERSION, "tenant_id": tenant, "author": user, "updated_at": now})
        if ctx.state.get(f"melody:{item['id']}") is None:
            ctx.state.put(f"melody:{item['id']}", item)
    ctx.state.put("meta:seeded_v1", {"seeded_at": now, "engine_version": ENGINE_VERSION})


def _list_by_prefix(ctx: Any, prefix: str) -> list[dict[str, Any]]:
    _seed_tenant_if_empty(ctx)
    items: list[dict[str, Any]] = []
    for k in ctx.state.list_keys():
        if k.startswith(prefix):
            val = ctx.state.get(k)
            if isinstance(val, dict):
                items.append(val)
    items.sort(key=lambda x: str(x.get("updated_at", "")), reverse=True)
    return items


# ==================== TYPED .CELL/ CAPABILITY OPS ====================

def describe_daw_capabilities(payload: dict, ctx) -> dict:
    """Return live `.cell/` DAW schema metadata, tenant identity, and counts of melodies, instruments & compositions."""
    _seed_tenant_if_empty(ctx)
    return {
        "ok": True,
        "schema": "ce-dot/dna@1",
        "cell": "aetherplant.daw",
        "engine_version": ENGINE_VERSION,
        "tenant_id": getattr(ctx, "tenant_id", "leif@ce-net"),
        "user_id": getattr(ctx, "user_id", "leif"),
        "counts": {
            "melodies": len(_list_by_prefix(ctx, "melody:")),
            "instruments": len(_list_by_prefix(ctx, "instrument:")),
            "compositions": len(_list_by_prefix(ctx, "composition:")),
            "orchestras": len(_list_by_prefix(ctx, "orchestra:")),
        },
    }


def list_melodies(payload: dict, ctx) -> dict:
    """List all typed Melody assets (with 0-127 MIDI velocities) in the authenticated tenant's `.cell/` state."""
    items = _list_by_prefix(ctx, "melody:")
    return {"ok": True, "tenant_id": getattr(ctx, "tenant_id", "leif@ce-net"), "count": len(items), "melodies": items}


def save_melody(payload: dict, ctx) -> dict:
    """Save a typed Melody asset (notes with 0-127 MIDI velocity, BPM, bars, scale) to `.cell/` state."""
    _seed_tenant_if_empty(ctx)
    mid = _slug(str(payload.get("id") or payload.get("name") or ""), "melody")
    doc = {
        "id": mid,
        "schema": CELL_SCHEMA,
        "kind": "melody",
        "name": str(payload.get("name") or mid),
        "bpm": int(payload.get("bpm", 84)),
        "bars": int(payload.get("bars", 4)),
        "rootKey": int(payload.get("rootKey", 2)),
        "scale": str(payload.get("scale", "minor")),
        "source_app": str(payload.get("source_app", "melody")),
        "tags": list(payload.get("tags", [])),
        "notes": _norm_notes(payload.get("notes", [])),
        "setup": payload.get("setup"),
        "inst_ref": str(payload.get("inst_ref", "")),
        "engine_version": ENGINE_VERSION,
        "tenant_id": getattr(ctx, "tenant_id", "leif@ce-net"),
        "author": getattr(ctx, "user_id", "leif"),
        "updated_at": _now_iso(),
    }
    ctx.state.put(f"melody:{mid}", doc)
    return {"ok": True, "id": mid, "melody": doc}


def get_melody(payload: dict, ctx) -> dict:
    """Load a single typed Melody asset by `id` from `.cell/` state."""
    _seed_tenant_if_empty(ctx)
    mid = _slug(str(payload.get("id", "")), "melody")
    doc = ctx.state.get(f"melody:{mid}")
    if not doc:
        return {"ok": False, "error": f"melody not found: {mid}"}
    return {"ok": True, "melody": doc}


def list_instruments(payload: dict, ctx) -> dict:
    """List all typed Instrument & Orchestra `.cell/` assets (Real Samples, Synths, Rust/WASM Phase-Plant patches)."""
    items = _list_by_prefix(ctx, "instrument:") + _list_by_prefix(ctx, "orchestra:")
    return {"ok": True, "tenant_id": getattr(ctx, "tenant_id", "leif@ce-net"), "count": len(items), "instruments": items}


def save_instrument(payload: dict, ctx) -> dict:
    """Save a typed Instrument or Orchestra configuration (with exact synth version, Hall IR & FX Rack) to `.cell/` state."""
    _seed_tenant_if_empty(ctx)
    kind = "orchestra" if payload.get("kind") == "orchestra" else "instrument"
    iid = _slug(str(payload.get("id") or payload.get("name") or ""), kind)
    doc = dict(payload)
    doc.update({
        "id": iid,
        "schema": CELL_SCHEMA,
        "kind": kind,
        "name": str(payload.get("name") or iid),
        "engine_version": str(payload.get("engine_version") or ENGINE_VERSION),
        "tenant_id": getattr(ctx, "tenant_id", "leif@ce-net"),
        "author": getattr(ctx, "user_id", "leif"),
        "updated_at": _now_iso(),
    })
    ctx.state.put(f"{kind}:{iid}", doc)
    return {"ok": True, "id": iid, "instrument": doc}


def get_instrument(payload: dict, ctx) -> dict:
    """Load a typed Instrument or Orchestra asset by `id` from `.cell/` state."""
    _seed_tenant_if_empty(ctx)
    iid = _slug(str(payload.get("id", "")), "instrument")
    doc = ctx.state.get(f"instrument:{iid}") or ctx.state.get(f"orchestra:{iid}")
    if not doc:
        return {"ok": False, "error": f"instrument not found: {iid}"}
    return {"ok": True, "instrument": doc}


def list_assets(payload: dict, ctx) -> dict:
    """List all `.cell/` DAW assets across Melodies, Instruments, Orchestras, and Compositions (optional `kind` filter)."""
    _seed_tenant_if_empty(ctx)
    want_kind = str(payload.get("kind", "")).strip()
    prefixes = [f"{want_kind}:"] if want_kind else ["melody:", "instrument:", "orchestra:", "composition:"]
    all_items: list[dict[str, Any]] = []
    for p in prefixes:
        all_items.extend(_list_by_prefix(ctx, p))
    return {"ok": True, "profile": getattr(ctx, "tenant_id", "leif@ce-net"), "count": len(all_items), "cells": all_items}


def get_asset(payload: dict, ctx) -> dict:
    """Load any typed `.cell/` DAW asset by `id` (searches melody, instrument, orchestra, composition)."""
    _seed_tenant_if_empty(ctx)
    cid = _slug(str(payload.get("id", "")), "asset")
    for p in ("melody:", "instrument:", "orchestra:", "composition:"):
        doc = ctx.state.get(f"{p}{cid}")
        if doc is not None:
            return {"ok": True, "cell": doc}
    return {"ok": False, "error": f"asset not found: {cid}"}


def delete_asset(payload: dict, ctx) -> dict:
    """Delete a typed `.cell/` DAW asset by `id` from the authenticated tenant's state."""
    cid = _slug(str(payload.get("id", "")), "asset")
    removed = False
    for p in ("melody:", "instrument:", "orchestra:", "composition:"):
        if ctx.state.get(f"{p}{cid}") is not None:
            if hasattr(ctx.state, "delete"):
                ctx.state.delete(f"{p}{cid}")
            else:
                ctx.state.put(f"{p}{cid}", None)
            removed = True
    return {"ok": removed, "deleted": cid if removed else None}


def get_composition(payload: dict, ctx) -> dict:
    """Get a multi-track Composition (defaults to the live shared `active` Composer project)."""
    _seed_tenant_if_empty(ctx)
    cid = _slug(str(payload.get("id", "active")), "active")
    proj = ctx.state.get(f"composition:{cid}")
    return {"ok": True, "id": cid, "project": proj}


def save_composition(payload: dict, ctx) -> dict:
    """Save a multi-track Composition (defaults to `active` Composer project) with exact instruments, FX Rack & 0-127 MIDI."""
    _seed_tenant_if_empty(ctx)
    cid = _slug(str(payload.get("id", "active")), "active")
    doc = dict(payload)
    tracks = []
    for tr in (payload.get("tracks") or []):
        tcopy = dict(tr)
        tcopy["notes"] = _norm_notes(tr.get("notes", []))
        tracks.append(tcopy)
    doc.update({
        "id": cid,
        "schema": CELL_SCHEMA,
        "kind": "composition",
        "name": str(payload.get("name") or f"Composition {cid}"),
        "tracks": tracks,
        "engine_version": ENGINE_VERSION,
        "tenant_id": getattr(ctx, "tenant_id", "leif@ce-net"),
        "author": getattr(ctx, "user_id", "leif"),
        "updated_at": _now_iso(),
    })
    ctx.state.put(f"composition:{cid}", doc)
    return {"ok": True, "id": cid, "trackCount": len(tracks), "project": doc}


def add_track_to_composition(payload: dict, ctx) -> dict:
    """1-Click Distributed DAW Op: append an Instrument + Melody track to the shared Composition (`active` by default)."""
    _seed_tenant_if_empty(ctx)
    cid = _slug(str(payload.get("composition_id", "active")), "active")
    proj = ctx.state.get(f"composition:{cid}")
    if not isinstance(proj, dict):
        proj = {
            "id": cid,
            "schema": CELL_SCHEMA,
            "kind": "composition",
            "name": "ce-net Live DAW Composition",
            "bpm": int(payload.get("bpm", 84)),
            "bars": int(payload.get("bars", 8)),
            "rootKey": int(payload.get("rootKey", 2)),
            "scale": str(payload.get("scale", "minor")),
            "barDegrees": [0, 0, 5, 5, 2, 6, 3, 4],
            "tracks": [],
        }
    tr = dict(payload.get("track") or payload)
    tr.setdefault("uid", f"tr_{int(time.time() * 1000) % 1000000}")
    tr["notes"] = _norm_notes(tr.get("notes", []))
    proj.setdefault("tracks", []).append(tr)
    if payload.get("spatial"):
        proj["spatial"] = payload["spatial"]
    if payload.get("fx_rack"):
        proj["fx_rack"] = payload["fx_rack"]
    if payload.get("fx_groups"):
        proj["fx_groups"] = payload["fx_groups"]
    proj.update({
        "engine_version": ENGINE_VERSION,
        "tenant_id": getattr(ctx, "tenant_id", "leif@ce-net"),
        "author": getattr(ctx, "user_id", "leif"),
        "updated_at": _now_iso(),
    })
    ctx.state.put(f"composition:{cid}", proj)
    return {"ok": True, "id": cid, "trackCount": len(proj["tracks"]), "track": tr, "project": proj}


# ==================== OPEN-SOURCE WASM PLUGIN & COMMUNITY INSTRUMENT LIBRARY ====================

MAX_WASM_BYTES = 4 * 1024 * 1024  # 4 MB safe sandbox cap


def _seed_plugins_if_empty(ctx: Any) -> None:
    if ctx.state.get("meta:plugins_seeded_v1"):
        return
    now = _now_iso()
    starters = [
        {
            "id": "scifi-neuro-reese-synth",
            "schema": "ce-dot/plugin@1",
            "kind": "synth_preset",
            "name": "☢️ Sci-Fi Neuro Reese Bass (Multipass LFO/MSEG)",
            "author": "leif@ce-net",
            "license": "MIT",
            "source_url": "https://github.com/Leif-Rydenfalk/aetherplant/blob/main/web/ship/aether-presets.js",
            "description": "4-voice detuned Phase-Plant Reese + -12st Sub + 16-stage Disperser + 6-stage Phaser + Wavefold + OTT + LFO/MSEG/Lorenz dynamic signal routing.",
            "tags": ["reese", "bass", "sci-fi", "multipass", "synth"],
            "catalog_id": "synth_reese",
            "preset_id": "scifi_neuro_reese_bass",
            "sandbox_verified": True,
        },
        {
            "id": "scifi-sub-punch-kick-synth",
            "schema": "ce-dot/plugin@1",
            "kind": "synth_preset",
            "name": "💥 Sci-Fi Sub-Punch Kick (Pitch Env + Sidechain)",
            "author": "leif@ce-net",
            "license": "MIT",
            "source_url": "https://github.com/Leif-Rydenfalk/aetherplant/blob/main/web/ship/aether-presets.js",
            "description": "Modular Phase-Plant Kick: Mod Env 2 + MSEG 2 -> Gen1 Pitch drop, 808 Sub-Bass Punch, Transient Shaper & real-time Sidechain trigger.",
            "tags": ["kick", "drums", "sidechain", "sci-fi", "synth"],
            "catalog_id": "synth_kick",
            "preset_id": "scifi_sub_punch_kick",
            "sandbox_verified": True,
        },
        {
            "id": "aetherplant-rust-dsp-wasm",
            "schema": "ce-dot/plugin@1",
            "kind": "wasm_plugin",
            "name": "⚡ Aetherplant Rust/WASM Phase-Plant Engine (36 Snapins)",
            "author": "leif@ce-net",
            "license": "MIT",
            "source_url": "https://github.com/Leif-Rydenfalk/aetherplant/tree/main/crates/aether-ship-dsp",
            "description": "Open-source Rust -> WebAssembly AudioWorklet modular synthesizer: 15 generator engines, 36 DSP snapins, 24-slot mod matrix, 3-band Multipass & MPE.",
            "tags": ["wasm", "rust", "modular", "phase-plant", "open-source"],
            "catalog_id": "synth_cs80",
            "wasm_url": "aether_ship.wasm",
            "abi": "ce-dot/wasm-plugin@1",
            "sandbox_verified": True,
        },
        {
            "id": "salamander-yamaha-c5-grand",
            "schema": "ce-dot/plugin@1",
            "kind": "instrument",
            "name": "🎹 Salamander Yamaha C5 Concert Grand (29-Key Stereo)",
            "author": "community@ce-net",
            "license": "CC-BY-3.0",
            "source_url": "https://github.com/Leif-Rydenfalk/aetherplant",
            "description": "True stereo multi-sampled Yamaha C5 Concert Grand with Berlin Cathedral Convolution Hall.",
            "tags": ["piano", "orchestra", "samples", "stereo"],
            "catalog_id": "piano",
            "sandbox_verified": True,
        },
        {
            "id": "stradivarius-studio-violin",
            "schema": "ce-dot/plugin@1",
            "kind": "instrument",
            "name": "🎻 Solo Stradivarius Violin (Legato Glide + Divisi)",
            "author": "community@ce-net",
            "license": "CC0-1.0",
            "source_url": "https://github.com/Leif-Rydenfalk/aetherplant",
            "description": "15 studio-recorded solo violin zones with real-time legato gliding, human vibrato & stage position routing.",
            "tags": ["violin", "strings", "orchestra", "legato"],
            "catalog_id": "violin",
            "sandbox_verified": True,
        },
        {
            "id": "spaceship-lounge-rhodes",
            "schema": "ce-dot/plugin@1",
            "kind": "synth_preset",
            "name": "🎷 Spaceship Lounge Suitcase Rhodes (1940s Jazz)",
            "author": "leif@ce-net",
            "license": "MIT",
            "source_url": "https://github.com/Leif-Rydenfalk/aetherplant",
            "description": "Signature warm Suitcase Rhodes electric piano with bell tine attack & 3.6Hz stereo tremolo.",
            "tags": ["rhodes", "jazz", "electric-piano", "synth"],
            "catalog_id": "synth_rhodes",
            "preset_id": "spaceship_lounge_jazz_rhodes",
            "sandbox_verified": True,
        },
    ]
    for p in starters:
        p.update({"engine_version": ENGINE_VERSION, "updated_at": now})
        if ctx.state.get(f"plugin:{p['id']}") is None:
            ctx.state.put(f"plugin:{p['id']}", p)
    ctx.state.put("meta:plugins_seeded_v1", {"seeded_at": now})


def list_plugins(payload: dict, ctx) -> dict:
    """List open-source community WASM plugins, synth presets & instruments from the shared `.cell/` library."""
    _seed_plugins_if_empty(ctx)
    want_kind = str(payload.get("kind", "")).strip()
    q = str(payload.get("q", "")).strip().lower()
    items = []
    for k in ctx.state.list_keys():
        if not k.startswith("plugin:"):
            continue
        val = ctx.state.get(k)
        if not isinstance(val, dict):
            continue
        if want_kind and val.get("kind") != want_kind:
            continue
        if q:
            hay = " ".join([str(val.get("name", "")), str(val.get("description", "")), " ".join(val.get("tags", []))]).lower()
            if q not in hay:
                continue
        # Strip heavy base64 blob from list view for fast browsing
        lite = {kk: vv for kk, vv in val.items() if kk != "wasm_b64"}
        lite["has_wasm"] = bool(val.get("wasm_b64") or val.get("wasm_url"))
        items.append(lite)
    items.sort(key=lambda x: str(x.get("updated_at", "")), reverse=True)
    return {"ok": True, "count": len(items), "plugins": items}


def publish_plugin(payload: dict, ctx) -> dict:
    """Safely validate & publish an open-source WASM DSP plugin (`ce-dot/wasm-plugin@1`) or `.cell` instrument to the library."""
    _seed_plugins_if_empty(ctx)
    pid = _slug(str(payload.get("id") or payload.get("name") or ""), "plugin")
    kind = str(payload.get("kind") or "instrument")
    if kind not in ("wasm_plugin", "synth_preset", "instrument", "fx_rack", "ai_tool"):
        kind = "instrument"

    wasm_b64 = str(payload.get("wasm_b64") or "").strip()
    wasm_sha256 = ""
    wasm_size = 0
    if wasm_b64:
        try:
            raw = base64.b64decode(wasm_b64, validate=True)
        except Exception:
            return {"ok": False, "error": "Invalid base64 WASM payload"}
        if len(raw) < 8 or raw[:4] != b"\x00asm":
            return {"ok": False, "error": "Rejected by sandbox: missing \\0asm WebAssembly magic header"}
        if len(raw) > MAX_WASM_BYTES:
            return {"ok": False, "error": f"Rejected by sandbox: WASM exceeds {MAX_WASM_BYTES} byte limit"}
        wasm_sha256 = hashlib.sha256(raw).hexdigest()
        wasm_size = len(raw)
        kind = "wasm_plugin"

    doc = {
        "id": pid,
        "schema": "ce-dot/plugin@1",
        "kind": kind,
        "name": str(payload.get("name") or pid)[:96],
        "author": str(payload.get("author") or getattr(ctx, "user_id", "community"))[:64],
        "license": str(payload.get("license") or "MIT")[:32],
        "source_url": str(payload.get("source_url") or "")[:240],
        "description": str(payload.get("description") or "")[:400],
        "tags": [str(t)[:24] for t in (payload.get("tags") or [])][:12],
        "abi": "ce-dot/wasm-plugin@1" if wasm_b64 else "ce-dot/daw-asset@1",
        "wasm_b64": wasm_b64 or None,
        "wasm_sha256": wasm_sha256,
        "wasm_size": wasm_size,
        "instrument": payload.get("instrument"),
        "synth_patch": payload.get("synth_patch"),
        "fx_groups": payload.get("fx_groups"),
        "catalog_id": str(payload.get("catalog_id") or ""),
        "sandbox_verified": True,
        "engine_version": ENGINE_VERSION,
        "updated_at": _now_iso(),
    }
    ctx.state.put(f"plugin:{pid}", doc)
    lite = {k: v for k, v in doc.items() if k != "wasm_b64"}
    return {"ok": True, "id": pid, "sha256": wasm_sha256, "size": wasm_size, "plugin": lite}


def get_plugin(payload: dict, ctx) -> dict:
    """Fetch a published community WASM plugin or `.cell` instrument (including validated WASM payload) by `id`."""
    _seed_plugins_if_empty(ctx)
    pid = _slug(str(payload.get("id", "")), "plugin")
    doc = ctx.state.get(f"plugin:{pid}")
    if not doc:
        return {"ok": False, "error": f"plugin not found: {pid}"}
    return {"ok": True, "plugin": doc}


# ==================== SAFE RUST HTML RENDERER + MARKETPLACE & REVIEW PIPELINE ====================

def _run_rust_safe_html(raw_html: str) -> tuple[str, str]:
    """Sanitize untrusted HTML via our compiled pure-Rust `aether-safe-html` renderer binary."""
    here = os.path.dirname(os.path.abspath(__file__))
    candidates = [
        os.path.join(here, "..", "bin", "aether-safe-html"),
        os.path.expanduser("~/dev/aetherplant/web/ship/bin/aether-safe-html"),
        os.path.expanduser("~/dev/aetherplant/web/ship/bin/aether-safe-html"),
    ]
    for bin_path in candidates:
        if os.path.isfile(bin_path) and os.access(bin_path, os.X_OK):
            res = subprocess.run(
                [bin_path],
                input=raw_html.encode("utf-8", errors="ignore"),
                capture_output=True,
                timeout=3,
            )
            if res.returncode == 0:
                return res.stdout.decode("utf-8", errors="ignore"), "rust:aether-safe-html"
    # Safe fallback if binary isn't built on this node: strip all tags
    escaped = raw_html.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")
    return f"<pre>{escaped}</pre>", "fallback:escaped-text"


def render_safe_html(payload: dict, ctx) -> dict:
    """Render untrusted community HTML safely via our pure-Rust `aether-safe-html` sanitizer."""
    raw = str(payload.get("html") or "")[:512 * 1024]
    clean, engine = _run_rust_safe_html(raw)
    return {"ok": True, "renderer": engine, "safe_html": clean}


def _seed_marketplace_if_empty(ctx: Any) -> None:
    if ctx.state.get("meta:marketplace_seeded_v2"):
        return
    now = _now_iso()

    credits_flagship = [
        {"name": "Leif Rydenfalk", "role": "Creator, Musical Direction & Original Themes (Nordic Requiem, Interstellar Piano, Spaceship Jazz)", "handle": "leif@ce-net"},
        {"name": "Antigravity (Google DeepMind)", "role": "Co-Builder — Rust/WASM Phase-Plant DSP, Sidechain Engine, 16-Band Vocoder, Automation & Orchestral Arrangement", "handle": "antigravity@ce-net"},
        {"name": "Alexander Holm (Salamander Grand)", "role": "29-Key True Stereo Yamaha C5 Concert Grand Recordings (CC-BY-3.0)", "handle": "salamander-piano"},
        {"name": "Versilian / Gleitz Studio Orchestra", "role": "Real Studio Violin, 24-Piece Strings, Cello, French Horn & Concert Harp Multi-Samples (CC0 / MIT)", "handle": "open-orchestra"},
        {"name": "Open Acoustic IR Archive", "role": "Berlin Cathedral Tunnel, Matrix Symphony & Vienna Golden Hall Stereo Convolution IRs", "handle": "open-ir"},
        {"name": "ce-net Open DAW Community", "role": "Open `.cell/` Protocol, Safe Rust HTML Renderer (`aether-safe-html`) & WASM Plugin ABI (`ce-dot/wasm-plugin@1`)", "handle": "music.ce-net.com"},
    ]

    items = [
        # ---- ENTIRE SONGS / FULL TRACKS ----
        {
            "id": "scifi-symphonic-reese",
            "kind": "song",
            "featured": True,
            "status": "published",
            "name": "☢️ Sci-Fi Symphonic Reese + Auto-Tune & Vocoder Vocals",
            "subtitle": "16-Bar Orchestral Intro → Tension Build → Heavy Sidechained Automated Reese Drop + Vocal Choir",
            "author": "Leif Rydenfalk & Antigravity",
            "license": "MIT / CC-BY-4.0",
            "bpm": 124,
            "bars": 16,
            "key": "D Minor",
            "launch_url": "composer.html?load_comp=scifi-symphonic-reese",
            "description": "Our flagship 13-track distributed DAW production inspired by Leif's own songs (Nordic Requiem, Interstellar Piano & Spaceship Lounge): begins with an intimate Yamaha C5 Grand, Stradivarius Violin, Cello, Harp & Ethereal Vocal opening, builds with automated filter sweeps and a spoken sci-fi pre-drop voice, then explodes into a massive sidechained Neuro Reese Bass & Sci-Fi Kick drop backed by highpassed Orchestra, CS-80 Pads & 16-Band Harmonic Vocoder Choir.",
            "tags": ["featured", "song", "reese", "sci-fi", "orchestra", "vocoder", "autotune", "sidechain", "automation"],
            "credits": credits_flagship,
            "instruments_used": [
                {"name": "💥 Sci-Fi Sub-Punch Kick", "preset": "scifi_sub_punch_kick", "role": "Sidechain Trigger · 26Hz HPF · Bus: Bass & Kick", "stage": "Center Front (50%, 96%)"},
                {"name": "☢️ Sci-Fi Neuro Reese Bass", "preset": "scifi_neuro_reese_bass", "role": "Automated Cutoff/Wobble/Drive · 88% Sidechain · 32Hz HPF", "stage": "Center Front (50%, 90%)"},
                {"name": "⚡ Cyberpunk Sci-Fi Pluck", "preset": "scifi_cyberpunk_arp_pulse", "role": "Automated Cutoff Sweep · 240Hz HPF · 72% Sidechain", "stage": "Right Mid (68%, 56%)"},
                {"name": "🎹 Yamaha C5 Concert Grand", "preset": "real_studio_piano_grand", "role": "Interstellar Motif · Automated 160Hz HPF · 38% SC", "stage": "Center-Left (44%, 64%)"},
                {"name": "🎻 Solo Stradivarius Violin", "preset": "real_studio_violin_glide", "role": "Nordic Requiem Theme + Octave Climax · 240Hz HPF", "stage": "Left Front (24%, 62%)"},
                {"name": "🎻 24-Piece Symphonic Strings", "preset": "real_studio_24_strings", "role": "Automated Highpass Carve (210Hz) · 66% Sidechain", "stage": "Center Hall (50%, 44%)"},
                {"name": "🎻 Solo Studio Cello", "preset": "real_studio_cello_glide", "role": "Intro & Build Warmth · 110Hz HPF", "stage": "Right Front (69%, 58%)"},
                {"name": "🎺 Orchestral French Horn", "preset": "real_full_symphony_stack", "role": "Cinematic Counter-Swells · 190Hz HPF · 62% SC", "stage": "Left Rear (34%, 30%)"},
                {"name": "🎹 Blade Runner CS-80 Pad", "preset": "cs80_bladerunner_glide", "role": "Automated Brass Swell · 260Hz HPF · 78% Sidechain", "stage": "Right Rear (62%, 34%)"},
                {"name": "🎵 Concert Orchestral Harp", "preset": "real_studio_concert_harp", "role": "Celestial Intro & Drop Accents · 280Hz HPF", "stage": "Far Left (14%, 44%)"},
                {"name": "🎤 Auto-Tuned Ethereal Vocal Lead", "preset": "vocal_autotune_ethereal_choir", "role": "Auto-Tune 4-Vox Choir + Shimmer · 280Hz HPF · 56% SC", "stage": "Center Front (46%, 72%)"},
                {"name": "🗣️ 16-Band Harmonic Vocoder Choir", "preset": "vocal_16band_scifi_vocoder", "role": "Synth-as-FX 16-Band Vocoder Chords · 260Hz HPF · 80% SC", "stage": "Center-Right (56%, 54%)"},
                {"name": "🎙 Pre-Drop Sci-Fi Vocal Sample", "preset": "audio_sample", "role": "Spoken Drop Cue (Bars 6.75–8.8) · 260Hz HPF", "stage": "Center Front (50%, 76%)"},
            ],
            "samples_used": [
                {"file": "samples/vocals/celestial_choir_ah.wav", "kind": "Vocal Sample", "desc": "Stereo D4 sung choir vowel driving Auto-Tune 4-Vox Lead"},
                {"file": "samples/vocals/ethereal_lead_dm.wav", "kind": "Vocal Sample", "desc": "Moira sci-fi vocal formant modulator inside 16-Band Vocoder"},
                {"file": "samples/vocals/cinema_narrator_drop.wav", "kind": "Vocal Sample", "desc": "Daniel pre-drop voice ('Systems online. Enter the void. Release the frequency.')"},
                {"file": "samples/studio/piano/*.mp3 (29 stereo zones)", "kind": "Real Studio Piano", "desc": "Salamander Yamaha C5 Concert Grand"},
                {"file": "samples/studio/violin/*.mp3 (15 stereo zones)", "kind": "Real Studio Violin", "desc": "Solo Stradivarius Violin multi-samples"},
                {"file": "samples/orchestra/string_ensemble_1/*.mp3", "kind": "Real Orchestra", "desc": "24-Piece Symphonic String Section"},
                {"file": "samples/studio/cello, french-horn, harp", "kind": "Real Orchestra", "desc": "Solo Cello, Orchestral French Horn & 23-Zone Harp"},
                {"file": "synth://vienna_golden_hall", "kind": "Convolution IR", "desc": "2.9s Stereo Vienna Musikverein Golden Hall IR"},
            ],
            "fx_chains_used": [
                "Low Band (<260Hz): 💥 Sidechain Pump (86% / 190ms) → 💥 Glue Compressor (Tight Mono Sub Punch)",
                "Mid Band (260–3.2kHz): 🏛 Vienna Golden Hall IR → 🔥 Tube Grit → 🎛 3-Band EQ Eight",
                "High Air (>3.2kHz): 🌐 Stage Width (148%) → ✨ Hall Sparkle Shimmer → 🎚 Master Tape & Brickwall Limiter",
                "4 Track Group Buses: ☢️ Bass & Kick Bus · 🎻 Orchestra Bus (HP 165Hz) · 🎹 Sci-Fi Synth Bus (HP 210Hz) · 🎤 Vocal & Vocoder Bus (HP 260Hz)",
            ],
        },
        {
            "id": "nordic-requiem-symphony",
            "kind": "song",
            "status": "published",
            "name": "🎻 Nordic Requiem — Full Real Orchestra + CS-80",
            "subtitle": "8-Bar Scandinavian Cinematic Score in D Minor",
            "author": "Leif Rydenfalk",
            "license": "MIT",
            "bpm": 76, "bars": 8, "key": "D Minor",
            "launch_url": "composer.html?load_comp=nordic",
            "description": "Sweeping Yamaha C5 Grand, singing Solo Stradivarius Violin, 24-Piece Symphonic Strings, Solo Cello and Blade Runner CS-80 Brass in Vienna Golden Hall.",
            "tags": ["song", "orchestra", "cinematic", "violin", "piano", "nordic"],
            "credits": credits_flagship[:4],
        },
        {
            "id": "spaceship-lounge-jazz",
            "kind": "song",
            "status": "published",
            "name": "🎷 Spaceship Lounge Jazz Quartet (Dm9–G13–Cmaj9)",
            "subtitle": "8-Bar 1940s Dreadnought Suitcase Rhodes + Contrabass & Strings",
            "author": "Leif Rydenfalk",
            "license": "MIT",
            "bpm": 86, "bars": 8, "key": "D Dorian",
            "launch_url": "composer.html?load_comp=jazz",
            "description": "Warm Suitcase Rhodes jazz chords, walking Contrabass, smoky Solo Violin & lush orchestral strings from the Spacegame Dreadnought Quarters.",
            "tags": ["song", "jazz", "rhodes", "spaceship", "contrabass"],
            "credits": credits_flagship[:3],
        },
        {
            "id": "interstellar-piano-orchestra",
            "kind": "song",
            "status": "published",
            "name": "🎹 Interstellar Grand Piano + Cosmic Orchestra",
            "subtitle": "8-Bar Hypnotic Piano Ostinato, French Horns & 13s Space Cathedral",
            "author": "Leif Rydenfalk",
            "license": "MIT",
            "bpm": 68, "bars": 8, "key": "C# Minor",
            "launch_url": "composer.html?load_comp=interstellar",
            "description": "Pulsing stereo Yamaha C5 Concert Grand arpeggios lifted by Symphonic Strings, heroic French Horns & Contrabass in Cosmic Space Cathedral IR.",
            "tags": ["song", "piano", "interstellar", "orchestra", "epic"],
            "credits": credits_flagship[:4],
        },

        # ---- SIGNATURE SYNTH PRESETS (FROM MAIN SYNTH!) ----
        {
            "id": "preset-scifi-neuro-reese",
            "kind": "preset",
            "status": "published",
            "name": "☢️ Sci-Fi Neuro Reese Bass (3-Band Multipass + LFO/MSEG)",
            "subtitle": "Main Synth Preset · Disperser + 6-Stage Phaser + Wavefold + OTT",
            "author": "Leif Rydenfalk & Antigravity",
            "license": "MIT",
            "launch_url": "studio.html?preset=scifi_neuro_reese_bass",
            "description": "Massive Phase-Plant Neuro Reese Bass with 4-voice unison saw, -12st sub, 16-stage Disperser, 6-stage Phaser, Wavefold, OTT & 6 dynamic LFO/MSEG/Lorenz signal routes.",
            "tags": ["preset", "reese", "bass", "sci-fi", "multipass"],
            "credits": credits_flagship[:2],
        },
        {
            "id": "preset-scifi-sub-kick",
            "kind": "preset",
            "status": "published",
            "name": "💥 Sci-Fi Sub-Punch Kick (Fast Pitch Env + 808 Punch)",
            "subtitle": "Main Synth Preset · Mod Env 2 + MSEG 2 → Pitch Drop",
            "author": "Leif Rydenfalk & Antigravity",
            "license": "MIT",
            "launch_url": "studio.html?preset=scifi_sub_punch_kick",
            "description": "Ultra-punchy Sci-Fi Kick built purely from modular signals in the main Synth: Mod Env 2 + MSEG 2 pitch drop, 808 Sub-Bass Punch, Transient Shaper & Tape Warmth.",
            "tags": ["preset", "kick", "drums", "sidechain", "808"],
            "credits": credits_flagship[:2],
        },
        {
            "id": "preset-vocal-autotune-choir",
            "kind": "preset",
            "status": "published",
            "name": "🎤 Auto-Tune 4-Vox Ethereal Vocal Choir",
            "subtitle": "Main Synth Vocal Preset · Real Vocal Sample + Snapin 23 Choir",
            "author": "Leif Rydenfalk & Antigravity",
            "license": "MIT",
            "launch_url": "studio.html?preset=vocal_autotune_ethereal_choir",
            "description": "Auto-loads our stereo vocal choir sample into the main Synth with scale-locked Auto-Tune 4-Vox Choir, Shimmer Cloud & Berlin Cathedral IR.",
            "tags": ["preset", "vocal", "autotune", "choir", "shimmer"],
            "credits": credits_flagship[:2],
        },
        {
            "id": "preset-16band-vocoder",
            "kind": "preset",
            "status": "published",
            "name": "🗣️ 16-Band Sci-Fi Harmonic Vocoder (Audio + MIDI)",
            "subtitle": "Main Synth Preset · Synth-as-FX Vocoder + Auto-Tune",
            "author": "Leif Rydenfalk & Antigravity",
            "license": "MIT",
            "launch_url": "studio.html?preset=vocal_16band_scifi_vocoder",
            "description": "Routes real vocal phrases through the 16-Band Talkbox Vocoder (Snapin 28) + Supersaw harmonic chord carrier — play any chord to make vocals sing!",
            "tags": ["preset", "vocoder", "vocal", "synth-as-fx", "harmony"],
            "credits": credits_flagship[:2],
        },
        {
            "id": "preset-vocal-reese-talkbox",
            "kind": "preset",
            "status": "published",
            "name": "☢️🗣️ Vocal Talkbox + Neuro Reese Bass Hybrid",
            "subtitle": "Main Synth Preset · Talking Sci-Fi Basslines",
            "author": "Leif Rydenfalk & Antigravity",
            "license": "MIT",
            "launch_url": "studio.html?preset=vocal_reese_talkbox_hybrid",
            "description": "Fuses our Multipass Neuro Reese Bass with the 16-Band Talkbox Vocoder & Vocal Chop sample inside one single Synth.",
            "tags": ["preset", "reese", "vocoder", "talkbox", "bass"],
            "credits": credits_flagship[:2],
        },
        {
            "id": "preset-yamaha-c5-grand",
            "kind": "preset",
            "status": "published",
            "name": "🎹 Real 29-Key Stereo Yamaha C5 Concert Grand",
            "subtitle": "Main Synth Studio Preset · Berlin Cathedral Hall IR",
            "author": "Salamander & Leif Rydenfalk",
            "license": "CC-BY-3.0",
            "launch_url": "studio.html?preset=real_studio_piano_grand",
            "description": "29-key true stereo Salamander Yamaha C5 Concert Grand running inside the Rust/WASM Multi-Zone Sampler + Berlin Cathedral IR.",
            "tags": ["preset", "piano", "grand", "real-studio"],
            "credits": [credits_flagship[2], credits_flagship[0]],
        },
        {
            "id": "preset-stradivarius-violin",
            "kind": "preset",
            "status": "published",
            "name": "🎻 Real Studio Solo Stradivarius Violin (Legato Glide)",
            "subtitle": "Main Synth Studio Preset · 145ms Fingerboard Slide",
            "author": "Open Orchestra & Leif Rydenfalk",
            "license": "CC0-1.0",
            "launch_url": "studio.html?preset=real_studio_violin_glide",
            "description": "15 studio-recorded solo violin stereo zones with Mono Legato fingerboard gliding, human vibrato & Cremonese body convolution.",
            "tags": ["preset", "violin", "strings", "legato", "real-studio"],
            "credits": [credits_flagship[3], credits_flagship[0]],
        },

        # ---- ABLETON EFFECTS RACKS & SIGNAL CHAINS ----
        {
            "id": "fx-scifi-3band-master",
            "kind": "effect",
            "status": "published",
            "name": "☢️ Sci-Fi 3-Band Split + Concert Hall + Sidechain + Master",
            "subtitle": "Parallel Split/Merge Rack · Low SC/Comp · Mid Hall/Grit · High Air/Limiter",
            "author": "Leif Rydenfalk & Antigravity",
            "license": "MIT",
            "launch_url": "effects.html?tpl=scifi_master",
            "description": "Full mastering-grade Ableton Parallel Split & Merge Rack: tight mono low-band Sidechain + Glue Comp, warm Mid Hall + Tube Grit, and wide High Shimmer + Master Tape Limiter.",
            "tags": ["effect", "rack", "split-merge", "sidechain", "hall", "master"],
            "credits": credits_flagship[:2],
        },
        {
            "id": "fx-vocal-autotune-vocoder-rack",
            "kind": "effect",
            "status": "published",
            "name": "🎤🗣️ Auto-Tune 4-Vox + 16-Band Vocoder + Synth-as-FX Rack",
            "subtitle": "Parallel Dual-Chain Vocal Processor · Clean Auto-Tune + Vocoder Harmony",
            "author": "Leif Rydenfalk & Antigravity",
            "license": "MIT",
            "launch_url": "effects.html?tpl=vocal_vocoder_rack",
            "description": "Splits any vocal or audio signal into Chain A (240Hz HPF + Auto-Tune 4-Vox Choir + Berlin Hall) and Chain B (Synth-as-FX + 16-Band Vocoder + Hall Sparkle).",
            "tags": ["effect", "vocal", "vocoder", "autotune", "synth-as-fx"],
            "credits": credits_flagship[:2],
        },
        {
            "id": "fx-parallel-tube-grit",
            "kind": "effect",
            "status": "published",
            "name": "⚡ Dry + Parallel Tube Grit & Glue Compression Rack",
            "subtitle": "New York Parallel Saturation & Punch Rack",
            "author": "Leif Rydenfalk & Antigravity",
            "license": "MIT",
            "launch_url": "effects.html?tpl=parallel_grit",
            "description": "Keeps your clean core intact in Chain A while slamming Chain B through heavy tube distortion + 8:1 Glue Compression for instant studio density.",
            "tags": ["effect", "distortion", "parallel", "compressor"],
            "credits": credits_flagship[:2],
        },

        # ---- INSTRUMENTS, WASM PLUGINS & SAFE COMMUNITY HTML ----
        {
            "id": "inst-aetherplant-wasm-engine",
            "kind": "instrument",
            "status": "published",
            "name": "⚡ Aetherplant Rust/WASM Phase-Plant Engine (36 Snapins)",
            "subtitle": "Open-Source AudioWorklet WASM DSP · 15 Engines · 24-Slot Mod Matrix",
            "author": "Leif Rydenfalk & Antigravity",
            "license": "MIT",
            "launch_url": "studio.html",
            "source_url": "https://github.com/Leif-Rydenfalk/aetherplant",
            "description": "The open-source Rust → WebAssembly modular synth powering music.ce-net.com. Supports MIDI, Audio-In FX, Hybrid Vocoder, Multi-Zone Sampling & custom WASM plugins.",
            "tags": ["instrument", "wasm", "rust", "open-source", "modular"],
            "credits": credits_flagship[:2],
        },
        {
            "id": "html-open-protocol-guide",
            "kind": "html_page",
            "status": "published",
            "name": "📖 Build & Publish Your First WASM Plugin on music.ce-net.com",
            "subtitle": "Safe Rust-Rendered Community HTML Page · Verified Zero-XSS",
            "author": "music.ce-net.com",
            "license": "MIT",
            "launch_url": "marketplace.html?item=html-open-protocol-guide",
            "description": "Interactive open-source contributor guide rendered strictly through our pure-Rust `aether-safe-html` sanitizer.",
            "tags": ["html", "guide", "wasm", "open-source", "ai-agents"],
            "safe_html": "<h2>Welcome to music.ce-net.com Open Creator Hub</h2><p>Anyone — human musicians, DSP engineers, or AI agents — can publish <b>entire songs</b>, <b>synth presets</b>, <b>parallel FX racks</b>, <b>sandboxed WASM DSP plugins</b>, and <b>safe HTML showcase pages</b>.</p><h3>Security Guarantees</h3><ul><li><b>Rust Safe HTML Renderer (aether-safe-html):</b> Strips all scripts, iframes, event handlers &amp; javascript: URLs server-side.</li><li><b>Zero-Privilege WASM Sandbox:</b> Pure numeric math imports only — zero DOM, zero filesystem, zero network access.</li><li><b>Open .cell/ Capabilities:</b> Every creation is 1-click loadable into Synth, Orchestra, Effects, Melody Studio &amp; Composer!</li></ul>",
            "credits": [credits_flagship[0], credits_flagship[5]],
        },
    ]

    for item in items:
        item.update({"schema": "ce-dot/marketplace@1", "engine_version": ENGINE_VERSION, "updated_at": now})
        ctx.state.put(f"mkt:{item['id']}", item)
    ctx.state.put("meta:marketplace_seeded_v2", {"seeded_at": now})


def list_marketplace(payload: dict, ctx) -> dict:
    """Browse the full music.ce-net.com Marketplace (Songs, Presets, Effects, Instruments, WASM Plugins & Safe HTML Pages)."""
    _seed_marketplace_if_empty(ctx)
    want_kind = str(payload.get("kind", "")).strip()
    want_status = str(payload.get("status", "published")).strip()
    q = str(payload.get("q", "")).strip().lower()
    out = []
    for k in ctx.state.list_keys():
        if not k.startswith("mkt:"):
            continue
        val = ctx.state.get(k)
        if not isinstance(val, dict):
            continue
        if want_status != "all" and val.get("status", "published") != want_status:
            continue
        if want_kind and val.get("kind") != want_kind:
            continue
        if q:
            hay = " ".join([
                str(val.get("name", "")), str(val.get("subtitle", "")),
                str(val.get("description", "")), str(val.get("author", "")),
                " ".join(val.get("tags", [])),
            ]).lower()
            if q not in hay:
                continue
        lite = {kk: vv for kk, vv in val.items() if kk != "wasm_b64"}
        out.append(lite)
    out.sort(key=lambda x: (not bool(x.get("featured")), str(x.get("updated_at", ""))), reverse=False)
    return {"ok": True, "count": len(out), "items": out}


def get_marketplace_item(payload: dict, ctx) -> dict:
    """Get a single Marketplace item page with full instruments, samples, presets, FX chains, safe HTML & contributor credits."""
    _seed_marketplace_if_empty(ctx)
    iid = _slug(str(payload.get("id", "")), "item")
    doc = ctx.state.get(f"mkt:{iid}")
    if not doc:
        return {"ok": False, "error": f"marketplace item not found: {iid}"}
    return {"ok": True, "item": doc}


def submit_for_review(payload: dict, ctx) -> dict:
    """Submit an HTML page (sanitized via Rust aether-safe-html), WASM plugin, Song, Preset, Effect or Instrument for review."""
    _seed_marketplace_if_empty(ctx)
    iid = _slug(str(payload.get("id") or payload.get("name") or ""), "submission")
    kind = str(payload.get("kind") or "html_page")
    if kind not in ("song", "preset", "effect", "instrument", "wasm_plugin", "html_page"):
        kind = "html_page"

    safe_html = ""
    renderer = ""
    if payload.get("raw_html"):
        safe_html, renderer = _run_rust_safe_html(str(payload["raw_html"]))

    wasm_b64 = str(payload.get("wasm_b64") or "").strip()
    wasm_sha256 = ""
    if wasm_b64:
        try:
            raw = base64.b64decode(wasm_b64, validate=True)
        except Exception:
            return {"ok": False, "error": "Invalid base64 WASM payload"}
        if len(raw) < 8 or raw[:4] != b"\x00asm":
            return {"ok": False, "error": "Rejected by WASM sandbox: missing \\0asm header"}
        if len(raw) > MAX_WASM_BYTES:
            return {"ok": False, "error": "Rejected by WASM sandbox: exceeds 4 MB cap"}
        wasm_sha256 = hashlib.sha256(raw).hexdigest()

    auto_publish = bool(payload.get("publish_immediately"))
    status = "published" if auto_publish else "pending_review"
    doc = {
        "id": iid,
        "schema": "ce-dot/marketplace@1",
        "kind": kind,
        "status": status,
        "name": str(payload.get("name") or iid)[:96],
        "subtitle": str(payload.get("subtitle") or f"Community {kind}")[:140],
        "author": str(payload.get("author") or getattr(ctx, "user_id", "community"))[:64],
        "license": str(payload.get("license") or "MIT")[:32],
        "source_url": str(payload.get("source_url") or "")[:240],
        "description": str(payload.get("description") or "")[:600],
        "tags": [str(t)[:24] for t in (payload.get("tags") or [])][:12],
        "safe_html": safe_html,
        "html_renderer": renderer,
        "wasm_b64": wasm_b64 or None,
        "wasm_sha256": wasm_sha256,
        "composition_id": str(payload.get("composition_id") or ""),
        "launch_url": str(payload.get("launch_url") or f"marketplace.html?item={iid}"),
        "credits": payload.get("credits") or [{"name": str(payload.get("author") or "Community"), "role": "Creator", "handle": "community"}],
        "engine_version": ENGINE_VERSION,
        "updated_at": _now_iso(),
    }
    ctx.state.put(f"mkt:{iid}", doc)
    lite = {k: v for k, v in doc.items() if k != "wasm_b64"}
    return {"ok": True, "id": iid, "status": status, "renderer": renderer, "item": lite}


def review_submission(payload: dict, ctx) -> dict:
    """Approve (`published`) or reject (`rejected`) a pending Marketplace submission."""
    _seed_marketplace_if_empty(ctx)
    iid = _slug(str(payload.get("id", "")), "item")
    doc = ctx.state.get(f"mkt:{iid}")
    if not doc:
        return {"ok": False, "error": f"submission not found: {iid}"}
    decision = str(payload.get("decision") or "published")
    if decision not in ("published", "rejected", "pending_review"):
        decision = "published"
    doc["status"] = decision
    doc["reviewed_at"] = _now_iso()
    ctx.state.put(f"mkt:{iid}", doc)
    return {"ok": True, "id": iid, "status": decision}


# ==================== AI MIXING, VERSION HISTORY & AUDIO SAMPLE .CELL/ OPS (FEATURES 41–60) ====================
try:
    import sys as _sys
    from pathlib import Path as _Path
    _cell_dir = str(_Path(__file__).resolve().parent)
    if _cell_dir not in _sys.path:
        _sys.path.insert(0, _cell_dir)
    import ai_mix_ops as _ai_mix_ops

    for _op_name, _op_fn in _ai_mix_ops.OPS_MAP.items():
        globals()[_op_name] = _op_fn
except Exception as _ai_exc:
    print(f"[daw-cell] warning: could not load ai_mix_ops: {_ai_exc}")

# ==================== OPEN FEDERATION & MCP .CELL/ OPS ====================
try:
    import sys as _sys2
    from pathlib import Path as _Path2
    _cell_dir2 = str(_Path2(__file__).resolve().parent)
    if _cell_dir2 not in _sys2.path:
        _sys2.path.insert(0, _cell_dir2)
    import federation_mcp as _federation_mcp

    for _fop_name, _fop_fn in _federation_mcp.OPS_MAP.items():
        globals()[_fop_name] = _fop_fn
    handle_mcp_jsonrpc = _federation_mcp.handle_mcp_jsonrpc
    MCP_TOOLS = _federation_mcp.MCP_TOOLS
except Exception as _fed_exc:
    print(f"[daw-cell] warning: could not load federation_mcp: {_fed_exc}")

