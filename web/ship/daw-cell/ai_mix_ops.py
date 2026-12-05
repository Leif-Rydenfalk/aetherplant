"""Aetherplant DAW — Stream 3 AI Mixing, Diagnostics, Mastering & `.cell/` Studio Ops (Features 41–60).

Self-contained `.cell/` capability module designed for import by `daw-cell/cell.py`
and direct invocation under `ce-dot serve` / `server.py` (`POST /ops/<op_name>`).

Implements Features 41–60:
  41. analyze_mix               — AI Mix Doctor / Frequency Clash Detector
  42. ai_mix_project            — One-Click AI Auto-Mix Engine
  43. MIX_PROFILES              — 6 Genre-Aware AI Mixing Profiles
  44. ai_mix_track              — AI Per-Track Auto-Mix Op (12 canonical roles)
  45. score_mix / analyze_mix   — AI Mix Score & Diagnostic Report (0–100)
  46. auto_wire_sidechain       — AI Sidechain Routing Assistant
  47. auto_gain_stage           — AI Gain-Staging Auto-Normalizer (-6 dBFS headroom)
  48. auto_stage_pan            — AI Panning & Stage Depth Orchestrator
  49. carve_vocal_pocket        — AI Vocal Pocket Carver
  50. ai_master_chain           — AI Mastering Preset Recommender & Applicator
  51. ai_mix_command            — AI Natural-Language Mix Command Parser
  54. classify_track_role       — AI Track Role Classifier
  55. save/list/restore/prune_version(s) — Bounded `.cell/` Version History (max 25/project)
  56. list_audio_samples        — Dynamic Audio & Vocal Sample Library Scanner
  57. upload_audio_sample       — Safe Base64 Voice/Audio Upload Op (<=12 MB)
  58. compute_stem_targets      — AI Stem Loudness Target Planner
  59. export_mix_report_json    — Agent-Friendly Mix Audit JSON Export
  60. verify_mix_safety         — Automated Mix Regression Guard
"""
from __future__ import annotations

import base64
import copy
import hashlib
import json
import math
import os
import re
import struct
import time
from pathlib import Path
from typing import Any

ENGINE_VERSION = "aetherplant-v83-ai-mix"
MIX_AUDIT_SCHEMA = "ce-dot/mix-audit@1"
MAX_VERSIONS_PER_PROJECT = 25
MAX_AUDIO_UPLOAD_BYTES = 12 * 1024 * 1024  # 12 MB strict upload cap
SAFE_ID_RE = re.compile(r"[^a-zA-Z0-9._-]+")
AUDIO_EXTS = {".wav", ".mp3", ".webm", ".ogg", ".m4a", ".flac"}

CANONICAL_ROLES = (
    "sub",
    "kick",
    "snare",
    "hats",
    "reese",
    "vocal",
    "vocoder",
    "strings",
    "piano",
    "arp",
    "pad",
    "fx",
)

ROLE_TO_BUS = {
    "sub": "bus_bass",
    "reese": "bus_bass",
    "kick": "bus_drums",
    "snare": "bus_drums",
    "hats": "bus_drums",
    "vocal": "bus_vocal",
    "vocoder": "bus_vocal",
    "strings": "bus_orch",
    "piano": "bus_orch",
    "arp": "bus_synth",
    "pad": "bus_synth",
    "fx": "bus_synth",
}

BUS_METADATA = {
    "bus_bass": {"name": "☢️ Bass & Sub Bus", "col": "#10b981"},
    "bus_drums": {"name": "💥 Drums & Kick Bus", "col": "#f43f5e"},
    "bus_vocal": {"name": "🎤 Vocal & Vocoder Bus", "col": "#ec4899"},
    "bus_orch": {"name": "🎻 Orchestra & Keys Bus", "col": "#f59e0b"},
    "bus_synth": {"name": "🎹 Sci-Fi Synth & FX Bus", "col": "#c084fc"},
}


# ==================== FEATURE 43: 6 GENRE-AWARE AI MIXING PROFILES ====================

MIX_PROFILES: dict[str, dict[str, Any]] = {
    "dark_scifi_dnb": {
        "id": "dark_scifi_dnb",
        "name": "Dark Sci-Fi DnB",
        "icon": "☢️",
        "description": "Tight mono sub & neuro reese punch, crisp vocal pocket, dark wide orchestra, -1.4 dBFS true-peak master.",
        "target_headroom_db": -6.0,
        "master_lufs_target": -8.5,
        "limiter_ceiling_db": -1.4,
        "tape_drive": 0.08,
        "stereo_width": 1.38,
        "stage_depth": 0.34,
        "hall_ir": "synth://vienna_golden_hall",
        "hall_wet": 0.34,
        "hall_tone": 9800,
        "hall_pre_ms": 24,
        "shimmer_mix": 0.24,
        "sc_release_ms": 170,
        "low_sc_depth": 0.84,
        "mid_eq": [-1.2, 0.4, 1.4],
        "bus_targets": {
            "bus_bass":  {"lufs": -11.0, "peak_db": -3.5, "vol": 0.98, "hpHz": 28,  "scDepth": 0.00, "width": 0.90},
            "bus_drums": {"lufs": -10.5, "peak_db": -3.0, "vol": 1.00, "hpHz": 26,  "scDepth": 0.00, "width": 1.05},
            "bus_vocal": {"lufs": -12.0, "peak_db": -4.0, "vol": 0.98, "hpHz": 200, "scDepth": 0.22, "width": 1.15},
            "bus_orch":  {"lufs": -15.5, "peak_db": -7.0, "vol": 0.86, "hpHz": 180, "scDepth": 0.48, "width": 1.38},
            "bus_synth": {"lufs": -14.5, "peak_db": -6.5, "vol": 0.84, "hpHz": 220, "scDepth": 0.68, "width": 1.42},
        },
        "roles": {
            "sub":     {"vol": 0.92, "hpHz": 28,  "lpHz": 140,   "sc": 0.72, "sx": 0.50, "sy": 0.92},
            "kick":    {"vol": 0.98, "hpHz": 26,  "lpHz": 16000, "sc": 0.00, "sx": 0.50, "sy": 0.96},
            "snare":   {"vol": 0.92, "hpHz": 130, "lpHz": 16000, "sc": 0.00, "sx": 0.50, "sy": 0.90},
            "hats":    {"vol": 0.64, "hpHz": 420, "lpHz": 18000, "sc": 0.14, "sx": 0.64, "sy": 0.78},
            "reese":   {"vol": 0.92, "hpHz": 32,  "lpHz": 9500,  "sc": 0.84, "sx": 0.50, "sy": 0.88},
            "vocal":   {"vol": 0.95, "hpHz": 210, "lpHz": 15000, "sc": 0.20, "sx": 0.50, "sy": 0.82},
            "vocoder": {"vol": 0.78, "hpHz": 240, "lpHz": 11500, "sc": 0.68, "sx": 0.58, "sy": 0.56},
            "strings": {"vol": 0.72, "hpHz": 210, "lpHz": 12000, "sc": 0.56, "sx": 0.28, "sy": 0.46},
            "piano":   {"vol": 0.76, "hpHz": 170, "lpHz": 13000, "sc": 0.36, "sx": 0.40, "sy": 0.62},
            "arp":     {"vol": 0.68, "hpHz": 240, "lpHz": 12500, "sc": 0.66, "sx": 0.68, "sy": 0.58},
            "pad":     {"vol": 0.62, "hpHz": 250, "lpHz": 9500,  "sc": 0.74, "sx": 0.66, "sy": 0.32},
            "fx":      {"vol": 0.60, "hpHz": 260, "lpHz": 14000, "sc": 0.42, "sx": 0.22, "sy": 0.36},
        },
    },
    "cinematic_orchestra": {
        "id": "cinematic_orchestra",
        "name": "Cinematic Orchestra",
        "icon": "🎻",
        "description": "Wide concert hall acoustics, natural orchestral dynamics, gentle sidechain, transparent -1.5 dBFS ceiling.",
        "target_headroom_db": -7.0,
        "master_lufs_target": -14.0,
        "limiter_ceiling_db": -1.5,
        "tape_drive": 0.06,
        "stereo_width": 1.44,
        "stage_depth": 0.44,
        "hall_ir": "synth://vienna_golden_hall",
        "hall_wet": 0.48,
        "hall_tone": 11600,
        "hall_pre_ms": 28,
        "shimmer_mix": 0.16,
        "sc_release_ms": 240,
        "low_sc_depth": 0.24,
        "mid_eq": [-0.5, 0.6, 1.2],
        "bus_targets": {
            "bus_bass":  {"lufs": -17.5, "peak_db": -7.5, "vol": 0.88, "hpHz": 28,  "scDepth": 0.00, "width": 0.95},
            "bus_drums": {"lufs": -16.5, "peak_db": -6.0, "vol": 0.90, "hpHz": 32,  "scDepth": 0.00, "width": 1.10},
            "bus_vocal": {"lufs": -15.5, "peak_db": -5.5, "vol": 0.96, "hpHz": 185, "scDepth": 0.15, "width": 1.15},
            "bus_orch":  {"lufs": -15.0, "peak_db": -5.0, "vol": 0.96, "hpHz": 115, "scDepth": 0.14, "width": 1.46},
            "bus_synth": {"lufs": -18.5, "peak_db": -8.5, "vol": 0.82, "hpHz": 180, "scDepth": 0.20, "width": 1.40},
        },
        "roles": {
            "sub":     {"vol": 0.84, "hpHz": 28,  "lpHz": 160,   "sc": 0.18, "sx": 0.50, "sy": 0.72},
            "kick":    {"vol": 0.88, "hpHz": 30,  "lpHz": 14000, "sc": 0.00, "sx": 0.50, "sy": 0.76},
            "snare":   {"vol": 0.84, "hpHz": 140, "lpHz": 15000, "sc": 0.00, "sx": 0.50, "sy": 0.74},
            "hats":    {"vol": 0.58, "hpHz": 450, "lpHz": 17000, "sc": 0.05, "sx": 0.62, "sy": 0.64},
            "reese":   {"vol": 0.80, "hpHz": 36,  "lpHz": 7800,  "sc": 0.24, "sx": 0.50, "sy": 0.70},
            "vocal":   {"vol": 0.95, "hpHz": 190, "lpHz": 15500, "sc": 0.15, "sx": 0.50, "sy": 0.80},
            "vocoder": {"vol": 0.74, "hpHz": 220, "lpHz": 11000, "sc": 0.22, "sx": 0.56, "sy": 0.54},
            "strings": {"vol": 0.86, "hpHz": 125, "lpHz": 14500, "sc": 0.14, "sx": 0.26, "sy": 0.52},
            "piano":   {"vol": 0.88, "hpHz": 100, "lpHz": 15000, "sc": 0.10, "sx": 0.42, "sy": 0.66},
            "arp":     {"vol": 0.72, "hpHz": 190, "lpHz": 13500, "sc": 0.18, "sx": 0.68, "sy": 0.56},
            "pad":     {"vol": 0.70, "hpHz": 190, "lpHz": 11500, "sc": 0.22, "sx": 0.64, "sy": 0.34},
            "fx":      {"vol": 0.64, "hpHz": 220, "lpHz": 15000, "sc": 0.12, "sx": 0.20, "sy": 0.36},
        },
    },
    "neurofunk_club": {
        "id": "neurofunk_club",
        "name": "Neurofunk Club",
        "icon": "⚡",
        "description": "Maximum club bass & kick translation, tight dry mid-range, deep pumping sidechain, controlled mono low-end.",
        "target_headroom_db": -5.5,
        "master_lufs_target": -7.5,
        "limiter_ceiling_db": -1.2,
        "tape_drive": 0.10,
        "stereo_width": 1.28,
        "stage_depth": 0.24,
        "hall_ir": "samples/ir/berlin_tunnel_ir.wav",
        "hall_wet": 0.22,
        "hall_tone": 9200,
        "hall_pre_ms": 18,
        "shimmer_mix": 0.18,
        "sc_release_ms": 145,
        "low_sc_depth": 0.90,
        "mid_eq": [-1.5, 0.2, 1.6],
        "bus_targets": {
            "bus_bass":  {"lufs": -9.5,  "peak_db": -2.8, "vol": 1.00, "hpHz": 30,  "scDepth": 0.00, "width": 0.85},
            "bus_drums": {"lufs": -9.2,  "peak_db": -2.5, "vol": 1.00, "hpHz": 28,  "scDepth": 0.00, "width": 1.00},
            "bus_vocal": {"lufs": -12.0, "peak_db": -4.0, "vol": 0.95, "hpHz": 225, "scDepth": 0.26, "width": 1.12},
            "bus_orch":  {"lufs": -16.5, "peak_db": -8.0, "vol": 0.80, "hpHz": 230, "scDepth": 0.68, "width": 1.30},
            "bus_synth": {"lufs": -14.0, "peak_db": -6.0, "vol": 0.84, "hpHz": 240, "scDepth": 0.78, "width": 1.32},
        },
        "roles": {
            "sub":     {"vol": 0.95, "hpHz": 30,  "lpHz": 130,   "sc": 0.82, "sx": 0.50, "sy": 0.94},
            "kick":    {"vol": 1.00, "hpHz": 28,  "lpHz": 16000, "sc": 0.00, "sx": 0.50, "sy": 0.98},
            "snare":   {"vol": 0.96, "hpHz": 150, "lpHz": 17000, "sc": 0.00, "sx": 0.50, "sy": 0.94},
            "hats":    {"vol": 0.68, "hpHz": 500, "lpHz": 18000, "sc": 0.18, "sx": 0.64, "sy": 0.82},
            "reese":   {"vol": 0.95, "hpHz": 34,  "lpHz": 10500, "sc": 0.90, "sx": 0.50, "sy": 0.90},
            "vocal":   {"vol": 0.93, "hpHz": 225, "lpHz": 14500, "sc": 0.25, "sx": 0.50, "sy": 0.84},
            "vocoder": {"vol": 0.76, "hpHz": 260, "lpHz": 11000, "sc": 0.78, "sx": 0.58, "sy": 0.58},
            "strings": {"vol": 0.66, "hpHz": 240, "lpHz": 11500, "sc": 0.70, "sx": 0.28, "sy": 0.44},
            "piano":   {"vol": 0.70, "hpHz": 210, "lpHz": 12000, "sc": 0.52, "sx": 0.38, "sy": 0.58},
            "arp":     {"vol": 0.70, "hpHz": 260, "lpHz": 13000, "sc": 0.76, "sx": 0.68, "sy": 0.62},
            "pad":     {"vol": 0.56, "hpHz": 280, "lpHz": 9000,  "sc": 0.84, "sx": 0.68, "sy": 0.30},
            "fx":      {"vol": 0.62, "hpHz": 300, "lpHz": 15000, "sc": 0.55, "sx": 0.20, "sy": 0.40},
        },
    },
    "vocal_pop_edm": {
        "id": "vocal_pop_edm",
        "name": "Vocal Pop / EDM",
        "icon": "🎤",
        "description": "Radio-ready lead vocal front & center, carved wide mid instruments, glossy top air & clean festival low-end.",
        "target_headroom_db": -6.0,
        "master_lufs_target": -9.0,
        "limiter_ceiling_db": -1.4,
        "tape_drive": 0.07,
        "stereo_width": 1.42,
        "stage_depth": 0.30,
        "hall_ir": "synth://abbey_studio_one",
        "hall_wet": 0.32,
        "hall_tone": 12200,
        "hall_pre_ms": 26,
        "shimmer_mix": 0.28,
        "sc_release_ms": 165,
        "low_sc_depth": 0.72,
        "mid_eq": [-1.0, 0.8, 2.0],
        "bus_targets": {
            "bus_bass":  {"lufs": -12.0, "peak_db": -4.0, "vol": 0.94, "hpHz": 28,  "scDepth": 0.00, "width": 0.92},
            "bus_drums": {"lufs": -11.0, "peak_db": -3.5, "vol": 0.96, "hpHz": 26,  "scDepth": 0.00, "width": 1.08},
            "bus_vocal": {"lufs": -10.0, "peak_db": -3.0, "vol": 1.00, "hpHz": 195, "scDepth": 0.16, "width": 1.18},
            "bus_orch":  {"lufs": -16.0, "peak_db": -7.5, "vol": 0.82, "hpHz": 190, "scDepth": 0.42, "width": 1.42},
            "bus_synth": {"lufs": -14.5, "peak_db": -6.5, "vol": 0.84, "hpHz": 210, "scDepth": 0.62, "width": 1.46},
        },
        "roles": {
            "sub":     {"vol": 0.88, "hpHz": 28,  "lpHz": 145,   "sc": 0.68, "sx": 0.50, "sy": 0.88},
            "kick":    {"vol": 0.94, "hpHz": 26,  "lpHz": 16000, "sc": 0.00, "sx": 0.50, "sy": 0.94},
            "snare":   {"vol": 0.90, "hpHz": 140, "lpHz": 16500, "sc": 0.00, "sx": 0.50, "sy": 0.88},
            "hats":    {"vol": 0.62, "hpHz": 460, "lpHz": 18000, "sc": 0.12, "sx": 0.64, "sy": 0.76},
            "reese":   {"vol": 0.84, "hpHz": 34,  "lpHz": 8500,  "sc": 0.72, "sx": 0.50, "sy": 0.84},
            "vocal":   {"vol": 0.98, "hpHz": 195, "lpHz": 16000, "sc": 0.16, "sx": 0.50, "sy": 0.88},
            "vocoder": {"vol": 0.76, "hpHz": 230, "lpHz": 12500, "sc": 0.52, "sx": 0.62, "sy": 0.56},
            "strings": {"vol": 0.70, "hpHz": 210, "lpHz": 13000, "sc": 0.44, "sx": 0.24, "sy": 0.44},
            "piano":   {"vol": 0.74, "hpHz": 180, "lpHz": 13500, "sc": 0.34, "sx": 0.36, "sy": 0.58},
            "arp":     {"vol": 0.68, "hpHz": 240, "lpHz": 14000, "sc": 0.58, "sx": 0.72, "sy": 0.56},
            "pad":     {"vol": 0.62, "hpHz": 240, "lpHz": 11000, "sc": 0.66, "sx": 0.74, "sy": 0.30},
            "fx":      {"vol": 0.58, "hpHz": 260, "lpHz": 15000, "sc": 0.36, "sx": 0.18, "sy": 0.36},
        },
    },
    "ambient_cyberpunk": {
        "id": "ambient_cyberpunk",
        "name": "Ambient Cyberpunk",
        "icon": "🌌",
        "description": "Blade Runner cosmic space cathedral, lush silky CS-80 pads, deep warm low-end & hypnotic spacious width.",
        "target_headroom_db": -6.5,
        "master_lufs_target": -12.5,
        "limiter_ceiling_db": -1.5,
        "tape_drive": 0.09,
        "stereo_width": 1.50,
        "stage_depth": 0.48,
        "hall_ir": "samples/ir/cosmic-ping-long.mp3",
        "hall_wet": 0.52,
        "hall_tone": 8800,
        "hall_pre_ms": 34,
        "shimmer_mix": 0.34,
        "sc_release_ms": 230,
        "low_sc_depth": 0.38,
        "mid_eq": [-0.6, 0.2, 0.8],
        "bus_targets": {
            "bus_bass":  {"lufs": -14.5, "peak_db": -5.5, "vol": 0.92, "hpHz": 26,  "scDepth": 0.00, "width": 0.95},
            "bus_drums": {"lufs": -15.5, "peak_db": -6.0, "vol": 0.86, "hpHz": 30,  "scDepth": 0.00, "width": 1.08},
            "bus_vocal": {"lufs": -14.0, "peak_db": -5.0, "vol": 0.95, "hpHz": 195, "scDepth": 0.18, "width": 1.24},
            "bus_orch":  {"lufs": -15.5, "peak_db": -6.5, "vol": 0.90, "hpHz": 145, "scDepth": 0.26, "width": 1.48},
            "bus_synth": {"lufs": -14.0, "peak_db": -5.5, "vol": 0.92, "hpHz": 165, "scDepth": 0.34, "width": 1.54},
        },
        "roles": {
            "sub":     {"vol": 0.88, "hpHz": 26,  "lpHz": 150,   "sc": 0.32, "sx": 0.50, "sy": 0.82},
            "kick":    {"vol": 0.86, "hpHz": 28,  "lpHz": 13000, "sc": 0.00, "sx": 0.50, "sy": 0.84},
            "snare":   {"vol": 0.80, "hpHz": 140, "lpHz": 13500, "sc": 0.00, "sx": 0.50, "sy": 0.78},
            "hats":    {"vol": 0.54, "hpHz": 420, "lpHz": 16000, "sc": 0.10, "sx": 0.66, "sy": 0.66},
            "reese":   {"vol": 0.86, "hpHz": 30,  "lpHz": 7200,  "sc": 0.38, "sx": 0.50, "sy": 0.78},
            "vocal":   {"vol": 0.94, "hpHz": 200, "lpHz": 14500, "sc": 0.18, "sx": 0.50, "sy": 0.78},
            "vocoder": {"vol": 0.82, "hpHz": 210, "lpHz": 11000, "sc": 0.34, "sx": 0.60, "sy": 0.48},
            "strings": {"vol": 0.80, "hpHz": 150, "lpHz": 12000, "sc": 0.24, "sx": 0.24, "sy": 0.42},
            "piano":   {"vol": 0.82, "hpHz": 120, "lpHz": 12500, "sc": 0.18, "sx": 0.38, "sy": 0.58},
            "arp":     {"vol": 0.74, "hpHz": 200, "lpHz": 11500, "sc": 0.32, "sx": 0.70, "sy": 0.50},
            "pad":     {"vol": 0.78, "hpHz": 170, "lpHz": 9800,  "sc": 0.36, "sx": 0.72, "sy": 0.26},
            "fx":      {"vol": 0.70, "hpHz": 200, "lpHz": 14000, "sc": 0.22, "sx": 0.18, "sy": 0.28},
        },
    },
    "mastering_transparent": {
        "id": "mastering_transparent",
        "name": "Mastering Transparent",
        "icon": "🎚",
        "description": "Ultra-clean reference calibration: zero coloration, minimal tape (0.04), neutral EQ, strict -1.4 dBFS true peak.",
        "target_headroom_db": -6.0,
        "master_lufs_target": -11.0,
        "limiter_ceiling_db": -1.4,
        "tape_drive": 0.04,
        "stereo_width": 1.15,
        "stage_depth": 0.26,
        "hall_ir": "synth://abbey_studio_one",
        "hall_wet": 0.20,
        "hall_tone": 13000,
        "hall_pre_ms": 20,
        "shimmer_mix": 0.08,
        "sc_release_ms": 180,
        "low_sc_depth": 0.42,
        "mid_eq": [0.0, 0.0, 0.4],
        "bus_targets": {
            "bus_bass":  {"lufs": -14.0, "peak_db": -5.5, "vol": 0.92, "hpHz": 26,  "scDepth": 0.00, "width": 0.95},
            "bus_drums": {"lufs": -13.5, "peak_db": -5.0, "vol": 0.94, "hpHz": 26,  "scDepth": 0.00, "width": 1.02},
            "bus_vocal": {"lufs": -13.0, "peak_db": -4.8, "vol": 0.96, "hpHz": 180, "scDepth": 0.15, "width": 1.08},
            "bus_orch":  {"lufs": -16.0, "peak_db": -7.0, "vol": 0.88, "hpHz": 140, "scDepth": 0.24, "width": 1.18},
            "bus_synth": {"lufs": -16.0, "peak_db": -7.0, "vol": 0.86, "hpHz": 170, "scDepth": 0.32, "width": 1.20},
        },
        "roles": {
            "sub":     {"vol": 0.88, "hpHz": 26,  "lpHz": 145,   "sc": 0.40, "sx": 0.50, "sy": 0.86},
            "kick":    {"vol": 0.92, "hpHz": 26,  "lpHz": 16000, "sc": 0.00, "sx": 0.50, "sy": 0.90},
            "snare":   {"vol": 0.88, "hpHz": 130, "lpHz": 16000, "sc": 0.00, "sx": 0.50, "sy": 0.86},
            "hats":    {"vol": 0.60, "hpHz": 400, "lpHz": 18000, "sc": 0.08, "sx": 0.60, "sy": 0.74},
            "reese":   {"vol": 0.86, "hpHz": 32,  "lpHz": 9500,  "sc": 0.45, "sx": 0.50, "sy": 0.84},
            "vocal":   {"vol": 0.94, "hpHz": 185, "lpHz": 16000, "sc": 0.15, "sx": 0.50, "sy": 0.82},
            "vocoder": {"vol": 0.78, "hpHz": 210, "lpHz": 12500, "sc": 0.35, "sx": 0.56, "sy": 0.56},
            "strings": {"vol": 0.78, "hpHz": 160, "lpHz": 14500, "sc": 0.24, "sx": 0.32, "sy": 0.52},
            "piano":   {"vol": 0.80, "hpHz": 130, "lpHz": 15000, "sc": 0.18, "sx": 0.42, "sy": 0.64},
            "arp":     {"vol": 0.72, "hpHz": 200, "lpHz": 14000, "sc": 0.32, "sx": 0.64, "sy": 0.58},
            "pad":     {"vol": 0.68, "hpHz": 200, "lpHz": 12000, "sc": 0.38, "sx": 0.62, "sy": 0.38},
            "fx":      {"vol": 0.62, "hpHz": 220, "lpHz": 15000, "sc": 0.22, "sx": 0.26, "sy": 0.42},
        },
    },
}


