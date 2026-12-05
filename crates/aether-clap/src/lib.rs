//! Aetherplant Native CLAP 1.2 Synthesizer Plugin (Zero external crates!)
//!
//! Exports the official `clap_entry` C ABI symbol so Bitwig, Reaper, FL Studio, Studio One, and
//! Ableton/Logic (via clap-wrapper) can load Aetherplant directly as a native stereo MPE synth plugin!
//!
//! Build:
//!   cargo build -p aether-clap --release
//!   cp target/release/libaether_clap.so ~/.clap/Aetherplant.clap   # Linux
//!   cp target/release/libaether_clap.dylib ~/Library/Audio/Plug-Ins/CLAP/Aetherplant.clap # macOS

#![allow(non_camel_case_types, dead_code)]

use core::ffi::{c_char, c_void};
use core::ptr;

use aether_ship::{AetherShipEngine, P_FX_SHIMMER, P_SCENE_MODE, P_SPACE_MIX};

// ---------------- Minimal Official CLAP 1.2.0 C ABI Structs ----------------
#[repr(C)]
#[derive(Clone, Copy)]
pub struct clap_version_t { pub major: u32, pub minor: u32, pub revision: u32 }
const CLAP_VERSION: clap_version_t = clap_version_t { major: 1, minor: 2, revision: 0 };

#[repr(C)]
pub struct clap_plugin_entry_t {
    pub clap_version: clap_version_t,
    pub init: extern "C" fn(*const c_char) -> bool,
    pub deinit: extern "C" fn(),
    pub get_factory: extern "C" fn(*const c_char) -> *const c_void,
}

#[repr(C)]
pub struct clap_plugin_descriptor_t {
    pub clap_version: clap_version_t,
    pub id: *const c_char,
    pub name: *const c_char,
    pub vendor: *const c_char,
    pub url: *const c_char,
    pub manual_url: *const c_char,
    pub support_url: *const c_char,
    pub version: *const c_char,
    pub description: *const c_char,
    pub features: *const *const c_char,
}

#[repr(C)]
pub struct clap_plugin_factory_t {
    pub get_plugin_count: extern "C" fn(*const clap_plugin_factory_t) -> u32,
    pub get_plugin_descriptor: extern "C" fn(*const clap_plugin_factory_t, u32) -> *const clap_plugin_descriptor_t,
    pub create_plugin: extern "C" fn(*const clap_plugin_factory_t, *const c_void, *const c_char) -> *const clap_plugin_t,
}

#[repr(C)]
pub struct clap_audio_buffer_t {
    pub data32: *mut *mut f32,
    pub data64: *mut *mut f64,
    pub channel_count: u32,
    pub latency: u32,
    pub constant_mask: u64,
}

#[repr(C)]
pub struct clap_event_header_t {
    pub size: u32,
    pub time: u32,
    pub space_id: u16,
    pub r#type: u16,
    pub flags: u32,
}

#[repr(C)]
pub struct clap_event_note_t {
    pub header: clap_event_header_t,
    pub note_id: i32,
    pub port_index: i16,
    pub channel: i16,
    pub key: i16,
    pub velocity: f64,
}

#[repr(C)]
pub struct clap_event_note_expression_t {
    pub header: clap_event_header_t,
    pub expression_id: i32,
    pub note_id: i32,
    pub port_index: i16,
    pub channel: i16,
    pub key: i16,
    pub value: f64,
}

#[repr(C)]
pub struct clap_input_events_t {
    pub ctx: *mut c_void,
    pub size: extern "C" fn(*const clap_input_events_t) -> u32,
    pub get: extern "C" fn(*const clap_input_events_t, u32) -> *const clap_event_header_t,
}

#[repr(C)]
pub struct clap_process_t {
    pub steady_time: i64,
    pub frames_count: u32,
    pub transport: *const c_void,
    pub audio_inputs: *const clap_audio_buffer_t,
    pub audio_outputs: *mut clap_audio_buffer_t,
    pub audio_inputs_count: u32,
    pub audio_outputs_count: u32,
    pub in_events: *const clap_input_events_t,
    pub out_events: *const c_void,
}

