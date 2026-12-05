//! `aether-compose` — Universal Pure-Rust 3D/2D Song & Soundscape Composition CLI for AI Agents & Humans!
//!
//! Zero external crate dependencies: parses declarative JSON song/soundscape specs, renders directly through
//! the full Aetherplant DSP engine (12 multi-engine tracks + 2D/3D spatialization + Bode FreqShifter +
//! Auto-Tune + 3x FFT Convolution Reverb + Cosmic Shimmer + 3-Band Auto-Mixer + Lookahead Limiter) into
//! studio-grade 48 kHz 16-bit Stereo PCM WAV + machine-readable acoustic QA telemetry!
//!
//! Usage:
//!   aether-compose list
//!   aether-compose preset dreadnought -o battle.wav --stats
//!   aether-compose dump-preset forest > my-forest.json
//!   aether-compose render my-forest.json -o my-forest.wav --stats

use std::env;
use std::fs::{self, File};
use std::io::Write;
use std::time::Instant;

use aether_ship::{
    AetherShipEngine, P_CONV_IR_OVERRIDE, P_CONV_ROOM_MIX, P_FX_MOD_DEPTH, P_FX_SHIMMER,
    P_FX_TAPE_DRIVE, P_FX_WIDTH, P_MASTER_VOL, P_METAL_MIX, P_SCENE_MODE, P_SPACE_MIX,
};

// ---------------- Minimal Zero-Dep Recursive Descent JSON Parser ----------------
#[derive(Debug, Clone)]
enum JVal {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<JVal>),
    Obj(Vec<(String, JVal)>),
}

impl JVal {
    fn get(&self, key: &str) -> Option<&JVal> {
        if let JVal::Obj(pairs) = self {
            for (k, v) in pairs {
                if k == key { return Some(v); }
            }
        }
        None
    }
    fn as_f32(&self, def: f32) -> f32 {
        match self {
            JVal::Num(n) => *n as f32,
            JVal::Bool(b) => if *b { 1.0 } else { 0.0 },
            _ => def,
        }
    }
    fn as_u32(&self, def: u32) -> u32 { self.as_f32(def as f32).round().max(0.0) as u32 }
    fn as_bool(&self, def: bool) -> bool {
        match self {
            JVal::Bool(b) => *b,
            JVal::Num(n) => *n != 0.0,
            _ => def,
        }
    }
    fn as_str(&self) -> Option<&str> {
        if let JVal::Str(s) = self { Some(s.as_str()) } else { None }
    }
    fn as_arr(&self) -> Option<&[JVal]> {
        if let JVal::Arr(a) = self { Some(a.as_slice()) } else { None }
    }
}