# ==================== INTERNAL HELPERS ====================

def _slug(raw: str, prefix: str = "item") -> str:
    s = SAFE_ID_RE.sub("-", (raw or "").strip()).strip("-.").lower()[:64]
    return s or f"{prefix}-{int(time.time())}"


def _now_iso() -> str:
    return time.strftime("%Y-%m-%dT%H:%M:%S%z")


def _clamp(x: float, lo: float, hi: float) -> float:
    return max(lo, min(hi, float(x)))


def _round3(x: float) -> float:
    return round(float(x), 3)


def _lin_to_db(lin: float, floor_db: float = -60.0) -> float:
    if lin <= 1e-6:
        return floor_db
    return max(floor_db, 20.0 * math.log10(lin))


def _db_to_lin(db: float) -> float:
    return 10.0 ** (float(db) / 20.0)


def _state_keys(ctx: Any) -> list[str]:
    if ctx is None or not hasattr(ctx, "state") or ctx.state is None:
        return []
    st = ctx.state
    if hasattr(st, "list_keys") and callable(st.list_keys):
        return list(st.list_keys())
    if hasattr(st, "keys") and callable(st.keys):
        return list(st.keys())
    return []


def _state_get(ctx: Any, key: str) -> Any:
    if ctx is None or not hasattr(ctx, "state") or ctx.state is None:
        return None
    return ctx.state.get(key)


def _state_put(ctx: Any, key: str, value: Any) -> None:
    if ctx is None or not hasattr(ctx, "state") or ctx.state is None:
        return
    ctx.state.put(key, value)


def _state_delete(ctx: Any, key: str) -> None:
    if ctx is None or not hasattr(ctx, "state") or ctx.state is None:
        return
    if hasattr(ctx.state, "delete") and callable(ctx.state.delete):
        ctx.state.delete(key)
    else:
        ctx.state.put(key, None)


def _get_track_hp(tr: dict[str, Any]) -> float:
    val = tr.get("highpassHz")
    if val is None:
        val = tr.get("hpHz", 0.0)
    try:
        return max(0.0, float(val))
    except Exception:
        return 0.0


def _set_track_hp(tr: dict[str, Any], hz: float) -> None:
    hz_val = int(round(_clamp(hz, 0, 2000)))
    tr["highpassHz"] = hz_val
    if "hpHz" in tr:
        tr["hpHz"] = hz_val


def _get_track_sc(tr: dict[str, Any]) -> float:
    val = tr.get("sidechainDepth")
    if val is None:
        val = tr.get("sc", 0.0)
    try:
        return _clamp(float(val), 0.0, 0.98)
    except Exception:
        return 0.0


def _set_track_sc(tr: dict[str, Any], depth: float) -> None:
    d = _round3(_clamp(depth, 0.0, 0.96))
    tr["sidechainDepth"] = d
    if "sc" in tr:
        tr["sc"] = d


def _get_track_vol(tr: dict[str, Any]) -> float:
    try:
        return _clamp(float(tr.get("vol", 0.85)), 0.0, 1.5)
    except Exception:
        return 0.85


def _get_track_sx(tr: dict[str, Any]) -> float:
    if tr.get("sx") is not None:
        try:
            return _clamp(float(tr["sx"]), 0.0, 1.0)
        except Exception:
            pass
    if tr.get("pan") is not None:
        try:
            return _clamp(0.5 + float(tr["pan"]) * 0.5, 0.0, 1.0)
        except Exception:
            pass
    return 0.5


def _get_track_sy(tr: dict[str, Any]) -> float:
    try:
        return _clamp(float(tr.get("sy", 0.60)), 0.0, 1.0)
    except Exception:
        return 0.60


def _set_track_stage(tr: dict[str, Any], sx: float, sy: float | None = None) -> None:
    sx_c = _round3(_clamp(sx, 0.08, 0.92))
    tr["sx"] = sx_c
    tr["pan"] = _round3(_clamp((sx_c - 0.5) * 2.0, -0.95, 0.95))
    if sy is not None:
        tr["sy"] = _round3(_clamp(sy, 0.15, 0.98))


def _avg_midi(tr: dict[str, Any]) -> float | None:
    notes = tr.get("notes")
    if not isinstance(notes, list) or not notes:
        return None
    vals = []
    for n in notes:
        if isinstance(n, dict) and n.get("n") is not None:
            try:
                vals.append(float(n["n"]))
            except Exception:
                pass
    return (sum(vals) / len(vals)) if vals else None


def _track_snapshot(tr: dict[str, Any]) -> dict[str, Any]:
    return {
        "uid": str(tr.get("uid") or tr.get("id") or ""),
        "name": str(tr.get("name") or "Track"),
        "vol": _round3(_get_track_vol(tr)),
        "hpHz": int(round(_get_track_hp(tr))),
        "lpHz": int(round(float(tr.get("lowpassHz", tr.get("lpHz", 16000))))),
        "sc": _round3(_get_track_sc(tr)),
        "sx": _round3(_get_track_sx(tr)),
        "sy": _round3(_get_track_sy(tr)),
        "pan": _round3(float(tr.get("pan", (_get_track_sx(tr) - 0.5) * 2.0))),
        "groupId": str(tr.get("groupId") or ""),
        "sidechainTrigger": bool(tr.get("sidechainTrigger", False)),
    }


def _compute_track_diffs(before_snaps: list[dict[str, Any]], after_tracks: list[dict[str, Any]]) -> list[dict[str, Any]]:
    diffs: list[dict[str, Any]] = []
    for i, tr in enumerate(after_tracks):
        b = before_snaps[i] if i < len(before_snaps) else {}
        a = _track_snapshot(tr)
        changes: dict[str, dict[str, Any]] = {}
        for k in ("vol", "hpHz", "lpHz", "sc", "sx", "sy", "pan", "groupId", "sidechainTrigger"):
            if b.get(k) != a.get(k):
                changes[k] = {"before": b.get(k), "after": a.get(k)}
        if changes:
            diffs.append({
                "uid": a["uid"] or f"track_{i}",
                "name": a["name"],
                "role": classify_track_role(tr),
                "before": b,
                "after": a,
                "changes": changes,
            })
    return diffs


def _resolve_project(payload: dict, ctx: Any) -> tuple[dict[str, Any] | None, str, bool]:
    """Return (project_copy, composition_id, loaded_from_state)."""
    cid = _slug(str(payload.get("composition_id") or payload.get("id") or "active"), "active")
    inline = payload.get("project")
    if isinstance(inline, dict):
        proj = copy.deepcopy(inline)
        proj.setdefault("id", cid)
        proj.setdefault("tracks", [])
        return proj, cid, False
    stored = _state_get(ctx, f"composition:{cid}")
    if isinstance(stored, dict):
        proj = copy.deepcopy(stored)
        proj.setdefault("id", cid)
        proj.setdefault("tracks", [])
        return proj, cid, True
    return None, cid, False


def _maybe_save_project(payload: dict, ctx: Any, proj: dict[str, Any], cid: str, loaded_from_state: bool) -> bool:
    should_save = payload.get("save")
    if should_save is None:
        should_save = loaded_from_state
    if should_save and ctx is not None and getattr(ctx, "state", None) is not None:
        proj["updated_at"] = _now_iso()
        proj["engine_version"] = ENGINE_VERSION
        _state_put(ctx, f"composition:{cid}", proj)
        return True
    return False


def _ensure_groups(proj: dict[str, Any], profile_cfg: dict[str, Any]) -> list[dict[str, Any]]:
    existing = {g.get("id"): g for g in (proj.get("groups") or []) if isinstance(g, dict) and g.get("id")}
    out: list[dict[str, Any]] = []
    bus_targets = profile_cfg["bus_targets"]
    for bid, meta in BUS_METADATA.items():
        tgt = bus_targets[bid]
        g = dict(existing.get(bid, {}))
        g.update({
            "id": bid,
            "name": g.get("name") or meta["name"],
            "col": g.get("col") or meta["col"],
            "vol": _round3(tgt["vol"]),
            "hpHz": int(tgt["hpHz"]),
            "scDepth": _round3(tgt["scDepth"]),
            "mute": bool(g.get("mute", False)),
            "solo": bool(g.get("solo", False)),
        })
        out.append(g)
    # Keep any user-defined custom buses beyond the 5 canonical ones
    for bid, g in existing.items():
        if bid not in BUS_METADATA:
            out.append(g)
    proj["groups"] = out
    return out


