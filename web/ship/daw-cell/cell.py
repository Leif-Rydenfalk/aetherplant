"""Aetherplant Distributed DAW — Native ce-net `.cell/` Capability Module (`ce-dot` standard).

Exposes fully typed, multi-tenant `.cell/` capabilities for the three first-class DAW concepts:
  - Melodies      (`melody:<id>`      — MIDI notes with exact 0..127 velocity, BPM, bars, scale)
  - Instruments   (`instrument:<id>`  — Real Studio Orchestra, Synths, or full Rust/WASM Phase-Plant patches + Hall + FX Rack)
  - Compositions  (`composition:<id>` — Multi-track Ableton/Orchestra scores, active project `composition:active`)

Runs natively under `ce-dot serve` (HTTP/REST `/ops/<op>`, OpenAPI 3.1, MCP, ce-wire, ui://)
AND locally via `server.py` on port 4190 with identical typed `/ops/<op>` contracts and `TenantStateStore` isolation!
"""
from __future__ import annotations

import re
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