struct JParser<'a> { b: &'a [u8], i: usize }
impl<'a> JParser<'a> {
    fn skip_ws(&mut self) {
        while self.i < self.b.len() && matches!(self.b[self.i], b' ' | b'\t' | b'\r' | b'\n') {
            self.i += 1;
        }
    }
    fn parse_val(&mut self) -> Result<JVal, String> {
        self.skip_ws();
        if self.i >= self.b.len() { return Err("Unexpected EOF".into()); }
        match self.b[self.i] {
            b'{' => self.parse_obj(),
            b'[' => self.parse_arr(),
            b'"' => Ok(JVal::Str(self.parse_str()?)),
            b't' => { self.expect(b"true")?; Ok(JVal::Bool(true)) }
            b'f' => { self.expect(b"false")?; Ok(JVal::Bool(false)) }
            b'n' => { self.expect(b"null")?; Ok(JVal::Null) }
            b'-' | b'0'..=b'9' => self.parse_num(),
            c => Err(format!("Unexpected char '{}' at byte {}", c as char, self.i)),
        }
    }
    fn expect(&mut self, lit: &[u8]) -> Result<(), String> {
        if self.b[self.i..].starts_with(lit) { self.i += lit.len(); Ok(()) }
        else { Err(format!("Expected {:?} at byte {}", String::from_utf8_lossy(lit), self.i)) }
    }
    fn parse_str(&mut self) -> Result<String, String> {
        self.i += 1; // skip '"'
        let mut out = String::new();
        while self.i < self.b.len() {
            let c = self.b[self.i];
            self.i += 1;
            if c == b'"' { return Ok(out); }
            if c == b'\\' && self.i < self.b.len() {
                let esc = self.b[self.i]; self.i += 1;
                match esc {
                    b'"' => out.push('"'), b'\\' => out.push('\\'), b'/' => out.push('/'),
                    b'n' => out.push('\n'), b'r' => out.push('\r'), b't' => out.push('\t'),
                    _ => out.push(esc as char),
                }
            } else {
                out.push(c as char);
            }
        }
        Err("Unterminated string".into())
    }
    fn parse_num(&mut self) -> Result<JVal, String> {
        let start = self.i;
        while self.i < self.b.len() && matches!(self.b[self.i], b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9') {
            self.i += 1;
        }
        let s = std::str::from_utf8(&self.b[start..self.i]).map_err(|e| e.to_string())?;
        let n: f64 = s.parse().map_err(|_| format!("Bad number '{}'", s))?;
        Ok(JVal::Num(n))
    }
    fn parse_arr(&mut self) -> Result<JVal, String> {
        self.i += 1;
        let mut arr = Vec::new();
        loop {
            self.skip_ws();
            if self.i < self.b.len() && self.b[self.i] == b']' { self.i += 1; return Ok(JVal::Arr(arr)); }
            arr.push(self.parse_val()?);
            self.skip_ws();
            if self.i < self.b.len() && self.b[self.i] == b',' { self.i += 1; continue; }
            if self.i < self.b.len() && self.b[self.i] == b']' { self.i += 1; return Ok(JVal::Arr(arr)); }
            return Err(format!("Expected ',' or ']' at byte {}", self.i));
        }
    }
    fn parse_obj(&mut self) -> Result<JVal, String> {
        self.i += 1;
        let mut pairs = Vec::new();
        loop {
            self.skip_ws();
            if self.i < self.b.len() && self.b[self.i] == b'}' { self.i += 1; return Ok(JVal::Obj(pairs)); }
            if self.b.get(self.i) != Some(&b'"') { return Err(format!("Expected key string at byte {}", self.i)); }
            let k = self.parse_str()?;
            self.skip_ws();
            if self.b.get(self.i) != Some(&b':') { return Err(format!("Expected ':' at byte {}", self.i)); }
            self.i += 1;
            let v = self.parse_val()?;
            pairs.push((k, v));
            self.skip_ws();
            if self.i < self.b.len() && self.b[self.i] == b',' { self.i += 1; continue; }
            if self.i < self.b.len() && self.b[self.i] == b'}' { self.i += 1; return Ok(JVal::Obj(pairs)); }
            return Err(format!("Expected ',' or '}}' at byte {}", self.i));
        }
    }
}

fn parse_json(src: &str) -> Result<JVal, String> {
    JParser { b: src.as_bytes(), i: 0 }.parse_val()
}

fn parse_note_name(s: &str) -> Option<f32> {
    let b = s.as_bytes();
    if b.len() < 2 { return None; }
    let base = match b[0].to_ascii_uppercase() {
        b'C' => 0, b'D' => 2, b'E' => 4, b'F' => 5, b'G' => 7, b'A' => 9, b'B' => 11, _ => return None,
    };
    let (acc, rest) = match b.get(1) {
        Some(b'#') => (1, &s[2..]),
        Some(b'b') => (-1, &s[2..]),
        _ => (0, &s[1..]),
    };
    let oct: i32 = rest.parse().ok()?;
    Some(((oct + 1) * 12 + base + acc) as f32)
}

fn engine_from_val(v: &JVal) -> u8 {
    if let Some(s) = v.as_str() {
        match s.to_ascii_lowercase().as_str() {
            "polysynth" | "synth" => 0,
            "drumkit" | "drums" => 1,
            "bowedmetal" | "bowed" | "metal" => 2,
            "shipfx" | "ship" => 3,
            "forestfx" | "forest" | "nature" | "alien" => 4,
            "sample" | "samplegranular" | "granular" => 5,
            _ => 0,
        }
    } else {
        v.as_u32(0) as u8
    }
}

fn motion_from_val(v: &JVal) -> u8 {
    if let Some(s) = v.as_str() {
        match s.to_ascii_lowercase().as_str() {
            "orbit" => 1, "flyby" => 2, "sway" => 3, "figure8" | "fig8" => 4, _ => 0,
        }
    } else {
        v.as_u32(0) as u8
    }
}