def _estimate_headroom(proj: dict[str, Any]) -> dict[str, Any]:
    tracks = [t for t in (proj.get("tracks") or []) if isinstance(t, dict) and not t.get("mute")]
    groups_by_id = {g.get("id"): g for g in (proj.get("groups") or []) if isinstance(g, dict) and g.get("id")}
    spatial = proj.get("spatial") or {}
    master_vol = _clamp(float(spatial.get("masterVol", 0.92)), 0.1, 1.5)

    # Check if master snapin specifies output gain
    for fg in (proj.get("fx_groups") or []):
        if isinstance(fg, dict) and fg.get("enabled", True) and not fg.get("mute"):
            for fx in (fg.get("fx") or []):
                if isinstance(fx, dict) and fx.get("kind") == "master" and fx.get("enabled", True):
                    master_vol = _clamp(float(fx.get("p3", master_vol)), 0.1, 1.5)

    eff_vols: list[float] = []
    for tr in tracks:
        grp = groups_by_id.get(tr.get("groupId"))
        if grp and grp.get("mute"):
            continue
        g_vol = float(grp.get("vol", 1.0)) if grp else 1.0
        # Weight tracks with notes or audio_sample slightly higher than empty lanes
        has_content = bool(tr.get("notes")) or tr.get("type") == "audio_sample" or bool(tr.get("sampleUrl") or tr.get("sampleKey"))
        weight = 1.0 if has_content else 0.45
        eff = _get_track_vol(tr) * g_vol * weight
        eff_vols.append(eff)

    n_active = len(eff_vols)
    if n_active == 0:
        return {
            "active_tracks": 0,
            "rms_sum": 0.0,
            "peak_est": 0.0,
            "headroom_db": -24.0,
            "master_vol": _round3(master_vol),
            "clipping_risk": False,
        }

    # Realistic multi-track summing model:
    # Uncorrelated tracks sum by sqrt(sum(v^2)) scaled by per-track nominal -14 dB RMS (-14 dB = 0.20)
    # plus partial coherent transient crest sum.
    rms_sum = math.sqrt(sum(v * v for v in eff_vols)) * 0.22
    lin_sum = sum(eff_vols) * 0.048
    peak_est = (rms_sum * 0.72 + lin_sum * 0.28) * master_vol
    headroom_db = round(_lin_to_db(peak_est, -36.0), 2)
    return {
        "active_tracks": n_active,
        "rms_sum": _round3(rms_sum),
        "peak_est": _round3(peak_est),
        "headroom_db": headroom_db,
        "master_vol": _round3(master_vol),
        "clipping_risk": headroom_db > -2.0,
    }


def _guess_profile(proj: dict[str, Any]) -> str:
    tracks = [t for t in (proj.get("tracks") or []) if isinstance(t, dict)]
    roles = [classify_track_role(t) for t in tracks]
    bpm = float(proj.get("bpm", 120))
    has_reese = "reese" in roles
    has_kick = "kick" in roles
    has_vocal = "vocal" in roles
    has_orch = any(r in ("strings", "piano") for r in roles)
    has_pad = "pad" in roles

    if has_reese and bpm >= 155 and not has_orch:
        return "neurofunk_club"
    if has_reese and (has_kick or has_orch):
        return "dark_scifi_dnb"
    if has_orch and not has_kick and not has_reese:
        return "cinematic_orchestra"
    if has_vocal and has_kick and not has_reese:
        return "vocal_pop_edm"
    if has_pad and bpm <= 105 and not has_kick:
        return "ambient_cyberpunk"
    if has_reese:
        return "dark_scifi_dnb"
    return "mastering_transparent"


def _resolve_samples_root() -> Path:
    here = Path(__file__).resolve().parent
    candidates = [
        here.parent / "samples",
        Path.home() / "dev" / "aetherplant" / "web" / "samples",
        Path.home() / "dev" / "aetherplant" / "web" / "samples",
    ]
    for c in candidates:
        if c.exists():
            return c
    return here.parent / "samples"


def _estimate_audio_duration(path: Path) -> float:
    try:
        size = path.stat().st_size
    except Exception:
        return 0.0
    ext = path.suffix.lower()
    if ext == ".wav":
        try:
            with path.open("rb") as fh:
                hdr = fh.read(64)
            if len(hdr) >= 44 and hdr[:4] == b"RIFF" and hdr[8:12] == b"WAVE":
                # Locate fmt and data chunks
                with path.open("rb") as fh:
                    data = fh.read(min(size, 4096))
                idx = 12
                byte_rate = 0
                data_size = max(0, size - 44)
                while idx + 8 <= len(data):
                    cid = data[idx:idx + 4]
                    csize = struct.unpack("<I", data[idx + 4:idx + 8])[0]
                    if cid == b"fmt " and idx + 16 <= len(data):
                        byte_rate = struct.unpack("<I", data[idx + 16:idx + 20])[0]
                    elif cid == b"data":
                        data_size = csize
                        break
                    idx += 8 + csize + (csize % 2)
                if byte_rate > 0:
                    return round(data_size / float(byte_rate), 2)
        except Exception:
            pass
        return round(max(0.1, (size - 44) / 176400.0), 2)
    if ext == ".mp3":
        # Assume ~192 kbps (24000 bytes/sec)
        return round(max(0.1, size / 24000.0), 2)
    # WebM / OGG / M4A (~128 kbps -> 16000 bytes/sec)
    return round(max(0.1, size / 16000.0), 2)


# ==================== FEATURE 54: AI TRACK ROLE CLASSIFIER ====================

def classify_track_role(track: dict[str, Any]) -> str:
    """Classify any DAW track into one of 12 canonical roles from synthKind, catId, type, name & MIDI pitch."""
    return classify_track_detailed(track)["role"]


def classify_track_detailed(track: dict[str, Any]) -> dict[str, Any]:
    """Return role, confidence, canonical bus, average MIDI pitch, and classification reasons."""
    if not isinstance(track, dict):
        return {"role": "fx", "confidence": 0.3, "bus": "bus_synth", "avg_midi": None, "note_count": 0, "reasons": ["invalid_track"]}

    synth_kind = str(track.get("synthKind") or "").lower()
    cat_id = str(track.get("catId") or track.get("id") or "").lower()
    tr_type = str(track.get("type") or "").lower()
    name = str(track.get("name") or "").lower()
    key = str(track.get("key") or "").lower()
    sample_url = str(track.get("sampleUrl") or track.get("sampleKey") or "").lower()
    combined = f"{synth_kind} {cat_id} {key} {name} {sample_url}"
    avg_m = _avg_midi(track)
    note_cnt = len(track.get("notes") or []) if isinstance(track.get("notes"), list) else 0
    reasons: list[str] = []

    def _ret(role: str, conf: float) -> dict[str, Any]:
        return {
            "role": role,
            "confidence": round(conf, 2),
            "bus": ROLE_TO_BUS.get(role, "bus_synth"),
            "avg_midi": round(avg_m, 1) if avg_m is not None else None,
            "note_count": note_cnt,
            "reasons": reasons,
        }

    # 1. Explicit synthKind / catId exact matches (highest confidence)
    if synth_kind in ("scifi_kick", "kick", "drum_kick") or cat_id in ("synth_kick", "kick"):
        reasons.append("synthKind/catId=kick")
        return _ret("kick", 0.99)
    if synth_kind in ("reese_bass", "reese", "neuro_bass") or cat_id in ("synth_reese", "reese"):
        reasons.append("synthKind/catId=reese")
        return _ret("reese", 0.99)
    if synth_kind in ("moog_sub", "sub_bass", "sub", "808_sub") or cat_id in ("synth_moog", "contrabass", "sub"):
        reasons.append("synthKind/catId=sub")
        return _ret("sub", 0.97)
    if synth_kind in ("vocal_vocoder", "vocoder") or cat_id in ("vocal_vocoder", "vocoder"):
        reasons.append("synthKind/catId=vocoder")
        return _ret("vocoder", 0.98)
    if synth_kind in ("vocal_autotune", "vocal", "choir") or cat_id in ("vocal_autotune", "vocal"):
        reasons.append("synthKind/catId=vocal")
        return _ret("vocal", 0.98)
    if synth_kind in ("scifi_arp", "arp", "pluck", "crystal_bell") or cat_id in ("synth_arp", "synth_bell", "orchestral_harp"):
        reasons.append("synthKind/catId=arp/pluck")
        return _ret("arp", 0.93)
    if synth_kind in ("shimmer_pad", "cs80", "pad") or cat_id in ("synth_pad", "synth_cs80"):
        reasons.append("synthKind/catId=pad/cs80")
        return _ret("pad", 0.92)
    if synth_kind in ("rhodes", "piano") or cat_id in ("piano", "synth_rhodes"):
        if tr_type != "audio_sample":
            reasons.append("synthKind/catId=piano/rhodes")
            return _ret("piano", 0.95)
    if cat_id in ("violin", "string_ensemble_1", "viola", "cello", "pizzicato_strings", "french_horn"):
        reasons.append(f"catId={cat_id}->strings/orch")
        return _ret("strings", 0.95)
    if cat_id == "timpani":
        reasons.append("catId=timpani->kick")
        return _ret("kick", 0.88)

    # 2. Audio sample tracks
    if tr_type == "audio_sample" or sample_url:
        if any(w in combined for w in ("vocal", "voice", "narrator", "choir", "sing", "speech", "moira", "karen", "daniel", "samples/vocals")):
            reasons.append("audio_sample+vocal_keyword")
            return _ret("vocal", 0.96)
        if any(w in combined for w in ("kick", "bd", "808")):
            reasons.append("audio_sample+kick_keyword")
            return _ret("kick", 0.92)
        if any(w in combined for w in ("snare", "clap", "rim")):
            reasons.append("audio_sample+snare_keyword")
            return _ret("snare", 0.92)
        if any(w in combined for w in ("hat", "hihat", "cymbal", "ride", "shaker", "perc")):
            reasons.append("audio_sample+hats_keyword")
            return _ret("hats", 0.92)
        reasons.append("audio_sample->fx")
        return _ret("fx", 0.78)

    # 3. Keyword classification from name / tags
    keyword_rules = [
        ("vocoder", ("vocoder", "talkbox", "robot vox")),
        ("vocal",   ("vocal", "voice", "vox", "choir", "singer", "narrator", "acapella", "autotune", "auto-tune")),
        ("reese",   ("reese", "neuro", "growl", "wobble bass", "acid bass")),
        ("kick",    ("kick", "bd ", "sub-punch", "timpani", "bassdrum", "bass drum")),
        ("snare",   ("snare", "clap", "rimshot", "sd ")),
        ("hats",    ("hi-hat", "hihat", "hat", "cymbal", "ride", "shaker", "crash", "tambourine", "top loop")),
        ("sub",     ("sub", "808", "contrabass", "double bass", "moog", "bass")),
        ("piano",   ("piano", "grand", "rhodes", "keys", "clav", "epiano", "wurlitzer", "organ")),
        ("strings", ("string", "violin", "viola", "cello", "stradivarius", "orchestra", "horn", "brass", "symphon", "flute", "oboe")),
        ("arp",     ("arp", "pluck", "harp", "bell", "kalimba", "marimba", "seq", "lead")),
        ("pad",     ("pad", "cs-80", "cs80", "atmosphere", "atmos", "drone", "shimmer", "ambient")),
        ("fx",      ("fx", "riser", "sweep", "impact", "noise", "foley", "sfx", "transition", "downlifter")),
    ]
    for role, words in keyword_rules:
        for w in words:
            if w in combined:
                reasons.append(f"keyword:{w}")
                return _ret(role, 0.88)

    # 4. Pitch-based fallback using average MIDI note
    if avg_m is not None:
        reasons.append(f"pitch_fallback:avg_midi={avg_m:.1f}")
        if avg_m < 43:
            return _ret("sub", 0.74)
        if avg_m < 54:
            return _ret("reese" if tr_type == "synth" else "strings", 0.68)
        if avg_m < 72:
            return _ret("pad" if track.get("sustain") else "piano", 0.65)
        return _ret("arp", 0.66)

    reasons.append("default_fallback")
    return _ret("pad" if track.get("sustain") else "fx", 0.50)


# ==================== FEATURE 41 & 45: MIX DOCTOR & SCORE ====================

