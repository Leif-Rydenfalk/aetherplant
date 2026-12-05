// Aetherplant v2.1 — Pure Rust/WASM AudioWorkletProcessor
// Runs crates/aether-ship-dsp:
//   - 3x Zero-Latency Partitioned FFT Stereo Convolvers (Chassis Body + Vocal Booth + 6-Bank Morphing Room FFT)
//   - 20 Real Named Purposeful Bridge Console Panels (with live per-panel activity glow + direct panel triggering)
//   - Bassy Heavy Artillery Cannon + Realistic Quiet HEL Laser with Heavy Ventilation & Thermal Cooling
//   - 6-Layer Space Physics, 3D Binaural ITD/Elevation, Modular FX Rack, Non-Pumping Human-Brain AGC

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
    this.pendingMsgs = [];
    this.telemCounter = 0;
    this.smoothedPeak = 0;
    this.blockUsAvg = 0;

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
          this.ready = true;

          // Read the 20 real 3D Bridge panel coordinates straight from Rust WASM memory!
          const txPtr = this.wasm.aether_term_x_ptr();
          const tyPtr = this.wasm.aether_term_y_ptr();
          const tzPtr = this.wasm.aether_term_z_ptr();
          const tx = new Float32Array(this.mem.buffer, txPtr, 20).slice();
          const ty = new Float32Array(this.mem.buffer, tyPtr, 20).slice();
          const tz = new Float32Array(this.mem.buffer, tzPtr, 20).slice();

          for (const pm of this.pendingMsgs) this.applyMsg(pm);
          this.pendingMsgs.length = 0;

          this.port.postMessage({ type: 'ready', sampleRate, tx, ty, tz });
        } catch (err) {
          this.port.postMessage({ type: 'error', message: String(err) });
        }
        return;
      }
      if (!this.ready) {
        this.pendingMsgs.push(m);
        return;
      }
      this.applyMsg(m);
    };
  }

  applyMsg(m) {
    const w = this.wasm;
    if (!w) return;
    switch (m.type) {
      case 'param':
        w.aether_set_param(m.idx | 0, +m.val);
        break;
      case 'params':
        for (let i = 0; i < m.list.length; i++) {
          const pair = m.list[i];
          w.aether_set_param(pair[0] | 0, +pair[1]);
        }
        break;
      case 'player':
        w.aether_set_player(+m.x, +m.y, +m.z, +m.yaw);
        break;
      case 'obj':
        w.aether_set_obj(m.idx | 0, +m.x, +m.y, +m.z);
        break;
      case 'layout':
        w.aether_set_music_layout(m.mode != null ? (m.mode | 0) : (m.spread ? 2 : 0));
        break;
      case 'trigger':
        w.aether_trigger(m.kind | 0, m.vel != null ? +m.vel : 1.0);
        break;
      case 'panel':
        if (w.aether_trigger_panel) w.aether_trigger_panel(m.idx | 0);
        break;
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

    const t0 = typeof performance !== 'undefined' ? performance.now() : 0;
    this.wasm.aether_process(n);
    const t1 = typeof performance !== 'undefined' ? performance.now() : 0;
    if (t1 >= t0 && t0 > 0) {
      const us = (t1 - t0) * 1000.0;
      this.blockUsAvg = this.blockUsAvg === 0 ? us : this.blockUsAvg * 0.92 + us * 0.08;
    }

    const buf = this.mem.buffer;
    const rustL = new Float32Array(buf, this.outLPtr, n);
    const rustR = new Float32Array(buf, this.outRPtr, n);

    let peak = 0;
    let sumSq = 0;
    for (let i = 0; i < n; i++) {
      const l = Number.isFinite(rustL[i]) ? rustL[i] : 0;
      const r = Number.isFinite(rustR[i]) ? rustR[i] : 0;
      outL[i] = l;
      outR[i] = r;
      const a = Math.max(Math.abs(l), Math.abs(r));
      if (a > peak) peak = a;
      sumSq += 0.5 * (l * l + r * r);
    }
    this.smoothedPeak = Math.max(peak, this.smoothedPeak * 0.86);

    if (++this.telemCounter >= 16) {
      this.telemCounter = 0;
      const irEnv = this.irEnvPtr ? new Float32Array(buf, this.irEnvPtr, 64).slice() : null;
      const roomWeights = this.roomWPtr ? new Float32Array(buf, this.roomWPtr, 6).slice() : null;
      const panelAct = this.panelActPtr ? new Float32Array(buf, this.panelActPtr, 20).slice() : null;
      const rayHits = this.rayHitsPtr ? new Float32Array(buf, this.rayHitsPtr, 192).slice() : null;
      this.port.postMessage({
        type: 'telem',
        agcGain: this.wasm.aether_agc_gain(),
        curRoom: this.wasm.aether_cur_room(),
        activeTerminals: this.wasm.aether_active_terminals(),
        curRt60: this.wasm.aether_cur_rt60(),
        rms: Math.sqrt(sumSq / n),
        peak: this.smoothedPeak,
        blockUs: this.blockUsAvg,
        irEnv,
        roomWeights,
        panelAct,
        rayHits,
        rayMfp: this.wasm.aether_ray_mfp ? this.wasm.aether_ray_mfp() : 6.5,
        farRatio: this.wasm.aether_far_ratio ? this.wasm.aether_far_ratio() : 0.35,
      });
    }
    return true;
  }
}

registerProcessor('aether-ship-worklet', AetherShipWorklet);