fn load_wav_mono(path: &str) -> Result<Vec<f32>, String> {
    let bytes = fs::read(path).map_err(|e| format!("Failed to read WAV {}: {}", path, e))?;
    if bytes.len() < 44 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err("Only uncompressed 16-bit PCM WAV files are supported by CLI sample loader".into());
    }
    let ch = u16::from_le_bytes([bytes[22], bytes[23]]).max(1) as usize;
    let bps = u16::from_le_bytes([bytes[34], bytes[35]]);
    if bps != 16 { return Err(format!("Expected 16-bit WAV, got {}-bit", bps)); }
    let mut pos = 12usize;
    while pos + 8 <= bytes.len() {
        let id = &bytes[pos..pos + 4];
        let sz = u32::from_le_bytes([bytes[pos + 4], bytes[pos + 5], bytes[pos + 6], bytes[pos + 7]]) as usize;
        pos += 8;
        if id == b"data" {
            let end = (pos + sz).min(bytes.len());
            let frames = (end - pos) / (2 * ch);
            let mut out = Vec::with_capacity(frames.min(480_000));
            for f in 0..frames.min(480_000) {
                let mut sum = 0.0f32;
                for c in 0..ch {
                    let off = pos + (f * ch + c) * 2;
                    let s = i16::from_le_bytes([bytes[off], bytes[off + 1]]) as f32 / 32768.0;
                    sum += s;
                }
                out.push(sum / ch as f32);
            }
            return Ok(out);
        }
        pos += sz + (sz & 1);
    }
    Err("No data chunk found in WAV".into())
}

fn write_wav_stereo_16(path: &str, sr: u32, l: &[f32], r: &[f32]) -> Result<(), String> {
    let n = l.len().min(r.len());
    let data_bytes = (n * 4) as u32;
    let mut f = File::create(path).map_err(|e| format!("Cannot create {}: {}", path, e))?;
    let mut hdr = Vec::with_capacity(44);
    hdr.extend_from_slice(b"RIFF");
    hdr.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    hdr.extend_from_slice(b"WAVEfmt ");
    hdr.extend_from_slice(&16u32.to_le_bytes());
    hdr.extend_from_slice(&1u16.to_le_bytes()); // PCM
    hdr.extend_from_slice(&2u16.to_le_bytes()); // Stereo
    hdr.extend_from_slice(&sr.to_le_bytes());
    hdr.extend_from_slice(&(sr * 4).to_le_bytes());
    hdr.extend_from_slice(&4u16.to_le_bytes());
    hdr.extend_from_slice(&16u16.to_le_bytes());
    hdr.extend_from_slice(b"data");
    hdr.extend_from_slice(&data_bytes.to_le_bytes());
    f.write_all(&hdr).map_err(|e| e.to_string())?;

    let mut buf = Vec::with_capacity(n * 4);
    for i in 0..n {
        let sl = (l[i].clamp(-1.0, 1.0) * 32767.0).round() as i16;
        let sr_s = (r[i].clamp(-1.0, 1.0) * 32767.0).round() as i16;
        buf.extend_from_slice(&sl.to_le_bytes());
        buf.extend_from_slice(&sr_s.to_le_bytes());
    }
    f.write_all(&buf).map_err(|e| e.to_string())?;
    Ok(())
}