def analyze_mix(payload: dict, ctx=None) -> dict:
    """Feature 41 & 45: AI Mix Doctor / Frequency Clash Detector + 0–100 Mix Score."""
    proj, cid, _ = _resolve_project(payload, ctx)
    if proj is None:
        return {"ok": False, "error": f"No project provided and composition:{cid} not found"}

    tracks = [t for t in (proj.get("tracks") or []) if isinstance(t, dict)]
    active_tracks = [t for t in tracks if not t.get("mute")]
    groups_by_id = {g.get("id"): g for g in (proj.get("groups") or []) if isinstance(g, dict) and g.get("id")}
    fx_groups = proj.get("fx_groups") or []
    spatial = proj.get("spatial") or {}

    classified: list[dict[str, Any]] = []
    for idx, tr in enumerate(tracks):
        info = classify_track_detailed(tr)
        grp = groups_by_id.get(tr.get("groupId"))
        eff_hp = max(_get_track_hp(tr), float(grp.get("hpHz", 0)) if grp else 0.0)
        eff_sc = max(_get_track_sc(tr), float(grp.get("scDepth", 0)) if grp else 0.0)
        classified.append({
            "index": idx,
            "uid": str(tr.get("uid") or f"track_{idx}"),
            "name": str(tr.get("name") or f"Track {idx + 1}"),
            "muted": bool(tr.get("mute", False)),
            "role": info["role"],
            "confidence": info["confidence"],
            "recommended_bus": info["bus"],
            "current_bus": str(tr.get("groupId") or ""),
            "vol": _round3(_get_track_vol(tr)),
            "hpHz": int(round(_get_track_hp(tr))),
            "effective_hpHz": int(round(eff_hp)),
            "sc": _round3(_get_track_sc(tr)),
            "effective_sc": _round3(eff_sc),
            "sx": _round3(_get_track_sx(tr)),
            "sy": _round3(_get_track_sy(tr)),
            "pan": _round3(float(tr.get("pan", (_get_track_sx(tr) - 0.5) * 2.0))),
            "avg_midi": info["avg_midi"],
            "sidechainTrigger": bool(tr.get("sidechainTrigger", False)),
        })

    active_cls = [c for c in classified if not c["muted"]]
    headroom_info = _estimate_headroom(proj)
    issues: list[dict[str, Any]] = []

    # --- 1. Sub-bass (<120 Hz) conflict analysis ---
    sub_energy_tracks = []
    unfiltered_non_bass = []
    sub_off_center = []
    bass_roles = {"sub", "kick", "reese"}
    for c in active_cls:
        if c["role"] in bass_roles:
            sub_energy_tracks.append(c)
            if abs(c["sx"] - 0.5) > 0.06 or abs(c["pan"]) > 0.12:
                sub_off_center.append(c)
        else:
            if c["effective_hpHz"] < 110 and c["vol"] > 0.25:
                sub_energy_tracks.append(c)
                unfiltered_non_bass.append(c)

    if unfiltered_non_bass:
        issues.append({
            "id": "sub_clash_unfiltered",
            "severity": "critical" if len(unfiltered_non_bass) >= 3 else "warning",
            "category": "bass_clarity",
            "title": f"{len(unfiltered_non_bass)} non-bass tracks leak <120 Hz sub energy without HPF",
            "detail": "Tracks without a >=120 Hz highpass filter muddy the kick & sub-bass foundation.",
            "affected_tracks": [c["uid"] for c in unfiltered_non_bass],
            "affected_names": [c["name"] for c in unfiltered_non_bass],
            "auto_fix_action": "ai_mix_project",
        })

    # Check if both kick & reese/sub exist without sidechain
    kicks = [c for c in active_cls if c["role"] == "kick"]
    basses = [c for c in active_cls if c["role"] in ("sub", "reese")]
    unsidechained_bass = [b for b in basses if b["effective_sc"] < 0.20]
    if kicks and unsidechained_bass:
        issues.append({
            "id": "bass_kick_no_sidechain",
            "severity": "warning",
            "category": "bass_clarity",
            "title": "Kick and Bass/Reese overlap without sidechain ducking",
            "detail": "Wiring kick-triggered sidechain onto Sub/Reese clears transient mud and adds punch.",
            "affected_tracks": [b["uid"] for b in unsidechained_bass],
            "affected_names": [b["name"] for b in unsidechained_bass],
            "auto_fix_action": "auto_wire_sidechain",
        })

    if sub_off_center:
        issues.append({
            "id": "sub_not_mono",
            "severity": "critical",
            "category": "stereo_balance",
            "title": "Low-end track(s) panned off-center (sub mono hazard)",
            "detail": "Kick, Sub, and Reese bass should sit dead-center (sx=0.50, pan=0) for club/mono translation.",
            "affected_tracks": [c["uid"] for c in sub_off_center],
            "affected_names": [c["name"] for c in sub_off_center],
            "auto_fix_action": "auto_stage_pan",
        })

    # --- 2. Mid-range masking (250 Hz - 3 kHz) ---
    mid_roles = {"strings", "piano", "pad", "arp", "vocoder", "vocal"}
    mid_tracks = [c for c in active_cls if c["role"] in mid_roles and c["vol"] >= 0.45]
    center_mid_crowd = [c for c in mid_tracks if c["role"] != "vocal" and abs(c["sx"] - 0.5) < 0.10 and c["vol"] > 0.72]
    loud_mids = [c for c in mid_tracks if c["role"] != "vocal" and c["vol"] > 0.80]
    if len(center_mid_crowd) >= 2 or len(loud_mids) >= 4:
        affected = center_mid_crowd if len(center_mid_crowd) >= 2 else loud_mids
        issues.append({
            "id": "mid_range_masking",
            "severity": "warning",
            "category": "vocal_presence",
            "title": f"Mid-range masking (250 Hz–3 kHz) across {len(affected)} competing tracks",
            "detail": "Too many loud mid-band instruments overlap in the center pocket. Spread pan positions and trim -1.5 dB.",
            "affected_tracks": [c["uid"] for c in affected],
            "affected_names": [c["name"] for c in affected],
            "auto_fix_action": "carve_vocal_pocket",
        })

    # --- 3. Vocal clarity analysis ---
    vocals = [c for c in active_cls if c["role"] == "vocal"]
    vocal_issues_count = 0
    for v in vocals:
        if v["vol"] < 0.88:
            vocal_issues_count += 1
            issues.append({
                "id": f"vocal_low_{v['uid']}",
                "severity": "warning",
                "category": "vocal_presence",
                "title": f"Vocal '{v['name']}' sits too quiet ({v['vol']:.2f} < 0.92)",
                "detail": "Raise lead vocal volume >= 0.92 and carve competing mid instruments -1.5 dB.",
                "affected_tracks": [v["uid"]],
                "affected_names": [v["name"]],
                "auto_fix_action": "carve_vocal_pocket",
            })
        if v["effective_hpHz"] < 160:
            vocal_issues_count += 1
            issues.append({
                "id": f"vocal_mud_{v['uid']}",
                "severity": "warning",
                "category": "vocal_presence",
                "title": f"Vocal '{v['name']}' lacks 180–240 Hz HPF ({v['effective_hpHz']} Hz)",
                "detail": "High-passing vocals at 180–240 Hz removes plosive/chest mud cleanly.",
                "affected_tracks": [v["uid"]],
                "affected_names": [v["name"]],
                "auto_fix_action": "carve_vocal_pocket",
            })
        if v["effective_sc"] > 0.36:
            vocal_issues_count += 1
            issues.append({
                "id": f"vocal_over_ducked_{v['uid']}",
                "severity": "warning",
                "category": "vocal_presence",
                "title": f"Vocal '{v['name']}' over-ducked by sidechain ({int(v['effective_sc']*100)}%)",
                "detail": "Keep lead vocal sidechain gentle (15–28%) so lyrics stay clear over the kick.",
                "affected_tracks": [v["uid"]],
                "affected_names": [v["name"]],
                "auto_fix_action": "carve_vocal_pocket",
            })

    # --- 4. Stereo balance analysis ---
    total_w = sum(c["vol"] for c in active_cls) or 1.0
    weighted_pan = sum(c["vol"] * c["pan"] for c in active_cls) / total_w
    non_bass_pans = [c["pan"] for c in active_cls if c["role"] not in bass_roles and c["role"] != "vocal"]
    pan_spread = (
        math.sqrt(sum((p - weighted_pan) ** 2 for p in non_bass_pans) / len(non_bass_pans))
        if non_bass_pans else 0.35
    )
    if abs(weighted_pan) > 0.16:
        side = "Right" if weighted_pan > 0 else "Left"
        issues.append({
            "id": "stereo_lopsided",
            "severity": "warning",
            "category": "stereo_balance",
            "title": f"Stereo image leans {side} (balance {weighted_pan:+.2f})",
            "detail": "Re-balance left/right orchestral & synth panning symmetrically around center.",
            "affected_tracks": [c["uid"] for c in active_cls if (c["pan"] > 0.15 if weighted_pan > 0 else c["pan"] < -0.15)],
            "affected_names": [c["name"] for c in active_cls if (c["pan"] > 0.15 if weighted_pan > 0 else c["pan"] < -0.15)],
            "auto_fix_action": "auto_stage_pan",
        })
    if len(non_bass_pans) >= 3 and pan_spread < 0.16:
        issues.append({
            "id": "stereo_too_narrow",
            "severity": "info",
            "category": "stereo_balance",
            "title": "Stereo field is overly narrow — instruments stacked near center",
            "detail": "Spread orchestra, hats, arps, and pads across the stereo stage for cinematic width.",
            "affected_tracks": [c["uid"] for c in active_cls if c["role"] not in bass_roles and c["role"] != "vocal"],
            "affected_names": [c["name"] for c in active_cls if c["role"] not in bass_roles and c["role"] != "vocal"],
            "auto_fix_action": "auto_stage_pan",
        })

    # --- 5. Headroom & FX / Mastering chain inspection ---
    hr_db = headroom_info["headroom_db"]
    if hr_db > -2.5:
        issues.append({
            "id": "headroom_clipping",
            "severity": "critical",
            "category": "headroom",
            "title": f"Summing bus too hot ({hr_db:+.1f} dBFS est., target -6.0 dBFS)",
            "detail": "Too many tracks summing near 0 dBFS causes limiter pumping and harsh clipping.",
            "affected_tracks": [c["uid"] for c in active_cls if c["vol"] > 0.82],
            "affected_names": [c["name"] for c in active_cls if c["vol"] > 0.82],
            "auto_fix_action": "auto_gain_stage",
        })
    elif hr_db > -4.2:
        issues.append({
            "id": "headroom_tight",
            "severity": "warning",
            "category": "headroom",
            "title": f"Tight headroom ({hr_db:+.1f} dBFS est., optimal -6.0 dBFS)",
            "detail": "Gain-staging track volumes cleanly to -6 dBFS gives the master limiter breathing room.",
            "affected_tracks": [c["uid"] for c in active_cls if c["vol"] > 0.85],
            "affected_names": [c["name"] for c in active_cls if c["vol"] > 0.85],
            "auto_fix_action": "auto_gain_stage",
        })

    mid_dist_found = False
    tape_drive_val = float(spatial.get("tapeDrive", 0.08))
    limiter_db_val: float | None = None
    hall_wet_val = float(spatial.get("revWet", 0.35))

    for fg in fx_groups:
        if not isinstance(fg, dict) or not fg.get("enabled", True) or fg.get("mute"):
            continue
        band = str(fg.get("band") or "").lower()
        for fx in (fg.get("fx") or []):
            if not isinstance(fx, dict) or not fx.get("enabled", True):
                continue
            kind = str(fx.get("kind") or "").lower()
            if kind == "dist" and band in ("mid", "full", ""):
                mid_dist_found = True
            if kind == "master":
                tape_drive_val = max(tape_drive_val, float(fx.get("p1", 0.08)))
                limiter_db_val = float(fx.get("p2", -1.4))
            if kind == "hall":
                hall_wet_val = max(hall_wet_val, float(fx.get("p1", hall_wet_val)))

    if mid_dist_found:
        issues.append({
            "id": "mid_band_harsh_dist",
            "severity": "critical",
            "category": "dynamics",
            "title": "Harsh distortion snapin enabled on Mid-Band master bus",
            "detail": "Mid-band master `dist` destroys orchestral & vocal clarity. Remove it and use clean EQ + <=0.10 silk tape.",
            "affected_tracks": [],
            "affected_names": ["Mid Band FX Group"],
            "auto_fix_action": "ai_master_chain",
        })
    if tape_drive_val > 0.14:
        issues.append({
            "id": "excessive_tape_drive",
            "severity": "warning",
            "category": "dynamics",
            "title": f"Master tape drive too hot ({tape_drive_val:.2f} > 0.10)",
            "detail": "Keep master silk tape saturation <= 0.10 to prevent intermodulation distortion.",
            "affected_tracks": [],
            "affected_names": ["Master Chain"],
            "auto_fix_action": "ai_master_chain",
        })
    if limiter_db_val is None or limiter_db_val > -1.0:
        issues.append({
            "id": "limiter_ceiling_unsafe",
            "severity": "warning" if limiter_db_val is None else "critical",
            "category": "dynamics",
            "title": "Master true-peak limiter missing or above -1.0 dBFS",
            "detail": "Set master brickwall true-peak ceiling to -1.4 dBFS for streaming & club safety.",
            "affected_tracks": [],
            "affected_names": ["Master Limiter"],
            "auto_fix_action": "ai_master_chain",
        })
    if hall_wet_val > 0.58:
        issues.append({
            "id": "reverb_wash",
            "severity": "info",
            "category": "dynamics",
            "title": f"Concert hall reverb wet is very high ({int(hall_wet_val*100)}%)",
            "detail": "Excessive reverb blurs transients. Try 22–48% depending on genre.",
            "affected_tracks": [],
            "affected_names": ["Concert Hall IR"],
            "auto_fix_action": "ai_master_chain",
        })

    # --- Feature 45: Score Calculation (0–100 across 5 pillars + overall) ---
    # 1. Headroom score (ideal: -8.0 to -4.5 dBFS)
    if -8.5 <= hr_db <= -4.5:
        headroom_score = 100.0 - abs(hr_db - (-6.0)) * 3.0
    elif hr_db > -4.5:
        headroom_score = 88.0 - (hr_db - (-4.5)) * 18.0
    else:
        headroom_score = 92.0 - max(0.0, (-8.5 - hr_db)) * 3.5
    headroom_score = int(round(_clamp(headroom_score, 10, 100)))

    # 2. Bass clarity score
    bass_score = 100.0
    bass_score -= len(unfiltered_non_bass) * 11.0
    bass_score -= len(sub_off_center) * 20.0
    if kicks and unsidechained_bass:
        bass_score -= 16.0
    bass_score = int(round(_clamp(bass_score, 10, 100)))

    # 3. Vocal presence score
    vocal_score = 96.0
    vocal_score -= vocal_issues_count * 15.0
    if len(center_mid_crowd) >= 2:
        vocal_score -= (len(center_mid_crowd) - 1) * 10.0
    if len(loud_mids) >= 4:
        vocal_score -= (len(loud_mids) - 3) * 6.0
    vocal_score = int(round(_clamp(vocal_score, 10, 100)))

    # 4. Stereo balance score
    stereo_score = 100.0 - min(45.0, abs(weighted_pan) * 130.0)
    stereo_score -= len(sub_off_center) * 22.0
    if len(non_bass_pans) >= 3 and pan_spread < 0.16:
        stereo_score -= 16.0
    stereo_score = int(round(_clamp(stereo_score, 10, 100)))

    # 5. Dynamics & mastering cleanliness score
    dyn_score = 100.0
    if mid_dist_found:
        dyn_score -= 32.0
    if tape_drive_val > 0.14:
        dyn_score -= min(24.0, (tape_drive_val - 0.10) * 90.0)
    if limiter_db_val is None:
        dyn_score -= 14.0
    elif limiter_db_val > -1.0:
        dyn_score -= 22.0
    if hall_wet_val > 0.58:
        dyn_score -= 10.0
    if hr_db > -2.0:
        dyn_score -= 18.0
    dyn_score = int(round(_clamp(dyn_score, 10, 100)))

    overall = int(round(
        headroom_score * 0.24
        + bass_score * 0.24
        + vocal_score * 0.18
        + stereo_score * 0.16
        + dyn_score * 0.18
    ))
    grade = "S" if overall >= 92 else "A" if overall >= 84 else "B" if overall >= 74 else "C" if overall >= 60 else "D"

    scores = {
        "overall": overall,
        "grade": grade,
        "headroom": headroom_score,
        "bass_clarity": bass_score,
        "vocal_presence": vocal_score,
        "stereo_balance": stereo_score,
        "dynamics": dyn_score,
    }

    recommendations = [f"[{iss['severity'].upper()}] {iss['title']} -> {iss['detail']}" for iss in issues]
    if not recommendations:
        recommendations.append("Mix is clean, balanced, and mastering-safe across all frequency bands!")

    return {
        "ok": True,
        "composition_id": cid,
        "profile_guess": _guess_profile(proj),
        "scores": scores,
        "metrics": {
            **headroom_info,
            "total_tracks": len(tracks),
            "sub_energy_count": len(sub_energy_tracks),
            "unfiltered_non_bass_count": len(unfiltered_non_bass),
            "mid_track_count": len(mid_tracks),
            "vocal_count": len(vocals),
            "stereo_center_of_gravity": _round3(weighted_pan),
            "stereo_spread": _round3(pan_spread),
            "mid_band_dist_detected": mid_dist_found,
            "tape_drive": _round3(tape_drive_val),
            "limiter_ceiling_db": limiter_db_val,
            "hall_wet": _round3(hall_wet_val),
        },
        "tracks_classified": classified,
        "issues": issues,
        "issue_count": len(issues),
        "recommendations": recommendations,
        "summary": f"Mix Score {overall}/100 ({grade}) · Headroom {hr_db:+.1f} dBFS · {len(issues)} diagnostic item(s).",
    }


def score_mix(payload: dict, ctx=None) -> dict:
    """Feature 45 shorthand op returning the 0–100 mix score breakdown."""
    res = analyze_mix(payload, ctx)
    if not res.get("ok"):
        return res
    return {
        "ok": True,
        "composition_id": res["composition_id"],
        "scores": res["scores"],
        "issue_count": res["issue_count"],
        "summary": res["summary"],
    }


# ==================== FEATURE 46: AI SIDECHAIN ROUTING ASSISTANT ====================

def auto_wire_sidechain(payload: dict, ctx=None) -> dict:
    """Feature 46: Automatically identifies kick/drum triggers & wires musical sidechain ducking."""
    proj, cid, from_state = _resolve_project(payload, ctx)
    if proj is None:
        return {"ok": False, "error": f"No project provided and composition:{cid} not found"}

    profile_id = str(payload.get("profile") or _guess_profile(proj))
    prof = MIX_PROFILES.get(profile_id, MIX_PROFILES["dark_scifi_dnb"])
    tracks = [t for t in (proj.get("tracks") or []) if isinstance(t, dict)]
    before_snaps = [_track_snapshot(t) for t in tracks]

    triggers: list[dict[str, Any]] = []
    routing: list[dict[str, Any]] = []

    # 1. Find kick / transient drum trigger tracks
    for idx, tr in enumerate(tracks):
        role = classify_track_role(tr)
        if role == "kick":
            tr["sidechainTrigger"] = True
            _set_track_sc(tr, 0.0)
            triggers.append({"uid": tr.get("uid") or f"track_{idx}", "name": tr.get("name"), "role": role})
        else:
            tr["sidechainTrigger"] = False

    has_trigger = len(triggers) > 0
    scale_factor = 1.0 if has_trigger else 0.45

    # 2. Wire musical sidechain depth per role
    for idx, tr in enumerate(tracks):
        role = classify_track_role(tr)
        if role == "kick":
            continue
        target_sc = prof["roles"].get(role, prof["roles"]["fx"])["sc"] * scale_factor
        # Keep lead vocals gently ducked (0.15-0.28)
        if role == "vocal":
            target_sc = _clamp(target_sc, 0.15, 0.28) if has_trigger else 0.10
        _set_track_sc(tr, target_sc)
        if target_sc > 0.02:
            routing.append({
                "uid": tr.get("uid") or f"track_{idx}",
                "name": tr.get("name"),
                "role": role,
                "sidechainDepth": _round3(target_sc),
            })

    # 3. Sync bus scDepth & low-band sidechain FX
    for g in (proj.get("groups") or []):
        if isinstance(g, dict) and g.get("id") in prof["bus_targets"]:
            g["scDepth"] = _round3(prof["bus_targets"][g["id"]]["scDepth"] * scale_factor)

    for fg in (proj.get("fx_groups") or []):
        if isinstance(fg, dict) and fg.get("band") == "low":
            for fx in (fg.get("fx") or []):
                if isinstance(fx, dict) and fx.get("kind") == "sidechain":
                    fx["enabled"] = True
                    fx["p1"] = _round3(prof["low_sc_depth"] * scale_factor)
                    fx["p2"] = int(prof["sc_release_ms"])

    _maybe_save_project(payload, ctx, proj, cid, from_state)
    diffs = _compute_track_diffs(before_snaps, tracks)
    return {
        "ok": True,
        "profile": prof["id"],
        "triggers": triggers,
        "routing": routing,
        "diff": diffs,
        "project": proj,
        "summary": f"Wired {len(triggers)} trigger(s) -> {len(routing)} ducked tracks ({prof['name']}).",
    }


