// Aetherplant v6 — Pure Rust/WASM AudioWorkletProcessor with Full Telemetry,
// Crash Capture, NaN Detection, Silence-Dropout Watchdog & Player-Move Coalescing!

class AetherShipWorklet extends AudioWorkletProcessor {
  constructor() {
    super();
    this.ready = false;
    this.wasm = null;
    this.mem = null;
    this.outLPtr = 0;
    this.outRPtr = 0;
    this.irEnvPtr = 0;
    this.roomWPtr = 0;
    this.panelActPtr = 0;
    this.rayHitsPtr = 0;
    this.entitiesPtr = 0;
    this.trackPosPtr = 0;
    this.modOutPtr = 0;
    this.extInPtr = 0;
    this.customPluginFn = null;
    this.customPluginEnabled = false;
    this.customPluginState = {};
    this.customPluginParams = [0.5, 0.5, 0.5, 0.5]; // p1, p2, p3, mix
    this.pendingMsgs = [];
    this.pendingPlayer = null; // Coalesce rapid pointermove events -> max 1 raytrace per block!
    this.lastPlayer = { x: 0.5, y: 0.48, z: 0.18, yaw: 0 };
    this.lastMsgType = 'init';
    this.telemCounter = 0;
    this.blockCount = 0;
    this.smoothedPeak = 0;
    this.blockUsAvg = 0;
    this.maxBlockUs = 0;
    this.nanTotal = 0;
    this.silentBlocks = 0;
    this.reportedSilence = false;
    this.errorCount = 0;

    this.port.onmessage = async (ev) => {
      const m = ev.data;
      if (!m) return;
      if (m.type === 'wasm') {
        try {
          const { instance } = await WebAssembly.instantiate(m.bytes, {});
          this.wasm = instance.exports;
          this.mem = this.wasm.memory;
          this.wasm.aether_init(sampleRate);
          this.outLPtr = this.wasm.aether_out_l_ptr();
          this.outRPtr = this.wasm.aether_out_r_ptr();
          this.irEnvPtr = this.wasm.aether_ir_env_ptr ? this.wasm.aether_ir_env_ptr() : 0;
          this.roomWPtr = this.wasm.aether_room_weights_ptr ? this.wasm.aether_room_weights_ptr() : 0;
          this.panelActPtr = this.wasm.aether_panel_activity_ptr ? this.wasm.aether_panel_activity_ptr() : 0;
          this.rayHitsPtr = this.wasm.aether_ray_hits_ptr ? this.wasm.aether_ray_hits_ptr() : 0;
          this.entitiesPtr = this.wasm.aether_entities_ptr ? this.wasm.aether_entities_ptr() : 0;
          this.trackPosPtr = this.wasm.aether_comp_track_pos_ptr ? this.wasm.aether_comp_track_pos_ptr() : 0;
          this.modOutPtr = this.wasm.aether_mod_out_ptr ? this.wasm.aether_mod_out_ptr() : 0;
          this.extInPtr = this.wasm.aether_ext_in_ptr ? this.wasm.aether_ext_in_ptr() : 0;
          this.ready = true;

          const txPtr = this.wasm.aether_term_x_ptr();
          const tyPtr = this.wasm.aether_term_y_ptr();
          const tzPtr = this.wasm.aether_term_z_ptr();
          const tx = new Float32Array(this.mem.buffer, txPtr, 20).slice();
          const ty = new Float32Array(this.mem.buffer, tyPtr, 20).slice();
          const tz = new Float32Array(this.mem.buffer, tzPtr, 20).slice();

          for (const pm of this.pendingMsgs) this.safeApplyMsg(pm);
          this.pendingMsgs.length = 0;

          this.port.postMessage({ type: 'ready', sampleRate, tx, ty, tz });
        } catch (err) {
          this.reportError('wasm_init', err);
        }
        return;
      }
      if (!this.ready) {
        this.pendingMsgs.push(m);
        return;
      }
      if (m.type === 'player') {
        // Coalesce high-frequency trackpad/mouse drag updates to at most 1 raytrace per audio quantum!
        this.pendingPlayer = m;
        return;
      }
      this.safeApplyMsg(m);
    };
  }

  reportError(stage, err) {
    this.errorCount += 1;
    this.port.postMessage({
      type: 'worklet_error',
      stage,
      message: err && err.message ? err.message : String(err),
      stack: err && err.stack ? String(err.stack).slice(0, 600) : '',
      lastMsgType: this.lastMsgType,
      lastPlayer: this.lastPlayer,
      blockCount: this.blockCount,
      errorCount: this.errorCount,
    });
  }