fn apply_song_json(eng: &mut AetherShipEngine, root: &JVal) -> Result<f32, String> {
    let bpm = root.get("bpm").map(|v| v.as_f32(112.0)).unwrap_or(112.0);
    let loop_beats = root.get("loop_beats").map(|v| v.as_f32(32.0)).unwrap_or(32.0);
    eng.composer.reset(bpm, loop_beats);

    if let Some(m) = root.get("master") {
        if let Some(v) = m.get("reverb") { eng.params[P_SPACE_MIX] = v.as_f32(1.15); }
        if let Some(v) = m.get("conv_mix") { eng.params[P_CONV_ROOM_MIX] = v.as_f32(0.38); }
        if let Some(v) = m.get("conv_ir") { eng.params[P_CONV_IR_OVERRIDE] = v.as_f32(0.0); }
        if let Some(v) = m.get("shimmer") { eng.params[P_FX_SHIMMER] = v.as_f32(0.32); }
        if let Some(v) = m.get("chorus") { eng.params[P_FX_MOD_DEPTH] = v.as_f32(0.35); }
        if let Some(v) = m.get("tape_drive") { eng.params[P_FX_TAPE_DRIVE] = v.as_f32(0.28); }
        if let Some(v) = m.get("width") { eng.params[P_FX_WIDTH] = v.as_f32(1.42); }
        if let Some(v) = m.get("metal_hull") { eng.params[P_METAL_MIX] = v.as_f32(0.22); }
        if let Some(v) = m.get("volume") { eng.params[P_MASTER_VOL] = v.as_f32(0.90); }
        if let Some(v) = m.get("delay_ms") { eng.composer.delay_time_ms = v.as_f32(360.0); }
        if let Some(v) = m.get("delay_fb") { eng.composer.delay_fb = v.as_f32(0.44); }
    }

    if let Some(sp) = root.get("sample_wav").and_then(|v| v.as_str()) {
        if !sp.is_empty() {
            let pcm = load_wav_mono(sp)?;
            let n = pcm.len().min(eng.modular.sampler.buf.len());
            eng.modular.sampler.buf[..n].copy_from_slice(&pcm[..n]);
            eng.modular.sampler.set_len(n);
        }
    }

    if let Some(tracks) = root.get("tracks").and_then(|v| v.as_arr()) {
        for (i, tr) in tracks.iter().enumerate() {
            let tid = tr.get("id").map(|v| v.as_u32(i as u32) as usize).unwrap_or(i);
            let engine = tr.get("engine").map(engine_from_val).unwrap_or(0);
            let voice = tr.get("voice").map(|v| v.as_u32(0) as u8).unwrap_or(0);
            let vol = tr.get("vol").map(|v| v.as_f32(0.8)).unwrap_or(0.8);
            let pan = tr.get("pan").map(|v| v.as_f32(0.0)).unwrap_or(0.0);
            let space_3d = tr.get("space_3d").map(|v| v.as_bool(false)).unwrap_or(false);
            let x = tr.get("x").map(|v| v.as_f32(0.0)).unwrap_or(0.0);
            let y = tr.get("y").map(|v| v.as_f32(0.0)).unwrap_or(0.0);
            let z = tr.get("z").map(|v| v.as_f32(3.0)).unwrap_or(3.0);
            let motion = tr.get("motion").map(motion_from_val).unwrap_or(0);
            let m_spd = tr.get("motion_spd").map(|v| v.as_f32(0.25)).unwrap_or(0.25);
            let m_rad = tr.get("motion_rad").map(|v| v.as_f32(5.0)).unwrap_or(5.0);
            eng.composer.set_track(tid, engine, voice, vol, pan, space_3d, x, y, z, motion, m_spd, m_rad);

            let atk = tr.get("atk").map(|v| v.as_f32(0.02)).unwrap_or(0.02);
            let rel = tr.get("rel").map(|v| v.as_f32(0.65)).unwrap_or(0.65);
            let fm = tr.get("fm").map(|v| v.as_f32(0.20)).unwrap_or(0.20);
            let detune = tr.get("detune").map(|v| v.as_f32(0.22)).unwrap_or(0.22);
            let morph = tr.get("morph").map(|v| v.as_f32(0.45)).unwrap_or(0.45);
            let oct = tr.get("oct").map(|v| v.as_f32(0.0)).unwrap_or(0.0);
            eng.composer.set_track_env(tid, atk, rel, fm, detune, morph, oct);

            let cutoff = tr.get("cutoff").map(|v| v.as_f32(6000.0)).unwrap_or(6000.0);
            let q = tr.get("q").map(|v| v.as_f32(1.2)).unwrap_or(1.2);
            let drive = tr.get("drive").map(|v| v.as_f32(0.12)).unwrap_or(0.12);
            let bode_hz = tr.get("bode_hz").map(|v| v.as_f32(0.0)).unwrap_or(0.0);
            let bode_mix = tr.get("bode_mix").map(|v| v.as_f32(0.0)).unwrap_or(0.0);
            let at_amt = tr.get("autotune").map(|v| v.as_f32(0.0)).unwrap_or(0.0);
            let at_scale = tr.get("autotune_scale").map(|v| v.as_u32(1) as u8).unwrap_or(1);
            let del_send = tr.get("delay_send").map(|v| v.as_f32(0.20)).unwrap_or(0.20);
            let rev_send = tr.get("rev_send").map(|v| v.as_f32(0.45)).unwrap_or(0.45);
            let mute = tr.get("mute").map(|v| v.as_bool(false)).unwrap_or(false);
            let solo = tr.get("solo").map(|v| v.as_bool(false)).unwrap_or(false);
            eng.composer.set_track_fx(tid, cutoff, q, drive, bode_hz, bode_mix, at_amt, at_scale, del_send, rev_send, mute, solo);
        }
    }

    if let Some(events) = root.get("events").and_then(|v| v.as_arr()) {
        for ev in events {
            let tr = ev.get("track").map(|v| v.as_u32(0) as u8).unwrap_or(0);
            let beat = ev.get("beat").map(|v| v.as_f32(0.0)).unwrap_or(0.0);
            let dur = ev.get("dur").map(|v| v.as_f32(0.5)).unwrap_or(0.5);
            let vel = ev.get("vel").map(|v| v.as_f32(0.85)).unwrap_or(0.85);
            let note = match ev.get("note") {
                Some(JVal::Str(s)) => parse_note_name(s).unwrap_or(60.0),
                Some(v) => v.as_f32(60.0),
                None => ev.get("kind").map(|v| v.as_f32(0.0)).unwrap_or(60.0),
            };
            eng.composer.add_event(tr, beat, dur, note, vel);
        }
    }

    let default_secs = (loop_beats * 60.0 / bpm) + 2.5;
    Ok(root.get("seconds").map(|v| v.as_f32(default_secs)).unwrap_or(default_secs))
}