# ==================== FEATURE 47: AI GAIN-STAGING AUTO-NORMALIZER ====================

def auto_gain_stage(payload: dict, ctx=None) -> dict:
    """Feature 47: Scales track & bus volumes so N active tracks maintain -6 dBFS summing headroom."""
    proj, cid, from_state = _resolve_project(payload, ctx)
    if proj is None:
        return {"ok": False, "error": f"No project provided and composition:{cid} not found"}

    target_db = _clamp(float(payload.get("target_headroom_db", -6.0)), -12.0, -3.0)
    tracks = [t for t in (proj.get("tracks") or []) if isinstance(t, dict)]
    before_snaps = [_track_snapshot(t) for t in tracks]
    before_hr = _estimate_headroom(proj)

    # First ensure bus gains are sensible (never > 1.0)
    for g in (proj.get("groups") or []):
        if isinstance(g, dict) and g.get("vol") is not None:
            g["vol"] = _round3(_clamp(float(g["vol"]), 0.55, 1.0))

    # Iterative proportional scaling (exact convergence in 4 steps)
    scale_total = 1.0
    for _ in range(5):
        cur = _estimate_headroom(proj)
        if cur["active_tracks"] == 0:
            break
        diff_db = target_db - cur["headroom_db"]
        if abs(diff_db) < 0.25:
            break
        factor = _clamp(_db_to_lin(diff_db), 0.55, 1.45)
        scale_total *= factor
        for tr in tracks:
            if tr.get("mute"):
                continue
            role = classify_track_role(tr)
            # Keep lead vocal anchored >= 0.90 if we're pulling overall level down slightly
            lo = 0.90 if role == "vocal" else (0.72 if role in ("kick", "sub", "reese") else 0.32)
            hi = 1.00
            new_v = _clamp(_get_track_vol(tr) * factor, lo, hi)
            tr["vol"] = _round3(new_v)

    # If still slightly above target (e.g. many anchored tracks), gently trim masterVol within [0.76, 0.94]
    after_hr = _estimate_headroom(proj)
    if after_hr["active_tracks"] > 0 and abs(after_hr["headroom_db"] - target_db) > 0.6:
        spatial = proj.setdefault("spatial", {})
        cur_mv = float(spatial.get("masterVol", 0.92))
        adj = _db_to_lin(target_db - after_hr["headroom_db"])
        new_mv = _round3(_clamp(cur_mv * adj, 0.72, 0.95))
        spatial["masterVol"] = new_mv
        for fg in (proj.get("fx_groups") or []):
            if isinstance(fg, dict):
                for fx in (fg.get("fx") or []):
                    if isinstance(fx, dict) and fx.get("kind") == "master":
                        fx["p3"] = new_mv
        after_hr = _estimate_headroom(proj)

    _maybe_save_project(payload, ctx, proj, cid, from_state)
    diffs = _compute_track_diffs(before_snaps, tracks)
    return {
        "ok": True,
        "active_tracks": after_hr["active_tracks"],
        "target_headroom_db": target_db,
        "before_headroom_db": before_hr["headroom_db"],
        "after_headroom_db": after_hr["headroom_db"],
        "scale_factor": _round3(scale_total),
        "diff": diffs,
        "project": proj,
        "summary": f"Gain-staged {after_hr['active_tracks']} active tracks: {before_hr['headroom_db']:+.1f} -> {after_hr['headroom_db']:+.1f} dBFS (target {target_db:+.1f} dBFS).",
    }


# ==================== FEATURE 48: AI PANNING & STAGE DEPTH ORCHESTRATOR ====================

def auto_stage_pan(payload: dict, ctx=None) -> dict:
    """Feature 48: Centers Kick/Sub/Snare/Lead Vocal and spreads Orchestra, Hats, Arps & Backing symmetrically."""
    proj, cid, from_state = _resolve_project(payload, ctx)
    if proj is None:
        return {"ok": False, "error": f"No project provided and composition:{cid} not found"}

    profile_id = str(payload.get("profile") or _guess_profile(proj))
    prof = MIX_PROFILES.get(profile_id, MIX_PROFILES["dark_scifi_dnb"])
    tracks = [t for t in (proj.get("tracks") or []) if isinstance(t, dict)]
    before_snaps = [_track_snapshot(t) for t in tracks]

    def _balance(tr_list: list[dict[str, Any]]) -> float:
        act = [t for t in tr_list if not t.get("mute")]
        tw = sum(_get_track_vol(t) for t in act) or 1.0
        return _round3(sum(_get_track_vol(t) * float(t.get("pan", (_get_track_sx(t) - 0.5) * 2.0)) for t in act) / tw)

    bal_before = _balance(tracks)

    # Center anchors: kick, sub, reese, snare, primary lead vocal
    center_roles = {"kick", "sub", "reese", "snare"}
    vocal_seen = 0
    spread_groups: dict[str, list[dict[str, Any]]] = {
        "strings": [],
        "piano": [],
        "arp": [],
        "pad": [],
        "hats": [],
        "vocoder": [],
        "fx": [],
        "backing_vocal": [],
    }

    for tr in tracks:
        role = classify_track_role(tr)
        role_cfg = prof["roles"].get(role, prof["roles"]["fx"])
        if role in center_roles:
            _set_track_stage(tr, 0.50, role_cfg["sy"])
        elif role == "vocal":
            if vocal_seen == 0:
                _set_track_stage(tr, 0.50, max(0.78, role_cfg["sy"]))
            else:
                spread_groups["backing_vocal"].append(tr)
            vocal_seen += 1
        else:
            spread_groups.setdefault(role, []).append(tr)

    # Symmetrical L/R alternating offsets per category with orchestral depth layering
    # Ordered offsets alternate L, R, wider L, wider R so center-of-gravity stays ~0.0
    category_patterns = {
        "strings":       [(-0.24, 0.54), (0.22, 0.52), (-0.16, 0.36), (0.16, 0.38), (-0.34, 0.44), (0.34, 0.44)],
        "piano":         [(-0.14, 0.64), (0.14, 0.62), (-0.26, 0.58), (0.26, 0.58)],
        "arp":           [(0.20, 0.58), (-0.20, 0.56), (0.30, 0.52), (-0.30, 0.52)],
        "pad":           [(0.22, 0.32), (-0.22, 0.30), (0.32, 0.26), (-0.32, 0.26)],
        "hats":          [(0.16, 0.78), (-0.16, 0.76), (0.24, 0.74)],
        "vocoder":       [(0.12, 0.54), (-0.12, 0.54), (0.22, 0.48)],
        "backing_vocal": [(-0.14, 0.68), (0.14, 0.68), (-0.24, 0.62), (0.24, 0.62)],
        "fx":            [(-0.30, 0.36), (0.30, 0.36), (-0.22, 0.28), (0.22, 0.28)],
    }

    # Global sign flip balancing across single-item categories so L and R total energy balance out!
    running_skew = 0.0
    for cat, items in spread_groups.items():
        pat = category_patterns.get(cat, [(-0.20, 0.50), (0.20, 0.50)])
        for i, tr in enumerate(items):
            dx, sy = pat[i % len(pat)]
            if len(items) == 1 and running_skew != 0.0:
                # Flip side if single item would worsen L/R skew
                if (running_skew > 0 and dx > 0) or (running_skew < 0 and dx < 0):
                    dx = -dx
            _set_track_stage(tr, 0.50 + dx, sy)
            running_skew += dx * _get_track_vol(tr)

    bal_after = _balance(tracks)
    _maybe_save_project(payload, ctx, proj, cid, from_state)
    diffs = _compute_track_diffs(before_snaps, tracks)
    stage_map = [
        {"uid": t.get("uid"), "name": t.get("name"), "role": classify_track_role(t), "sx": t.get("sx"), "sy": t.get("sy"), "pan": t.get("pan")}
        for t in tracks
    ]
    return {
        "ok": True,
        "profile": prof["id"],
        "balance_before": bal_before,
        "balance_after": bal_after,
        "stage_map": stage_map,
        "diff": diffs,
        "project": proj,
        "summary": f"Orchestrated stereo stage for {len(tracks)} tracks (L/R balance {bal_before:+.2f} -> {bal_after:+.2f}).",
    }


# ==================== FEATURE 49: AI VOCAL POCKET CARVER ====================

def carve_vocal_pocket(payload: dict, ctx=None) -> dict:
    """Feature 49: Places vocals cleanly above the mix while carving competing mids -1.5 dB & slightly wider."""
    proj, cid, from_state = _resolve_project(payload, ctx)
    if proj is None:
        return {"ok": False, "error": f"No project provided and composition:{cid} not found"}

    profile_id = str(payload.get("profile") or _guess_profile(proj))
    prof = MIX_PROFILES.get(profile_id, MIX_PROFILES["dark_scifi_dnb"])
    tracks = [t for t in (proj.get("tracks") or []) if isinstance(t, dict)]
    before_snaps = [_track_snapshot(t) for t in tracks]

    vocal_tracks: list[dict[str, Any]] = []
    carved_tracks: list[dict[str, Any]] = []
    mid_competitors = {"strings", "piano", "pad", "arp", "vocoder"}
    carve_gain = _db_to_lin(-1.5)  # ~0.8414

    vocal_idx = 0
    for tr in tracks:
        role = classify_track_role(tr)
        if role == "vocal":
            # Lead vocal sits cleanly above mix: vol >= 0.92, hpHz 180-240, low SC 0.15-0.28
            new_vol = _round3(_clamp(max(_get_track_vol(tr), 0.94), 0.92, 1.0))
            tr["vol"] = new_vol
            cur_hp = _get_track_hp(tr)
            target_hp = _clamp(cur_hp if 180 <= cur_hp <= 240 else 210, 180, 240)
            _set_track_hp(tr, target_hp)
            cur_sc = _get_track_sc(tr)
            target_sc = _clamp(cur_sc if 0.15 <= cur_sc <= 0.28 else 0.20, 0.15, 0.28)
            _set_track_sc(tr, target_sc)
            tr["groupId"] = "bus_vocal"
            if vocal_idx == 0:
                _set_track_stage(tr, 0.50, max(0.80, _get_track_sy(tr)))
            else:
                sx_side = 0.40 if vocal_idx % 2 == 1 else 0.60
                _set_track_stage(tr, sx_side, 0.68)
            vocal_idx += 1
            vocal_tracks.append({"uid": tr.get("uid"), "name": tr.get("name"), "vol": new_vol, "hpHz": int(target_hp), "sc": _round3(target_sc)})

    # Only carve mids if vocals are present (or forced via payload.force=True)
    if vocal_tracks or payload.get("force"):
        side_toggle = -1
        for tr in tracks:
            role = classify_track_role(tr)
            if role in mid_competitors and not tr.get("mute"):
                old_v = _get_track_vol(tr)
                new_v = _round3(_clamp(old_v * carve_gain, 0.35, 0.84))
                tr["vol"] = new_v
                # Ensure clean HPF out of bass/chest mud
                min_hp = 180 if role != "piano" else 160
                if _get_track_hp(tr) < min_hp:
                    _set_track_hp(tr, min_hp)
                # Push competing mids gently wider out of center 0.50 vocal pocket
                sx = _get_track_sx(tr)
                if abs(sx - 0.50) < 0.14:
                    direction = -1 if sx < 0.50 else (1 if sx > 0.50 else side_toggle)
                    side_toggle *= -1
                    _set_track_stage(tr, 0.50 + direction * 0.18, min(0.62, _get_track_sy(tr)))
                carved_tracks.append({"uid": tr.get("uid"), "name": tr.get("name"), "role": role, "vol": new_v, "sx": tr.get("sx")})

    # Tune bus_vocal if present
    for g in (proj.get("groups") or []):
        if isinstance(g, dict) and g.get("id") == "bus_vocal":
            g["vol"] = _round3(max(float(g.get("vol", 0.96)), 0.96))
            g["hpHz"] = int(_clamp(float(g.get("hpHz", 200)), 180, 240))
            g["scDepth"] = _round3(_clamp(float(g.get("scDepth", 0.20)), 0.15, 0.28))

    _maybe_save_project(payload, ctx, proj, cid, from_state)
    diffs = _compute_track_diffs(before_snaps, tracks)
    return {
        "ok": True,
        "profile": prof["id"],
        "vocal_tracks": vocal_tracks,
        "carved_tracks": carved_tracks,
        "diff": diffs,
        "project": proj,
        "summary": f"Carved vocal pocket: {len(vocal_tracks)} vocal track(s) elevated, {len(carved_tracks)} mid track(s) pulled -1.5 dB & widened.",
    }


# ==================== FEATURE 50: AI MASTERING PRESET RECOMMENDER & APPLICATOR ====================

def ai_master_chain(payload: dict, ctx=None) -> dict:
    """Feature 50: Configures clean 3-band fx_groups (ZERO mid-band dist), <=0.10 silk tape & -1.4 dBFS true-peak ceiling."""
    proj, cid, from_state = _resolve_project(payload, ctx)
    if proj is None:
        return {"ok": False, "error": f"No project provided and composition:{cid} not found"}

    recommended = _guess_profile(proj)
    profile_id = str(payload.get("profile") or recommended)
    prof = MIX_PROFILES.get(profile_id, MIX_PROFILES["dark_scifi_dnb"])

    tape = _round3(_clamp(float(payload.get("tape_drive", prof["tape_drive"])), 0.0, 0.10))
    ceiling_db = round(_clamp(float(payload.get("limiter_ceiling_db", prof["limiter_ceiling_db"])), -3.0, -1.0), 2)
    width = _round3(_clamp(float(payload.get("stereo_width", prof["stereo_width"])), 0.90, 1.65))
    hall_wet = _round3(_clamp(float(payload.get("hall_wet", prof["hall_wet"])), 0.05, 0.56))
    hall_tone = int(_clamp(float(payload.get("hall_tone", prof["hall_tone"])), 4000, 15000))
    shimmer = _round3(_clamp(float(payload.get("shimmer_mix", prof["shimmer_mix"])), 0.0, 0.42))
    eq_lo, eq_mid, eq_hi = prof["mid_eq"]

    before_fx = copy.deepcopy(proj.get("fx_groups") or [])

    fx_groups = [
        {
            "id": "grp_sub_low",
            "name": f"Low Band (<250Hz) — Tight Mono Sub & Sidechain ({prof['name']})",
            "enabled": True,
            "mute": False,
            "solo": False,
            "gain": 0.92,
            "pan": 0.0,
            "band": "low",
            "fx": [
                {"id": "fx_sc_low", "kind": "sidechain", "enabled": True, "p1": _round3(prof["low_sc_depth"]), "p2": int(prof["sc_release_ms"]), "p3": 1.0, "mix": 1.0},
                {"id": "fx_cmp_low", "kind": "comp", "enabled": True, "p1": -14.0, "p2": 3.2, "p3": 1.02, "mix": 1.0},
            ],
        },
        {
            "id": "grp_mid_clean",
            "name": f"Mid Band (250–3.2kHz) — Pristine Clarity Hall & EQ (Zero Harsh Dist)",
            "enabled": True,
            "mute": False,
            "solo": False,
            "gain": 0.86,
            "pan": 0.0,
            "band": "mid",
            "fx": [
                {"id": "fx_hall_mid", "kind": "hall", "enabled": True, "p1": hall_wet, "p2": hall_tone, "p3": int(prof["hall_pre_ms"]), "mix": 1.0, "ir": prof["hall_ir"]},
                {"id": "fx_eq_mid", "kind": "eq3", "enabled": True, "p1": eq_lo, "p2": eq_mid, "p3": eq_hi, "mix": 1.0},
            ],
        },
        {
            "id": "grp_high_air",
            "name": f"High Air (>3.2kHz) — Wide Silk Tape ({tape:.2f}) & {ceiling_db:.1f} dBFS True-Peak Limiter",
            "enabled": True,
            "mute": False,
            "solo": False,
            "gain": 0.84,
            "pan": 0.0,
            "band": "high",
            "fx": [
                {"id": "fx_spat_hi", "kind": "spatial", "enabled": True, "p1": width, "p2": _round3(prof["stage_depth"]), "p3": 0.28, "mix": 1.0},
                {"id": "fx_shim_hi", "kind": "shimmer", "enabled": shimmer > 0.02, "p1": 5800, "p2": 0.45, "p3": 0, "mix": shimmer},
                {"id": "fx_mast_hi", "kind": "master", "enabled": True, "p1": tape, "p2": ceiling_db, "p3": 0.90, "mix": 1.0},
            ],
        },
    ]

    spatial = dict(proj.get("spatial") or {})
    spatial.update({
        "ir": prof["hall_ir"],
        "revWet": hall_wet,
        "preDelayMs": int(prof["hall_pre_ms"]),
        "hallTone": hall_tone,
        "stageDepth": _round3(prof["stage_depth"]),
        "stereoWidth": width,
        "tapeDrive": tape,
        "masterVol": 0.90,
    })

    proj["fx_groups"] = fx_groups
    proj["spatial"] = spatial

    _maybe_save_project(payload, ctx, proj, cid, from_state)
    return {
        "ok": True,
        "profile": prof["id"],
        "recommended_profile": recommended,
        "fx_groups": fx_groups,
        "spatial": spatial,
        "before_fx_group_count": len(before_fx),
        "after_fx_group_count": len(fx_groups),
        "project": proj,
        "summary": f"Applied clean 3-band '{prof['name']}' master chain (zero mid-band dist, silk tape {tape:.2f}, limiter {ceiling_db:.1f} dBFS, width {width:.2f}).",
    }