  safeApplyMsg(m) {
    const w = this.wasm;
    if (!w) return;
    this.lastMsgType = m.type;
    try {
      switch (m.type) {
        case 'param':
          if (Number.isFinite(+m.val)) w.aether_set_param(m.idx | 0, +m.val);
          break;
        case 'params':
          for (let i = 0; i < m.list.length; i++) {
            const pair = m.list[i];
            if (Number.isFinite(+pair[1])) w.aether_set_param(pair[0] | 0, +pair[1]);
          }
          break;
        case 'player': {
          const x = Number.isFinite(+m.x) ? +m.x : 0.5;
          const y = Number.isFinite(+m.y) ? +m.y : 0.48;
          const z = Number.isFinite(+m.z) ? +m.z : 0.18;
          const yaw = Number.isFinite(+m.yaw) ? +m.yaw : 0.0;
          this.lastPlayer = { x, y, z, yaw };
          w.aether_set_player(x, y, z, yaw);
          break;
        }
        case 'obj': {
          const x = Number.isFinite(+m.x) ? +m.x : 0.5;
          const y = Number.isFinite(+m.y) ? +m.y : 0.45;
          const z = Number.isFinite(+m.z) ? +m.z : 0.5;
          w.aether_set_obj(m.idx | 0, x, y, z);
          break;
        }
        case 'layout':
          w.aether_set_music_layout(m.mode != null ? (m.mode | 0) : (m.spread ? 2 : 0));
          break;
        case 'trigger':
          w.aether_trigger(m.kind | 0, m.vel != null && Number.isFinite(+m.vel) ? +m.vel : 1.0);
          break;
        case 'panel':
          if (w.aether_trigger_panel) w.aether_trigger_panel(m.idx | 0);
          break;
        case 'synth_param':
          if (w.aether_synth_param && Number.isFinite(+m.val)) w.aether_synth_param(m.idx | 0, +m.val);
          break;
        case 'synth_params':
          if (w.aether_synth_param) {
            for (let i = 0; i < m.list.length; i++) w.aether_synth_param(m.list[i][0] | 0, +m.list[i][1]);
          }
          break;
        case 'note_on':
          if (w.aether_synth_note_on_mpe) w.aether_synth_note_on_mpe(+m.midi, m.vel != null ? +m.vel : 1.0, m.slide || 0, m.press || 0);
          else if (w.aether_synth_note_on) w.aether_synth_note_on(+m.midi);
          break;
        case 'note_off':
          if (m.midi != null && w.aether_synth_note_off_midi) w.aether_synth_note_off_midi(+m.midi);
          else if (w.aether_synth_note_off) w.aether_synth_note_off();
          break;
        case 'mpe_expr':
          if (w.aether_synth_mpe_expr) w.aether_synth_mpe_expr(m.midi != null ? +m.midi : -1, +m.bend || 0, +m.slide || 0, +m.press || 0);
          break;
        case 'wt_update':
          if (w.aether_wt_buf_ptr && m.frames) {
            const ptr = w.aether_wt_buf_ptr();
            const n = Math.min(2048, m.frames.length);
            new Float32Array(this.mem.buffer, ptr, n).set(m.frames.subarray ? m.frames.subarray(0, n) : m.frames.slice(0, n));
          }
          break;
        case 'mseg_update':
          if (w.aether_mseg_buf_ptr && m.points) {
            const ptr = w.aether_mseg_buf_ptr(m.idx | 0);
            const n = Math.min(64, m.points.length);
            new Float32Array(this.mem.buffer, ptr, n).set(m.points.subarray ? m.points.subarray(0, n) : m.points.slice(0, n));
          }
          break;
        case 'mod_set':
          if (w.aether_mod_set) w.aether_mod_set(m.slot | 0, m.active ? 1 : 0, m.src | 0, m.dst | 0, +m.amt);
          break;
        case 'snapin_set':
          if (w.aether_snapin_set) w.aether_snapin_set(m.lane | 0, m.slot | 0, m.kind | 0, m.enabled !== false ? 1 : 0, +m.p1, +m.p2, +m.p3, +m.mix);
          break;
        case 'lane_set':
          if (w.aether_lane_set) w.aether_lane_set(m.lane | 0, +m.gain, +m.pan, m.mute ? 1 : 0, m.solo ? 1 : 0);
          break;
        case 'load_custom_plugin':
          try {
            // Compile user/agent JS DSP plugin: function(l, r, st, p, sr) { return [outL, outR]; }
            const fn = new Function('l', 'r', 'st', 'p', 'sr', m.code || 'return [l, r];');
            this.customPluginState = {};
            const test = fn(0, 0, this.customPluginState, this.customPluginParams, sampleRate);
            if (!Array.isArray(test) || test.length < 2) throw new Error('Plugin must return [outL, outR]');
            this.customPluginFn = fn;
            this.customPluginEnabled = true;
            this.port.postMessage({ type: 'plugin_status', ok: true, name: m.name || 'Custom Plugin' });
          } catch (err) {
            this.customPluginFn = null;
            this.customPluginEnabled = false;
            this.port.postMessage({ type: 'plugin_status', ok: false, error: err && err.message ? err.message : String(err) });
          }
          break;
        case 'custom_plugin_params':
          if (Array.isArray(m.params)) this.customPluginParams = m.params.map((x) => Number.isFinite(+x) ? +x : 0.5);
          if (m.enabled != null) this.customPluginEnabled = !!m.enabled;
          break;
        case 'load_sample':
          if (w.aether_sample_buf_ptr && w.aether_sample_set_len && m.pcm) {
            const ptr = w.aether_sample_buf_ptr();
            const maxN = 480000;
            const n = Math.min(maxN, m.pcm.length);
            const dst = new Float32Array(this.mem.buffer, ptr, n);
            dst.set(m.pcm.subarray(0, n));
            w.aether_sample_set_len(n);
            this.port.postMessage({ type: 'sample_loaded', frames: n });
          }
          break;
        case 'mz_clear':
          if (w.aether_mz_clear) w.aether_mz_clear();
          break;
        case 'mz_zone':
          if (w.aether_mz_staging_ptr && m.pcm) {
            const maxN = 480000;
            const n = Math.min(maxN, m.pcm.length);
            new Float32Array(this.mem.buffer, w.aether_mz_staging_ptr(), n).set(m.pcm.subarray(0, n));
            const hasStereo = !!(m.pcmR && w.aether_mz_staging_r_ptr && w.aether_mz_commit_zone_stereo);
            if (hasStereo) {
              const nr = Math.min(n, m.pcmR.length);
              new Float32Array(this.mem.buffer, w.aether_mz_staging_r_ptr(), nr).set(m.pcmR.subarray(0, nr));
              const cnt = w.aether_mz_commit_zone_stereo(nr, +m.rootMidi, m.sustain ? 1 : 0, 1);
              this.port.postMessage({ type: 'mz_loaded', count: cnt, bank: m.bank || '' });
            } else if (w.aether_mz_commit_zone) {
              const cnt = w.aether_mz_commit_zone(n, +m.rootMidi, m.sustain ? 1 : 0);
              this.port.postMessage({ type: 'mz_loaded', count: cnt, bank: m.bank || '' });
            }
          }
          break;
        case 'comp_preset':
          if (w.aether_comp_load_preset) w.aether_comp_load_preset(m.id | 0);
          break;
        case 'comp_play':
          if (w.aether_comp_set_playing) w.aether_comp_set_playing(m.on ? 1 : 0);
          break;
        case 'comp_seek':
          if (w.aether_comp_seek) w.aether_comp_seek(+m.beat);
          break;
        case 'comp_bpm':
          if (w.aether_comp_set_bpm) w.aether_comp_set_bpm(+m.bpm);
          break;
        case 'comp_delay':
          if (w.aether_comp_set_delay) w.aether_comp_set_delay(+m.ms, +m.fb);
          break;
        case 'comp_trigger':
          if (w.aether_comp_trigger_now) w.aether_comp_trigger_now(m.track | 0, +m.note, m.vel != null ? +m.vel : 0.9, m.dur != null ? +m.dur : 0.5);
          break;
        case 'comp_track':
          if (w.aether_comp_set_track) w.aether_comp_set_track(m.t | 0, m.engine | 0, m.voice | 0, +m.vol, +m.pan, m.space3d ? 1 : 0, +m.x, +m.y, +m.z, m.motion | 0, +m.mSpd, +m.mRad);
          break;
        case 'comp_track_fx':
          if (w.aether_comp_set_track_fx) w.aether_comp_set_track_fx(m.t | 0, +m.cutoff, +m.q, +m.drive, +m.bodeHz, +m.bodeMix, +m.atAmt, m.atScale | 0, +m.delSend, +m.revSend, m.mute ? 1 : 0, m.solo ? 1 : 0);
          break;
        case 'comp_track_env':
          if (w.aether_comp_set_track_env) w.aether_comp_set_track_env(m.t | 0, +m.atk, +m.rel, +m.fm, +m.detune, +m.morph, +m.oct);
          break;
        case 'comp_load_song':
          if (w.aether_comp_reset && m.song) {
            const s = m.song;
            w.aether_comp_reset(s.bpm || 112, s.loop_beats || 32);
            if (s.master && w.aether_comp_set_delay) {
              w.aether_comp_set_delay(s.master.delay_ms != null ? +s.master.delay_ms : 360, s.master.delay_fb != null ? +s.master.delay_fb : 0.44);
            }
            const tracks = s.tracks || [];
            for (let i = 0; i < tracks.length; i++) {
              const t = tracks[i];
              const tid = t.id != null ? (t.id | 0) : i;
              w.aether_comp_set_track(
                tid, t.engine | 0, t.voice | 0,
                t.vol != null ? +t.vol : 0.8, t.pan != null ? +t.pan : 0,
                t.space_3d ? 1 : 0, t.x || 0, t.y || 0, t.z != null ? +t.z : 3,
                t.motion | 0, t.motion_spd != null ? +t.motion_spd : 0.25, t.motion_rad != null ? +t.motion_rad : 5
              );
              w.aether_comp_set_track_env(
                tid, t.atk != null ? +t.atk : 0.02, t.rel != null ? +t.rel : 0.65,
                t.fm != null ? +t.fm : 0.2, t.detune != null ? +t.detune : 0.22,
                t.morph != null ? +t.morph : 0.45, t.oct || 0
              );
              w.aether_comp_set_track_fx(
                tid, t.cutoff != null ? +t.cutoff : 6000, t.q != null ? +t.q : 1.2,
                t.drive != null ? +t.drive : 0.12, t.bode_hz || 0, t.bode_mix || 0,
                t.autotune || 0, (t.autotune_scale != null ? t.autotune_scale : 1) | 0,
                t.delay_send != null ? +t.delay_send : 0.2, t.rev_send != null ? +t.rev_send : 0.45,
                t.mute ? 1 : 0, t.solo ? 1 : 0
              );
            }
            const evs = s.events || [];
            for (let i = 0; i < evs.length; i++) {
              const e = evs[i];
              w.aether_comp_add_event(e.track | 0, +e.beat, e.dur != null ? +e.dur : 0.5, +e.note, e.vel != null ? +e.vel : 0.85);
            }
          }
          break;
      }
    } catch (err) {
      this.reportError('applyMsg:' + m.type, err);
    }
  }