fn preset_id_from_name(name: &str) -> u32 {
    match name.to_ascii_lowercase().as_str() {
        "0" | "dreadnought" | "battle" | "space" => 0,
        "1" | "forest" | "alien-forest" | "symphony" => 1,
        "2" | "cyberpunk" | "groove" | "fm" => 2,
        "3" | "rain" | "rhodes" | "chill" => 3,
        "4" | "leviathan" | "abyss" | "horror" => 4,
        "5" | "nordic" | "orchestra" | "violin" => 5,
        "6" | "piano" | "nocturne" | "felt" => 6,
        "7" | "starfall" | "cinema" | "epic" => 7,
        _ => 0,
    }
}

fn print_catalogue() {
    println!(r#"{{
  "tool": "aether-compose",
  "version": "1.0",
  "sample_rate": 48000,
  "max_tracks": 12,
  "engines": {{
    "0_PolySynth": ["0=AnalogSawPWM", "1=SpectralWavetable", "2=AlienBioVocal", "3=CrystalFMBell", "4=WarmRhodes", "5=DeepReeseSub", "6=PluckedHarp"],
    "1_DrumKit": ["36=SubKick", "38=Snare", "39=Clap", "42=ClosedHat", "46=OpenHat", "49=Crash", "45=LowTom", "48=MidTom", "56=ArmoryAnvil", "64=SubBoom"],
    "2_BowedMetal": ["0..9=10xBowedMetalPresets", "10=HugeMetalCollisionScrape", "11=SingularityGravityFold"],
    "3_ShipFx": ["0=155mmCannon+Reload", "1=Railgun+Sabot", "2=PlasmaLaser", "3=Ricochet", "4=Airlock", "5=Alarm", "6=DroidEmotion", "7=HullAlien", "8=ArmoryFactoryBed", "9=ThrustersBed", "10=HVACBed", "11=30mmHeavyMGBurst", "12=DarkDreadBed"],
    "4_ForestFx": ["0=CleanRiverBed", "1=CanopyWindBed", "2=RainOnLeavesBed", "3=Songbird", "4=NightOwl", "5=TreeCreak", "6=Thunder", "7=Raven", "8=Wings", "9=Stag", "10=NightBeast", "11=40mSubCanopyLeviathan", "12=InsectoidSwarm", "13=SkyLeviathan", "14=StalkerBreath"],
    "5_SampleGranular": ["Loads any 16-bit WAV via sample_wav; morph=granular_mix; MIDI note pitches sample"]
  }},
  "spatial": {{ "space_3d": "false=2D Studio Pan(-1..1) | true=3D Meters(x,y,z)+AirAbsorb+BinauralITD", "motion": ["static", "orbit", "flyby", "sway", "figure8"] }},
  "snapin_fx_per_track": ["cutoff", "q", "drive", "bode_hz(-1500..1500)", "bode_mix", "autotune(0..1)", "autotune_scale(0..6)", "delay_send", "rev_send"],
  "presets": ["dreadnought", "forest", "cyberpunk", "rain", "leviathan", "nordic", "piano", "starfall"]
}}"#);
}