# ==================== FEATURE 44: AI PER-TRACK AUTO-MIX OP ====================

def ai_mix_track(payload: dict, ctx=None) -> dict:
    """Feature 44: Sets optimal volume, HPF, LPF, sidechain, stage pan & group bus for a single track by role."""
    profile_id = str(payload.get("profile") or "dark_scifi_dnb")
    prof = MIX_PROFILES.get(profile_id, MIX_PROFILES["dark_scifi_dnb"])

    proj = None
    cid = _slug(str(payload.get("composition_id") or payload.get("id") or "active"), "active")
    from_state = False
    track = payload.get("track")

    if not isinstance(track, dict):
        proj, cid, from_state = _resolve_project(payload, ctx)
        if proj is None:
            return {"ok": False, "error": "Provide `track` dict or `project`/`composition_id` with `track_uid`/`track_index`"}
        tracks = proj.get("tracks") or []
        tuid = payload.get("track_uid") or payload.get("uid")
        tidx = payload.get("track_index")
        if tuid is not None:
            for t in tracks:
                if isinstance(t, dict) and str(t.get("uid")) == str(tuid):
                    track = t
                    break
        elif tidx is not None and isinstance(tidx, int) and 0 <= tidx < len(tracks):
            track = tracks[tidx]
        if not isinstance(track, dict):
            return {"ok": False, "error": f"Track not found (uid={tuid}, index={tidx})"}
    else:
        track = copy.deepcopy(track)

    before = _track_snapshot(track)
    role = str(payload.get("role") or "").lower().strip()
    if role not in CANONICAL_ROLES:
        role = classify_track_role(track)

    cfg = prof["roles"].get(role, prof["roles"]["fx"])
    track["vol"] = _round3(cfg["vol"])
    _set_track_hp(track, cfg["hpHz"])
    track["lowpassHz"] = int(cfg["lpHz"])
    _set_track_sc(track, cfg["sc"])
    track["sidechainTrigger"] = (role == "kick")
    _set_track_stage(track, cfg["sx"], cfg["sy"])
    track["groupId"] = ROLE_TO_BUS.get(role, "bus_synth")

    after = _track_snapshot(track)
    changes = {k: {"before": before.get(k), "after": after.get(k)} for k in ("vol", "hpHz", "lpHz", "sc", "sx", "sy", "pan", "groupId", "sidechainTrigger") if before.get(k) != after.get(k)}

    if proj is not None:
        _maybe_save_project(payload, ctx, proj, cid, from_state)

    return {
        "ok": True,
        "role": role,
        "profile": prof["id"],
        "track": track,
        "before": before,
        "after": after,
        "diff": changes,
        "project": proj,
        "summary": f"Auto-mixed '{after['name']}' as [{role}] ({prof['name']}): vol {after['vol']}, HP {after['hpHz']}Hz, SC {int(after['sc']*100)}%, sx {after['sx']}.",
    }


# ==================== FEATURE 42: ONE-CLICK AI AUTO-MIX ENGINE ====================

def ai_mix_project(payload: dict, ctx=None) -> dict:
    """Feature 42: Full One-Click AI Auto-Mix Engine with before/after score, diff & safety verification."""
    proj, cid, from_state = _resolve_project(payload, ctx)
    if proj is None:
        return {"ok": False, "error": f"No project provided and composition:{cid} not found"}

    profile_id = str(payload.get("profile") or "dark_scifi_dnb")
    if profile_id not in MIX_PROFILES:
        profile_id = _guess_profile(proj)
    prof = MIX_PROFILES[profile_id]

    before_report = analyze_mix({"project": proj}, ctx)
    before_score = before_report["scores"]
    tracks = [t for t in (proj.get("tracks") or []) if isinstance(t, dict)]
    before_snaps = [_track_snapshot(t) for t in tracks]

    # Step 1: Ensure canonical buses with profile targets
    _ensure_groups(proj, prof)

    # Step 2: Role classification + per-track baseline HPF/LPF/vol/bus
    for tr in tracks:
        role = classify_track_role(tr)
        cfg = prof["roles"].get(role, prof["roles"]["fx"])
        tr["vol"] = _round3(cfg["vol"])
        _set_track_hp(tr, cfg["hpHz"])
        tr["lowpassHz"] = int(cfg["lpHz"])
        tr["groupId"] = ROLE_TO_BUS.get(role, "bus_synth")

    # Step 3: Stereo stage & depth orchestration (Feature 48)
    stage_res = auto_stage_pan({"project": proj, "profile": prof["id"], "save": False}, ctx)
    proj = stage_res["project"]

    # Step 4: Sidechain routing assistant (Feature 46)
    sc_res = auto_wire_sidechain({"project": proj, "profile": prof["id"], "save": False}, ctx)
    proj = sc_res["project"]

    # Step 5: Vocal pocket carving (Feature 49)
    voc_res = carve_vocal_pocket({"project": proj, "profile": prof["id"], "save": False}, ctx)
    proj = voc_res["project"]

    # Step 6: Clean 3-band mastering chain (Feature 50)
    mast_res = ai_master_chain({"project": proj, "profile": prof["id"], "save": False}, ctx)
    proj = mast_res["project"]

    # Step 7: Gain-staging auto-normalizer to profile headroom target (Feature 47)
    gs_res = auto_gain_stage(
        {"project": proj, "target_headroom_db": prof["target_headroom_db"], "save": False},
        ctx,
    )
    proj = gs_res["project"]

    # Final diagnostics & safety check
    after_report = analyze_mix({"project": proj}, ctx)
    after_score = after_report["scores"]
    safety = verify_mix_safety({"project": proj}, ctx)
    diffs = _compute_track_diffs(before_snaps, proj.get("tracks") or [])

    _maybe_save_project(payload, ctx, proj, cid, from_state)
    delta = after_score["overall"] - before_score["overall"]
    return {
        "ok": True,
        "profile": prof["id"],
        "profile_meta": {
            "id": prof["id"],
            "name": prof["name"],
            "icon": prof["icon"],
            "description": prof["description"],
        },
        "project": proj,
        "diff": diffs,
        "tracks_changed": len(diffs),
        "before_score": before_score,
        "after_score": after_score,
        "score_delta": delta,
        "before_issues": before_report["issue_count"],
        "after_issues": after_report["issue_count"],
        "safety": safety,
        "summary": (
            f"AI Auto-Mix ({prof['name']}): score {before_score['overall']} -> {after_score['overall']}/100 "
            f"({delta:+d}), {len(diffs)} tracks refined, headroom {after_report['metrics']['headroom_db']:+.1f} dBFS, "
            f"safety {'PASS' if safety['passed'] else 'WARN'}."
        ),
    }


# ==================== FEATURE 51: AI NATURAL-LANGUAGE MIX COMMAND PARSER ====================

def ai_mix_command(payload: dict, ctx=None) -> dict:
    """Feature 51: Parses plain-English mix instructions into deterministic, inspectable project mutations + diff."""
    proj, cid, from_state = _resolve_project(payload, ctx)
    if proj is None:
        return {"ok": False, "error": f"No project provided and composition:{cid} not found"}

    raw_cmd = str(payload.get("command") or payload.get("prompt") or "").strip()
    if not raw_cmd:
        return {"ok": False, "error": "Missing `command` string"}
    cmd = raw_cmd.lower()

    before_report = analyze_mix({"project": proj}, ctx)
    before_score = before_report["scores"]
    tracks = [t for t in (proj.get("tracks") or []) if isinstance(t, dict)]
    before_snaps = [_track_snapshot(t) for t in tracks]

    matched_intents: list[str] = []
    actions_taken: list[str] = []

    def _ensure_fx_groups() -> list[dict[str, Any]]:
        if not proj.get("fx_groups"):
            res = ai_master_chain({"project": proj, "save": False}, ctx)
            proj["fx_groups"] = res["fx_groups"]
            proj["spatial"] = res["spatial"]
        return proj["fx_groups"]

    # 0. Explicit profile switch / full auto-mix
    profile_aliases = {
        "dark_scifi_dnb": ("dark scifi", "dark sci-fi", "scifi dnb", "sci-fi dnb", "dark_scifi_dnb"),
        "cinematic_orchestra": ("cinematic", "orchestral mix", "film score", "cinematic_orchestra"),
        "neurofunk_club": ("neurofunk", "club mix", "club bass", "neurofunk_club"),
        "vocal_pop_edm": ("vocal pop", "pop edm", "radio mix", "vocal_pop_edm"),
        "ambient_cyberpunk": ("ambient", "cyberpunk", "blade runner", "ambient_cyberpunk"),
        "mastering_transparent": ("transparent", "reference master", "mastering_transparent"),
    }
    for pid, kws in profile_aliases.items():
        if any(k in cmd for k in kws):
            matched_intents.append(f"apply_profile:{pid}")
            r = ai_mix_project({"project": proj, "profile": pid, "save": False}, ctx)
            proj = r["project"]
            tracks = proj.get("tracks") or []
            actions_taken.append(f"Applied '{MIX_PROFILES[pid]['name']}' AI profile")
            break

    if any(k in cmd for k in ("auto mix", "automix", "fix everything", "mix this", "full mix")) and not matched_intents:
        matched_intents.append("auto_mix")
        r = ai_mix_project({"project": proj, "profile": _guess_profile(proj), "save": False}, ctx)
        proj = r["project"]
        tracks = proj.get("tracks") or []
        actions_taken.append("Executed full One-Click AI Auto-Mix")

    # 1. Dark / bass focus ("more dark focus on the bass", "heavier bass", "more sub", "darker")
    if any(k in cmd for k in ("dark", "bass focus", "focus on the bass", "heavier bass", "more bass", "more sub", "more reese")):
        matched_intents.append("dark_bass_focus")
        for tr in tracks:
            role = classify_track_role(tr)
            if role in ("sub", "reese"):
                tr["vol"] = _round3(_clamp(_get_track_vol(tr) * 1.12, 0.78, 1.0))
                _set_track_stage(tr, 0.50, max(0.88, _get_track_sy(tr)))
                if "cutoff" in tr:
                    tr["cutoff"] = int(_clamp(float(tr["cutoff"]) * 0.88, 280, 3200))
            elif role in ("pad", "strings", "arp"):
                tr["vol"] = _round3(_clamp(_get_track_vol(tr) * 0.88, 0.36, 0.82))
                _set_track_hp(tr, max(_get_track_hp(tr), 220))
                tr["lowpassHz"] = int(min(float(tr.get("lowpassHz", 14000)), 9800))
        fgs = _ensure_fx_groups()
        for fg in fgs:
            if fg.get("band") == "low":
                fg["gain"] = _round3(_clamp(float(fg.get("gain", 0.92)) + 0.05, 0.75, 1.0))
            elif fg.get("band") == "mid":
                for fx in (fg.get("fx") or []):
                    if fx.get("kind") == "hall":
                        fx["p2"] = int(min(float(fx.get("p2", 10000)), 8600))
            elif fg.get("band") == "high":
                fg["gain"] = _round3(_clamp(float(fg.get("gain", 0.84)) - 0.06, 0.65, 0.95))
        spatial = proj.setdefault("spatial", {})
        spatial["hallTone"] = int(min(float(spatial.get("hallTone", 10000)), 8600))
        actions_taken.append("Boosted mono Sub/Reese focus (+12%), carved mids >=220Hz, darkened hall & high band")

    # 2. Louder / clearer vocals ("louder vocals", "more vocal", "bring voice forward", "vocal clarity")
    if any(k in cmd for k in ("vocal", "voice", "vox", "singing", "lyrics", "choir")):
        if any(k in cmd for k in ("quieter", "less vocal", "lower vocal", "softer vocal")):
            matched_intents.append("softer_vocals")
            for tr in tracks:
                if classify_track_role(tr) in ("vocal", "vocoder"):
                    tr["vol"] = _round3(_clamp(_get_track_vol(tr) * 0.85, 0.45, 0.95))
            actions_taken.append("Pulled vocal/vocoder tracks back by -1.4 dB")
        else:
            matched_intents.append("louder_vocals")
            voc_res = carve_vocal_pocket({"project": proj, "save": False, "force": True}, ctx)
            proj = voc_res["project"]
            tracks = proj.get("tracks") or []
            for tr in tracks:
                if classify_track_role(tr) == "vocal":
                    tr["vol"] = _round3(_clamp(max(_get_track_vol(tr) * 1.06, 0.95), 0.92, 1.0))
            actions_taken.append("Carved vocal pocket (vocals >=0.95, HP 180-240Hz, low SC) & ducked competing mids -1.5 dB")

    # 3. Tighter DnB kick / punchier drums
    if any(k in cmd for k in ("kick", "dnb", "punch", "tighter drum", "punchier")):
        matched_intents.append("tighter_dnb_kick")
        for tr in tracks:
            role = classify_track_role(tr)
            if role == "kick":
                tr["vol"] = _round3(_clamp(max(_get_track_vol(tr) * 1.08, 0.96), 0.88, 1.0))
                tr["release"] = _round3(min(float(tr.get("release", 0.34)), 0.24))
                _set_track_hp(tr, 28)
                tr["sidechainTrigger"] = True
                _set_track_sc(tr, 0.0)
                _set_track_stage(tr, 0.50, 0.96)
            elif role in ("sub", "reese"):
                _set_track_sc(tr, max(_get_track_sc(tr), 0.86))
        fgs = _ensure_fx_groups()
        for fg in fgs:
            if fg.get("band") == "low":
                for fx in (fg.get("fx") or []):
                    if fx.get("kind") == "sidechain":
                        fx["p1"] = _round3(max(float(fx.get("p1", 0.82)), 0.86))
                        fx["p2"] = 145
        actions_taken.append("Tightened DnB kick (release 0.24s, HP 28Hz, center front) & snapped sidechain release to 145ms")

    # 4. Wider orchestra / wider stereo
    if any(k in cmd for k in ("wider", "wide", "stereo", "spacious", "bigger stage")):
        matched_intents.append("wider_stereo")
        orch_only = "orchestra" in cmd or "string" in cmd
        for tr in tracks:
            role = classify_track_role(tr)
            if role in ("kick", "sub", "reese", "snare", "vocal"):
                continue
            if orch_only and role not in ("strings", "piano", "pad"):
                continue
            sx = _get_track_sx(tr)
            delta = sx - 0.50
            if abs(delta) < 0.08:
                delta = 0.24 if (hash(str(tr.get("uid"))) % 2 == 0) else -0.24
            else:
                delta = _clamp(delta * 1.38, -0.40, 0.40)
            _set_track_stage(tr, 0.50 + delta, _get_track_sy(tr))
        fgs = _ensure_fx_groups()
        for fg in fgs:
            if fg.get("band") == "high":
                for fx in (fg.get("fx") or []):
                    if fx.get("kind") == "spatial":
                        fx["p1"] = _round3(_clamp(float(fx.get("p1", 1.35)) + 0.16, 1.15, 1.62))
        spatial = proj.setdefault("spatial", {})
        spatial["stereoWidth"] = _round3(_clamp(float(spatial.get("stereoWidth", 1.35)) + 0.16, 1.15, 1.62))
        actions_taken.append("Widened orchestral/melodic stereo placement & boosted high-air stage width while keeping bass mono")

    # 5. Less reverb / drier
    if any(k in cmd for k in ("less reverb", "drier", "dry", "less hall", "less wet", "tighter room")):
        matched_intents.append("less_reverb")
        fgs = _ensure_fx_groups()
        for fg in fgs:
            for fx in (fg.get("fx") or []):
                if fx.get("kind") == "hall":
                    fx["p1"] = _round3(_clamp(float(fx.get("p1", 0.36)) * 0.58, 0.08, 0.30))
                elif fx.get("kind") == "shimmer":
                    fx["mix"] = _round3(_clamp(float(fx.get("mix", 0.24)) * 0.50, 0.0, 0.16))
        spatial = proj.setdefault("spatial", {})
        spatial["revWet"] = _round3(_clamp(float(spatial.get("revWet", 0.36)) * 0.58, 0.08, 0.30))
        actions_taken.append("Reduced Concert Hall reverb wet by ~42% and trimmed high shimmer for tighter clarity")

    # 6. More reverb / lush space
    elif any(k in cmd for k in ("more reverb", "bigger hall", "lush", "cathedral", "more space")):
        matched_intents.append("more_reverb")
        fgs = _ensure_fx_groups()
        for fg in fgs:
            for fx in (fg.get("fx") or []):
                if fx.get("kind") == "hall":
                    fx["p1"] = _round3(_clamp(float(fx.get("p1", 0.34)) + 0.14, 0.25, 0.54))
                elif fx.get("kind") == "shimmer":
                    fx["enabled"] = True
                    fx["mix"] = _round3(_clamp(float(fx.get("mix", 0.20)) + 0.10, 0.12, 0.38))
        spatial = proj.setdefault("spatial", {})
        spatial["revWet"] = _round3(_clamp(float(spatial.get("revWet", 0.34)) + 0.14, 0.25, 0.54))
        actions_taken.append("Increased Concert Hall wet & shimmer tail (capped safely <= 54%)")

    # 7. Fix distortion / clipping / harshness
    if any(k in cmd for k in ("fix distortion", "distortion", "harsh", "clip", "clean", "mud", "fix mix", "crackl")):
        matched_intents.append("fix_distortion")
        fgs = _ensure_fx_groups()
        removed_dist = 0
        for fg in fgs:
            if fg.get("band") in ("mid", "full", ""):
                new_fx = []
                for fx in (fg.get("fx") or []):
                    if isinstance(fx, dict) and fx.get("kind") == "dist":
                        removed_dist += 1
                        continue
                    new_fx.append(fx)
                fg["fx"] = new_fx
            for fx in (fg.get("fx") or []):
                if isinstance(fx, dict) and fx.get("kind") == "master":
                    fx["p1"] = _round3(min(float(fx.get("p1", 0.08)), 0.08))
                    fx["p2"] = round(min(float(fx.get("p2", -1.4)), -1.4), 2)
        spatial = proj.setdefault("spatial", {})
        spatial["tapeDrive"] = _round3(min(float(spatial.get("tapeDrive", 0.08)), 0.08))
        # High-pass muddy non-bass tracks
        for tr in tracks:
            role = classify_track_role(tr)
            if role not in ("sub", "kick", "reese") and _get_track_hp(tr) < 130:
                _set_track_hp(tr, 180 if role != "piano" else 140)
        gs_res = auto_gain_stage({"project": proj, "target_headroom_db": -6.0, "save": False}, ctx)
        proj = gs_res["project"]
        tracks = proj.get("tracks") or []
        actions_taken.append(f"Removed {removed_dist} mid-band dist module(s), clamped tape <=0.08, limiter -1.4 dBFS, gain-staged to -6 dBFS")

    # 8. Sidechain pump up or down
    if any(k in cmd for k in ("sidechain", "pump", "duck")):
        if any(k in cmd for k in ("less sidechain", "less pump", "gentle sidechain", "softer pump", "no sidechain")):
            matched_intents.append("less_sidechain")
            for tr in tracks:
                _set_track_sc(tr, _get_track_sc(tr) * 0.55)
            for fg in _ensure_fx_groups():
                if fg.get("band") == "low":
                    for fx in (fg.get("fx") or []):
                        if fx.get("kind") == "sidechain":
                            fx["p1"] = _round3(_clamp(float(fx.get("p1", 0.70)) * 0.60, 0.15, 0.55))
            actions_taken.append("Reduced sidechain ducking depths by 45% for smoother flow")
        else:
            matched_intents.append("more_sidechain_pump")
            for tr in tracks:
                role = classify_track_role(tr)
                if role == "kick":
                    tr["sidechainTrigger"] = True
                    _set_track_sc(tr, 0.0)
                elif role == "vocal":
                    _set_track_sc(tr, _clamp(_get_track_sc(tr) + 0.05, 0.18, 0.28))
                elif role in ("reese", "sub", "pad", "strings", "arp", "vocoder"):
                    _set_track_sc(tr, _clamp(max(_get_track_sc(tr) + 0.16, 0.68), 0.50, 0.92))
            for fg in _ensure_fx_groups():
                if fg.get("band") == "low":
                    for fx in (fg.get("fx") or []):
                        if fx.get("kind") == "sidechain":
                            fx["enabled"] = True
                            fx["p1"] = _round3(_clamp(float(fx.get("p1", 0.80)) + 0.10, 0.75, 0.94))
            actions_taken.append("Increased rhythmic sidechain pump across Reese, Pads, Strings & Synths while protecting Lead Vocals")

    # 9. Brighter / more air
    if any(k in cmd for k in ("bright", "more air", "crisp", "sparkle", "presence")):
        matched_intents.append("brighter_air")
        fgs = _ensure_fx_groups()
        for fg in fgs:
            if fg.get("band") == "mid":
                for fx in (fg.get("fx") or []):
                    if fx.get("kind") == "eq3":
                        fx["p3"] = _round3(_clamp(float(fx.get("p3", 1.5)) + 1.2, -2.0, 4.5))
            elif fg.get("band") == "high":
                fg["gain"] = _round3(_clamp(float(fg.get("gain", 0.84)) + 0.06, 0.70, 0.98))
        spatial = proj.setdefault("spatial", {})
        spatial["hallTone"] = int(_clamp(float(spatial.get("hallTone", 10500)) + 1800, 6000, 14500))
        actions_taken.append("Added +1.2 dB silky air presence and opened hall tone filter")

    # 10. Mono bass / tighter low end
    if any(k in cmd for k in ("mono bass", "center bass", "tighter low", "clean low")):
        matched_intents.append("mono_bass")
        for tr in tracks:
            role = classify_track_role(tr)
            if role in ("sub", "kick", "reese"):
                _set_track_stage(tr, 0.50, _get_track_sy(tr))
            elif _get_track_hp(tr) < 160:
                _set_track_hp(tr, 180)
        actions_taken.append("Locked Sub/Kick/Reese to dead-center mono & high-passed non-bass tracks >=180Hz")

    # Fallback if no specific keyword matched -> smart auto-balance
    if not matched_intents:
        matched_intents.append("smart_balance_fallback")
        r = ai_mix_project({"project": proj, "profile": _guess_profile(proj), "save": False}, ctx)
        proj = r["project"]
        tracks = proj.get("tracks") or []
        actions_taken.append(f"No narrow keyword matched '{raw_cmd}' — applied smart AI Auto-Mix ({r['profile']})")

    after_report = analyze_mix({"project": proj}, ctx)
    after_score = after_report["scores"]
    diffs = _compute_track_diffs(before_snaps, proj.get("tracks") or [])
    _maybe_save_project(payload, ctx, proj, cid, from_state)

    return {
        "ok": True,
        "command": raw_cmd,
        "matched_intents": matched_intents,
        "actions_taken": actions_taken,
        "diff": diffs,
        "before_score": before_score,
        "after_score": after_score,
        "score_delta": after_score["overall"] - before_score["overall"],
        "project": proj,
        "summary": f"Executed '{raw_cmd}' ({', '.join(matched_intents)}): score {before_score['overall']} -> {after_score['overall']}/100.",
    }