  process(_inputs, outputs) {
    const out = outputs[0];
    if (!out || out.length < 2) return true;
    const outL = out[0];
    const outR = out[1];
    const n = outL.length;

    if (!this.ready || !this.wasm) {
      outL.fill(0);
      outR.fill(0);
      return true;
    }

    try {
      // Apply latest coalesced player pose cleanly once per block!
      if (this.pendingPlayer) {
        const pm = this.pendingPlayer;
        this.pendingPlayer = null;
        this.safeApplyMsg(pm);
      }

      // Feed Live Microphone / External Audio Input directly into Rust WASM buffer!
      if (this.extInPtr) {
        const ext = new Float32Array(this.mem.buffer, this.extInPtr, n);
        const inp = _inputs && _inputs[0] && _inputs[0][0];
        if (inp && inp.length >= n) ext.set(inp.subarray(0, n));
        else ext.fill(0);
      }

      const t0 = typeof performance !== 'undefined' ? performance.now() : 0;
      this.wasm.aether_process(n);
      const t1 = typeof performance !== 'undefined' ? performance.now() : 0;
      if (t1 >= t0 && t0 > 0) {
        const us = (t1 - t0) * 1000.0;
        this.blockUsAvg = this.blockUsAvg === 0 ? us : this.blockUsAvg * 0.92 + us * 0.08;
        if (us > this.maxBlockUs) this.maxBlockUs = us;
        if (us > 2400 && (this.blockCount & 31) === 0) {
          this.port.postMessage({
            type: 'anomaly',
            kind: 'cpu_overrun',
            us: Math.round(us),
            player: this.lastPlayer,
            blockCount: this.blockCount,
          });
        }
      }

      const buf = this.mem.buffer;
      const rustL = new Float32Array(buf, this.outLPtr, n);
      const rustR = new Float32Array(buf, this.outRPtr, n);

      let peak = 0;
      let sumSq = 0;
      let blockNans = 0;
      const cpActive = this.customPluginEnabled && typeof this.customPluginFn === 'function';
      const cpMix = cpActive ? Math.max(0, Math.min(1, this.customPluginParams[3] ?? 0.5)) : 0;
      for (let i = 0; i < n; i++) {
        let l = rustL[i];
        let r = rustR[i];
        if (!Number.isFinite(l)) { l = 0; blockNans++; }
        if (!Number.isFinite(r)) { r = 0; blockNans++; }
        if (cpActive && cpMix > 0.005) {
          try {
            const res = this.customPluginFn(l, r, this.customPluginState, this.customPluginParams, sampleRate);
            if (res && Number.isFinite(res[0]) && Number.isFinite(res[1])) {
              l = Math.max(-1.0, Math.min(1.0, l * (1 - cpMix) + res[0] * cpMix));
              r = Math.max(-1.0, Math.min(1.0, r * (1 - cpMix) + res[1] * cpMix));
            }
          } catch (err) {
            this.customPluginEnabled = false;
            this.port.postMessage({ type: 'plugin_status', ok: false, error: String(err) });
          }
        }
        outL[i] = l;
        outR[i] = r;
        const a = Math.max(Math.abs(l), Math.abs(r));
        if (a > peak) peak = a;
        sumSq += 0.5 * (l * l + r * r);
      }
      this.blockCount += 1;

      if (blockNans > 0) {
        this.nanTotal += blockNans;
        this.port.postMessage({
          type: 'anomaly',
          kind: 'nan_detected',
          blockNans,
          nanTotal: this.nanTotal,
          player: this.lastPlayer,
          blockCount: this.blockCount,
        });
      }

      const rms = Math.sqrt(sumSq / n);
      if (rms < 1e-6) {
        this.silentBlocks += 1;
        // Flag if audio silently died for > 0.35s (~130 blocks at 48kHz)!
        if (this.silentBlocks === 130 && !this.reportedSilence) {
          this.reportedSilence = true;
          this.port.postMessage({
            type: 'anomaly',
            kind: 'silence_dropout',
            silentBlocks: this.silentBlocks,
            player: this.lastPlayer,
            blockCount: this.blockCount,
            agcGain: this.wasm.aether_agc_gain(),
          });
        }
      } else {
        this.silentBlocks = 0;
        this.reportedSilence = false;
      }

      this.smoothedPeak = Math.max(peak, this.smoothedPeak * 0.86);

      if (++this.telemCounter >= 16) {
        this.telemCounter = 0;
        const irEnv = this.irEnvPtr ? new Float32Array(buf, this.irEnvPtr, 64).slice() : null;
        const roomWeights = this.roomWPtr ? new Float32Array(buf, this.roomWPtr, 6).slice() : null;
        const panelAct = this.panelActPtr ? new Float32Array(buf, this.panelActPtr, 20).slice() : null;
        const rayHits = this.rayHitsPtr ? new Float32Array(buf, this.rayHitsPtr, 192).slice() : null;
        const entities = this.entitiesPtr ? new Float32Array(buf, this.entitiesPtr, 4).slice() : null;
        const trackPos = this.trackPosPtr ? new Float32Array(buf, this.trackPosPtr, 24).slice() : null;
        const modOut = this.modOutPtr ? new Float32Array(buf, this.modOutPtr, 16).slice() : null;
        this.port.postMessage({
          type: 'telem',
          agcGain: this.wasm.aether_agc_gain(),
          curRoom: this.wasm.aether_cur_room(),
          activeTerminals: this.wasm.aether_active_terminals(),
          curRt60: this.wasm.aether_cur_rt60(),
          rms,
          peak: this.smoothedPeak,
          blockUs: this.blockUsAvg,
          maxBlockUs: this.maxBlockUs,
          nanTotal: this.nanTotal,
          errorCount: this.errorCount,
          irEnv,
          roomWeights,
          panelAct,
          rayHits,
          entities,
          trackPos,
          modOut,
          compBeat: this.wasm.aether_comp_beat ? this.wasm.aether_comp_beat() : 0,
          rayMfp: this.wasm.aether_ray_mfp ? this.wasm.aether_ray_mfp() : 6.5,
          farRatio: this.wasm.aether_far_ratio ? this.wasm.aether_far_ratio() : 0.35,
        });
      }
    } catch (err) {
      outL.fill(0);
      outR.fill(0);
      this.reportError('process', err);
    }
    return true;
  }
}

registerProcessor('aether-ship-worklet', AetherShipWorklet);