fn dump_preset_json(id: u32) {
    let mut eng = AetherShipEngine::new(48000.0);
    eng.composer.load_preset(id);
    let c = &eng.composer;
    println!("{{");
    println!("  \"bpm\": {},", c.bpm);
    println!("  \"loop_beats\": {},", c.loop_beats);
    println!("  \"master\": {{ \"reverb\": 1.15, \"conv_mix\": 0.38, \"shimmer\": 0.32, \"chorus\": 0.35, \"width\": 1.45, \"volume\": 0.90, \"delay_ms\": {}, \"delay_fb\": {} }},", c.delay_time_ms, c.delay_fb);
    println!("  \"tracks\": [");
    let active_ts: Vec<(usize, &_)> = c.tracks.iter().enumerate().filter(|(_, t)| t.active).collect();
    for (idx, (tid, t)) in active_ts.iter().enumerate() {
        let comma = if idx + 1 < active_ts.len() { "," } else { "" };
        println!(
            "    {{ \"id\": {}, \"engine\": {}, \"voice\": {}, \"vol\": {:.2}, \"pan\": {:.2}, \"space_3d\": {}, \"x\": {:.1}, \"y\": {:.1}, \"z\": {:.1}, \"motion\": {}, \"motion_spd\": {:.2}, \"motion_rad\": {:.1}, \"atk\": {:.3}, \"rel\": {:.2}, \"fm\": {:.2}, \"detune\": {:.2}, \"morph\": {:.2}, \"cutoff\": {:.0}, \"q\": {:.1}, \"drive\": {:.2}, \"bode_hz\": {:.0}, \"bode_mix\": {:.2}, \"autotune\": {:.2}, \"autotune_scale\": {}, \"delay_send\": {:.2}, \"rev_send\": {:.2} }}{}",
            tid, t.engine, t.voice, t.vol, t.pan, t.space_3d, t.x, t.y, t.z, t.motion, t.motion_spd, t.motion_rad,
            t.atk, t.rel, t.fm, t.detune, t.morph, t.cutoff, t.q, t.drive, t.bode_hz, t.bode_mix, t.autotune_amt, t.autotune_scale, t.delay_send, t.rev_send, comma
        );
    }
    println!("  ],");
    println!("  \"events\": [");
    for (idx, ev) in c.events.iter().enumerate() {
        let comma = if idx + 1 < c.events.len() { "," } else { "" };
        println!("    {{ \"track\": {}, \"beat\": {:.2}, \"dur\": {:.2}, \"note\": {:.1}, \"vel\": {:.2} }}{}", ev.track, ev.beat, ev.dur, ev.note, ev.vel, comma);
    }
    println!("  ]");
    println!("}}");
}