# ==================== FEATURE 55: .CELL/ PROJECT VERSION HISTORY OPS ====================

def _version_prefix(cid: str) -> str:
    return f"version:{cid}:"


def _list_version_records(ctx: Any, cid: str) -> list[tuple[str, dict[str, Any]]]:
    pref = _version_prefix(cid)
    recs: list[tuple[str, dict[str, Any]]] = []
    for k in _state_keys(ctx):
        if k.startswith(pref):
            val = _state_get(ctx, k)
            if isinstance(val, dict):
                recs.append((k, val))
    recs.sort(key=lambda item: (float(item[1].get("created_ts", 0.0)), str(item[1].get("created_at", ""))), reverse=True)
    return recs


def save_version(payload: dict, ctx=None) -> dict:
    """Feature 55: Save bounded project snapshot in `.cell/` state (auto-prunes beyond 25 versions/project)."""
    proj, cid, _ = _resolve_project(payload, ctx)
    if proj is None:
        return {"ok": False, "error": f"No project provided and composition:{cid} not found"}
    if ctx is None or getattr(ctx, "state", None) is None:
        return {"ok": False, "error": "ctx.state is required to persist project versions"}

    now_ts = time.time()
    vid = _slug(str(payload.get("version_id") or f"v-{int(now_ts * 1000)}"), "v")
    label = str(payload.get("label") or f"Snapshot {time.strftime('%H:%M:%S')}")[:120]
    diag = analyze_mix({"project": proj}, ctx)

    record = {
        "version_id": vid,
        "composition_id": cid,
        "label": label,
        "author": str(payload.get("author") or getattr(ctx, "user_id", "leif"))[:64],
        "created_at": _now_iso(),
        "created_ts": now_ts,
        "track_count": len(proj.get("tracks") or []),
        "bpm": proj.get("bpm", 120),
        "mix_score": diag["scores"]["overall"] if diag.get("ok") else None,
        "engine_version": ENGINE_VERSION,
        "project": proj,
    }
    _state_put(ctx, f"{_version_prefix(cid)}{vid}", record)

    # Automatically prune oldest versions beyond MAX_VERSIONS_PER_PROJECT (25)
    prune_res = prune_versions({"composition_id": cid, "keep": MAX_VERSIONS_PER_PROJECT}, ctx)
    lite = {k: v for k, v in record.items() if k != "project"}
    return {
        "ok": True,
        "composition_id": cid,
        "version_id": vid,
        "version": lite,
        "kept": prune_res.get("kept", 1),
        "pruned_count": prune_res.get("pruned_count", 0),
        "max_versions": MAX_VERSIONS_PER_PROJECT,
    }


def list_versions(payload: dict, ctx=None) -> dict:
    """Feature 55: List newest-first project snapshots stored in `.cell/` state."""
    cid = _slug(str(payload.get("composition_id") or payload.get("id") or "active"), "active")
    include_project = bool(payload.get("include_project", False))
    recs = _list_version_records(ctx, cid)
    versions = []
    for _, rec in recs:
        versions.append(rec if include_project else {k: v for k, v in rec.items() if k != "project"})
    return {
        "ok": True,
        "composition_id": cid,
        "count": len(versions),
        "max_versions": MAX_VERSIONS_PER_PROJECT,
        "versions": versions,
    }


def restore_version(payload: dict, ctx=None) -> dict:
    """Feature 55: Restore a saved project version snapshot back into `composition:<id>`."""
    cid = _slug(str(payload.get("composition_id") or payload.get("id") or "active"), "active")
    vid = _slug(str(payload.get("version_id") or ""), "v")
    if not payload.get("version_id"):
        return {"ok": False, "error": "Missing `version_id`"}
    rec = _state_get(ctx, f"{_version_prefix(cid)}{vid}")
    if not isinstance(rec, dict) or not isinstance(rec.get("project"), dict):
        return {"ok": False, "error": f"Version not found: {cid}/{vid}"}

    restored = copy.deepcopy(rec["project"])
    restored["id"] = cid
    restored["restored_from_version"] = vid
    restored["updated_at"] = _now_iso()
    _state_put(ctx, f"composition:{cid}", restored)
    return {
        "ok": True,
        "composition_id": cid,
        "version_id": vid,
        "label": rec.get("label", ""),
        "track_count": len(restored.get("tracks") or []),
        "project": restored,
    }


def prune_versions(payload: dict, ctx=None) -> dict:
    """Feature 55: Enforce bounded storage by keeping at most `keep` (default 25) newest snapshots."""
    cid = _slug(str(payload.get("composition_id") or payload.get("id") or "active"), "active")
    keep = int(_clamp(int(payload.get("keep", MAX_VERSIONS_PER_PROJECT)), 1, MAX_VERSIONS_PER_PROJECT))
    recs = _list_version_records(ctx, cid)
    to_prune = recs[keep:]
    pruned_ids: list[str] = []
    for key, rec in to_prune:
        _state_delete(ctx, key)
        pruned_ids.append(str(rec.get("version_id") or key))
    return {
        "ok": True,
        "composition_id": cid,
        "kept": min(len(recs), keep),
        "pruned_count": len(pruned_ids),
        "pruned_ids": pruned_ids,
    }


# ==================== FEATURE 56: DYNAMIC AUDIO & VOCAL SAMPLE LIBRARY SCANNER ====================