#[repr(C)]
pub struct clap_audio_port_info_t {
    pub id: u32,
    pub name: [c_char; 256],
    pub flags: u32,
    pub channel_count: u32,
    pub port_type: *const c_char,
    pub in_place_pair: u32,
}

#[repr(C)]
pub struct clap_plugin_audio_ports_t {
    pub count: extern "C" fn(*const clap_plugin_t, bool) -> u32,
    pub get: extern "C" fn(*const clap_plugin_t, u32, bool, *mut clap_audio_port_info_t) -> bool,
}

#[repr(C)]
pub struct clap_note_port_info_t {
    pub id: u32,
    pub supported_dialects: u32,
    pub preferred_dialect: u32,
    pub name: [c_char; 256],
}

#[repr(C)]
pub struct clap_plugin_note_ports_t {
    pub count: extern "C" fn(*const clap_plugin_t, bool) -> u32,
    pub get: extern "C" fn(*const clap_plugin_t, u32, bool, *mut clap_note_port_info_t) -> bool,
}

#[repr(C)]
pub struct clap_plugin_t {
    pub desc: *const clap_plugin_descriptor_t,
    pub plugin_data: *mut c_void,
    pub init: extern "C" fn(*const clap_plugin_t) -> bool,
    pub destroy: extern "C" fn(*const clap_plugin_t),
    pub activate: extern "C" fn(*const clap_plugin_t, f64, u32, u32) -> bool,
    pub deactivate: extern "C" fn(*const clap_plugin_t),
    pub start_processing: extern "C" fn(*const clap_plugin_t) -> bool,
    pub stop_processing: extern "C" fn(*const clap_plugin_t),
    pub reset: extern "C" fn(*const clap_plugin_t),
    pub process: extern "C" fn(*const clap_plugin_t, *const clap_process_t) -> i32,
    pub get_extension: extern "C" fn(*const clap_plugin_t, *const c_char) -> *const c_void,
    pub on_main_thread: extern "C" fn(*const clap_plugin_t),
}

// ---------------- Plugin Instance ----------------
struct AetherPlugin {
    engine: Box<AetherShipEngine>,
}

static FEATURES: SyncPtr<[*const c_char; 4]> = SyncPtr([
    b"instrument\0".as_ptr() as *const c_char,
    b"synthesizer\0".as_ptr() as *const c_char,
    b"stereo\0".as_ptr() as *const c_char,
    ptr::null(),
]);

struct SyncPtr<T>(T);
unsafe impl<T> Sync for SyncPtr<T> {}

static DESC: SyncPtr<clap_plugin_descriptor_t> = SyncPtr(clap_plugin_descriptor_t {
    clap_version: CLAP_VERSION,
    id: b"com.aetherplant.phaseplant-pro\0".as_ptr() as *const c_char,
    name: b"Aetherplant Phase-Plant Pro\0".as_ptr() as *const c_char,
    vendor: b"Aetherplant / CE-Net\0".as_ptr() as *const c_char,
    url: b"https://github.com/Leif-Rydenfalk/aetherplant\0".as_ptr() as *const c_char,
    manual_url: b"https://github.com/Leif-Rydenfalk/aetherplant\0".as_ptr() as *const c_char,
    support_url: b"https://github.com/Leif-Rydenfalk/aetherplant\0".as_ptr() as *const c_char,
    version: b"1.0.0\0".as_ptr() as *const c_char,
    description: b"Pure-Rust Phase-Plant Modular Synth: 8-Voice MPE, Custom WT, 2x MSEG, Multipass 3-Band, Disperser, Bode Shift, Auto-Tune & 3x FFT Reverb\0".as_ptr() as *const c_char,
    features: FEATURES.0.as_ptr(),
});