fn render_and_report(eng: &mut AetherShipEngine, out_path: &str, seconds: f32, show_stats: bool) -> Result<(), String> {
    let sr = 48000usize;
    let total_frames = ((seconds.max(1.0) * sr as f32) as usize + 127) & !127;
    let mut out_l = vec![0.0f32; total_frames];
    let mut out_r = vec![0.0f32; total_frames];

    eng.params[P_SCENE_MODE] = 3.0;
    eng.composer.playing = true;

    let t0 = Instant::now();
    let mut peak = 0.0f32;
    let mut sum_sq = 0.0f64;
    let mut sum_lr = 0.0f64;
    let mut sum_l2 = 0.0f64;
    let mut sum_r2 = 0.0f64;
    let mut nans = 0usize;

    let mut pos = 0usize;
    while pos < total_frames {
        eng.process(128);
        for i in 0..128 {
            let l = eng.out_l[i];
            let r = eng.out_r[i];
            if !l.is_finite() || !r.is_finite() { nans += 1; continue; }
            out_l[pos + i] = l;
            out_r[pos + i] = r;
            peak = peak.max(l.abs().max(r.abs()));
            sum_sq += 0.5 * ((l * l + r * r) as f64);
            sum_lr += (l * r) as f64;
            sum_l2 += (l * l) as f64;
            sum_r2 += (r * r) as f64;
        }
        pos += 128;
    }
    let elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;
    write_wav_stereo_16(out_path, sr as u32, &out_l, &out_r)?;

    if show_stats {
        let rms = (sum_sq / total_frames as f64).sqrt() as f32;
        let rms_db = if rms > 1e-6 { 20.0 * rms.log10() } else { -120.0 };
        let peak_db = if peak > 1e-6 { 20.0 * peak.log10() } else { -120.0 };
        let corr = if sum_l2 > 1e-9 && sum_r2 > 1e-9 { sum_lr / (sum_l2.sqrt() * sum_r2.sqrt()) } else { 1.0 };
        let rt_x = (seconds as f64 * 1000.0) / elapsed_ms.max(0.01);
        println!(
            "{{\"out\":\"{}\",\"seconds\":{:.2},\"frames\":{},\"render_ms\":{:.1},\"realtime_x\":{:.2},\"rms_db\":{:.2},\"peak_db\":{:.2},\"crest_db\":{:.2},\"stereo_corr\":{:.3},\"nan_count\":{}}}",
            out_path, seconds, total_frames, elapsed_ms, rt_x, rms_db, peak_db, peak_db - rms_db, corr, nans
        );
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage:\n  aether-compose list\n  aether-compose preset <dreadnought|forest|cyberpunk|rain|leviathan> -o out.wav [--seconds N] [--stats]\n  aether-compose dump-preset <name>\n  aether-compose render <song.json> -o out.wav [--seconds N] [--stats]");
        std::process::exit(1);
    }

    let mut out_path = String::from("out.wav");
    let mut seconds_override: Option<f32> = None;
    let mut show_stats = false;
    let mut i = 2;
    while i < args.len() {
        match args[i].as_str() {
            "-o" | "--out" if i + 1 < args.len() => { out_path = args[i + 1].clone(); i += 2; }
            "--seconds" | "-s" if i + 1 < args.len() => { seconds_override = args[i + 1].parse().ok(); i += 2; }
            "--stats" => { show_stats = true; i += 1; }
            _ => { i += 1; }
        }
    }

    match args[1].as_str() {
        "list" => print_catalogue(),
        "dump-preset" => {
            let name = args.get(2).map(|s| s.as_str()).unwrap_or("dreadnought");
            dump_preset_json(preset_id_from_name(name));
        }
        "preset" => {
            let name = args.get(2).map(|s| s.as_str()).unwrap_or("dreadnought");
            let id = preset_id_from_name(name);
            let mut eng = AetherShipEngine::new(48000.0);
            eng.params[P_FX_SHIMMER] = 0.34;
            eng.params[P_CONV_ROOM_MIX] = 0.38;
            eng.params[P_SPACE_MIX] = 1.15;
            eng.composer.load_preset(id);
            let def_s = eng.composer.loop_beats * 60.0 / eng.composer.bpm + 2.0;
            if let Err(e) = render_and_report(&mut eng, &out_path, seconds_override.unwrap_or(def_s), show_stats) {
                eprintln!("Error: {}", e); std::process::exit(1);
            }
        }
        "render" => {
            let json_path = args.get(2).unwrap_or_else(|| { eprintln!("Missing <song.json>"); std::process::exit(1); });
            let src = fs::read_to_string(json_path).unwrap_or_else(|e| { eprintln!("Read error: {}", e); std::process::exit(1); });
            let root = parse_json(&src).unwrap_or_else(|e| { eprintln!("JSON parse error: {}", e); std::process::exit(1); });
            let mut eng = AetherShipEngine::new(48000.0);
            eng.params[P_FX_SHIMMER] = 0.32;
            eng.params[P_CONV_ROOM_MIX] = 0.38;
            eng.params[P_SPACE_MIX] = 1.15;
            let def_s = apply_song_json(&mut eng, &root).unwrap_or_else(|e| { eprintln!("Song error: {}", e); std::process::exit(1); });
            if let Err(e) = render_and_report(&mut eng, &out_path, seconds_override.unwrap_or(def_s), show_stats) {
                eprintln!("Render error: {}", e); std::process::exit(1);
            }
        }
        other => {
            eprintln!("Unknown subcommand '{}'", other);
            std::process::exit(1);
        }
    }
}