def list_audio_samples(payload: dict, ctx=None) -> dict:
    """Feature 56: Dynamically scans samples/vocals/, samples/studio/, samples/orchestra/ & `.cell/audio_sample:*`."""
    samples_root = _resolve_samples_root()
    want_cat = str(payload.get("category") or "").strip().lower()
    q = str(payload.get("q") or "").strip().lower()
    expand_zones = bool(payload.get("expand_zones", False))

    found: list[dict[str, Any]] = []
    seen_urls: set[str] = set()

    # Load optional vocals manifest for friendly names
    vocal_manifest: dict[str, dict[str, Any]] = {}
    v_man_path = samples_root / "vocals" / "manifest.json"
    if v_man_path.is_file():
        try:
            raw_m = json.loads(v_man_path.read_text(encoding="utf-8"))
            for item in (raw_m.get("vocals") or []):
                if isinstance(item, dict) and item.get("file"):
                    vocal_manifest[str(item["file"])] = item
        except Exception:
            pass

    def _add_item(item: dict[str, Any]) -> None:
        url = item["url"]
        if url in seen_urls:
            return
        seen_urls.add(url)
        if want_cat and item["category"] != want_cat:
            return
        if q:
            hay = f"{item['id']} {item['name']} {item['category']} {' '.join(item.get('tags') or [])}".lower()
            if q not in hay:
                return
        found.append(item)

    # 1. Scan samples/vocals/ (including samples/vocals/user/)
    vocals_dir = samples_root / "vocals"
    if vocals_dir.is_dir():
        for root_dir, _, files in os.walk(vocals_dir, followlinks=True):
            for fname in sorted(files):
                fpath = Path(root_dir) / fname
                if fpath.suffix.lower() not in AUDIO_EXTS:
                    continue
                rel = fpath.relative_to(samples_root).as_posix()
                url = f"samples/{rel}"
                is_user = "/user/" in f"/{rel}" or rel.startswith("vocals/user/")
                meta = vocal_manifest.get(fname, {})
                st_size = fpath.stat().st_size if fpath.exists() else 0
                tags = ["vocals", fpath.suffix.lstrip(".").lower()]
                if is_user:
                    tags.append("user-upload")
                if "choir" in fname.lower():
                    tags.append("choir")
                if "drop" in fname.lower() or "narrator" in fname.lower():
                    tags.append("spoken")
                _add_item({
                    "id": str(meta.get("id") or _slug(fpath.stem, "vocal")),
                    "name": str(meta.get("name") or fpath.stem.replace("_", " ").replace("-", " ").title()),
                    "category": "user" if is_user else "vocals",
                    "url": url,
                    "bytes": st_size,
                    "duration_est": _estimate_audio_duration(fpath),
                    "tags": tags,
                    "source": "filesystem",
                })

    # 2. Scan samples/studio/ and samples/orchestra/
    for bank in ("studio", "orchestra"):
        bdir = samples_root / bank
        if not bdir.is_dir():
            continue
        for entry in sorted(bdir.iterdir(), key=lambda p: p.name.lower()):
            if entry.is_file() and entry.suffix.lower() in AUDIO_EXTS:
                rel = entry.relative_to(samples_root).as_posix()
                _add_item({
                    "id": _slug(f"{bank}-{entry.stem}", bank),
                    "name": f"{entry.stem.replace('_', ' ').replace('-', ' ').title()} ({bank.title()})",
                    "category": bank,
                    "url": f"samples/{rel}",
                    "bytes": entry.stat().st_size,
                    "duration_est": _estimate_audio_duration(entry),
                    "tags": [bank, entry.suffix.lstrip(".").lower()],
                    "source": "filesystem",
                })
            elif entry.is_dir():
                zone_files = sorted([f for f in entry.iterdir() if f.is_file() and f.suffix.lower() in AUDIO_EXTS], key=lambda p: p.name.lower())
                if not zone_files:
                    continue
                if expand_zones:
                    for zf in zone_files:
                        rel = zf.relative_to(samples_root).as_posix()
                        _add_item({
                            "id": _slug(f"{bank}-{entry.name}-{zf.stem}", bank),
                            "name": f"{entry.name.replace('_', ' ').replace('-', ' ').title()} — {zf.stem}",
                            "category": bank,
                            "url": f"samples/{rel}",
                            "bytes": zf.stat().st_size,
                            "duration_est": _estimate_audio_duration(zf),
                            "tags": [bank, entry.name.lower(), "zone"],
                            "source": "filesystem",
                        })
                else:
                    # Pick a pleasant representative note (C4/D4/A3/middle file)
                    rep = next((f for f in zone_files if f.stem.upper() in ("C4", "D4", "A3", "C3")), zone_files[len(zone_files) // 2])
                    rel = rep.relative_to(samples_root).as_posix()
                    total_bytes = sum(f.stat().st_size for f in zone_files)
                    _add_item({
                        "id": _slug(f"{bank}-{entry.name}", bank),
                        "name": f"{entry.name.replace('_', ' ').replace('-', ' ').title()} ({len(zone_files)} zones · {bank.title()})",
                        "category": bank,
                        "url": f"samples/{rel}",
                        "bytes": total_bytes,
                        "zone_count": len(zone_files),
                        "duration_est": _estimate_audio_duration(rep),
                        "tags": [bank, entry.name.lower(), "multi-zone", "instrument"],
                        "source": "filesystem",
                    })

    # 3. Merge user-uploaded `.cell/audio_sample:*` items
    for k in _state_keys(ctx):
        if not k.startswith("audio_sample:"):
            continue
        val = _state_get(ctx, k)
        if not isinstance(val, dict) or not val.get("url"):
            continue
        _add_item({
            "id": str(val.get("id") or k.split(":", 1)[1]),
            "name": str(val.get("name") or val.get("id") or "User Audio"),
            "category": str(val.get("category") or "user"),
            "url": str(val["url"]),
            "bytes": int(val.get("bytes", 0)),
            "duration_est": float(val.get("duration_est", 0.0)),
            "tags": list(val.get("tags") or ["user-upload", "vocals"]),
            "source": "cell_state",
            "uploaded_at": val.get("uploaded_at"),
        })

    categories: dict[str, int] = {}
    for s in found:
        categories[s["category"]] = categories.get(s["category"], 0) + 1

    return {
        "ok": True,
        "count": len(found),
        "categories": categories,
        "samples": found,
    }


# ==================== FEATURE 57: USER VOICE/AUDIO UPLOAD OP ====================

def _detect_audio_ext(raw: bytes, filename: str, mime_type: str) -> str | None:
    if len(raw) >= 12 and raw[:4] == b"RIFF" and raw[8:12] == b"WAVE":
        return ".wav"
    if len(raw) >= 4 and raw[:4] == b"\x1a\x45\xdf\xa3":
        return ".webm"
    if len(raw) >= 3 and (raw[:3] == b"ID3" or (raw[0] == 0xFF and (raw[1] & 0xE0) == 0xE0)):
        return ".mp3"
    if len(raw) >= 4 and raw[:4] == b"OggS":
        return ".ogg"
    if len(raw) >= 4 and raw[:4] == b"fLaC":
        return ".flac"
    ext = Path(filename or "").suffix.lower()
    if ext in (".wav", ".webm", ".mp3", ".ogg", ".m4a"):
        return ext
    mt = (mime_type or "").lower()
    if "wav" in mt:
        return ".wav"
    if "webm" in mt:
        return ".webm"
    if "mpeg" in mt or "mp3" in mt:
        return ".mp3"
    if "ogg" in mt:
        return ".ogg"
    return None


def upload_audio_sample(payload: dict, ctx=None) -> dict:
    """Feature 57: Safely decode base64 WAV/WebM/MP3 (<=12 MB), save into samples/vocals/user/ & register in ctx.state."""
    b64 = str(payload.get("data_b64") or payload.get("audio_b64") or payload.get("base64") or "").strip()
    if not b64:
        return {"ok": False, "error": "Missing `data_b64` audio payload"}

    mime_type = str(payload.get("mime_type") or "")
    if b64.startswith("data:") and "," in b64[:128]:
        header, b64 = b64.split(",", 1)
        if not mime_type and ";" in header:
            mime_type = header[5:].split(";", 1)[0]

    # Quick base64 pre-size check before decoding
    if len(b64) > int(MAX_AUDIO_UPLOAD_BYTES * 1.45):
        return {"ok": False, "error": f"Audio upload exceeds {MAX_AUDIO_UPLOAD_BYTES // (1024 * 1024)} MB cap"}

    try:
        raw = base64.b64decode(b64, validate=True)
    except Exception as exc:
        return {"ok": False, "error": f"Invalid base64 audio payload: {exc}"}

    if len(raw) == 0:
        return {"ok": False, "error": "Empty audio payload"}
    if len(raw) > MAX_AUDIO_UPLOAD_BYTES:
        return {"ok": False, "error": f"Audio upload ({len(raw)} bytes) exceeds 12 MB limit"}

    raw_name = str(payload.get("filename") or payload.get("name") or "user-voice.wav")
    ext = _detect_audio_ext(raw, raw_name, mime_type)
    if ext not in (".wav", ".webm", ".mp3", ".ogg"):
        return {"ok": False, "error": "Unsupported audio format: expected WAV, WebM, MP3, or OGG"}

    stem_slug = _slug(Path(raw_name).stem, "voice")
    short_hash = hashlib.sha256(raw).hexdigest()[:8]
    sid = f"{stem_slug}-{short_hash}"
    safe_filename = f"{sid}{ext}"

    samples_root = _resolve_samples_root()
    user_dir = samples_root / "vocals" / "user"
    user_dir.mkdir(parents=True, exist_ok=True)
    dest = (user_dir / safe_filename).resolve()

    # Path traversal safety guard
    if user_dir.resolve() not in dest.parents:
        return {"ok": False, "error": "Invalid destination filename"}

    dest.write_bytes(raw)
    dur_est = _estimate_audio_duration(dest)
    url = f"samples/vocals/user/{safe_filename}"

    tags = [str(t)[:24] for t in (payload.get("tags") or [])][:10]
    for base_tag in ("user-upload", "vocals", ext.lstrip(".")):
        if base_tag not in tags:
            tags.append(base_tag)

    doc = {
        "id": sid,
        "name": str(payload.get("name") or stem_slug.replace("-", " ").title())[:96],
        "category": str(payload.get("category") or "user")[:32],
        "url": url,
        "filename": safe_filename,
        "bytes": len(raw),
        "sha256": hashlib.sha256(raw).hexdigest(),
        "duration_est": dur_est,
        "tags": tags,
        "author": str(getattr(ctx, "user_id", "leif")),
        "uploaded_at": _now_iso(),
    }
    _state_put(ctx, f"audio_sample:{sid}", doc)
    return {
        "ok": True,
        "id": sid,
        "name": doc["name"],
        "url": url,
        "bytes": len(raw),
        "duration_est": dur_est,
        "category": doc["category"],
        "tags": tags,
        "sample": doc,
    }


# ==================== FEATURE 58: AI STEM LOUDNESS TARGET PLANNER ====================

def compute_stem_targets(payload: dict, ctx=None) -> dict:
    """Feature 58: Outputs target LUFS/dB budgets per canonical bus (bus_bass, bus_drums, bus_vocal, bus_orch, bus_synth)."""
    proj, cid, _ = _resolve_project(payload, ctx)
    profile_id = str(payload.get("profile") or (_guess_profile(proj) if proj else "dark_scifi_dnb"))
    prof = MIX_PROFILES.get(profile_id, MIX_PROFILES["dark_scifi_dnb"])

    tracks = [t for t in ((proj or {}).get("tracks") or []) if isinstance(t, dict) and not t.get("mute")]
    groups_by_id = {g.get("id"): g for g in ((proj or {}).get("groups") or []) if isinstance(g, dict) and g.get("id")}

    bus_tracks: dict[str, list[dict[str, Any]]] = {bid: [] for bid in BUS_METADATA}
    for tr in tracks:
        role = classify_track_role(tr)
        bid = str(tr.get("groupId") or ROLE_TO_BUS.get(role, "bus_synth"))
        if bid not in bus_tracks:
            bid = ROLE_TO_BUS.get(role, "bus_synth")
        bus_tracks[bid].append({"uid": tr.get("uid"), "name": tr.get("name"), "role": role, "vol": _round3(_get_track_vol(tr))})

    stems: dict[str, dict[str, Any]] = {}
    for bid, meta in BUS_METADATA.items():
        tgt = prof["bus_targets"][bid]
        cur_g = groups_by_id.get(bid)
        cur_vol = _round3(float(cur_g.get("vol", 1.0))) if cur_g else 1.0
        mapped = bus_tracks[bid]
        # Estimate stem current relative loudness vs target
        rms = math.sqrt(sum(t["vol"] ** 2 for t in mapped)) * cur_vol if mapped else 0.0
        est_lufs = round(-16.0 + _lin_to_db(rms, -30.0), 1) if mapped else None
        delta_db = round(tgt["lufs"] - est_lufs, 1) if est_lufs is not None else 0.0
        stems[bid] = {
            "bus_id": bid,
            "name": meta["name"],
            "color": meta["col"],
            "target_lufs": tgt["lufs"],
            "target_peak_db": tgt["peak_db"],
            "target_vol": tgt["vol"],
            "target_hpHz": tgt["hpHz"],
            "target_scDepth": tgt["scDepth"],
            "target_width": tgt["width"],
            "current_bus_vol": cur_vol,
            "estimated_lufs": est_lufs,
            "recommended_trim_db": delta_db,
            "track_count": len(mapped),
            "tracks": mapped,
        }

    return {
        "ok": True,
        "composition_id": cid,
        "profile": prof["id"],
        "master_target": {
            "integrated_lufs": prof["master_lufs_target"],
            "true_peak_db": prof["limiter_ceiling_db"],
            "headroom_target_db": prof["target_headroom_db"],
            "crest_target_db": round(abs(prof["master_lufs_target"] - prof["limiter_ceiling_db"]), 1),
        },
        "stems": stems,
    }


# ==================== FEATURE 60: AUTOMATED MIX REGRESSION GUARD ====================

def verify_mix_safety(payload: dict, ctx=None) -> dict:
    """Feature 60: Asserts zero mid-band distortion, limiter <= -1.0 dBFS, sub mono safety & balanced headroom."""
    proj, cid, _ = _resolve_project(payload, ctx)
    if proj is None:
        return {"ok": False, "error": f"No project provided and composition:{cid} not found"}

    diag = analyze_mix({"project": proj}, ctx)
    metrics = diag["metrics"]
    tracks_cls = [t for t in diag["tracks_classified"] if not t["muted"]]

    checks: list[dict[str, Any]] = []

    # 1. Zero mid-band distortion
    c1_pass = not bool(metrics["mid_band_dist_detected"])
    checks.append({
        "id": "no_mid_band_distortion",
        "name": "Zero Mid-Band Distortion",
        "passed": c1_pass,
        "severity": "critical",
        "actual": "dist_found" if not c1_pass else "clean",
        "expected": "zero enabled dist snapins in mid band",
        "detail": "Clean mid-band chain with zero harsh distortion." if c1_pass else "Remove enabled `dist` from mid-band fx_groups.",
    })

    # 2. Valid limiter ceiling <= -1.0 dBFS & silk tape <= 0.14
    lim = metrics["limiter_ceiling_db"]
    tape = metrics["tape_drive"]
    c2_pass = (lim is not None and -6.0 <= lim <= -1.0) and (tape <= 0.14)
    checks.append({
        "id": "valid_limiter_ceiling",
        "name": "True-Peak Limiter & Silk Tape Safety",
        "passed": c2_pass,
        "severity": "critical",
        "actual": {"limiter_ceiling_db": lim, "tape_drive": tape},
        "expected": {"limiter_ceiling_db": "<= -1.0 dBFS", "tape_drive": "<= 0.14"},
        "detail": f"Limiter {lim} dBFS, tape {tape:.2f}." if c2_pass else f"Limiter ({lim}) must be <= -1.0 dBFS and tape ({tape:.2f}) <= 0.14.",
    })

    # 3. Sub mono safety
    off_center_sub = [
        t for t in tracks_cls
        if t["role"] in ("sub", "kick", "reese") and (abs(t["sx"] - 0.5) > 0.06 or abs(t["pan"]) > 0.12)
    ]
    c3_pass = len(off_center_sub) == 0
    checks.append({
        "id": "sub_mono_safety",
        "name": "Sub / Kick / Reese Mono Center Safety",
        "passed": c3_pass,
        "severity": "critical",
        "actual": [t["name"] for t in off_center_sub] if off_center_sub else "centered",
        "expected": "all sub/kick/reese tracks at sx=0.50, pan=0",
        "detail": "All low-end foundations centered cleanly." if c3_pass else f"Center low-end tracks: {', '.join(t['name'] for t in off_center_sub)}.",
    })

    # 4. Balanced summing headroom
    hr = metrics["headroom_db"]
    active_n = metrics["active_tracks"]
    c4_pass = True if active_n == 0 else (-16.0 <= hr <= -2.5)
    checks.append({
        "id": "balanced_headroom",
        "name": "Balanced Summing Headroom",
        "passed": c4_pass,
        "severity": "critical",
        "actual": f"{hr:+.2f} dBFS ({active_n} active tracks)",
        "expected": "-16.0 to -2.5 dBFS (ideal -6.0 dBFS)",
        "detail": f"Headroom {hr:+.2f} dBFS within safe window." if c4_pass else f"Headroom {hr:+.2f} dBFS is outside safe range.",
    })

    # 5. Sub-clash warning check (non-blocking if <= 1)
    unfilt = metrics["unfiltered_non_bass_count"]
    c5_pass = unfilt <= 1
    checks.append({
        "id": "sub_hpf_hygiene",
        "name": "Non-Bass Sub-Frequency HPF Hygiene",
        "passed": c5_pass,
        "severity": "warning",
        "actual": f"{unfilt} unfiltered non-bass track(s)",
        "expected": "<= 1 unfiltered non-bass track",
        "detail": "Clean low-end separation across non-bass tracks." if c5_pass else f"{unfilt} non-bass tracks lack >=110 Hz HPF.",
    })

    failures = [c for c in checks if not c["passed"] and c["severity"] == "critical"]
    warnings = [c for c in checks if not c["passed"] and c["severity"] != "critical"]
    passed = len(failures) == 0

    return {
        "ok": True,
        "passed": passed,
        "composition_id": cid,
        "score": diag["scores"]["overall"],
        "checks": checks,
        "failures": failures,
        "warnings": warnings,
        "summary": f"Mix Safety Guard: {'PASS' if passed else 'FAIL'} ({len(checks) - len(failures) - len(warnings)}/{len(checks)} clean, {len(failures)} critical failure(s)).",
    }


# ==================== FEATURE 59: AGENT-FRIENDLY MIX AUDIT JSON EXPORT ====================

def export_mix_report_json(payload: dict, ctx=None) -> dict:
    """Feature 59: Clean structured JSON mix audit report for CLI / AI agent automation."""
    proj, cid, _ = _resolve_project(payload, ctx)
    if proj is None:
        return {"ok": False, "error": f"No project provided and composition:{cid} not found"}

    profile_id = str(payload.get("profile") or _guess_profile(proj))
    diag = analyze_mix({"project": proj}, ctx)
    stems = compute_stem_targets({"project": proj, "profile": profile_id}, ctx)
    safety = verify_mix_safety({"project": proj}, ctx)

    report = {
        "schema": MIX_AUDIT_SCHEMA,
        "engine_version": ENGINE_VERSION,
        "generated_at": _now_iso(),
        "composition": {
            "id": cid,
            "name": proj.get("name") or cid,
            "bpm": proj.get("bpm", 120),
            "bars": proj.get("bars", 8),
            "scale": proj.get("scale", "minor"),
            "rootKey": proj.get("rootKey", 2),
        },
        "profile_evaluated": profile_id,
        "scores": diag["scores"],
        "metrics": diag["metrics"],
        "safety": {
            "passed": safety["passed"],
            "failure_count": len(safety["failures"]),
            "warning_count": len(safety["warnings"]),
            "checks": safety["checks"],
        },
        "issues": diag["issues"],
        "recommendations": diag["recommendations"],
        "stem_targets": stems["stems"],
        "master_target": stems["master_target"],
        "tracks": diag["tracks_classified"],
    }

    return {
        "ok": True,
        "schema": MIX_AUDIT_SCHEMA,
        "report": report,
        "json_text": json.dumps(report, indent=2),
    }


def list_mix_profiles(payload: dict, ctx=None) -> dict:
    """Helper op returning the 6 genre-aware AI mixing profiles (Feature 43)."""
    return {
        "ok": True,
        "count": len(MIX_PROFILES),
        "profiles": list(MIX_PROFILES.values()),
    }


# ==================== OPS_MAP REGISTRY FOR `daw-cell/cell.py` ====================

OPS_MAP: dict[str, Any] = {
    "analyze_mix": analyze_mix,
    "score_mix": score_mix,
    "ai_mix_project": ai_mix_project,
    "ai_mix_track": ai_mix_track,
    "list_mix_profiles": list_mix_profiles,
    "auto_wire_sidechain": auto_wire_sidechain,
    "auto_gain_stage": auto_gain_stage,
    "auto_stage_pan": auto_stage_pan,
    "carve_vocal_pocket": carve_vocal_pocket,
    "ai_master_chain": ai_master_chain,
    "ai_mix_command": ai_mix_command,
    "save_version": save_version,
    "list_versions": list_versions,
    "restore_version": restore_version,
    "prune_versions": prune_versions,
    "list_audio_samples": list_audio_samples,
    "upload_audio_sample": upload_audio_sample,
    "compute_stem_targets": compute_stem_targets,
    "export_mix_report_json": export_mix_report_json,
    "verify_mix_safety": verify_mix_safety,
}