extern "C" fn audio_ports_count(_p: *const clap_plugin_t, is_input: bool) -> u32 { if is_input { 0 } else { 1 } }
extern "C" fn audio_ports_get(_p: *const clap_plugin_t, idx: u32, is_input: bool, info: *mut clap_audio_port_info_t) -> bool {
    if is_input || idx != 0 || info.is_null() { return false; }
    unsafe {
        let mut name = [0 as c_char; 256];
        for (i, &b) in b"Main Stereo Out".iter().enumerate() { name[i] = b as c_char; }
        *info = clap_audio_port_info_t {
            id: 0, name, flags: 1, channel_count: 2,
            port_type: b"stereo\0".as_ptr() as *const c_char, in_place_pair: u32::MAX,
        };
    }
    true
}
static AUDIO_PORTS: clap_plugin_audio_ports_t = clap_plugin_audio_ports_t { count: audio_ports_count, get: audio_ports_get };

extern "C" fn note_ports_count(_p: *const clap_plugin_t, is_input: bool) -> u32 { if is_input { 1 } else { 0 } }
extern "C" fn note_ports_get(_p: *const clap_plugin_t, idx: u32, is_input: bool, info: *mut clap_note_port_info_t) -> bool {
    if !is_input || idx != 0 || info.is_null() { return false; }
    unsafe {
        let mut name = [0 as c_char; 256];
        for (i, &b) in b"MIDI / MPE In".iter().enumerate() { name[i] = b as c_char; }
        *info = clap_note_port_info_t { id: 0, supported_dialects: 3, preferred_dialect: 1, name };
    }
    true
}
static NOTE_PORTS: clap_plugin_note_ports_t = clap_plugin_note_ports_t { count: note_ports_count, get: note_ports_get };

extern "C" fn plg_init(_p: *const clap_plugin_t) -> bool { true }
extern "C" fn plg_destroy(p: *const clap_plugin_t) {
    if p.is_null() { return; }
    unsafe {
        let plg = Box::from_raw(p as *mut clap_plugin_t);
        if !plg.plugin_data.is_null() { let _ = Box::from_raw(plg.plugin_data as *mut AetherPlugin); }
    }
}
extern "C" fn plg_activate(p: *const clap_plugin_t, sr: f64, _min_f: u32, _max_f: u32) -> bool {
    if p.is_null() { return false; }
    unsafe {
        let state = &mut *((*p).plugin_data as *mut AetherPlugin);
        let mut eng = Box::new(AetherShipEngine::new(sr as f32));
        eng.params[P_SCENE_MODE] = 2.0;
        eng.params[P_SPACE_MIX] = 1.05;
        eng.params[P_FX_SHIMMER] = 0.25;
        state.engine = eng;
    }
    true
}
extern "C" fn plg_deactivate(_p: *const clap_plugin_t) {}
extern "C" fn plg_start(_p: *const clap_plugin_t) -> bool { true }
extern "C" fn plg_stop(_p: *const clap_plugin_t) {}
extern "C" fn plg_reset(p: *const clap_plugin_t) {
    if p.is_null() { return; }
    unsafe { (*((*p).plugin_data as *mut AetherPlugin)).engine.modular.note_off(); }
}
extern "C" fn plg_on_main(_p: *const clap_plugin_t) {}

extern "C" fn plg_get_ext(_p: *const clap_plugin_t, id: *const c_char) -> *const c_void {
    if id.is_null() { return ptr::null(); }
    let s = unsafe { core::ffi::CStr::from_ptr(id) }.to_bytes();
    if s == b"clap.audio-ports" { &AUDIO_PORTS as *const _ as *const c_void }
    else if s == b"clap.note-ports" { &NOTE_PORTS as *const _ as *const c_void }
    else { ptr::null() }
}

extern "C" fn plg_process(p: *const clap_plugin_t, proc: *const clap_process_t) -> i32 {
    if p.is_null() || proc.is_null() { return 0; }
    unsafe {
        let pr = &*proc;
        let state = &mut *((*p).plugin_data as *mut AetherPlugin);
        let eng = &mut state.engine;

        // Consume CLAP Note & MPE Expression Events!
        if !pr.in_events.is_null() {
            let evs = &*pr.in_events;
            let count = (evs.size)(evs);
            for i in 0..count {
                let hdr = (evs.get)(evs, i);
                if hdr.is_null() || (*hdr).space_id != 0 { continue; }
                match (*hdr).r#type {
                    0 => { // CLAP_EVENT_NOTE_ON
                        let n = &*(hdr as *const clap_event_note_t);
                        eng.modular.note_on_mpe(n.key as f32, n.velocity as f32, 0.0, 0.0);
                    }
                    1 | 2 => { // CLAP_EVENT_NOTE_OFF / CHOKE
                        let n = &*(hdr as *const clap_event_note_t);
                        eng.modular.note_off_midi(n.key as f32);
                    }
                    4 => { // CLAP_EVENT_NOTE_EXPRESSION (MPE Tuning/Brightness/Pressure!)
                        let e = &*(hdr as *const clap_event_note_expression_t);
                        let key = if e.key >= 0 { e.key as f32 } else { -1.0 };
                        match e.expression_id {
                            3 => eng.modular.set_mpe_expr(key, e.value as f32, 0.0, 0.0), // Tuning (semitones)
                            5 => eng.modular.set_mpe_expr(key, 0.0, e.value as f32, 0.0), // Brightness / Slide
                            7 => eng.modular.set_mpe_expr(key, 0.0, 0.0, e.value as f32), // Pressure
                            _ => {}
                        }
                    }
                    _ => {}
                }
            }
        }

        if pr.audio_outputs_count == 0 || pr.audio_outputs.is_null() { return 1; }
        let out_bus = &*pr.audio_outputs;
        if out_bus.data32.is_null() || out_bus.channel_count < 2 { return 1; }
        let out_l = core::slice::from_raw_parts_mut(*out_bus.data32.add(0), pr.frames_count as usize);
        let out_r = core::slice::from_raw_parts_mut(*out_bus.data32.add(1), pr.frames_count as usize);

        let mut pos = 0usize;
        let total = pr.frames_count as usize;
        while pos < total {
            let chunk = (total - pos).min(128);
            eng.process(chunk);
            out_l[pos..pos + chunk].copy_from_slice(&eng.out_l[..chunk]);
            out_r[pos..pos + chunk].copy_from_slice(&eng.out_r[..chunk]);
            pos += chunk;
        }
    }
    1 // CLAP_PROCESS_CONTINUE
}

extern "C" fn fac_count(_f: *const clap_plugin_factory_t) -> u32 { 1 }
extern "C" fn fac_desc(_f: *const clap_plugin_factory_t, idx: u32) -> *const clap_plugin_descriptor_t {
    if idx == 0 { &DESC.0 } else { ptr::null() }
}
extern "C" fn fac_create(_f: *const clap_plugin_factory_t, _host: *const c_void, _id: *const c_char) -> *const clap_plugin_t {
    let mut eng = Box::new(AetherShipEngine::new(48000.0));
    eng.params[P_SCENE_MODE] = 2.0;
    let state = Box::new(AetherPlugin { engine: eng });
    let plg = Box::new(clap_plugin_t {
        desc: &DESC.0,
        plugin_data: Box::into_raw(state) as *mut c_void,
        init: plg_init, destroy: plg_destroy, activate: plg_activate, deactivate: plg_deactivate,
        start_processing: plg_start, stop_processing: plg_stop, reset: plg_reset,
        process: plg_process, get_extension: plg_get_ext, on_main_thread: plg_on_main,
    });
    Box::into_raw(plg)
}

static FACTORY: clap_plugin_factory_t = clap_plugin_factory_t {
    get_plugin_count: fac_count, get_plugin_descriptor: fac_desc, create_plugin: fac_create,
};

extern "C" fn entry_init(_p: *const c_char) -> bool { true }
extern "C" fn entry_deinit() {}
extern "C" fn entry_factory(id: *const c_char) -> *const c_void {
    if id.is_null() { return ptr::null(); }
    let s = unsafe { core::ffi::CStr::from_ptr(id) }.to_bytes();
    if s == b"clap.plugin-factory" { &FACTORY as *const _ as *const c_void } else { ptr::null() }
}

#[no_mangle]
pub static clap_entry: clap_plugin_entry_t = clap_plugin_entry_t {
    clap_version: CLAP_VERSION,
    init: entry_init,
    deinit: entry_deinit,
    get_factory: entry_factory,
};
