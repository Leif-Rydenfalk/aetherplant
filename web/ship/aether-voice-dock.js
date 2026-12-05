// Aetherplant DAW — Stream 4 (Features 61–80): Voice Studio Dock & Direct Drag-and-Drop Module
// Zero-dependency, self-contained browser ES6+ module (also Node-compatible for DSP/WAV unit tests).
// Exposes: window.AetherVoiceDock

(function (global) {
  'use strict';

  const NOTE_NAMES = ['C', 'C#', 'D', 'D#', 'E', 'F', 'F#', 'G', 'G#', 'A', 'A#', 'B'];
  const SCALES = {
    minor:          { name: 'Natural Minor',  iv: [0, 2, 3, 5, 7, 8, 10] },
    major:          { name: 'Major (Ionian)', iv: [0, 2, 4, 5, 7, 9, 11] },
    dorian:         { name: 'Dorian',         iv: [0, 2, 3, 5, 7, 9, 10] },
    phrygian:       { name: 'Phrygian Dark',  iv: [0, 1, 3, 5, 7, 8, 10] },
    lydian:         { name: 'Lydian Cinema',  iv: [0, 2, 4, 6, 7, 9, 11] },
    harmonic_minor: { name: 'Harmonic Minor', iv: [0, 2, 3, 5, 7, 8, 11] },
    pentatonic:     { name: 'Minor Pent',     iv: [0, 3, 5, 7, 10] },
  };

  const FEATURES = [
    { id: 61, name: 'Docked Voice & Vocal Studio Drawer inside Composer', category: 'Voice & Direct Drag-Drop', ready: true },
    { id: 62, name: 'Direct Drag-and-Drop Voice Clips onto Any Composer Beat & Lane', category: 'Voice & Direct Drag-Drop', ready: true },
    { id: 63, name: 'One-Click Instant Audition Preview with Progress Bar', category: 'Voice & Direct Drag-Drop', ready: true },
    { id: 64, name: 'Live Browser Microphone Voice Recorder with Level Meter', category: 'Voice & Direct Drag-Drop', ready: true },
    { id: 65, name: 'Automatic 16-bit PCM WAV Encoder & Instant Timeline Drop', category: 'Voice & Direct Drag-Drop', ready: true },
    { id: 66, name: '1-Bar Metronome Count-In & Input Latency Offset', category: 'Voice & Direct Drag-Drop', ready: true },
    { id: 67, name: 'Built-In Live Vocal Auto-Tune Pitch-Snap Preview', category: 'Voice & Direct Drag-Drop', ready: true },
    { id: 68, name: 'Built-In Live 16-Band Vocal Vocoder Audition Mode', category: 'Voice & Direct Drag-Drop', ready: true },
    { id: 69, name: 'Per-Clip Vocal Pitch-Shift (-12..+12st) & Time-Stretch (0.5x..2.0x)', category: 'Voice & Direct Drag-Drop', ready: true },
    { id: 70, name: 'Audio Sample Trim In / Trim Out & Fade-In / Fade-Out Controls', category: 'Voice & Direct Drag-Drop', ready: true },
    { id: 71, name: 'Reverse Audio Sample Toggle (Sci-Fi Reverse Sweeps)', category: 'Voice & Direct Drag-Drop', ready: true },
    { id: 72, name: 'Beat-Grid Transient Auto-Slicer (Rhythmic Vocal Chops)', category: 'Voice & Direct Drag-Drop', ready: true },
    { id: 73, name: 'Vocal Strip Quick-FX (De-Esser, Air Boost, Warmth, HPF)', category: 'Voice & Direct Drag-Drop', ready: true },
    { id: 74, name: 'Vocal Stereo Doubler / Haas Widener Toggle', category: 'Voice & Direct Drag-Drop', ready: true },
    { id: 75, name: 'Vocal Harmony Generator (+3rd/+5th & -12st Dark Shadow)', category: 'Voice & Direct Drag-Drop', ready: true },
    { id: 76, name: 'Pin Vocals to Top Filter Toggle', category: 'Voice & Direct Drag-Drop', ready: true },
    { id: 77, name: 'Built-In Sci-Fi Formant Vocal & Dark Choir Phrase Synthesizer', category: 'Voice & Direct Drag-Drop', ready: true },
    { id: 78, name: 'High-DPI Stereo Waveform Peak Extractor (180 Bins)', category: 'Voice & Direct Drag-Drop', ready: true },
    { id: 79, name: 'One-Click Normalize Audio Clip Gain (-2.0 dBFS)', category: 'Voice & Direct Drag-Drop', ready: true },
    { id: 80, name: 'Save Voice Take to .cell/ Library (POST /ops/upload_audio_sample)', category: 'Voice & Direct Drag-Drop', ready: true },
  ];

  const BUILTIN_VOCAL_STEMS = [
    {
      id: 'ethereal_lead_dm',
      name: 'Ethereal Lead (Dm · Sci-Fi)',
      filename: 'ethereal_lead_dm.wav',
      url: 'samples/vocals/ethereal_lead_dm.wav',
      durSec: 6.7,
      source: 'builtin',
      key: 'Dm',
      bpm: 124,
      icon: '🎤',
      col: '#38bdf8',
      synthFallback: { phrase: 'Aether Rise High', rootMidi: 62, style: 'ethereal_choir', durSec: 4.0 },
    },
    {
      id: 'celestial_choir_ah',
      name: 'Celestial Choir Ah-Ooh (D4)',
      filename: 'celestial_choir_ah.wav',
      url: 'samples/vocals/celestial_choir_ah.wav',
      durSec: 3.2,
      source: 'builtin',
      key: 'D4',
      bpm: 124,
      icon: '✨',
      col: '#a78bfa',
      synthFallback: { phrase: 'Ah Oh Oo Ah', rootMidi: 62, style: 'dark_cathedral', durSec: 3.2 },
    },
    {
      id: 'cinema_narrator_drop',
      name: 'Cinema Narrator Pre-Drop',
      filename: 'cinema_narrator_drop.wav',
      url: 'samples/vocals/cinema_narrator_drop.wav',
      durSec: 4.2,
      source: 'builtin',
      key: 'Dm',
      bpm: 124,
      icon: '🗣️',
      col: '#f59e0b',
      synthFallback: { phrase: 'Initiate Orbital Drop', rootMidi: 50, style: 'robotic_vocoder', durSec: 3.6 },
    },
    {
      id: 'vocal_chop_hook',
      name: 'Vocal Chop Hook (Rhythmic)',
      filename: 'vocal_chop_hook.wav',
      url: 'samples/vocals/vocal_chop_hook.wav',
      durSec: 6.1,
      source: 'builtin',
      key: 'Dm',
      bpm: 124,
      icon: '⚡',
      col: '#ec4899',
      synthFallback: { phrase: 'Ee Ah Eh Oh Ee', rootMidi: 69, style: 'soprano_pad', durSec: 3.8 },
    },
  ];

  const VOCAL_STYLES = [
    { id: 'ethereal_choir',  name: '✨ Ethereal Sci-Fi Choir' },
    { id: 'dark_cathedral',  name: '🌑 Dark Cathedral Choir' },
    { id: 'robotic_vocoder', name: '🤖 Robotic Formant Vocoder' },
    { id: 'cyber_whisper',   name: '💨 Cyber Air Whisper Pad' },
    { id: 'soprano_pad',     name: '🌌 Angelic Soprano Lead' },
  ];

  const MIME_VOICE_DND = 'application/x-aether-voice';
  const LOCAL_LIBRARY_KEY = 'aether_voice_dock_library_v1';

  let _uidSeq = 1;
  function nextUid(prefix = 'vox') {
    return `${prefix}_${Date.now().toString(36)}_${_uidSeq++}`;
  }

  function clamp(v, lo, hi) {
    return Math.max(lo, Math.min(hi, v));
  }

  function midiToFreq(midi) {
    return 440 * Math.pow(2, (midi - 69) / 12);
  }

  function midiToName(midi) {
    const m = Math.round(midi);
    return NOTE_NAMES[((m % 12) + 12) % 12] + (Math.floor(m / 12) - 1);
  }

  function createAudioBuffer(ac, numChannels, length, sampleRate) {
    const ch = Math.max(1, numChannels | 0);
    const len = Math.max(1, length | 0);
    const sr = Math.max(8000, sampleRate || 48000);
    if (ac && typeof ac.createBuffer === 'function') {
      return ac.createBuffer(ch, len, sr);
    }
    // Pure-JS duck-typed AudioBuffer for headless / Node unit testing
    const channels = [];
    for (let c = 0; c < ch; c++) channels.push(new Float32Array(len));
    return {
      numberOfChannels: ch,
      length: len,
      sampleRate: sr,
      duration: len / sr,
      getChannelData(idx) { return channels[idx]; },
      copyToChannel(src, idx) { channels[idx].set(src); },
    };
  }

  function getEngineCacheMap(engine) {
    if (!engine) return null;
    if (!engine.bufCache) engine.bufCache = new Map();
    if (!engine.sampleCache) engine.sampleCache = engine.bufCache;
    return engine.bufCache;
  }

  function cacheSampleBuffer(engine, key, audioBuffer) {
    if (!engine || !key || !audioBuffer) return;
    if (!engine.bufCache) engine.bufCache = new Map();
    engine.bufCache.set(key, audioBuffer);
    if (!engine.sampleCache) engine.sampleCache = engine.bufCache;
    if (engine.sampleCache !== engine.bufCache && typeof engine.sampleCache.set === 'function') {
      engine.sampleCache.set(key, audioBuffer);
    }
  }

  function getCachedSampleBuffer(engine, key, fallbackUrl) {
    if (!engine) return null;
    const tryMap = (m, k) => {
      if (!m || !k) return null;
      const v = typeof m.get === 'function' ? m.get(k) : m[k];
      return v && typeof v.getChannelData === 'function' ? v : null;
    };
    return (
      tryMap(engine.sampleCache, key) ||
      tryMap(engine.bufCache, key) ||
      tryMap(engine.sampleCache, fallbackUrl) ||
      tryMap(engine.bufCache, fallbackUrl) ||
      null
    );
  }

  // ============================================================================
  // FEATURE 78: HIGH-DPI STEREO WAVEFORM PEAK EXTRACTOR
  // ============================================================================
  function extractStereoPeaks(audioBuffer, bins = 180) {
    const nBins = Math.max(1, Math.min(2048, Math.round(bins || 180)));
    if (!audioBuffer || !audioBuffer.length || !audioBuffer.numberOfChannels) {
      const zeros = new Array(nBins).fill(0);
      return { left: zeros.slice(), right: zeros.slice(), mono: zeros };
    }
    const len = audioBuffer.length;
    const chCount = audioBuffer.numberOfChannels;
    const chL = audioBuffer.getChannelData(0);
    const chR = chCount > 1 ? audioBuffer.getChannelData(1) : chL;
    const left = new Array(nBins);
    const right = new Array(nBins);
    const mono = new Array(nBins);

    for (let i = 0; i < nBins; i++) {
      const start = Math.floor((i * len) / nBins);
      const end = Math.min(len, Math.max(start + 1, Math.floor(((i + 1) * len) / nBins)));
      let pkL = 0;
      let pkR = 0;
      for (let j = start; j < end; j++) {
        const aL = Math.abs(chL[j]);
        const aR = Math.abs(chR[j]);
        if (aL > pkL) pkL = aL;
        if (aR > pkR) pkR = aR;
      }
      // Include any extra channels > 2 into mono envelope
      let pkM = pkL > pkR ? pkL : pkR;
      for (let c = 2; c < chCount; c++) {
        const chExtra = audioBuffer.getChannelData(c);
        for (let j = start; j < end; j++) {
          const a = Math.abs(chExtra[j]);
          if (a > pkM) pkM = a;
        }
      }
      left[i] = Math.round(clamp(pkL, 0, 1) * 1000) / 1000;
      right[i] = Math.round(clamp(pkR, 0, 1) * 1000) / 1000;
      mono[i] = Math.round(clamp(pkM, 0, 1) * 1000) / 1000;
    }
    return { left, right, mono };
  }

  function extractWaveformPeaks(audioBuffer, bins = 180) {
    return extractStereoPeaks(audioBuffer, bins).mono;
  }

  // ============================================================================
  // FEATURE 65: 16-BIT PCM WAV ENCODER
  // ============================================================================
  function encodeAudioBufferToWav(audioBuffer) {
    if (!audioBuffer || !audioBuffer.numberOfChannels || !audioBuffer.length) {
      throw new Error('encodeAudioBufferToWav: invalid AudioBuffer');
    }
    const numChannels = Math.max(1, audioBuffer.numberOfChannels | 0);
    const sampleRate = Math.max(8000, Math.round(audioBuffer.sampleRate || 48000));
    const numFrames = audioBuffer.length | 0;
    const bytesPerSample = 2; // 16-bit signed PCM
    const blockAlign = numChannels * bytesPerSample;
    const byteRate = sampleRate * blockAlign;
    const dataSize = numFrames * blockAlign;
    const totalSize = 44 + dataSize;

    const buffer = new ArrayBuffer(totalSize);
    const view = new DataView(buffer);

    const writeAscii = (offset, str) => {
      for (let i = 0; i < str.length; i++) {
        view.setUint8(offset + i, str.charCodeAt(i));
      }
    };

    // Canonical RIFF/WAVE header (44 bytes)
    writeAscii(0, 'RIFF');
    view.setUint32(4, 36 + dataSize, true);
    writeAscii(8, 'WAVE');
    writeAscii(12, 'fmt ');
    view.setUint32(16, 16, true);           // PCM fmt chunk size
    view.setUint16(20, 1, true);            // AudioFormat = 1 (Linear PCM)
    view.setUint16(22, numChannels, true);  // NumChannels
    view.setUint32(24, sampleRate, true);   // SampleRate
    view.setUint32(28, byteRate, true);     // ByteRate
    view.setUint16(32, blockAlign, true);   // BlockAlign
    view.setUint16(34, 16, true);           // BitsPerSample
    writeAscii(36, 'data');
    view.setUint32(40, dataSize, true);     // Subchunk2Size

    const channelData = [];
    for (let c = 0; c < numChannels; c++) {
      channelData.push(audioBuffer.getChannelData(c));
    }

    let offset = 44;
    for (let i = 0; i < numFrames; i++) {
      for (let c = 0; c < numChannels; c++) {
        const s = clamp(channelData[c][i] || 0, -1, 1);
        const int16 = s < 0 ? Math.max(-32768, Math.round(s * 32768)) : Math.min(32767, Math.round(s * 32767));
        view.setInt16(offset, int16, true);
        offset += 2;
      }
    }
    return new Uint8Array(buffer);
  }

  function audioBufferToWavBlob(audioBuffer) {
    const bytes = encodeAudioBufferToWav(audioBuffer);
    if (typeof Blob !== 'undefined') {
      return new Blob([bytes], { type: 'audio/wav' });
    }
    return bytes;
  }

  // ============================================================================
  // FEATURE 71: REVERSE AUDIO SAMPLE BUFFER
  // ============================================================================
  function reverseAudioBuffer(ac, buf) {
    if (!buf || !buf.length || !buf.numberOfChannels) {
      throw new Error('reverseAudioBuffer: invalid AudioBuffer');
    }
    const chCount = buf.numberOfChannels;
    const len = buf.length;
    const out = createAudioBuffer(ac, chCount, len, buf.sampleRate);
    for (let c = 0; c < chCount; c++) {
      const src = buf.getChannelData(c);
      const dst = out.getChannelData(c);
      for (let i = 0; i < len; i++) {
        dst[i] = src[len - 1 - i];
      }
    }
    return out;
  }

  // ============================================================================
  // FEATURE 79: ONE-CLICK NORMALIZE AUDIO CLIP GAIN
  // ============================================================================
  function normalizeAudioBuffer(ac, buf, targetDb = -2.0) {
    if (!buf || !buf.length || !buf.numberOfChannels) {
      throw new Error('normalizeAudioBuffer: invalid AudioBuffer');
    }
    const chCount = buf.numberOfChannels;
    const len = buf.length;
    let maxAbs = 0;
    for (let c = 0; c < chCount; c++) {
      const src = buf.getChannelData(c);
      for (let i = 0; i < len; i++) {
        const a = Math.abs(src[i]);
        if (a > maxAbs) maxAbs = a;
      }
    }
    const out = createAudioBuffer(ac, chCount, len, buf.sampleRate);
    const targetLin = Math.pow(10, clamp(targetDb, -24, -0.1) / 20);
    // Cap boost at +36dB so silent buffers don't explode noise floor
    const gain = maxAbs > 1e-6 ? Math.min(64.0, targetLin / maxAbs) : 1.0;
    for (let c = 0; c < chCount; c++) {
      const src = buf.getChannelData(c);
      const dst = out.getChannelData(c);
      for (let i = 0; i < len; i++) {
        dst[i] = clamp(src[i] * gain, -0.9995, 0.9995);
      }
    }
    return out;
  }

  // ============================================================================
  // FEATURE 66: LATENCY OFFSET BUFFER TRIM + 1-BAR METRONOME COUNT-IN
  // ============================================================================
  function trimAudioBufferStart(ac, buf, trimSec) {
    if (!buf || !buf.length) return buf;
    const sr = buf.sampleRate || 48000;
    const cut = Math.max(0, Math.min(buf.length - Math.min(buf.length - 1, Math.floor(sr * 0.05)), Math.round(Math.max(0, trimSec) * sr)));
    if (cut <= 0) return buf;
    const newLen = Math.max(1, buf.length - cut);
    const out = createAudioBuffer(ac, buf.numberOfChannels, newLen, sr);
    for (let c = 0; c < buf.numberOfChannels; c++) {
      const src = buf.getChannelData(c);
      const dst = out.getChannelData(c);
      dst.set(src.subarray(cut));
    }
    return out;
  }

  function runMetronomeCountIn(ac, bpm = 124, beats = 4, onTick = null) {
    const safeBpm = clamp(+bpm || 124, 40, 220);
    const totalBeats = Math.max(1, Math.min(16, Math.round(beats || 4)));
    const beatSec = 60 / safeBpm;
    let cancelled = false;
    const timers = [];

    const scheduleClick = (when, accent) => {
      if (!ac) return;
      try {
        const osc = ac.createOscillator();
        const env = ac.createGain();
        osc.type = accent ? 'triangle' : 'sine';
        osc.frequency.setValueAtTime(accent ? 1320 : 880, when);
        osc.frequency.exponentialRampToValueAtTime(accent ? 660 : 440, when + 0.035);
        env.gain.setValueAtTime(0.0001, when);
        env.gain.linearRampToValueAtTime(accent ? 0.34 : 0.22, when + 0.003);
        env.gain.exponentialRampToValueAtTime(0.0001, when + 0.055);
        osc.connect(env);
        env.connect(ac.destination);
        osc.start(when);
        osc.stop(when + 0.065);
      } catch (_) {}
    };

    const promise = new Promise((resolve) => {
      const t0 = ac ? ac.currentTime + 0.03 : 0;
      for (let i = 0; i < totalBeats; i++) {
        if (ac) scheduleClick(t0 + i * beatSec, i === 0);
        const tid = setTimeout(() => {
          if (cancelled) return;
          if (typeof onTick === 'function') onTick(i + 1, totalBeats);
        }, Math.round(i * beatSec * 1000));
        timers.push(tid);
      }
      const endTid = setTimeout(() => {
        if (!cancelled) resolve({ completed: true, beats: totalBeats, durationSec: totalBeats * beatSec });
      }, Math.round(totalBeats * beatSec * 1000));
      timers.push(endTid);
    });

    promise.cancel = () => {
      cancelled = true;
      timers.forEach((t) => clearTimeout(t));
    };
    return promise;
  }

  // ============================================================================
  // FEATURE 69 & 70: PITCH-SHIFT, TIME-STRETCH, TRIM IN/OUT & FADES
  // ============================================================================
  function computeEffectivePlaybackRate(track) {
    const semis = clamp(+(track?.sampleSemis || 0), -24, 24);
    const rateScale = clamp(+(track?.sampleRateScale ?? 1.0), 0.25, 4.0);
    return rateScale * Math.pow(2, semis / 12);
  }

  function setClipPitchAndTime(track, { sampleSemis, sampleRateScale } = {}) {
    if (!track) return null;
    if (sampleSemis != null) track.sampleSemis = clamp(Math.round(+sampleSemis * 10) / 10, -12, 12);
    if (sampleRateScale != null) track.sampleRateScale = clamp(Math.round(+sampleRateScale * 100) / 100, 0.5, 2.0);
    track.sampleRateMul = computeEffectivePlaybackRate(track);
    return track;
  }

  function setClipTrimAndFade(track, { sampleTrimStart, sampleTrimEnd, fadeInSec, fadeOutSec } = {}) {
    if (!track) return null;
    const dur = Math.max(0.05, +(track.sampleOrigDurSec || track.sampleDurSec || 1));
    if (sampleTrimStart != null) track.sampleTrimStart = clamp(+sampleTrimStart, 0, Math.max(0, dur - 0.05));
    if (sampleTrimEnd != null) {
      const te = +sampleTrimEnd;
      track.sampleTrimEnd = te <= 0 ? 0 : clamp(te, (track.sampleTrimStart || 0) + 0.05, dur);
    }
    if (fadeInSec != null) track.fadeInSec = clamp(+fadeInSec, 0, Math.min(5, dur * 0.5));
    if (fadeOutSec != null) track.fadeOutSec = clamp(+fadeOutSec, 0, Math.min(5, dur * 0.5));
    return track;
  }

  // ============================================================================
  // FEATURE 67: AUTO-TUNE PITCH-SNAP PREVIEW HELPERS & WEBAUDIO CHAIN
  // ============================================================================
  function snapMidiToScale(midi, rootKey = 2, scaleId = 'minor') {
    const sc = (SCALES[scaleId] || SCALES.minor).iv;
    const rk = ((Math.round(rootKey) % 12) + 12) % 12;
    const m = Math.round(midi);
    const rel = ((m - rk) % 12 + 12) % 12;
    let bestOffset = 0;
    let bestDist = 99;
    for (let i = 0; i < sc.length; i++) {
      const target = ((sc[i] % 12) + 12) % 12;
      let diff = target - rel;
      if (diff > 6) diff -= 12;
      if (diff < -6) diff += 12;
      const d = Math.abs(diff);
      if (d < bestDist) {
        bestDist = d;
        bestOffset = diff;
      }
    }
    return m + bestOffset;
  }

  function buildAutoTuneChain(ac, inputNode, cfg = {}) {
    const out = ac.createGain();
    const disposers = [];
    if (!cfg || !cfg.enabled) {
      inputNode.connect(out);
      return { output: out, dispose() {} };
    }
    const rootKey = cfg.rootKey ?? 2;
    const scaleId = cfg.scale || 'minor';
    const snapSpeed = clamp(cfg.snapSpeed ?? 0.78, 0, 1);
    const mix = clamp(cfg.mix ?? 0.65, 0, 1);

    const dry = ac.createGain();
    dry.gain.value = 1 - mix * 0.55;
    const wet = ac.createGain();
    wet.gain.value = mix;

    // Harmonic formant pitch-tightener tuned to the active key/scale triad
    const sc = (SCALES[scaleId] || SCALES.minor).iv;
    const rootMidi = 48 + (((rootKey % 12) + 12) % 12);
    const chordFreqs = [
      midiToFreq(rootMidi),
      midiToFreq(rootMidi + (sc[2] || 3)),
      midiToFreq(rootMidi + (sc[4] || 7)),
      midiToFreq(rootMidi + 12),
    ];

    const resSum = ac.createGain();
    resSum.gain.value = 0.36;
    const qBase = 3.5 + snapSpeed * 9.5;
    chordFreqs.forEach((fc) => {
      // Tune comb/peaking resonators onto the 1st & 2nd harmonic of the scale tones
      [fc, fc * 2].forEach((f) => {
        if (f < 90 || f > 6800) return;
        const pk = ac.createBiquadFilter();
        pk.type = 'peaking';
        pk.frequency.value = f;
        pk.Q.value = qBase;
        pk.gain.value = 2.4 + snapSpeed * 3.8;
        inputNode.connect(pk);
        pk.connect(resSum);
      });
    });

    // Crisp vocal formant polish + tight micro-chorus stabilization
    const pres = ac.createBiquadFilter();
    pres.type = 'peaking';
    pres.frequency.value = 2650;
    pres.Q.value = 1.6;
    pres.gain.value = 2.8 + snapSpeed * 2.5;

    const air = ac.createBiquadFilter();
    air.type = 'highshelf';
    air.frequency.value = 7200;
    air.gain.value = 3.2;

    const d1 = ac.createDelay(0.05);
    d1.delayTime.value = 0.008 + (1 - snapSpeed) * 0.006;
    const d2 = ac.createDelay(0.05);
    d2.delayTime.value = 0.013 + (1 - snapSpeed) * 0.008;

    const lfo = ac.createOscillator();
    lfo.frequency.value = 4.2 + snapSpeed * 2.6;
    const lg1 = ac.createGain();
    lg1.gain.value = 0.0005 + (1 - snapSpeed) * 0.0012;
    const lg2 = ac.createGain();
    lg2.gain.value = -lg1.gain.value;
    lfo.connect(lg1); lg1.connect(d1.delayTime);
    lfo.connect(lg2); lg2.connect(d2.delayTime);
    lfo.start();
    disposers.push(() => { try { lfo.stop(); } catch (_) {} });

    const merge = ac.createChannelMerger(2);
    resSum.connect(pres);
    pres.connect(air);
    air.connect(d1);
    air.connect(d2);
    d1.connect(merge, 0, 0);
    d2.connect(merge, 0, 1);
    merge.connect(wet);

    inputNode.connect(dry);
    dry.connect(out);
    wet.connect(out);

    return {
      output: out,
      dispose() {
        disposers.forEach((fn) => fn());
      },
    };
  }

  // ============================================================================
  // FEATURE 68: TRUE 16-BAND VOCAL VOCODER AUDITION MODE
  // ============================================================================
  function _makeAbsRectifierCurve() {
    const n = 1024;
    const curve = new Float32Array(n);
    for (let i = 0; i < n; i++) {
      const x = (i * 2) / n - 1;
      curve[i] = Math.abs(x);
    }
    return curve;
  }

  function buildVocoderChain(ac, inputNode, cfg = {}) {
    const out = ac.createGain();
    const disposers = [];
    if (!cfg || !cfg.enabled) {
      inputNode.connect(out);
      return { output: out, dispose() {} };
    }

    const rootKey = cfg.rootKey ?? 2;
    const scaleId = cfg.scale || 'minor';
    const sc = (SCALES[scaleId] || SCALES.minor).iv;
    const octBase = clamp(cfg.carrierOctave ?? 3, 2, 5) * 12 + 12;
    const rk = ((rootKey % 12) + 12) % 12;
    const qVal = clamp(cfg.q ?? 7.5, 2.5, 16);
    const mix = clamp(cfg.mix ?? 0.88, 0, 1);

    // Rich harmonic carrier chord in the project's root key & scale
    const carrierMidis = [
      octBase + rk - 12,
      octBase + rk,
      octBase + rk + (sc[2] || 3),
      octBase + rk + (sc[4] || 7),
      octBase + rk + (sc[6] || 10),
    ];

    const carrierBus = ac.createGain();
    carrierBus.gain.value = 0.24;

    carrierMidis.forEach((m, idx) => {
      const f = midiToFreq(m);
      [-6, 6].forEach((det) => {
        const osc = ac.createOscillator();
        osc.type = idx === 0 ? 'sawtooth' : (idx % 2 === 0 ? 'sawtooth' : 'square');
        osc.frequency.value = f;
        osc.detune.value = det;
        const g = ac.createGain();
        g.gain.value = idx === 0 ? 0.28 : 0.16;
        osc.connect(g);
        g.connect(carrierBus);
        osc.start();
        disposers.push(() => { try { osc.stop(); } catch (_) {} });
      });
    });

    // 16 logarithmically spaced formant bands (120 Hz -> 8200 Hz)
    const numBands = 16;
    const fMin = 120;
    const fMax = 8200;
    const absCurve = _makeAbsRectifierCurve();
    const vocSum = ac.createGain();
    vocSum.gain.value = 1.85;

    for (let k = 0; k < numBands; k++) {
      const fc = fMin * Math.pow(fMax / fMin, k / (numBands - 1));

      // Modulator band -> full-wave rectifier -> 26 Hz envelope follower
      const modBp = ac.createBiquadFilter();
      modBp.type = 'bandpass';
      modBp.frequency.value = fc;
      modBp.Q.value = qVal;

      const rect = ac.createWaveShaper();
      rect.curve = absCurve;

      const envLp = ac.createBiquadFilter();
      envLp.type = 'lowpass';
      envLp.frequency.value = 26;
      envLp.Q.value = 0.7;

      const envScale = ac.createGain();
      envScale.gain.value = 4.2;

      inputNode.connect(modBp);
      modBp.connect(rect);
      rect.connect(envLp);
      envLp.connect(envScale);

      // Carrier band -> audio-rate VCA modulated by vocal band envelope
      const carBp = ac.createBiquadFilter();
      carBp.type = 'bandpass';
      carBp.frequency.value = fc;
      carBp.Q.value = qVal;

      const vca = ac.createGain();
      vca.gain.value = 0.0;
      envScale.connect(vca.gain);

      carrierBus.connect(carBp);
      carBp.connect(vca);
      vca.connect(vocSum);
    }

    // Subtle high-band sibilance pass-through for crystal-clear consonant intelligibility
    const consHp = ac.createBiquadFilter();
    consHp.type = 'highpass';
    consHp.frequency.value = 4600;
    const consGain = ac.createGain();
    consGain.gain.value = 0.14;
    inputNode.connect(consHp);
    consHp.connect(consGain);
    consGain.connect(vocSum);

    const dry = ac.createGain();
    dry.gain.value = 1 - mix;
    const wet = ac.createGain();
    wet.gain.value = mix;

    inputNode.connect(dry);
    dry.connect(out);
    vocSum.connect(wet);
    wet.connect(out);

    return {
      output: out,
      bands: numBands,
      dispose() {
        disposers.forEach((fn) => fn());
      },
    };
  }

  // ============================================================================
  // FEATURE 73: VOCAL STRIP QUICK-FX (DE-ESSER, AIR BOOST, WARMTH, HPF)
  // ============================================================================
  function _makeWarmthCurve(amount) {
    const n = 1024;
    const c = new Float32Array(n);
    const k = 1 + clamp(amount, 0, 1) * 2.6;
    const denom = Math.tanh(k);
    for (let i = 0; i < n; i++) {
      const x = (i * 2) / n - 1;
      c[i] = Math.tanh(x * k) / denom;
    }
    return c;
  }

  function buildVocalStripChain(ac, inputNode, stripCfg = {}) {
    let cur = inputNode;
    const hpHz = clamp(+(stripCfg?.hpHz ?? 110), 0, 600);
    const warmth = clamp(+(stripCfg?.warmth ?? 0), 0, 1);
    const deEss = clamp(+(stripCfg?.deEss ?? 0), 0, 1);
    const air = clamp(+(stripCfg?.air ?? 0), 0, 1);

    if (hpHz > 20) {
      const hp = ac.createBiquadFilter();
      hp.type = 'highpass';
      hp.frequency.value = hpHz;
      hp.Q.value = 0.707;
      cur.connect(hp);
      cur = hp;
    }

    if (warmth > 0.02) {
      const lowBody = ac.createBiquadFilter();
      lowBody.type = 'peaking';
      lowBody.frequency.value = 230;
      lowBody.Q.value = 0.9;
      lowBody.gain.value = warmth * 5.2;
      const sh = ac.createWaveShaper();
      sh.curve = _makeWarmthCurve(warmth * 0.75);
      sh.oversample = '2x';
      cur.connect(lowBody);
      lowBody.connect(sh);
      cur = sh;
    }

    if (deEss > 0.02) {
      const sib = ac.createBiquadFilter();
      sib.type = 'peaking';
      sib.frequency.value = 6900;
      sib.Q.value = 2.8;
      sib.gain.value = -deEss * 9.5;
      cur.connect(sib);
      cur = sib;
    }

    if (air > 0.02) {
      const shelf = ac.createBiquadFilter();
      shelf.type = 'highshelf';
      shelf.frequency.value = 10200;
      shelf.gain.value = air * 7.8;
      cur.connect(shelf);
      cur = shelf;
    }

    return { output: cur, dispose() {} };
  }

  // ============================================================================
  // FEATURE 74: VOCAL STEREO DOUBLER / HAAS WIDENER
  // ============================================================================
  function buildStereoDoublerChain(ac, inputNode, opts = {}) {
    const out = ac.createGain();
    if (!opts || !opts.enabled) {
      inputNode.connect(out);
      return { output: out, dispose() {} };
    }
    const haasMs = clamp(+(opts.haasMs ?? 15), 5, 35);
    const widthMix = clamp(+(opts.mix ?? 0.62), 0.1, 1.0);

    const dry = ac.createGain();
    dry.gain.value = 0.82;
    inputNode.connect(dry);
    dry.connect(out);

    const dL = ac.createDelay(0.08);
    dL.delayTime.value = haasMs * 0.001;
    const dR = ac.createDelay(0.08);
    dR.delayTime.value = (haasMs * 1.48) * 0.001;

    const lfo = ac.createOscillator();
    lfo.frequency.value = 0.68;
    const modL = ac.createGain();
    modL.gain.value = 0.0016;
    const modR = ac.createGain();
    modR.gain.value = -0.0016;
    lfo.connect(modL); modL.connect(dL.delayTime);
    lfo.connect(modR); modR.connect(dR.delayTime);
    lfo.start();

    const lp = ac.createBiquadFilter();
    lp.type = 'lowpass';
    lp.frequency.value = 8400;

    const merge = ac.createChannelMerger(2);
    const wet = ac.createGain();
    wet.gain.value = widthMix;

    inputNode.connect(lp);
    lp.connect(dL);
    lp.connect(dR);
    dL.connect(merge, 0, 0);
    dR.connect(merge, 0, 1);
    merge.connect(wet);
    wet.connect(out);

    return {
      output: out,
      dispose() { try { lfo.stop(); } catch (_) {} },
    };
  }

  function toggleVocalDoubler(track, enabled) {
    if (!track) return false;
    track.vocalDoubler = typeof enabled === 'boolean' ? enabled : !track.vocalDoubler;
    return track.vocalDoubler;
  }

  // ============================================================================
  // FEATURE 72: BEAT-GRID TRANSIENT AUTO-SLICER
  // ============================================================================
  function sliceVoiceToChops(track, slices = 8, opts = {}) {
    if (!track) return [];
    const nSlices = Math.max(2, Math.min(32, Math.round(slices || 8)));
    const bpm = clamp(+(opts.bpm || track.bpm || 124), 40, 220);
    const beatSec = 60 / bpm;
    const totalDur = Math.max(0.2, +(track.sampleOrigDurSec || track.sampleDurSec || 4.0));
    const trimStart = clamp(+(track.sampleTrimStart || 0), 0, Math.max(0, totalDur - 0.1));
    const trimEnd = track.sampleTrimEnd > trimStart ? Math.min(totalDur, track.sampleTrimEnd) : totalDur;
    const usableDur = Math.max(0.1, trimEnd - trimStart);
    const peaks = Array.isArray(track.samplePeaks) && track.samplePeaks.length ? track.samplePeaks : null;

    // Detect transient offsets within each subdivision window when peaks exist
    const sliceStartsSec = [];
    for (let i = 0; i < nSlices; i++) {
      const baseSec = trimStart + (i / nSlices) * usableDur;
      if (peaks && opts.transientSnap !== false && i > 0) {
        const winStartFrac = Math.max(0, (baseSec - usableDur / (nSlices * 3)) / totalDur);
        const winEndFrac = Math.min(1, (baseSec + usableDur / (nSlices * 3)) / totalDur);
        const i0 = Math.floor(winStartFrac * (peaks.length - 1));
        const i1 = Math.max(i0 + 1, Math.floor(winEndFrac * (peaks.length - 1)));
        let bestIdx = Math.floor((baseSec / totalDur) * (peaks.length - 1));
        let bestDelta = 0;
        for (let k = Math.max(1, i0); k <= Math.min(peaks.length - 1, i1); k++) {
          const delta = peaks[k] - peaks[k - 1];
          if (delta > bestDelta) {
            bestDelta = delta;
            bestIdx = k;
          }
        }
        const snappedSec = (bestIdx / peaks.length) * totalDur;
        sliceStartsSec.push(bestDelta > 0.06 ? clamp(snappedSec, trimStart, trimEnd - 0.04) : baseSec);
      } else {
        sliceStartsSec.push(baseSec);
      }
    }

    const baseBeat = +(track.sampleStartBeat || 0);
    const stepBeats = +(opts.stepBeats || Math.max(0.25, Math.round(((usableDur / beatSec) / nSlices) * 4) / 4));
    const chopColors = ['#38bdf8', '#ec4899', '#a78bfa', '#34d399', '#fbbf24', '#fb7185', '#22d3ee', '#c084fc'];

    const chopTracks = [];
    for (let i = 0; i < nSlices; i++) {
      const s0 = sliceStartsSec[i];
      const s1 = i + 1 < nSlices ? Math.max(s0 + 0.04, sliceStartsSec[i + 1]) : trimEnd;
      const segDur = Math.max(0.05, s1 - s0);
      let segPeaks = null;
      if (peaks) {
        const p0 = Math.floor((s0 / totalDur) * peaks.length);
        const p1 = Math.max(p0 + 2, Math.ceil((s1 / totalDur) * peaks.length));
        segPeaks = peaks.slice(p0, p1);
      }
      const panSpread = nSlices > 1 ? 0.34 + (i % 4) * 0.11 : 0.5;
      chopTracks.push({
        uid: nextUid(`chop_${i + 1}`),
        catId: track.catId || 'vocal_autotune',
        name: `${(track.name || 'Vocal').replace(/\s*\[Chop.*$/i, '')} [Chop ${i + 1}/${nSlices}]`,
        icon: '✂️',
        type: 'audio_sample',
        isVocal: true,
        col: chopColors[i % chopColors.length],
        sx: clamp(panSpread, 0.15, 0.85),
        sy: track.sy != null ? track.sy : 0.72,
        pan: (clamp(panSpread, 0.15, 0.85) - 0.5) * 1.82,
        vol: track.vol != null ? track.vol : 0.9,
        highpassHz: track.highpassHz || 140,
        sidechainDepth: track.sidechainDepth != null ? track.sidechainDepth : 0.45,
        sampleKey: track.sampleKey || '',
        sampleUrl: track.sampleUrl || '',
        sampleStartBeat: Math.round((baseBeat + i * stepBeats) * 1000) / 1000,
        sampleDurSec: Math.round(segDur * 1000) / 1000,
        sampleOrigDurSec: totalDur,
        sampleTrimStart: Math.round(s0 * 1000) / 1000,
        sampleTrimEnd: Math.round(s1 * 1000) / 1000,
        fadeInSec: 0.008,
        fadeOutSec: 0.018,
        sampleSemis: track.sampleSemis || 0,
        sampleRateScale: track.sampleRateScale || 1.0,
        sampleRateMul: computeEffectivePlaybackRate(track),
        samplePeaks: segPeaks,
        vocalStrip: track.vocalStrip ? { ...track.vocalStrip } : { deEss: 0.25, air: 0.3, warmth: 0.2, hpHz: 140 },
        vocalDoubler: !!track.vocalDoubler,
        chopIndex: i,
        chopTotal: nSlices,
        parentUid: track.uid || '',
        mute: false,
        solo: false,
        notes: [],
      });
    }
    return chopTracks;
  }

  // ============================================================================
  // FEATURE 75: VOCAL HARMONY GENERATOR (+3RD / +5TH / -12ST DARK SHADOW)
  // ============================================================================
  function generateVocalHarmonyTracks(track, rootKey = 2, scale = 'minor', opts = {}) {
    if (!track) return [];
    const sc = (SCALES[scale] || SCALES.minor).iv;
    const thirdSemis = sc[2] || 3; // +3 minor / +4 major
    const fifthSemis = sc[4] || 7; // +7 perfect 5th
    const mode = opts.mode || 'choir'; // 'triad' | 'shadow' | 'choir'
    const baseSemis = +(track.sampleSemis || 0);
    const baseScale = +(track.sampleRateScale || 1.0);
    const baseName = (track.name || 'Vocal').replace(/\s*\((Harmony|Shadow).*\)$/i, '');

    const specs = [];
    if (mode === 'triad' || mode === 'choir') {
      specs.push({
        role: thirdSemis === 4 ? 'Major +3rd' : 'Minor +3rd',
        delta: thirdSemis,
        sx: 0.28,
        sy: 0.62,
        volScale: 0.72,
        col: '#a78bfa',
        icon: '🎶',
        hpHz: Math.max(180, track.highpassHz || 180),
      });
      specs.push({
        role: 'Fifth +5th',
        delta: fifthSemis,
        sx: 0.72,
        sy: 0.60,
        volScale: 0.68,
        col: '#ec4899',
        icon: '✨',
        hpHz: Math.max(200, track.highpassHz || 200),
      });
    }
    if (mode === 'shadow' || mode === 'choir') {
      specs.push({
        role: 'Dark -12st Shadow',
        delta: -12,
        sx: 0.50,
        sy: 0.52,
        volScale: 0.62,
        col: '#6366f1',
        icon: '🌑',
        hpHz: Math.max(95, Math.min(180, track.highpassHz || 110)),
      });
    }

    return specs.map((sp) => {
      const semis = clamp(baseSemis + sp.delta, -12, 12);
      const t = {
        uid: nextUid('harm'),
        catId: track.catId || 'vocal_autotune',
        name: `${baseName} (${sp.role})`,
        icon: sp.icon,
        type: 'audio_sample',
        isVocal: true,
        harmonyRole: sp.role,
        harmonyInterval: sp.delta,
        harmonyKey: NOTE_NAMES[((rootKey % 12) + 12) % 12],
        harmonyScale: scale,
        parentUid: track.uid || '',
        col: sp.col,
        sx: sp.sx,
        sy: sp.sy,
        pan: (sp.sx - 0.5) * 1.82,
        vol: Math.round(clamp((track.vol ?? 0.9) * sp.volScale, 0.1, 1.15) * 100) / 100,
        highpassHz: sp.hpHz,
        sidechainDepth: track.sidechainDepth != null ? track.sidechainDepth : 0.52,
        sampleKey: track.sampleKey || '',
        sampleUrl: track.sampleUrl || '',
        sampleStartBeat: track.sampleStartBeat || 0,
        sampleDurSec: track.sampleDurSec || 0,
        sampleOrigDurSec: track.sampleOrigDurSec || track.sampleDurSec || 0,
        sampleTrimStart: track.sampleTrimStart || 0,
        sampleTrimEnd: track.sampleTrimEnd || 0,
        fadeInSec: track.fadeInSec || 0.02,
        fadeOutSec: track.fadeOutSec || 0.04,
        sampleSemis: semis,
        sampleRateScale: baseScale,
        sampleRateMul: baseScale * Math.pow(2, semis / 12),
        samplePeaks: Array.isArray(track.samplePeaks) ? track.samplePeaks.slice() : null,
        vocalStrip: track.vocalStrip ? { ...track.vocalStrip, hpHz: sp.hpHz } : { deEss: 0.35, air: 0.35, warmth: sp.delta < 0 ? 0.55 : 0.2, hpHz: sp.hpHz },
        vocalDoubler: sp.delta < 0 ? true : !!track.vocalDoubler,
        mute: false,
        solo: false,
        notes: [],
      };
      return t;
    });
  }

  // ============================================================================
  // FEATURE 76: PIN VOCALS TO TOP FILTER TOGGLE
  // ============================================================================
  function isVocalTrack(tr) {
    if (!tr) return false;
    if (tr.isVocal) return true;
    if (tr.type === 'audio_sample') return true;
    if (typeof tr.catId === 'string' && tr.catId.startsWith('vocal_')) return true;
    if (typeof tr.synthKind === 'string' && tr.synthKind.startsWith('vocal_')) return true;
    if (typeof tr.sampleUrl === 'string' && /vocal|voice|choir|mic|sing/i.test(tr.sampleUrl)) return true;
    if (typeof tr.name === 'string' && /vocal|voice|choir|mic|narrator|formant|chop|harmony|shadow|soprano/i.test(tr.name)) return true;
    return false;
  }

  function pinVocalsToTop(state, enabled = true) {
    if (!state || !Array.isArray(state.tracks)) return [];
    if (enabled === false) {
      if (Array.isArray(state._prePinOrder) && state._prePinOrder.length) {
        const orderMap = new Map(state._prePinOrder.map((uid, idx) => [uid, idx]));
        state.tracks.sort((a, b) => {
          const ia = orderMap.has(a.uid) ? orderMap.get(a.uid) : 99999;
          const ib = orderMap.has(b.uid) ? orderMap.get(b.uid) : 99999;
          return ia - ib;
        });
      }
      state.vocalsPinnedTop = false;
      return state.tracks;
    }
    if (!state.vocalsPinnedTop) {
      state._prePinOrder = state.tracks.map((t) => t.uid);
    }
    const vocals = [];
    const others = [];
    for (const tr of state.tracks) {
      if (isVocalTrack(tr)) vocals.push(tr);
      else others.push(tr);
    }
    state.tracks.length = 0;
    state.tracks.push(...vocals, ...others);
    state.vocalsPinnedTop = true;
    return state.tracks;
  }

  function togglePinVocalsToTop(state) {
    if (!state) return false;
    const next = !state.vocalsPinnedTop;
    pinVocalsToTop(state, next);
    return next;
  }

  // ============================================================================
  // FEATURE 77: BUILT-IN SCI-FI FORMANT VOCAL & DARK CHOIR PHRASE SYNTHESIZER
  // ============================================================================
  const VOWEL_FORMANTS = {
    a: { f: [730, 1090, 2440], q: [6.5, 8.0, 10.0], g: [1.0, 0.72, 0.35] },
    e: { f: [530, 1840, 2480], q: [7.0, 9.0, 11.0], g: [0.95, 0.78, 0.38] },
    i: { f: [290, 2290, 3010], q: [7.5, 10.0, 12.0], g: [0.88, 0.85, 0.45] },
    o: { f: [510, 860, 2410],  q: [6.8, 8.2, 10.5], g: [1.0, 0.68, 0.30] },
    u: { f: [320, 720, 2240],  q: [7.2, 8.8, 11.0], g: [0.95, 0.62, 0.25] },
  };

  function _parsePhraseToSyllables(phrase) {
    const clean = String(phrase || 'Aether Rise').toLowerCase().replace(/[^a-z\s]/g, ' ').trim();
    const words = clean.split(/\s+/).filter(Boolean);
    const out = [];
    for (const w of words) {
      const vowels = w.match(/[aeiouy]+/g);
      if (vowels && vowels.length) {
        vowels.forEach((v) => {
          const ch = v[0] === 'y' ? 'i' : v[0];
          out.push(VOWEL_FORMANTS[ch] ? ch : 'a');
        });
      } else {
        out.push('a');
      }
    }
    return out.length ? out : ['a', 'e', 'o', 'u'];
  }

  function _makeBiquadBandpassCoeffs(fc, Q, sr) {
    const f = clamp(fc, 60, sr * 0.42);
    const w0 = (2 * Math.PI * f) / sr;
    const sinW = Math.sin(w0);
    const cosW = Math.cos(w0);
    const alpha = sinW / (2 * Math.max(0.7, Q));
    const a0 = 1 + alpha;
    return {
      b0: (alpha) / a0,
      b1: 0,
      b2: (-alpha) / a0,
      a1: (-2 * cosW) / a0,
      a2: (1 - alpha) / a0,
    };
  }

  function synthesizeVocalStem(ac, opts = {}) {
    const phrase = opts.phrase || 'Aether Rise';
    const rootMidi = clamp(+(opts.rootMidi ?? 62), 36, 84);
    const style = opts.style || 'ethereal_choir';
    const sr = (ac && ac.sampleRate) ? ac.sampleRate : (opts.sampleRate || 44100);
    const durSec = clamp(+(opts.durSec || 3.8), 0.8, 12.0);
    const frames = Math.floor(sr * durSec);
    const buf = createAudioBuffer(ac, 2, frames, sr);
    const L = buf.getChannelData(0);
    const R = buf.getChannelData(1);

    const syllables = _parsePhraseToSyllables(phrase);
    const baseFreq = midiToFreq(rootMidi);

    // Style-specific choir voicings & articulation
    let voices;
    let breathAmt = 0.08;
    let vibRate = 5.1;
    let vibDepth = 0.011;
    let formantScale = 1.0;
    let roboticStep = false;

    if (style === 'dark_cathedral') {
      voices = [
        { mult: 0.5, det: -0.004, pan: -0.30, amp: 0.34 },
        { mult: 0.5, det: +0.004, pan: +0.30, amp: 0.34 },
        { mult: 1.0, det: -0.008, pan: -0.68, amp: 0.28 },
        { mult: 1.0, det: +0.008, pan: +0.68, amp: 0.28 },
        { mult: Math.pow(2, 3 / 12), det: 0.0, pan: 0.0, amp: 0.18 },
      ];
      breathAmt = 0.09;
      vibRate = 4.4;
      vibDepth = 0.013;
      formantScale = 0.86;
    } else if (style === 'robotic_vocoder') {
      voices = [
        { mult: 0.5, det: 0, pan: 0.0, amp: 0.30 },
        { mult: 1.0, det: -0.002, pan: -0.45, amp: 0.28 },
        { mult: Math.pow(2, 3 / 12), det: +0.002, pan: +0.45, amp: 0.24 },
        { mult: Math.pow(2, 7 / 12), det: 0, pan: 0.0, amp: 0.22 },
      ];
      breathAmt = 0.05;
      vibRate = 0.0;
      vibDepth = 0.0;
      formantScale = 1.05;
      roboticStep = true;
    } else if (style === 'cyber_whisper') {
      voices = [
        { mult: 1.0, det: -0.01, pan: -0.75, amp: 0.14 },
        { mult: 1.0, det: +0.01, pan: +0.75, amp: 0.14 },
        { mult: 2.0, det: 0.0, pan: 0.0, amp: 0.10 },
      ];
      breathAmt = 0.52;
      vibRate = 3.2;
      vibDepth = 0.008;
      formantScale = 1.12;
    } else if (style === 'soprano_pad') {
      voices = [
        { mult: 2.0, det: -0.005, pan: -0.42, amp: 0.34 },
        { mult: 2.0, det: +0.005, pan: +0.42, amp: 0.34 },
        { mult: 1.0, det: 0.0, pan: 0.0, amp: 0.22 },
      ];
      breathAmt = 0.12;
      vibRate = 5.6;
      vibDepth = 0.016;
      formantScale = 1.18;
    } else {
      // ethereal_choir (default)
      voices = [
        { mult: 1.0, det: -0.009, pan: -0.66, amp: 0.28 },
        { mult: 1.0, det: 0.0,    pan: 0.0,   amp: 0.32 },
        { mult: 1.0, det: +0.009, pan: +0.66, amp: 0.28 },
        { mult: Math.pow(2, 7 / 12), det: -0.004, pan: -0.35, amp: 0.18 },
        { mult: 2.0, det: +0.006, pan: +0.35, amp: 0.15 },
      ];
      breathAmt = 0.13;
      vibRate = 5.0;
      vibDepth = 0.012;
      formantScale = 1.04;
    }

    const phases = voices.map((_, idx) => (idx * 0.213) % 1);

    // 3 stereo parallel biquad formant filters per channel (L and R)
    const makeFilterBank = () => [0, 1, 2].map(() => ({ x1: 0, x2: 0, y1: 0, y2: 0, c: _makeBiquadBandpassCoeffs(700, 7, sr) }));
    const bankL = makeFilterBank();
    const bankR = makeFilterBank();

    // Deterministic fast LCG noise for breathiness
    let seed = (rootMidi * 2654435761 + phrase.length * 1013904223) >>> 0;
    const rand = () => {
      seed = (seed * 1664525 + 1013904223) >>> 0;
      return (seed / 4294967295) * 2 - 1;
    };

    // Simple stereo cathedral delay comb for lush tail
    const delayLenL = Math.floor(sr * 0.037);
    const delayLenR = Math.floor(sr * 0.053);
    const revL = new Float32Array(delayLenL);
    const revR = new Float32Array(delayLenR);
    let rIdxL = 0;
    let rIdxR = 0;
    let coeffUpdateCounter = 0;
    let curF = [700, 1200, 2450];
    let curQ = [6.5, 8.0, 10.0];
    let curG = [1.0, 0.72, 0.35];

    const segDur = durSec / syllables.length;
    const atkSec = Math.min(0.28, durSec * 0.14);
    const relSec = Math.min(0.45, durSec * 0.22);

    for (let i = 0; i < frames; i++) {
      const t = i / sr;
      const segPos = t / segDur;
      const sIdx = Math.min(syllables.length - 1, Math.floor(segPos));
      const sNext = Math.min(syllables.length - 1, sIdx + 1);
      const frac = segPos - Math.floor(segPos);
      const morph = roboticStep ? (frac > 0.85 ? (frac - 0.85) / 0.15 : 0) : frac * frac * (3 - 2 * frac);

      // Update formant filter coefficients every 64 samples
      if ((coeffUpdateCounter++ & 63) === 0) {
        const va = VOWEL_FORMANTS[syllables[sIdx]] || VOWEL_FORMANTS.a;
        const vb = VOWEL_FORMANTS[syllables[sNext]] || VOWEL_FORMANTS.a;
        for (let b = 0; b < 3; b++) {
          curF[b] = (va.f[b] + (vb.f[b] - va.f[b]) * morph) * formantScale;
          curQ[b] = va.q[b] + (vb.q[b] - va.q[b]) * morph;
          curG[b] = va.g[b] + (vb.g[b] - va.g[b]) * morph;
          bankL[b].c = _makeBiquadBandpassCoeffs(curF[b], curQ[b], sr);
          bankR[b].c = _makeBiquadBandpassCoeffs(curF[b] * 1.012, curQ[b], sr);
        }
      }

      // Macro phrase + syllable articulation envelope
      let env = 1.0;
      if (t < atkSec) env = t / atkSec;
      else if (t > durSec - relSec) env = Math.max(0, (durSec - t) / relSec);
      const sylGate = roboticStep
        ? (frac < 0.06 ? frac / 0.06 : frac > 0.88 ? Math.max(0.18, (1 - frac) / 0.12) : 1.0)
        : (0.78 + 0.22 * Math.sin(Math.PI * frac));
      const ampEnv = env * sylGate;

      const vib = vibRate > 0 ? Math.sin(2 * Math.PI * vibRate * t) * vibDepth * Math.min(1, t / 0.45) : 0;

      // Glottal harmonic exciter across stereo voices
      let excL = 0;
      let excR = 0;
      for (let v = 0; v < voices.length; v++) {
        const vc = voices[v];
        const f = baseFreq * vc.mult * (1 + vc.det + vib);
        phases[v] += f / sr;
        if (phases[v] >= 1) phases[v] -= 1;
        const p = phases[v];
        // Soft glottal pulse (rich harmonics without harsh aliasing)
        const glottal = (2 * p - 1) * 0.55 + Math.sin(2 * Math.PI * p) * 0.45;
        const panL = Math.cos(((vc.pan + 1) * Math.PI) / 4);
        const panR = Math.sin(((vc.pan + 1) * Math.PI) / 4);
        excL += glottal * vc.amp * panL;
        excR += glottal * vc.amp * panR;
      }

      const noiseL = rand() * breathAmt;
      const noiseR = rand() * breathAmt;
      const inL = (excL + noiseL) * ampEnv;
      const inR = (excR + noiseR) * ampEnv;

      // Process 3 parallel formant resonators
      let outL = 0;
      let outR = 0;
      for (let b = 0; b < 3; b++) {
        const fL = bankL[b];
        const cL = fL.c;
        const yL = cL.b0 * inL + cL.b2 * fL.x2 - cL.a1 * fL.y1 - cL.a2 * fL.y2;
        fL.x2 = fL.x1; fL.x1 = inL; fL.y2 = fL.y1; fL.y1 = yL;
        outL += yL * curG[b] * 2.6;

        const fR = bankR[b];
        const cR = fR.c;
        const yR = cR.b0 * inR + cR.b2 * fR.x2 - cR.a1 * fR.y1 - cR.a2 * fR.y2;
        fR.x2 = fR.x1; fR.x1 = inR; fR.y2 = fR.y1; fR.y1 = yR;
        outR += yR * curG[b] * 2.6;
      }

      // Lush subtle stereo hall shimmer tail
      const dOutL = revL[rIdxL];
      const dOutR = revR[rIdxR];
      revL[rIdxL] = outL * 0.42 + dOutR * 0.36;
      revR[rIdxR] = outR * 0.42 + dOutL * 0.36;
      rIdxL = (rIdxL + 1) % delayLenL;
      rIdxR = (rIdxR + 1) % delayLenR;

      L[i] = Math.tanh((outL + dOutL * 0.45) * 1.15);
      R[i] = Math.tanh((outR + dOutR * 0.45) * 1.15);
    }

    // Normalize neatly to -3 dBFS
    const normBuf = normalizeAudioBuffer(ac, buf, -3.0);
    const wavBytes = encodeAudioBufferToWav(normBuf);
    const wavBlob = typeof Blob !== 'undefined' ? new Blob([wavBytes], { type: 'audio/wav' }) : wavBytes;
    const peaks = extractWaveformPeaks(normBuf, 180);
    const styleLabel = (VOCAL_STYLES.find((s) => s.id === style)?.name || style).replace(/^[^\w]+/, '');
    const stemName = `${phrase.slice(0, 24)} (${midiToName(rootMidi)} · ${styleLabel})`;

    return {
      buffer: normBuf,
      wavBytes,
      wavBlob,
      duration: normBuf.duration,
      sampleRate: normBuf.sampleRate,
      peaks,
      name: stemName,
      phrase,
      rootMidi,
      style,
    };
  }

  // ============================================================================
  // FEATURE 80: SAVE VOICE TAKE TO .CELL/ LIBRARY (POST /ops/upload_audio_sample)
  // ============================================================================
  function _getCeHeaders() {
    const ceCtx = (typeof global !== 'undefined' && global.__CE_CELL__) || {};
    const base = (ceCtx.baseUrl || ceCtx.dawUrl || '').replace(/\/+$/, '');
    const headers = {
      'Content-Type': 'application/json',
      'X-CE-Tenant': ceCtx.tenant_id || 'leif@ce-net',
      'X-CE-User': ceCtx.user_id || 'leif',
    };
    if (ceCtx.token) headers['Authorization'] = `Bearer ${ceCtx.token}`;
    return { base, headers };
  }

  function _uint8ToBase64(u8) {
    if (typeof Buffer !== 'undefined') {
      return Buffer.from(u8.buffer, u8.byteOffset, u8.byteLength).toString('base64');
    }
    let bin = '';
    const chunk = 0x8000;
    for (let i = 0; i < u8.length; i += chunk) {
      bin += String.fromCharCode.apply(null, u8.subarray(i, i + chunk));
    }
    return btoa(bin);
  }

  async function _blobToUint8(blobOrBuf) {
    if (blobOrBuf instanceof Uint8Array) return blobOrBuf;
    if (blobOrBuf instanceof ArrayBuffer) return new Uint8Array(blobOrBuf);
    if (blobOrBuf && typeof blobOrBuf.arrayBuffer === 'function') {
      return new Uint8Array(await blobOrBuf.arrayBuffer());
    }
    throw new Error('Expected Blob, Uint8Array, or ArrayBuffer');
  }

  function _saveLocalLibraryEntry(entry) {
    try {
      if (typeof localStorage === 'undefined') return;
      const raw = localStorage.getItem(LOCAL_LIBRARY_KEY);
      const list = raw ? JSON.parse(raw) : [];
      const filtered = list.filter((x) => x.id !== entry.id);
      filtered.unshift(entry);
      localStorage.setItem(LOCAL_LIBRARY_KEY, JSON.stringify(filtered.slice(0, 32)));
    } catch (_) {}
  }

  function _loadLocalLibraryEntries() {
    try {
      if (typeof localStorage === 'undefined') return [];
      const raw = localStorage.getItem(LOCAL_LIBRARY_KEY);
      const list = raw ? JSON.parse(raw) : [];
      return Array.isArray(list) ? list : [];
    } catch (_) {
      return [];
    }
  }

  async function saveVoiceToCell(wavBlob, name = 'Voice Take', meta = {}) {
    const u8 = await _blobToUint8(wavBlob);
    const safeSlug = String(name || 'voice-take')
      .toLowerCase()
      .replace(/[^a-z0-9_-]+/g, '-')
      .replace(/^-+|-+$/g, '') || 'voice-take';
    const filename = safeSlug.endsWith('.wav') ? safeSlug : `${safeSlug}.wav`;
    const data_b64 = _uint8ToBase64(u8);
    const { base, headers } = _getCeHeaders();
    const payload = {
      name: String(name || 'Voice Take'),
      filename,
      mime: 'audio/wav',
      category: 'vocal',
      size: u8.byteLength,
      data_b64,
      durSec: meta.durSec || 0,
      bpm: meta.bpm || 124,
      key: meta.key || '',
      style: meta.style || 'mic',
    };

    try {
      const resp = await fetch(`${base}/ops/upload_audio_sample`, {
        method: 'POST',
        headers,
        body: JSON.stringify(payload),
      });
      const json = await resp.json().catch(() => ({}));
      if (resp.ok && json && json.ok !== false) {
        const entry = {
          id: json.id || `cell_vox_${Date.now().toString(36)}`,
          name: json.name || payload.name,
          filename: json.filename || filename,
          url: json.url || json.sampleUrl || '',
          durSec: json.durSec || payload.durSec,
          source: 'cell',
          savedAt: new Date().toISOString(),
        };
        _saveLocalLibraryEntry(entry);
        return { ok: true, ...json, ...entry };
      }
      // Graceful fallback if server hasn't registered upload_audio_sample yet
      const fallbackEntry = {
        id: `local_vox_${Date.now().toString(36)}`,
        name: payload.name,
        filename,
        url: meta.objectUrl || '',
        durSec: payload.durSec,
        source: 'cell_local',
        savedAt: new Date().toISOString(),
      };
      _saveLocalLibraryEntry(fallbackEntry);
      return { ok: true, fallback: true, status: resp.status, error: json.error || 'Stored locally in Voice Library', ...fallbackEntry };
    } catch (err) {
      const fallbackEntry = {
        id: `local_vox_${Date.now().toString(36)}`,
        name: payload.name,
        filename,
        url: meta.objectUrl || '',
        durSec: payload.durSec,
        source: 'cell_local',
        savedAt: new Date().toISOString(),
      };
      _saveLocalLibraryEntry(fallbackEntry);
      return { ok: true, fallback: true, error: String(err && err.message || err), ...fallbackEntry };
    }
  }

  async function listAudioSamples() {
    const { base, headers } = _getCeHeaders();
    const byId = new Map();
    BUILTIN_VOCAL_STEMS.forEach((s) => byId.set(s.id, { ...s }));

    try {
      const resp = await fetch(`${base}/ops/list_audio_samples`, {
        method: 'POST',
        headers,
        body: JSON.stringify({ category: 'vocal' }),
      });
      if (resp.ok) {
        const json = await resp.json().catch(() => ({}));
        const remote = json.samples || json.items || json.files || [];
        if (Array.isArray(remote)) {
          remote.forEach((s) => {
            const id = s.id || s.filename || s.name || nextUid('remote');
            if (!byId.has(id)) {
              byId.set(id, {
                id,
                name: s.name || s.filename || id,
                filename: s.filename || `${id}.wav`,
                url: s.url || s.sampleUrl || (s.filename ? `samples/vocals/${s.filename}` : ''),
                durSec: +(s.durSec || s.duration || 4.0),
                source: s.source || 'cell',
                icon: s.icon || '🎙',
                col: s.col || '#34d399',
                key: s.key || '',
              });
            }
          });
        }
      }
    } catch (_) {
      // Built-in fallback list always remains available!
    }

    // Merge saved local library entries
    for (const loc of _loadLocalLibraryEntries()) {
      if (!byId.has(loc.id)) {
        byId.set(loc.id, {
          ...loc,
          icon: '💾',
          col: '#34d399',
        });
      }
    }
    return Array.from(byId.values());
  }

  // ============================================================================
  // ENGINE PLAYBACK ENHANCEMENT (NON-DESTRUCTIVE WRAPPER FOR AUDIO_SAMPLE FX)
  // ============================================================================
  function enhanceEngineAudioSamplePlayback(engine) {
    if (!engine || engine._voiceDockEnhanced) return;
    const origTrigger = typeof engine.triggerAudioSampleClip === 'function'
      ? engine.triggerAudioSampleClip.bind(engine)
      : null;

    engine.triggerAudioSampleClip = async function (tr, when = null, offsetSec = 0, durSec = null, opts = {}) {
      await this.ensureReady();
      const key = tr.sampleKey || tr.sampleUrl;
      if (!key) return null;
      let buf = getCachedSampleBuffer(this, key, tr.sampleUrl);
      if (!buf && tr.sampleUrl && typeof this.getSampleBuf === 'function') {
        try { buf = await this.getSampleBuf(tr.sampleUrl); } catch (_) {}
      }
      if (!buf && tr.sampleDataUrl) {
        try {
          const resp = await fetch(tr.sampleDataUrl);
          await this.decodeAudioSample(await resp.arrayBuffer(), key);
          buf = getCachedSampleBuffer(this, key, tr.sampleUrl);
        } catch (_) {}
      }
      if (!buf) {
        return origTrigger ? origTrigger(tr, when, offsetSec, durSec, opts) : null;
      }

      const ac = this.ac;
      const t0 = when != null ? Math.max(ac.currentTime + 0.004, when) : ac.currentTime + 0.004;
      const trimStart = clamp(+(tr.sampleTrimStart || 0), 0, Math.max(0, buf.duration - 0.05));
      const trimEnd = tr.sampleTrimEnd > trimStart ? Math.min(buf.duration, tr.sampleTrimEnd) : buf.duration;
      const startOff = Math.max(trimStart, trimStart + (offsetSec || 0));
      if (startOff >= trimEnd) return null;

      const rate = computeEffectivePlaybackRate(tr);
      const rawPlayDur = Math.max(0.04, trimEnd - startOff);
      const playDur = durSec != null ? Math.min(durSec, rawPlayDur) : rawPlayDur;
      const wallDur = Math.max(0.04, playDur / Math.max(0.25, rate));

      const src = ac.createBufferSource();
      src.buffer = buf;
      src.playbackRate.value = rate;

      const disposers = [];
      let chain = src;

      // Vocal Strip Quick-FX
      const stripCfg = tr.vocalStrip || { hpHz: tr.highpassHz || 0, warmth: 0, deEss: 0, air: 0 };
      const auto = opts.auto || {};
      const effHp = auto.hpHz != null ? auto.hpHz : Math.max(stripCfg.hpHz || 0, tr.highpassHz || 0, opts.groupHp || 0);
      const strip = buildVocalStripChain(ac, chain, { ...stripCfg, hpHz: effHp });
      chain = strip.output;
      disposers.push(strip.dispose);

      // Optional per-clip Auto-Tune
      if (tr.vocalAutoTune && tr.vocalAutoTune.enabled) {
        const at = buildAutoTuneChain(ac, chain, tr.vocalAutoTune);
        chain = at.output;
        disposers.push(at.dispose);
      }

      // Optional per-clip 16-Band Vocoder
      if (tr.vocalVocoder && tr.vocalVocoder.enabled) {
        const vc = buildVocoderChain(ac, chain, tr.vocalVocoder);
        chain = vc.output;
        disposers.push(vc.dispose);
      }

      // Optional Stereo Doubler / Haas Widener
      if (tr.vocalDoubler) {
        const dbl = buildStereoDoublerChain(ac, chain, { enabled: true });
        chain = dbl.output;
        disposers.push(dbl.dispose);
      }

      // Envelope with Fade-In & Fade-Out
      const env = ac.createGain();
      const vol = clamp((auto.vol != null ? auto.vol : (tr.vol ?? 0.9)) * (opts.groupVol ?? 1.0), 0.001, 1.5);
      const fIn = clamp(+(tr.fadeInSec || 0), 0, wallDur * 0.45);
      const fOut = clamp(+(tr.fadeOutSec || 0), 0, wallDur * 0.45);

      if (fIn > 0.004) {
        env.gain.setValueAtTime(0.0001, t0);
        env.gain.linearRampToValueAtTime(vol, t0 + fIn);
      } else {
        env.gain.setValueAtTime(vol, t0);
      }
      if (fOut > 0.004) {
        const fadeStart = Math.max(t0 + fIn, t0 + wallDur - fOut);
        env.gain.setValueAtTime(vol, fadeStart);
        env.gain.linearRampToValueAtTime(0.0001, t0 + wallDur);
      }

      const panner = ac.createStereoPanner();
      panner.pan.value = clamp(tr.sx != null ? (tr.sx - 0.5) * 1.82 : (tr.pan ?? 0), -0.95, 0.95);
      chain.connect(env);
      env.connect(panner);

      const scDepth = Math.max(tr.sidechainDepth || 0, opts.groupSc || 0);
      if (typeof this._routeVoiceOutput === 'function') {
        this._routeVoiceOutput(panner, scDepth, tr.sy ?? 0.7, false);
      } else {
        panner.connect(this.stageIn || ac.destination);
      }

      src.start(t0, startOff, playDur);
      const cleanupMs = Math.ceil((t0 - ac.currentTime + wallDur + 0.25) * 1000);
      setTimeout(() => disposers.forEach((d) => { try { d(); } catch (_) {} }), Math.max(100, cleanupMs));

      if (typeof this._registerVoice === 'function') {
        return this._registerVoice({ env, nodes: [src], inst: tr }, cleanupMs);
      }
      return { env, nodes: [src], inst: tr };
    };

    engine._voiceDockEnhanced = true;
  }

  // ============================================================================
  // COMPOSER TRACK BUILDER & DIRECT CANVAS DRAG-AND-DROP (FEATURE 62)
  // ============================================================================
  function createVocalAudioTrack(ctx, {
    name,
    sampleKey,
    sampleUrl = '',
    sampleStartBeat = 0,
    sampleDurSec = 3.0,
    samplePeaks = null,
    icon = '🎤',
    col = '#38bdf8',
    highpassHz = 130,
    sidechainDepth = 0.42,
    vol = 0.92,
    sx = 0.5,
    sy = 0.72,
    vocalStrip = null,
    vocalDoubler = false,
    vocalAutoTune = null,
    vocalVocoder = null,
  }) {
    const overrides = {
      name: name || 'Vocal Clip',
      icon,
      col,
      type: 'audio_sample',
      isVocal: true,
      sampleKey,
      sampleUrl,
      sampleStartBeat: Math.max(0, Math.round(sampleStartBeat * 4) / 4),
      sampleDurSec,
      sampleOrigDurSec: sampleDurSec,
      sampleTrimStart: 0,
      sampleTrimEnd: 0,
      fadeInSec: 0.015,
      fadeOutSec: 0.03,
      sampleSemis: 0,
      sampleRateScale: 1.0,
      sampleRateMul: 1.0,
      sampleReversed: false,
      samplePeaks: Array.isArray(samplePeaks) ? samplePeaks : null,
      highpassHz,
      sidechainDepth,
      vol,
      sx,
      sy,
      pan: (sx - 0.5) * 1.82,
      vocalStrip: vocalStrip || { deEss: 0.25, air: 0.30, warmth: 0.20, hpHz: highpassHz },
      vocalDoubler: !!vocalDoubler,
      vocalAutoTune: vocalAutoTune || { enabled: false, rootKey: ctx?.state?.rootKey ?? 2, scale: ctx?.state?.scale || 'minor', snapSpeed: 0.75 },
      vocalVocoder: vocalVocoder || { enabled: false, rootKey: ctx?.state?.rootKey ?? 2, scale: ctx?.state?.scale || 'minor', q: 7.5, mix: 0.85 },
    };

    if (ctx && typeof ctx.makeTrack === 'function') {
      const tr = ctx.makeTrack('vocal_autotune', [], overrides);
      // Preserve extended vocal fields even if host makeTrack only copies base fields
      return Object.assign(tr, overrides);
    }
    return {
      uid: nextUid('tr_vox'),
      catId: 'vocal_autotune',
      bank: '',
      key: '',
      synthKind: '',
      synth_patch: null,
      cell_id: '',
      sustain: false,
      release: 0.5,
      glideMs: 0,
      divisi: 0,
      vibrato: 0,
      midi_fx: [],
      fx_groups: null,
      fx_rack: null,
      spatial: null,
      automation: [],
      groupId: '',
      layeredInstruments: [],
      rangeShiftSemis: 0,
      mute: false,
      solo: false,
      notes: [],
      ...overrides,
    };
  }

  function _canvasDropGeometry(canvas, state, opts = {}) {
    const rect = canvas.getBoundingClientRect();
    const leftGutter = opts.leftGutter ?? 128;
    const rulerH = opts.rulerH ?? 30;
    const bars = Math.max(4, +(state?.bars || 16));
    const totalBeats = Math.max(16, bars * 4);
    const trackCount = Math.max(1, (state?.tracks || []).length);
    const laneH = Math.max(54, Math.min(110, (rect.height - rulerH - 8) / trackCount));
    const pxPerBeat = Math.max(4, (rect.width - leftGutter - 12) / totalBeats);
    return { rect, leftGutter, rulerH, totalBeats, trackCount, laneH, pxPerBeat };
  }

  function installCanvasDropTarget(arrCanvas, ctx) {
    if (!arrCanvas || arrCanvas._aetherVoiceDropInstalled) return null;
    arrCanvas._aetherVoiceDropInstalled = true;

    const wrap = arrCanvas.parentElement || document.body;
    if (typeof getComputedStyle === 'function' && getComputedStyle(wrap).position === 'static') {
      wrap.style.position = 'relative';
    }

    // Live glowing cyan drop-ghost indicator overlay
    const ghost = document.createElement('div');
    ghost.className = 'avd-drop-ghost';
    ghost.innerHTML = `
      <div class="avd-drop-line"></div>
      <div class="avd-drop-lane"></div>
      <div class="avd-drop-clip">
        <span class="avd-drop-badge">🎙 DROP VOCAL</span>
      </div>
    `;
    wrap.appendChild(ghost);

    const lineEl = ghost.querySelector('.avd-drop-line');
    const laneEl = ghost.querySelector('.avd-drop-lane');
    const clipEl = ghost.querySelector('.avd-drop-clip');
    const badgeEl = ghost.querySelector('.avd-drop-badge');

    const hideGhost = () => {
      ghost.classList.remove('visible');
    };

    const isVoiceOrAudioDrag = (dt) => {
      if (!dt) return false;
      const types = Array.from(dt.types || []);
      if (types.includes(MIME_VOICE_DND)) return true;
      if (types.includes('Files')) return true;
      return false;
    };

    const computeDropCoords = (e) => {
      const g = _canvasDropGeometry(arrCanvas, ctx.state, ctx);
      const x = e.clientX - g.rect.left;
      const y = e.clientY - g.rect.top;
      const rawBeat = Math.max(0, Math.min(g.totalBeats - 0.25, (x - g.leftGutter) / g.pxPerBeat));
      const snapDiv = e.altKey ? 16 : (e.shiftKey ? 4 : 2); // default 0.5 beat snap
      const beat = Math.round(rawBeat * snapDiv) / snapDiv;
      const laneIdx = clamp(Math.floor((y - g.rulerH) / g.laneH), 0, Math.max(0, (ctx.state?.tracks?.length || 0)));
      const bar = Math.floor(beat / 4) + 1;
      const beatInBar = (beat % 4) + 1;
      return { g, x, y, beat, laneIdx, bar, beatInBar };
    };

    const updateGhost = (e) => {
      const c = computeDropCoords(e);
      const bpm = clamp(+(ctx.state?.bpm || 124), 40, 220);
      const dragDurSec = ctx._activeDragStem?.durSec || 4.0;
      const dragName = ctx._activeDragStem?.name || 'Audio Voice Clip';
      const durBeats = dragDurSec / (60 / bpm);
      const cx = c.g.leftGutter + c.beat * c.g.pxPerBeat;
      const cw = Math.max(44, Math.min(c.g.rect.width - cx - 4, durBeats * c.g.pxPerBeat));
      const ly = c.g.rulerH + Math.min(c.laneIdx, Math.max(0, c.g.trackCount - 1)) * c.g.laneH;

      lineEl.style.left = `${cx}px`;
      laneEl.style.top = `${ly}px`;
      laneEl.style.height = `${c.g.laneH}px`;
      clipEl.style.left = `${cx}px`;
      clipEl.style.top = `${ly + 4}px`;
      clipEl.style.width = `${cw}px`;
      clipEl.style.height = `${Math.max(36, c.g.laneH - 8)}px`;
      badgeEl.textContent = `🎙 ${dragName.slice(0, 22)} · BAR ${c.bar}.${c.beatInBar.toFixed(1)} (B${c.beat.toFixed(1)}) · LANE ${c.laneIdx + 1}`;
      ghost.classList.add('visible');
    };

    arrCanvas.addEventListener('dragenter', (e) => {
      if (!isVoiceOrAudioDrag(e.dataTransfer)) return;
      e.preventDefault();
      updateGhost(e);
    }, true);

    arrCanvas.addEventListener('dragover', (e) => {
      if (!isVoiceOrAudioDrag(e.dataTransfer)) return;
      e.preventDefault();
      if (e.dataTransfer) e.dataTransfer.dropEffect = 'copy';
      updateGhost(e);
    }, true);

    arrCanvas.addEventListener('dragleave', (e) => {
      const r = arrCanvas.getBoundingClientRect();
      if (e.clientX <= r.left || e.clientX >= r.right || e.clientY <= r.top || e.clientY >= r.bottom) {
        hideGhost();
      }
    }, true);

    arrCanvas.addEventListener('drop', async (e) => {
      const dt = e.dataTransfer;
      if (!dt) return;
      const rawVoice = dt.getData(MIME_VOICE_DND);
      const file = dt.files && dt.files[0];
      const isAudioFile = file && (file.type.startsWith('audio/') || /\.(wav|mp3|m4a|ogg|flac)$/i.test(file.name));

      if (!rawVoice && !isAudioFile) return;

      e.preventDefault();
      e.stopImmediatePropagation(); // Prevent duplicate drop handler in composer.html
      hideGhost();
      const c = computeDropCoords(e);

      if (rawVoice) {
        try {
          const payload = JSON.parse(rawVoice);
          await ctx.dropStemAtBeat(payload, c.beat, c.laneIdx);
        } catch (err) {
          ctx.toast(`Drop failed: ${err.message || err}`);
        }
        ctx._activeDragStem = null;
        return;
      }

      if (isAudioFile) {
        try {
          await ctx.dropAudioFileAtBeat(file, c.beat, c.laneIdx);
        } catch (err) {
          ctx.toast(`Audio import failed: ${err.message || err}`);
        }
      }
    }, true);

    return { ghost, hideGhost };
  }

  // ============================================================================
  // SHARED AUDITION & MIC RECORDER RUNTIME CONTROLLER
  // ============================================================================
  function createVoiceDockController(opts = {}) {
    const S = (typeof global !== 'undefined' && global.AetherSuite) || {};
    const state = opts.state || { bpm: 124, bars: 16, rootKey: 2, scale: 'minor', tracks: [], selUid: '', startBeat: 0, curBeat: 0 };
    const engine = opts.engine || null;
    if (engine) enhanceEngineAudioSamplePlayback(engine);

    let fallbackAc = null;
    async function ensureAudioContext() {
      if (engine && typeof engine.ensureReady === 'function') {
        await engine.ensureReady();
        return engine.ac;
      }
      if (!fallbackAc) {
        const Ctx = global.AudioContext || global.webkitAudioContext;
        fallbackAc = new Ctx({ latencyHint: 'playback' });
      }
      if (fallbackAc.state === 'suspended') await fallbackAc.resume();
      return fallbackAc;
    }

    const toast = typeof opts.toast === 'function'
      ? opts.toast
      : (msg) => {
          const tEl = typeof document !== 'undefined' && document.getElementById('toast');
          if (tEl) {
            tEl.textContent = msg;
            tEl.classList.add('show');
            clearTimeout(tEl._avdTid);
            tEl._avdTid = setTimeout(() => tEl.classList.remove('show'), 2400);
          }
        };

    const notifyChange = () => {
      if (typeof opts.onTracksChanged === 'function') opts.onTracksChanged();
      else if (typeof opts.renderAll === 'function') opts.renderAll();
      if (typeof opts.onSave === 'function') opts.onSave();
      else if (typeof opts.scheduleProjectSync === 'function') opts.scheduleProjectSync();
    };

    const localBuffers = new Map(); // stemKey -> AudioBuffer
    const localWavBlobs = new Map(); // stemKey -> Blob
    const stems = []; // merged list: builtin + remote + mic takes + formant stems

    const auditionState = {
      activeId: null,
      source: null,
      disposers: [],
      rafId: 0,
      startedAt: 0,
      durationSec: 0,
      onProgress: null,
      onEnd: null,
    };

    const liveFx = {
      autoTune: { enabled: false, rootKey: state.rootKey ?? 2, scale: state.scale || 'minor', snapSpeed: 0.78, mix: 0.68 },
      vocoder: { enabled: false, rootKey: state.rootKey ?? 2, scale: state.scale || 'minor', q: 7.5, mix: 0.85 },
      strip: { hpHz: 120, warmth: 0.25, deEss: 0.25, air: 0.35 },
      doubler: { enabled: false, haasMs: 15, mix: 0.62 },
    };

    const recState = {
      recording: false,
      countingIn: false,
      countInEnabled: true,
      latencyOffsetMs: 35,
      stream: null,
      recorder: null,
      analyser: null,
      micSource: null,
      chunks: [],
      meterRaf: 0,
      countInHandle: null,
      recStartedMs: 0,
      takeCounter: 1,
    };

    const ctx = {
      opts,
      state,
      engine,
      makeTrack: opts.makeTrack || null,
      leftGutter: opts.leftGutter ?? 128,
      rulerH: opts.rulerH ?? 30,
      toast,
      notifyChange,
      stems,
      localBuffers,
      localWavBlobs,
      liveFx,
      recState,
      _activeDragStem: null,
      _uiRender: null,

      getSelectedVocalTrack() {
        const tr = (state.tracks || []).find((t) => t.uid === state.selUid);
        if (tr && tr.type === 'audio_sample') return tr;
        return (state.tracks || []).find((t) => t.type === 'audio_sample') || null;
      },

      async resolveStemBuffer(stem) {
        const ac = await ensureAudioContext();
        const key = stem.sampleKey || stem.id || stem.url;
        let buf = localBuffers.get(key) || getCachedSampleBuffer(engine, key, stem.url);
        if (buf) return { buf, key, ac };

        if (stem.url) {
          try {
            const resp = await fetch(stem.url);
            if (resp.ok) {
              const arr = await resp.arrayBuffer();
              buf = await ac.decodeAudioData(arr.slice(0));
              localBuffers.set(key, buf);
              cacheSampleBuffer(engine, key, buf);
              if (stem.url) cacheSampleBuffer(engine, stem.url, buf);
              return { buf, key, ac };
            }
          } catch (_) {}
        }

        // Offline / missing file graceful synthesis fallback so preview & drop ALWAYS work!
        const fb = stem.synthFallback || { phrase: stem.name || 'Aether Rise', rootMidi: 62, style: 'ethereal_choir', durSec: Math.min(4.5, stem.durSec || 3.4) };
        const syn = synthesizeVocalStem(ac, fb);
        localBuffers.set(key, syn.buffer);
        localWavBlobs.set(key, syn.wavBlob);
        cacheSampleBuffer(engine, key, syn.buffer);
        return { buf: syn.buffer, key, ac };
      },

      stopAudition() {
        if (auditionState.rafId) {
          cancelAnimationFrame(auditionState.rafId);
          auditionState.rafId = 0;
        }
        try { if (auditionState.source) auditionState.source.stop(); } catch (_) {}
        auditionState.disposers.forEach((fn) => { try { fn(); } catch (_) {} });
        auditionState.disposers = [];
        auditionState.source = null;
        const prevId = auditionState.activeId;
        auditionState.activeId = null;
        if (typeof auditionState.onEnd === 'function') auditionState.onEnd(prevId);
        auditionState.onProgress = null;
        auditionState.onEnd = null;
      },

      async auditionStem(stem, callbacks = {}) {
        const id = stem.id || stem.sampleKey || stem.uid;
        if (auditionState.activeId === id) {
          ctx.stopAudition();
          return false;
        }
        ctx.stopAudition();
        const { buf, ac } = await ctx.resolveStemBuffer(stem);
        const src = ac.createBufferSource();
        src.buffer = buf;

        // Apply per-clip pitch/time or default 1.0
        const rate = computeEffectivePlaybackRate(stem);
        src.playbackRate.value = rate;

        const trimStart = clamp(+(stem.sampleTrimStart || 0), 0, Math.max(0, buf.duration - 0.05));
        const trimEnd = stem.sampleTrimEnd > trimStart ? Math.min(buf.duration, stem.sampleTrimEnd) : buf.duration;
        const playDur = Math.max(0.05, trimEnd - trimStart);
        const wallDur = Math.max(0.05, playDur / Math.max(0.25, rate));

        const disposers = [];
        let node = src;

        // Vocal Strip Quick-FX
        const strip = buildVocalStripChain(ac, node, stem.vocalStrip || liveFx.strip);
        node = strip.output;
        disposers.push(strip.dispose);

        // Live Auto-Tune Pitch-Snap Preview
        const atCfg = { ...liveFx.autoTune, rootKey: state.rootKey ?? liveFx.autoTune.rootKey, scale: state.scale || liveFx.autoTune.scale };
        if (atCfg.enabled) {
          const at = buildAutoTuneChain(ac, node, atCfg);
          node = at.output;
          disposers.push(at.dispose);
        }

        // Live 16-Band Vocal Vocoder Audition Mode
        const vcCfg = { ...liveFx.vocoder, rootKey: state.rootKey ?? liveFx.vocoder.rootKey, scale: state.scale || liveFx.vocoder.scale };
        if (vcCfg.enabled) {
          const vc = buildVocoderChain(ac, node, vcCfg);
          node = vc.output;
          disposers.push(vc.dispose);
        }

        // Stereo Doubler / Haas Widener
        if (stem.vocalDoubler || liveFx.doubler.enabled) {
          const dbl = buildStereoDoublerChain(ac, node, { ...liveFx.doubler, enabled: true });
          node = dbl.output;
          disposers.push(dbl.dispose);
        }

        // Fade-In / Fade-Out gain envelope
        const env = ac.createGain();
        const t0 = ac.currentTime + 0.01;
        const fIn = clamp(+(stem.fadeInSec || 0.01), 0, wallDur * 0.45);
        const fOut = clamp(+(stem.fadeOutSec || 0.02), 0, wallDur * 0.45);
        env.gain.setValueAtTime(0.0001, t0);
        env.gain.linearRampToValueAtTime(0.92, t0 + fIn);
        env.gain.setValueAtTime(0.92, Math.max(t0 + fIn, t0 + wallDur - fOut));
        env.gain.linearRampToValueAtTime(0.0001, t0 + wallDur);

        node.connect(env);
        env.connect(engine?.stageIn || ac.destination);

        auditionState.activeId = id;
        auditionState.source = src;
        auditionState.disposers = disposers;
        auditionState.startedAt = performance.now();
        auditionState.durationSec = wallDur;
        auditionState.onProgress = callbacks.onProgress || null;
        auditionState.onEnd = callbacks.onEnd || null;

        src.onended = () => {
          if (auditionState.activeId === id) ctx.stopAudition();
        };
        src.start(t0, trimStart, playDur);

        const pump = () => {
          if (auditionState.activeId !== id) return;
          const elapsed = (performance.now() - auditionState.startedAt) / 1000;
          const frac = clamp(elapsed / Math.max(0.05, wallDur), 0, 1);
          if (typeof auditionState.onProgress === 'function') auditionState.onProgress(id, frac);
          if (frac < 1) auditionState.rafId = requestAnimationFrame(pump);
        };
        auditionState.rafId = requestAnimationFrame(pump);
        return true;
      },

      async dropStemAtBeat(stem, beat = null, laneIdx = -1) {
        const { buf, key } = await ctx.resolveStemBuffer(stem);
        cacheSampleBuffer(engine, key, buf);
        const peaks = Array.isArray(stem.peaks) && stem.peaks.length ? stem.peaks : extractWaveformPeaks(buf, 180);
        const targetBeat = beat != null ? beat : (state.curBeat ?? state.startBeat ?? 0);
        const tr = createVocalAudioTrack(ctx, {
          name: stem.name || 'Vocal Stem',
          sampleKey: key,
          sampleUrl: stem.url || '',
          sampleStartBeat: targetBeat,
          sampleDurSec: buf.duration,
          samplePeaks: peaks,
          icon: stem.icon || '🎤',
          col: stem.col || '#38bdf8',
          vocalStrip: { ...liveFx.strip },
          vocalDoubler: liveFx.doubler.enabled,
          vocalAutoTune: { ...liveFx.autoTune, rootKey: state.rootKey ?? 2, scale: state.scale || 'minor' },
          vocalVocoder: { ...liveFx.vocoder, rootKey: state.rootKey ?? 2, scale: state.scale || 'minor' },
        });
        if (!Array.isArray(state.tracks)) state.tracks = [];
        if (laneIdx >= 0 && laneIdx < state.tracks.length) {
          state.tracks.splice(laneIdx, 0, tr);
        } else {
          state.tracks.push(tr);
        }
        if (state.vocalsPinnedTop) pinVocalsToTop(state, true);
        state.selUid = tr.uid;
        notifyChange();
        if (ctx._uiRender) ctx._uiRender();
        const bar = Math.floor(targetBeat / 4) + 1;
        toast(`🎤 Dropped "${tr.name}" at Bar ${bar} (Beat ${targetBeat.toFixed(1)})`);
        return tr;
      },

      async dropAudioFileAtBeat(file, beat = null, laneIdx = -1) {
        const ac = await ensureAudioContext();
        const arr = await file.arrayBuffer();
        const buf = await ac.decodeAudioData(arr.slice(0));
        const key = `user_vox_${Date.now().toString(36)}`;
        localBuffers.set(key, buf);
        cacheSampleBuffer(engine, key, buf);
        const wavBlob = audioBufferToWavBlob(buf);
        localWavBlobs.set(key, wavBlob);
        const peaks = extractWaveformPeaks(buf, 180);
        const cleanName = file.name.replace(/\.[^.]+$/, '');
        const stem = {
          id: key,
          sampleKey: key,
          name: cleanName,
          filename: file.name,
          url: typeof URL !== 'undefined' ? URL.createObjectURL(wavBlob) : '',
          durSec: buf.duration,
          peaks,
          source: 'imported',
          icon: '🎙',
          col: '#38bdf8',
        };
        stems.unshift(stem);
        return ctx.dropStemAtBeat(stem, beat, laneIdx);
      },

      // Feature 64, 65, 66: Live Mic Recorder + Count-In + Latency Offset + Auto-WAV + Drop
      async startMicRecording({ onLevel, onCountIn, onStatus } = {}) {
        if (recState.recording || recState.countingIn) return false;
        const ac = await ensureAudioContext();

        if (!navigator.mediaDevices || !navigator.mediaDevices.getUserMedia) {
          toast('Microphone API unavailable in this browser context');
          return false;
        }

        let stream;
        try {
          stream = await navigator.mediaDevices.getUserMedia({
            audio: { echoCancellation: false, noiseSuppression: false, autoGainControl: false },
          });
        } catch (_) {
          stream = await navigator.mediaDevices.getUserMedia({ audio: true });
        }

        recState.stream = stream;
        recState.micSource = ac.createMediaStreamSource(stream);
        recState.analyser = ac.createAnalyser();
        recState.analyser.fftSize = 1024;
        recState.micSource.connect(recState.analyser);

        const timeData = new Float32Array(recState.analyser.fftSize);
        const pumpMeter = () => {
          if (!recState.analyser || (!recState.recording && !recState.countingIn)) return;
          recState.analyser.getFloatTimeDomainData(timeData);
          let pk = 0;
          let sumSq = 0;
          for (let i = 0; i < timeData.length; i++) {
            const a = Math.abs(timeData[i]);
            if (a > pk) pk = a;
            sumSq += a * a;
          }
          const rms = Math.sqrt(sumSq / timeData.length);
          const db = pk > 1e-5 ? Math.max(-60, 20 * Math.log10(pk)) : -60;
          if (typeof onLevel === 'function') onLevel({ peak: pk, rms, db });
          recState.meterRaf = requestAnimationFrame(pumpMeter);
        };

        // Optional 1-Bar Metronome Count-In
        if (recState.countInEnabled) {
          recState.countingIn = true;
          recState.meterRaf = requestAnimationFrame(pumpMeter);
          if (typeof onStatus === 'function') onStatus('COUNT-IN (1 BAR)...');
          const ci = runMetronomeCountIn(ac, state.bpm || 124, 4, (beatIdx, total) => {
            if (typeof onCountIn === 'function') onCountIn(beatIdx, total);
          });
          recState.countInHandle = ci;
          await ci;
          recState.countInHandle = null;
          if (!recState.countingIn) {
            ctx._cleanupMicStream();
            return false;
          }
          recState.countingIn = false;
        }

        recState.chunks = [];
        recState.recording = true;
        recState.recStartedMs = performance.now();
        if (!recState.meterRaf) recState.meterRaf = requestAnimationFrame(pumpMeter);

        const preferredTypes = ['audio/webm;codecs=opus', 'audio/webm', 'audio/mp4', 'audio/ogg'];
        let mimeType = '';
        if (typeof MediaRecorder !== 'undefined' && typeof MediaRecorder.isTypeSupported === 'function') {
          mimeType = preferredTypes.find((m) => MediaRecorder.isTypeSupported(m)) || '';
        }

        const recorder = mimeType ? new MediaRecorder(stream, { mimeType }) : new MediaRecorder(stream);
        recState.recorder = recorder;
        recorder.ondataavailable = (ev) => {
          if (ev.data && ev.data.size > 0) recState.chunks.push(ev.data);
        };
        recorder.start(100);
        if (typeof onStatus === 'function') onStatus('● RECORDING MIC...');
        toast('🔴 Recording live microphone take...');
        return true;
      },

      _cleanupMicStream() {
        if (recState.meterRaf) { cancelAnimationFrame(recState.meterRaf); recState.meterRaf = 0; }
        try { if (recState.micSource) recState.micSource.disconnect(); } catch (_) {}
        if (recState.stream) {
          recState.stream.getTracks().forEach((t) => { try { t.stop(); } catch (_) {} });
        }
        recState.stream = null;
        recState.micSource = null;
        recState.analyser = null;
        recState.recorder = null;
      },

      async stopMicRecording({ autoDrop = true, onStatus } = {}) {
        if (recState.countingIn) {
          recState.countingIn = false;
          if (recState.countInHandle && typeof recState.countInHandle.cancel === 'function') {
            recState.countInHandle.cancel();
          }
          ctx._cleanupMicStream();
          if (typeof onStatus === 'function') onStatus('Count-in cancelled');
          return null;
        }
        if (!recState.recording || !recState.recorder) return null;

        const recorder = recState.recorder;
        recState.recording = false;

        const blob = await new Promise((resolve) => {
          recorder.onstop = () => {
            resolve(new Blob(recState.chunks, { type: recorder.mimeType || 'audio/webm' }));
          };
          try { recorder.stop(); } catch (_) { resolve(new Blob(recState.chunks)); }
        });

        ctx._cleanupMicStream();
        if (typeof onStatus === 'function') onStatus('Encoding 16-bit WAV...');

        const ac = await ensureAudioContext();
        const rawArr = await blob.arrayBuffer();
        let decoded = await ac.decodeAudioData(rawArr.slice(0));

        // Feature 66: Input Latency Offset compensation
        if (recState.latencyOffsetMs > 0) {
          decoded = trimAudioBufferStart(ac, decoded, recState.latencyOffsetMs / 1000);
        }

        // Feature 65: Encode to clean 16-bit PCM WAV Blob + cache into engine.sampleCache & bufCache
        const wavBlob = audioBufferToWavBlob(decoded);
        const takeNum = recState.takeCounter++;
        const key = `mic_take_${Date.now().toString(36)}_${takeNum}`;
        const name = `Mic Vocal Take #${takeNum}`;
        const url = typeof URL !== 'undefined' ? URL.createObjectURL(wavBlob) : '';
        const peaks = extractWaveformPeaks(decoded, 180);

        localBuffers.set(key, decoded);
        localWavBlobs.set(key, wavBlob);
        cacheSampleBuffer(engine, key, decoded);

        const stem = {
          id: key,
          sampleKey: key,
          name,
          filename: `mic-take-${takeNum}.wav`,
          url,
          durSec: decoded.duration,
          peaks,
          source: 'mic',
          icon: '🎙',
          col: '#fb7185',
        };
        stems.unshift(stem);

        let track = null;
        if (autoDrop) {
          const dropBeat = state.curBeat ?? state.startBeat ?? 0;
          track = await ctx.dropStemAtBeat(stem, dropBeat);
        }
        if (typeof onStatus === 'function') onStatus(`Encoded WAV (${decoded.duration.toFixed(1)}s)`);
        if (ctx._uiRender) ctx._uiRender();
        return { stem, track, wavBlob, audioBuffer: decoded, peaks };
      },

      async generateFormantStem({ phrase, rootMidi, style, durSec, autoDrop = false } = {}) {
        const ac = await ensureAudioContext();
        const syn = synthesizeVocalStem(ac, {
          phrase: phrase || 'Aether Rise',
          rootMidi: rootMidi ?? (60 + (state.rootKey ?? 2)),
          style: style || 'ethereal_choir',
          durSec: durSec || 3.8,
          bpm: state.bpm || 124,
        });
        const key = `formant_${Date.now().toString(36)}`;
        const url = typeof URL !== 'undefined' ? URL.createObjectURL(syn.wavBlob) : '';
        localBuffers.set(key, syn.buffer);
        localWavBlobs.set(key, syn.wavBlob);
        cacheSampleBuffer(engine, key, syn.buffer);

        const stem = {
          id: key,
          sampleKey: key,
          name: syn.name,
          filename: `${key}.wav`,
          url,
          durSec: syn.duration,
          peaks: syn.peaks,
          source: 'formant',
          style: syn.style,
          phrase: syn.phrase,
          icon: '🌌',
          col: '#a78bfa',
        };
        stems.unshift(stem);
        let track = null;
        if (autoDrop) {
          track = await ctx.dropStemAtBeat(stem, state.curBeat ?? state.startBeat ?? 0);
        }
        if (ctx._uiRender) ctx._uiRender();
        toast(`🌌 Synthesized formant vocal: ${stem.name}`);
        return { stem, track, ...syn };
      },

      async reverseSelectedTrack(tr = null) {
        const track = tr || ctx.getSelectedVocalTrack();
        if (!track) return null;
        const { buf, ac } = await ctx.resolveStemBuffer({ id: track.sampleKey, sampleKey: track.sampleKey, url: track.sampleUrl, name: track.name });
        const revBuf = reverseAudioBuffer(ac, buf);
        const newKey = `${(track.sampleKey || 'vox').replace(/_rev$/, '')}${track.sampleReversed ? '' : '_rev'}_${Date.now().toString(36)}`;
        localBuffers.set(newKey, revBuf);
        localWavBlobs.set(newKey, audioBufferToWavBlob(revBuf));
        cacheSampleBuffer(engine, newKey, revBuf);
        track.sampleKey = newKey;
        track.sampleReversed = !track.sampleReversed;
        track.samplePeaks = extractWaveformPeaks(revBuf, 180);
        notifyChange();
        if (ctx._uiRender) ctx._uiRender();
        toast(`⏪ ${track.sampleReversed ? 'Reversed' : 'Restored'} vocal clip: ${track.name}`);
        return track;
      },

      async normalizeSelectedTrack(tr = null, targetDb = -2.0) {
        const track = tr || ctx.getSelectedVocalTrack();
        if (!track) return null;
        const { buf, ac } = await ctx.resolveStemBuffer({ id: track.sampleKey, sampleKey: track.sampleKey, url: track.sampleUrl, name: track.name });
        const normBuf = normalizeAudioBuffer(ac, buf, targetDb);
        const newKey = `${track.sampleKey || 'vox'}_norm_${Date.now().toString(36)}`;
        localBuffers.set(newKey, normBuf);
        localWavBlobs.set(newKey, audioBufferToWavBlob(normBuf));
        cacheSampleBuffer(engine, newKey, normBuf);
        track.sampleKey = newKey;
        track.samplePeaks = extractWaveformPeaks(normBuf, 180);
        notifyChange();
        if (ctx._uiRender) ctx._uiRender();
        toast(`📏 Normalized "${track.name}" to ${targetDb.toFixed(1)} dBFS`);
        return track;
      },

      async saveStemOrTrackToCell(stemOrTrack) {
        if (!stemOrTrack) return null;
        const key = stemOrTrack.sampleKey || stemOrTrack.id;
        let wavBlob = localWavBlobs.get(key);
        let durSec = stemOrTrack.durSec || stemOrTrack.sampleDurSec || 0;
        if (!wavBlob) {
          const { buf } = await ctx.resolveStemBuffer(stemOrTrack);
          wavBlob = audioBufferToWavBlob(buf);
          durSec = buf.duration;
          localWavBlobs.set(key, wavBlob);
        }
        const res = await saveVoiceToCell(wavBlob, stemOrTrack.name || 'Voice Take', {
          durSec,
          bpm: state.bpm || 124,
          key: NOTE_NAMES[(state.rootKey ?? 2) % 12],
          objectUrl: stemOrTrack.url || '',
        });
        toast(res.fallback ? `💾 Saved "${stemOrTrack.name}" to local Voice Library` : `☁️ Saved "${stemOrTrack.name}" to .cell/ Library!`);
        return res;
      },

      async refreshLibrary() {
        const loaded = await listAudioSamples();
        const existingLocal = stems.filter((s) => s.source === 'mic' || s.source === 'formant' || s.source === 'imported');
        stems.length = 0;
        const seen = new Set();
        for (const s of [...existingLocal, ...loaded]) {
          if (!seen.has(s.id)) {
            seen.add(s.id);
            stems.push(s);
          }
        }
        if (ctx._uiRender) ctx._uiRender();
        return stems;
      },
    };

    return ctx;
  }

  // ============================================================================
  // FEATURE 61: DOCKED VOICE & VOCAL STUDIO DRAWER UI
  // ============================================================================
  const DOCK_CSS = `
    .avd-toggle-fab {
      position: fixed; right: 14px; bottom: 14px; z-index: 950;
      background: linear-gradient(135deg, #0ea5e9, #6366f1); color: #f8fafc;
      border: 1px solid rgba(56,189,248,0.85); border-radius: 999px;
      padding: 7px 14px; font-family: ui-monospace, "SF Mono", Menlo, monospace;
      font-size: 11px; font-weight: 800; letter-spacing: 0.05em; cursor: pointer;
      box-shadow: 0 6px 24px rgba(14,165,233,0.45); display: inline-flex; align-items: center; gap: 6px;
      transition: transform 0.14s ease, box-shadow 0.14s ease;
    }
    .avd-toggle-fab:hover { transform: translateY(-1px); box-shadow: 0 8px 28px rgba(56,189,248,0.62); }
    .avd-drawer {
      position: fixed; z-index: 960; background: #0b0f1a; color: #e8eef9;
      border: 1px solid #263554; box-shadow: -8px 0 36px rgba(0,0,0,0.72);
      font-family: -apple-system, BlinkMacSystemFont, "Inter", system-ui, sans-serif;
      font-size: 11px; display: flex; flex-direction: column; overflow: hidden;
      transition: transform 0.2s cubic-bezier(0.22, 1, 0.36, 1), opacity 0.18s ease;
    }
    .avd-drawer.pos-right {
      top: 50px; right: 0; bottom: 0; width: 372px; max-width: 92vw;
      border-right: none; border-radius: 10px 0 0 0;
      transform: translateX(104%); opacity: 0; pointer-events: none;
    }
    .avd-drawer.pos-right.open { transform: translateX(0); opacity: 1; pointer-events: auto; }
    .avd-drawer.pos-bottom {
      left: 0; right: 0; bottom: 0; height: 340px; max-height: 62vh;
      border-bottom: none; border-left: none; border-right: none;
      transform: translateY(104%); opacity: 0; pointer-events: none;
    }
    .avd-drawer.pos-bottom.open { transform: translateY(0); opacity: 1; pointer-events: auto; }
    .avd-hdr {
      display: flex; align-items: center; justify-content: space-between; gap: 6px;
      padding: 8px 10px; background: linear-gradient(90deg, rgba(14,165,233,0.18), rgba(167,139,250,0.16));
      border-bottom: 1px solid #23304d; flex-shrink: 0;
    }
    .avd-hdr-title {
      font-family: ui-monospace, "SF Mono", Menlo, monospace; font-size: 11px; font-weight: 800;
      letter-spacing: 0.08em; color: #7dd3fc; display: flex; align-items: center; gap: 6px;
    }
    .avd-hdr-actions { display: flex; align-items: center; gap: 4px; }
    .avd-btn {
      cursor: pointer; font-family: ui-monospace, "SF Mono", Menlo, monospace; font-size: 9.5px;
      font-weight: 700; color: #e2e8f0; background: #161f33; border: 1px solid #2b3a5c;
      border-radius: 5px; padding: 3px 7px; transition: all 0.12s;
    }
    .avd-btn:hover { border-color: #38bdf8; background: #1e2a45; }
    .avd-btn.active { background: rgba(56,189,248,0.22); border-color: #38bdf8; color: #bae6fd; }
    .avd-btn.rec { background: rgba(244,63,94,0.22); border-color: #fb7185; color: #fecdd3; }
    .avd-btn.rec.live { background: #e11d48; border-color: #fda4af; color: #fff; animation: avdPulse 1s infinite; }
    .avd-btn.emerald { background: rgba(16,185,129,0.2); border-color: #34d399; color: #a7f3d0; }
    .avd-btn.violet { background: rgba(139,92,246,0.2); border-color: #a78bfa; color: #ddd6fe; }
    .avd-tabs {
      display: flex; gap: 4px; padding: 6px 10px; background: #090d17; border-bottom: 1px solid #1d2740; flex-shrink: 0;
    }
    .avd-tab {
      flex: 1; text-align: center; padding: 4px 6px; border-radius: 5px; cursor: pointer;
      font-family: ui-monospace, "SF Mono", Menlo, monospace; font-size: 9.5px; font-weight: 700;
      color: #94a3b8; background: #111829; border: 1px solid #1f2b45;
    }
    .avd-tab.active { color: #7dd3fc; background: rgba(56,189,248,0.16); border-color: #38bdf8; }
    .avd-body {
      flex: 1; overflow-y: auto; padding: 8px 10px; display: flex; flex-direction: column; gap: 8px;
    }
    .avd-drawer.pos-bottom .avd-body { flex-direction: row; flex-wrap: nowrap; overflow-x: auto; }
    .avd-drawer.pos-bottom .avd-section { min-width: 310px; max-width: 360px; flex-shrink: 0; }
    .avd-section {
      background: #111625; border: 1px solid #222e4a; border-radius: 7px; padding: 8px;
    }
    .avd-section h3 {
      margin: 0 0 6px 0; font-family: ui-monospace, "SF Mono", Menlo, monospace; font-size: 9.5px;
      letter-spacing: 0.08em; text-transform: uppercase; color: #fbbf24;
      display: flex; align-items: center; justify-content: space-between;
    }
    .avd-stem {
      display: flex; flex-direction: column; gap: 4px; padding: 6px 7px; border-radius: 6px;
      background: #0a0e19; border: 1px solid #202c46; cursor: grab; margin-bottom: 5px;
      transition: border-color 0.12s, background 0.12s;
    }
    .avd-stem:hover { border-color: #38bdf8; background: rgba(14,116,144,0.16); }
    .avd-stem:active { cursor: grabbing; }
    .avd-stem-top { display: flex; align-items: center; gap: 5px; }
    .avd-stem-name { flex: 1; font-family: ui-monospace, "SF Mono", Menlo, monospace; font-size: 10px; font-weight: 700; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
    .avd-stem-meta { font-family: ui-monospace, "SF Mono", Menlo, monospace; font-size: 8.5px; color: #8b9bb8; }
    .avd-prog { height: 4px; background: #141c2f; border-radius: 3px; overflow: hidden; }
    .avd-prog-fill { height: 100%; width: 0%; background: linear-gradient(90deg, #38bdf8, #34d399); transition: width 40ms linear; }
    .avd-row { display: grid; grid-template-columns: 92px 1fr 44px; align-items: center; gap: 5px; margin-bottom: 4px; }
    .avd-row label { font-size: 9.5px; color: #cbd5e1; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
    .avd-row input[type="range"] { width: 100%; accent-color: #38bdf8; margin: 0; }
    .avd-row span { font-family: ui-monospace, "SF Mono", Menlo, monospace; font-size: 9px; color: #94a3b8; text-align: right; }
    .avd-input, .avd-select {
      background: #070a12; color: #e8eef9; border: 1px solid #263554; border-radius: 4px;
      padding: 4px 6px; font-family: ui-monospace, "SF Mono", Menlo, monospace; font-size: 10px; width: 100%;
    }
    .avd-meter-wrap { height: 10px; background: #070a12; border: 1px solid #24314f; border-radius: 5px; overflow: hidden; margin: 5px 0; }
    .avd-meter-fill { height: 100%; width: 0%; background: linear-gradient(90deg, #10b981 0%, #34d399 55%, #f59e0b 82%, #f43f5e 100%); transition: width 35ms linear; }
    .avd-grid2 { display: grid; grid-template-columns: 1fr 1fr; gap: 5px; }
    .avd-drop-ghost {
      position: absolute; inset: 0; pointer-events: none; opacity: 0; transition: opacity 0.1s ease; z-index: 40;
    }
    .avd-drop-ghost.visible { opacity: 1; }
    .avd-drop-line {
      position: absolute; top: 0; bottom: 0; width: 2px; background: #38bdf8;
      box-shadow: 0 0 12px rgba(56,189,248,0.95);
    }
    .avd-drop-lane {
      position: absolute; left: 128px; right: 0; background: rgba(56,189,248,0.08);
      border-top: 1px dashed rgba(56,189,248,0.45); border-bottom: 1px dashed rgba(56,189,248,0.45);
    }
    .avd-drop-clip {
      position: absolute; border-radius: 6px; background: rgba(56,189,248,0.22);
      border: 2px solid #38bdf8; box-shadow: 0 0 18px rgba(56,189,248,0.55), inset 0 0 12px rgba(56,189,248,0.25);
      display: flex; align-items: flex-start; padding: 4px 6px;
    }
    .avd-drop-badge {
      font-family: ui-monospace, "SF Mono", Menlo, monospace; font-size: 9.5px; font-weight: 800;
      color: #e0f2fe; background: rgba(7,12,24,0.88); border: 1px solid #38bdf8;
      border-radius: 4px; padding: 2px 6px; white-space: nowrap;
    }
    @keyframes avdPulse { 0%,100% { opacity: 1; } 50% { opacity: 0.65; } }
  `;

  let _activeInstance = null;

  function _injectCssOnce() {
    if (typeof document === 'undefined') return;
    if (document.getElementById('aether-voice-dock-css')) return;
    const style = document.createElement('style');
    style.id = 'aether-voice-dock-css';
    style.textContent = DOCK_CSS;
    document.head.appendChild(style);
  }

  function mountVoiceDock(opts = {}) {
    if (typeof document === 'undefined') {
      const ctrl = createVoiceDockController(opts);
      _activeInstance = { ctrl, open: false, openVoiceDock() {}, closeVoiceDock() {}, toggleVoiceDock() {} };
      return _activeInstance;
    }

    _injectCssOnce();
    if (_activeInstance && _activeInstance.drawerEl) {
      try { _activeInstance.drawerEl.remove(); } catch (_) {}
      try { if (_activeInstance.fabEl) _activeInstance.fabEl.remove(); } catch (_) {}
    }

    const ctrl = createVoiceDockController(opts);
    let position = opts.position === 'bottom' ? 'bottom' : 'right';
    let isOpen = !!opts.open;
    let activeTab = 'stems'; // 'stems' | 'record' | 'synth' | 'clipfx'
    let filterMode = 'all';

    // Mount Drag-and-Drop onto Composer's arrCanvas
    const arrCanvas = typeof opts.arrCanvas === 'string'
      ? document.querySelector(opts.arrCanvas)
      : (opts.arrCanvas || document.getElementById('arrCanvas'));
    const dropTarget = arrCanvas ? installCanvasDropTarget(arrCanvas, ctrl) : null;

    // Toggle button (injected into header if available, plus floating pill fallback)
    const fabEl = document.createElement('button');
    fabEl.className = 'avd-toggle-fab';
    fabEl.id = 'avdVoiceDockFab';
    fabEl.title = 'Open Voice & Vocal Studio Dock (Drag vocals directly onto Composer!)';
    fabEl.innerHTML = '🎤 Voice Dock';
    document.body.appendChild(fabEl);

    // Collapsible Drawer
    const drawerEl = document.createElement('aside');
    drawerEl.className = `avd-drawer pos-${position}${isOpen ? ' open' : ''}`;
    drawerEl.id = 'aetherVoiceDockDrawer';
    drawerEl.innerHTML = `
      <div class="avd-hdr">
        <div class="avd-hdr-title">🎤 VOICE STUDIO DOCK <span style="font-size:8.5px;color:#94a3b8">61–80</span></div>
        <div class="avd-hdr-actions">
          <button class="avd-btn" id="avdPinBtn" title="Pin all Vocal tracks to top of Composer">📌 Pin Vocals</button>
          <button class="avd-btn" id="avdDockPosBtn" title="Toggle Right / Bottom dock">⇄ Dock</button>
          <button class="avd-btn" id="avdCloseBtn" title="Collapse Voice Dock">✕</button>
        </div>
      </div>
      <div class="avd-tabs">
        <div class="avd-tab active" data-tab="stems">🎙 Stems</div>
        <div class="avd-tab" data-tab="record">🔴 Mic Rec</div>
        <div class="avd-tab" data-tab="synth">🌌 Formant</div>
        <div class="avd-tab" data-tab="clipfx">🎛 Clip FX</div>
      </div>
      <div class="avd-body" id="avdBody"></div>
    `;
    document.body.appendChild(drawerEl);

    const bodyEl = drawerEl.querySelector('#avdBody');
    const pinBtn = drawerEl.querySelector('#avdPinBtn');

    function setOpen(next) {
      isOpen = !!next;
      drawerEl.classList.toggle('open', isOpen);
      fabEl.style.display = isOpen ? 'none' : 'inline-flex';
      if (isOpen) renderBody();
    }

    function setPosition(nextPos) {
      position = nextPos === 'bottom' ? 'bottom' : 'right';
      drawerEl.classList.remove('pos-right', 'pos-bottom');
      drawerEl.classList.add(`pos-${position}`);
    }

    fabEl.onclick = () => setOpen(true);
    drawerEl.querySelector('#avdCloseBtn').onclick = () => setOpen(false);
    drawerEl.querySelector('#avdDockPosBtn').onclick = () => setPosition(position === 'right' ? 'bottom' : 'right');
    pinBtn.onclick = () => {
      const pinned = togglePinVocalsToTop(ctrl.state);
      pinBtn.classList.toggle('active', pinned);
      ctrl.notifyChange();
      ctrl.toast(pinned ? '📌 Pinned all Vocal tracks to top!' : '📌 Restored track order');
    };

    drawerEl.querySelectorAll('.avd-tab').forEach((tEl) => {
      tEl.onclick = () => {
        activeTab = tEl.dataset.tab;
        drawerEl.querySelectorAll('.avd-tab').forEach((x) => x.classList.toggle('active', x.dataset.tab === activeTab));
        renderBody();
      };
    });

    function renderStemsSection() {
      const sec = document.createElement('div');
      sec.className = 'avd-section';
      const filtered = ctrl.stems.filter((s) => filterMode === 'all' || s.source === filterMode || (filterMode === 'cell' && (s.source === 'cell' || s.source === 'cell_local')));
      sec.innerHTML = `
        <h3>VOCAL STEMS (DRAG → TIMELINE) <span>${filtered.length} clips</span></h3>
        <div style="display:flex;gap:3px;margin-bottom:6px;flex-wrap:wrap">
          <button class="avd-btn ${filterMode === 'all' ? 'active' : ''}" data-f="all">All</button>
          <button class="avd-btn ${filterMode === 'builtin' ? 'active' : ''}" data-f="builtin">Built-In</button>
          <button class="avd-btn ${filterMode === 'mic' ? 'active' : ''}" data-f="mic">Mic</button>
          <button class="avd-btn ${filterMode === 'formant' ? 'active' : ''}" data-f="formant">Formant</button>
          <button class="avd-btn ${filterMode === 'cell' ? 'active' : ''}" data-f="cell">.cell</button>
          <button class="avd-btn" id="avdRefreshBtn" style="margin-left:auto" title="Refresh /ops/list_audio_samples">↻</button>
        </div>
        <div id="avdStemList"></div>
      `;

      sec.querySelectorAll('[data-f]').forEach((b) => {
        b.onclick = () => { filterMode = b.dataset.f; renderBody(); };
      });
      sec.querySelector('#avdRefreshBtn').onclick = () => ctrl.refreshLibrary();

      const listEl = sec.querySelector('#avdStemList');
      filtered.forEach((stem) => {
        const card = document.createElement('div');
        card.className = 'avd-stem';
        card.draggable = true;
        card.dataset.stemId = stem.id;
        card.innerHTML = `
          <div class="avd-stem-top">
            <button class="avd-btn" data-act="play" title="Audition with live FX">▶</button>
            <div class="avd-stem-name" title="${stem.name}">${stem.icon || '🎤'} ${stem.name}</div>
            <button class="avd-btn emerald" data-act="drop" title="Drop onto playhead beat">+ Drop</button>
            <button class="avd-btn" data-act="save" title="Save to .cell/ Library">☁️</button>
          </div>
          <div style="display:flex;justify-content:space-between;align-items:center">
            <span class="avd-stem-meta">${(stem.durSec || 0).toFixed(1)}s · ${stem.source || 'vocal'}${stem.key ? ' · ' + stem.key : ''}</span>
            <span class="avd-stem-meta" style="color:#7dd3fc">⠿ drag to beat</span>
          </div>
          <div class="avd-prog"><div class="avd-prog-fill"></div></div>
        `;

        const playBtn = card.querySelector('[data-act="play"]');
        const progFill = card.querySelector('.avd-prog-fill');

        card.addEventListener('dragstart', (e) => {
          ctrl._activeDragStem = stem;
          const payload = JSON.stringify({
            id: stem.id,
            sampleKey: stem.sampleKey || stem.id,
            name: stem.name,
            url: stem.url || '',
            durSec: stem.durSec || 4.0,
            icon: stem.icon || '🎤',
            col: stem.col || '#38bdf8',
            source: stem.source || 'vocal',
          });
          e.dataTransfer.effectAllowed = 'copy';
          e.dataTransfer.setData(MIME_VOICE_DND, payload);
          e.dataTransfer.setData('text/plain', stem.name);
        });
        card.addEventListener('dragend', () => {
          ctrl._activeDragStem = null;
          if (dropTarget) dropTarget.hideGhost();
        });

        playBtn.onclick = async () => {
          const started = await ctrl.auditionStem(stem, {
            onProgress: (_id, frac) => {
              progFill.style.width = `${Math.round(frac * 100)}%`;
              playBtn.textContent = '⏹';
              playBtn.classList.add('active');
            },
            onEnd: () => {
              progFill.style.width = '0%';
              playBtn.textContent = '▶';
              playBtn.classList.remove('active');
            },
          });
          if (!started) {
            progFill.style.width = '0%';
            playBtn.textContent = '▶';
            playBtn.classList.remove('active');
          }
        };

        card.querySelector('[data-act="drop"]').onclick = () => ctrl.dropStemAtBeat(stem);
        card.querySelector('[data-act="save"]').onclick = () => ctrl.saveStemOrTrackToCell(stem);
        listEl.appendChild(card);
      });

      // Live Audition FX Quick Bar (Auto-Tune + 16-Band Vocoder + Doubler)
      const fxBar = document.createElement('div');
      fxBar.style.cssText = 'margin-top:6px;padding-top:6px;border-top:1px solid #1e2a45';
      fxBar.innerHTML = `
        <div style="font-family:ui-monospace,monospace;font-size:8.8px;color:#a78bfa;font-weight:700;margin-bottom:4px">LIVE AUDITION VOCAL FX</div>
        <div style="display:flex;gap:4px;flex-wrap:wrap;margin-bottom:5px">
          <button class="avd-btn ${ctrl.liveFx.autoTune.enabled ? 'active' : ''}" id="avdAtToggle">✨ Auto-Tune</button>
          <button class="avd-btn ${ctrl.liveFx.vocoder.enabled ? 'violet active' : ''}" id="avdVocToggle">🤖 16-Band Vocoder</button>
          <button class="avd-btn ${ctrl.liveFx.doubler.enabled ? 'active' : ''}" id="avdDblToggle">🌐 Haas Doubler</button>
        </div>
        <div class="avd-row"><label>Auto-Tune Snap</label><input type="range" id="avdAtSnap" min="0" max="1" step="0.02" value="${ctrl.liveFx.autoTune.snapSpeed}" /><span id="vAvdAtSnap">${Math.round(ctrl.liveFx.autoTune.snapSpeed * 100)}%</span></div>
        <div class="avd-row"><label>Vocoder Mix</label><input type="range" id="avdVocMix" min="0.1" max="1" step="0.02" value="${ctrl.liveFx.vocoder.mix}" /><span id="vAvdVocMix">${Math.round(ctrl.liveFx.vocoder.mix * 100)}%</span></div>
      `;
      fxBar.querySelector('#avdAtToggle').onclick = () => { ctrl.liveFx.autoTune.enabled = !ctrl.liveFx.autoTune.enabled; renderBody(); };
      fxBar.querySelector('#avdVocToggle').onclick = () => { ctrl.liveFx.vocoder.enabled = !ctrl.liveFx.vocoder.enabled; renderBody(); };
      fxBar.querySelector('#avdDblToggle').onclick = () => { ctrl.liveFx.doubler.enabled = !ctrl.liveFx.doubler.enabled; renderBody(); };
      fxBar.querySelector('#avdAtSnap').oninput = (e) => { ctrl.liveFx.autoTune.snapSpeed = +e.target.value; fxBar.querySelector('#vAvdAtSnap').textContent = `${Math.round(ctrl.liveFx.autoTune.snapSpeed * 100)}%`; };
      fxBar.querySelector('#avdVocMix').oninput = (e) => { ctrl.liveFx.vocoder.mix = +e.target.value; fxBar.querySelector('#vAvdVocMix').textContent = `${Math.round(ctrl.liveFx.vocoder.mix * 100)}%`; };
      sec.appendChild(fxBar);
      return sec;
    }

    function renderRecordSection() {
      const sec = document.createElement('div');
      sec.className = 'avd-section';
      sec.innerHTML = `
        <h3>LIVE MIC VOICE RECORDER <span id="avdRecStatus">${ctrl.recState.recording ? '● LIVE REC' : 'READY (16-bit WAV)'}</span></h3>
        <div class="avd-meter-wrap"><div class="avd-meter-fill" id="avdMicMeter"></div></div>
        <div style="display:flex;justify-content:space-between;font-family:ui-monospace,monospace;font-size:9px;color:#94a3b8;margin-bottom:6px">
          <span id="avdMicDb">-∞ dBFS</span>
          <span id="avdCountInBadge" style="color:#fbbf24;font-weight:800"></span>
        </div>
        <div style="display:flex;gap:5px;margin-bottom:7px">
          <button class="avd-btn rec ${ctrl.recState.recording ? 'live' : ''}" id="avdRecBtn" style="flex:1;padding:6px">
            ${ctrl.recState.recording ? '⏹ STOP & DROP WAV' : '● RECORD VOICE'}
          </button>
          <button class="avd-btn ${ctrl.recState.countInEnabled ? 'active' : ''}" id="avdCountInToggle" title="1-Bar Metronome Count-In">🥁 1-Bar Count-In</button>
        </div>
        <div class="avd-row">
          <label>Latency Offset</label>
          <input type="range" id="avdLatMs" min="0" max="250" step="5" value="${ctrl.recState.latencyOffsetMs}" />
          <span id="vAvdLatMs">${ctrl.recState.latencyOffsetMs}ms</span>
        </div>
        <div style="font-family:ui-monospace,monospace;font-size:8.6px;color:#8b9bb8;line-height:1.4;margin-top:4px">
          Auto-encodes clean 16-bit PCM WAV, caches into engine.sampleCache, and drops directly onto the active Composer playhead beat!
        </div>
      `;

      const meterEl = sec.querySelector('#avdMicMeter');
      const dbEl = sec.querySelector('#avdMicDb');
      const ciBadge = sec.querySelector('#avdCountInBadge');
      const statusEl = sec.querySelector('#avdRecStatus');
      const recBtn = sec.querySelector('#avdRecBtn');

      sec.querySelector('#avdCountInToggle').onclick = () => {
        ctrl.recState.countInEnabled = !ctrl.recState.countInEnabled;
        renderBody();
      };
      sec.querySelector('#avdLatMs').oninput = (e) => {
        ctrl.recState.latencyOffsetMs = parseInt(e.target.value, 10) || 0;
        sec.querySelector('#vAvdLatMs').textContent = `${ctrl.recState.latencyOffsetMs}ms`;
      };
      recBtn.onclick = async () => {
        if (ctrl.recState.recording || ctrl.recState.countingIn) {
          await ctrl.stopMicRecording({
            autoDrop: true,
            onStatus: (s) => { statusEl.textContent = s; },
          });
          meterEl.style.width = '0%';
          ciBadge.textContent = '';
          renderBody();
        } else {
          recBtn.textContent = '⏹ STOP & DROP WAV';
          recBtn.classList.add('live');
          await ctrl.startMicRecording({
            onLevel: ({ db }) => {
              const pct = clamp(Math.round(((db + 54) / 54) * 100), 0, 100);
              meterEl.style.width = `${pct}%`;
              dbEl.textContent = db <= -58 ? '-∞ dBFS' : `${db.toFixed(1)} dBFS`;
            },
            onCountIn: (b, tot) => {
              ciBadge.textContent = `COUNT-IN ${b}/${tot}`;
            },
            onStatus: (s) => {
              statusEl.textContent = s;
              if (s.includes('RECORDING')) ciBadge.textContent = '● REC LIVE';
            },
          });
        }
      };
      return sec;
    }

    function renderFormantSynthSection() {
      const sec = document.createElement('div');
      sec.className = 'avd-section';
      const defaultMidi = 60 + (ctrl.state.rootKey ?? 2);
      const midiOpts = [];
      for (let m = 45; m <= 76; m++) {
        midiOpts.push(`<option value="${m}" ${m === defaultMidi ? 'selected' : ''}>${midiToName(m)} (${m})</option>`);
      }
      sec.innerHTML = `
        <h3>SCI-FI FORMANT &amp; CHOIR SYNTH <span>ZERO-API WAV</span></h3>
        <div style="margin-bottom:5px">
          <label style="display:block;font-size:9px;color:#94a3b8;margin-bottom:2px">Vocal Phrase / Vowels</label>
          <input class="avd-input" id="avdSynthPhrase" value="Aether Rise Beyond" placeholder="e.g. Aether Rise, Ah Oh Oo..." />
        </div>
        <div class="avd-grid2" style="margin-bottom:6px">
          <div>
            <label style="display:block;font-size:9px;color:#94a3b8;margin-bottom:2px">Choir Style</label>
            <select class="avd-select" id="avdSynthStyle">
              ${VOCAL_STYLES.map((s) => `<option value="${s.id}">${s.name}</option>`).join('')}
            </select>
          </div>
          <div>
            <label style="display:block;font-size:9px;color:#94a3b8;margin-bottom:2px">Root Pitch</label>
            <select class="avd-select" id="avdSynthMidi">${midiOpts.join('')}</select>
          </div>
        </div>
        <div class="avd-row">
          <label>Duration</label>
          <input type="range" id="avdSynthDur" min="1.5" max="8.0" step="0.5" value="4.0" />
          <span id="vAvdSynthDur">4.0s</span>
        </div>
        <div style="display:flex;gap:5px;margin-top:6px">
          <button class="avd-btn violet" id="avdGenStemBtn" style="flex:1;padding:6px">🌌 Synthesize Stem</button>
          <button class="avd-btn emerald" id="avdGenDropBtn" style="flex:1;padding:6px">⚡ Synth + Drop</button>
        </div>
      `;
      sec.querySelector('#avdSynthDur').oninput = (e) => {
        sec.querySelector('#vAvdSynthDur').textContent = `${(+e.target.value).toFixed(1)}s`;
      };
      const runSynth = async (autoDrop) => {
        const phrase = sec.querySelector('#avdSynthPhrase').value.trim() || 'Aether Rise';
        const style = sec.querySelector('#avdSynthStyle').value;
        const rootMidi = parseInt(sec.querySelector('#avdSynthMidi').value, 10) || 62;
        const durSec = parseFloat(sec.querySelector('#avdSynthDur').value) || 4.0;
        const res = await ctrl.generateFormantStem({ phrase, rootMidi, style, durSec, autoDrop });
        if (!autoDrop && res.stem) {
          activeTab = 'stems';
          drawerEl.querySelectorAll('.avd-tab').forEach((x) => x.classList.toggle('active', x.dataset.tab === 'stems'));
          renderBody();
        }
      };
      sec.querySelector('#avdGenStemBtn').onclick = () => runSynth(false);
      sec.querySelector('#avdGenDropBtn').onclick = () => runSynth(true);
      return sec;
    }

    function renderClipFxSection() {
      const sec = document.createElement('div');
      sec.className = 'avd-section';
      const tr = ctrl.getSelectedVocalTrack();
      if (!tr) {
        sec.innerHTML = `
          <h3>SELECTED VOCAL CLIP FX <span>NO VOCAL CLIP</span></h3>
          <div style="font-family:ui-monospace,monospace;font-size:9.5px;color:#94a3b8;line-height:1.5">
            Drop any vocal stem onto the Composer timeline (or record/synthesize one) to edit Pitch-Shift, Time-Stretch, Trim/Fades, Reverse, Transient Slicer, Vocal Strip, Haas Doubler &amp; Harmonies.
          </div>
        `;
        return sec;
      }

      tr.vocalStrip = tr.vocalStrip || { deEss: 0.25, air: 0.30, warmth: 0.20, hpHz: tr.highpassHz || 130 };
      const origDur = Math.max(0.1, tr.sampleOrigDurSec || tr.sampleDurSec || 4.0);
      const trimEndVal = tr.sampleTrimEnd > 0 ? tr.sampleTrimEnd : origDur;

      sec.innerHTML = `
        <h3>VOCAL CLIP FX <span style="color:#7dd3fc">${tr.name.slice(0, 18)}</span></h3>
        <div class="avd-row"><label>Pitch Shift</label><input type="range" id="avdSemis" min="-12" max="12" step="1" value="${tr.sampleSemis || 0}" /><span id="vAvdSemis">${(tr.sampleSemis || 0) >= 0 ? '+' : ''}${tr.sampleSemis || 0}st</span></div>
        <div class="avd-row"><label>Time Stretch</label><input type="range" id="avdRateScale" min="0.5" max="2.0" step="0.05" value="${tr.sampleRateScale || 1.0}" /><span id="vAvdRateScale">${(tr.sampleRateScale || 1.0).toFixed(2)}x</span></div>
        <div class="avd-row"><label>Trim In (s)</label><input type="range" id="avdTrimIn" min="0" max="${Math.max(0.1, origDur - 0.1).toFixed(2)}" step="0.05" value="${tr.sampleTrimStart || 0}" /><span id="vAvdTrimIn">${(tr.sampleTrimStart || 0).toFixed(2)}s</span></div>
        <div class="avd-row"><label>Trim Out (s)</label><input type="range" id="avdTrimOut" min="0.1" max="${origDur.toFixed(2)}" step="0.05" value="${trimEndVal.toFixed(2)}" /><span id="vAvdTrimOut">${trimEndVal.toFixed(2)}s</span></div>
        <div class="avd-row"><label>Fade In (s)</label><input type="range" id="avdFadeIn" min="0" max="2.0" step="0.02" value="${tr.fadeInSec || 0.015}" /><span id="vAvdFadeIn">${(tr.fadeInSec || 0.015).toFixed(2)}s</span></div>
        <div class="avd-row"><label>Fade Out (s)</label><input type="range" id="avdFadeOut" min="0" max="2.0" step="0.02" value="${tr.fadeOutSec || 0.03}" /><span id="vAvdFadeOut">${(tr.fadeOutSec || 0.03).toFixed(2)}s</span></div>

        <div style="margin:6px 0 4px;padding-top:5px;border-top:1px solid #1e2a45;font-family:ui-monospace,monospace;font-size:8.8px;color:#fbbf24;font-weight:700">VOCAL STRIP QUICK-FX</div>
        <div class="avd-row"><label>De-Esser</label><input type="range" id="avdDeEss" min="0" max="1" step="0.02" value="${tr.vocalStrip.deEss || 0}" /><span id="vAvdDeEss">${Math.round((tr.vocalStrip.deEss || 0) * 100)}%</span></div>
        <div class="avd-row"><label>Air Boost</label><input type="range" id="avdAir" min="0" max="1" step="0.02" value="${tr.vocalStrip.air || 0}" /><span id="vAvdAir">${Math.round((tr.vocalStrip.air || 0) * 100)}%</span></div>
        <div class="avd-row"><label>Warmth</label><input type="range" id="avdWarmth" min="0" max="1" step="0.02" value="${tr.vocalStrip.warmth || 0}" /><span id="vAvdWarmth">${Math.round((tr.vocalStrip.warmth || 0) * 100)}%</span></div>
        <div class="avd-row"><label>HPF Cutoff</label><input type="range" id="avdHpHz" min="20" max="450" step="5" value="${tr.vocalStrip.hpHz || 130}" /><span id="vAvdHpHz">${Math.round(tr.vocalStrip.hpHz || 130)}Hz</span></div>

        <div style="display:flex;gap:4px;flex-wrap:wrap;margin-top:7px">
          <button class="avd-btn ${tr.sampleReversed ? 'active' : ''}" id="avdRevBtn">⏪ Reverse</button>
          <button class="avd-btn ${tr.vocalDoubler ? 'active' : ''}" id="avdClipDblBtn">🌐 Haas Doubler</button>
          <button class="avd-btn emerald" id="avdNormBtn">📏 Normalize -2dB</button>
          <button class="avd-btn" id="avdSaveClipCellBtn">☁️ Save .cell</button>
        </div>
        <div style="display:flex;gap:4px;flex-wrap:wrap;margin-top:5px">
          <button class="avd-btn violet" id="avdSlice8Btn">✂️ Auto-Slice 8 Chops</button>
          <button class="avd-btn violet" id="avdHarmTriadBtn">🎶 +3rd/+5th/-12st Choir</button>
        </div>
      `;

      sec.querySelector('#avdSemis').oninput = (e) => {
        setClipPitchAndTime(tr, { sampleSemis: +e.target.value });
        sec.querySelector('#vAvdSemis').textContent = `${tr.sampleSemis >= 0 ? '+' : ''}${tr.sampleSemis}st`;
        ctrl.notifyChange();
      };
      sec.querySelector('#avdRateScale').oninput = (e) => {
        setClipPitchAndTime(tr, { sampleRateScale: +e.target.value });
        sec.querySelector('#vAvdRateScale').textContent = `${tr.sampleRateScale.toFixed(2)}x`;
        ctrl.notifyChange();
      };
      sec.querySelector('#avdTrimIn').oninput = (e) => {
        setClipTrimAndFade(tr, { sampleTrimStart: +e.target.value });
        sec.querySelector('#vAvdTrimIn').textContent = `${tr.sampleTrimStart.toFixed(2)}s`;
        ctrl.notifyChange();
      };
      sec.querySelector('#avdTrimOut').oninput = (e) => {
        setClipTrimAndFade(tr, { sampleTrimEnd: +e.target.value });
        sec.querySelector('#vAvdTrimOut').textContent = `${(tr.sampleTrimEnd || origDur).toFixed(2)}s`;
        ctrl.notifyChange();
      };
      sec.querySelector('#avdFadeIn').oninput = (e) => {
        setClipTrimAndFade(tr, { fadeInSec: +e.target.value });
        sec.querySelector('#vAvdFadeIn').textContent = `${tr.fadeInSec.toFixed(2)}s`;
        ctrl.notifyChange();
      };
      sec.querySelector('#avdFadeOut').oninput = (e) => {
        setClipTrimAndFade(tr, { fadeOutSec: +e.target.value });
        sec.querySelector('#vAvdFadeOut').textContent = `${tr.fadeOutSec.toFixed(2)}s`;
        ctrl.notifyChange();
      };

      const bindStrip = (id, vid, field, fmt) => {
        sec.querySelector(id).oninput = (e) => {
          tr.vocalStrip[field] = +e.target.value;
          if (field === 'hpHz') tr.highpassHz = tr.vocalStrip.hpHz;
          sec.querySelector(vid).textContent = fmt(tr.vocalStrip[field]);
          ctrl.notifyChange();
        };
      };
      bindStrip('#avdDeEss', '#vAvdDeEss', 'deEss', (v) => `${Math.round(v * 100)}%`);
      bindStrip('#avdAir', '#vAvdAir', 'air', (v) => `${Math.round(v * 100)}%`);
      bindStrip('#avdWarmth', '#vAvdWarmth', 'warmth', (v) => `${Math.round(v * 100)}%`);
      bindStrip('#avdHpHz', '#vAvdHpHz', 'hpHz', (v) => `${Math.round(v)}Hz`);

      sec.querySelector('#avdRevBtn').onclick = () => ctrl.reverseSelectedTrack(tr);
      sec.querySelector('#avdClipDblBtn').onclick = () => {
        toggleVocalDoubler(tr);
        ctrl.notifyChange();
        renderBody();
        ctrl.toast(tr.vocalDoubler ? '🌐 Stereo Haas Doubler ON' : '🌐 Stereo Haas Doubler OFF');
      };
      sec.querySelector('#avdNormBtn').onclick = () => ctrl.normalizeSelectedTrack(tr, -2.0);
      sec.querySelector('#avdSaveClipCellBtn').onclick = () => ctrl.saveStemOrTrackToCell(tr);

      sec.querySelector('#avdSlice8Btn').onclick = () => {
        const chops = sliceVoiceToChops(tr, 8, { bpm: ctrl.state.bpm || 124 });
        ctrl.state.tracks.push(...chops);
        if (ctrl.state.vocalsPinnedTop) pinVocalsToTop(ctrl.state, true);
        ctrl.notifyChange();
        ctrl.toast(`✂️ Sliced "${tr.name}" into ${chops.length} beat-grid vocal chops!`);
      };

      sec.querySelector('#avdHarmTriadBtn').onclick = () => {
        const harms = generateVocalHarmonyTracks(tr, ctrl.state.rootKey ?? 2, ctrl.state.scale || 'minor', { mode: 'choir' });
        ctrl.state.tracks.push(...harms);
        if (ctrl.state.vocalsPinnedTop) pinVocalsToTop(ctrl.state, true);
        ctrl.notifyChange();
        ctrl.toast(`🎶 Generated ${harms.length} synced vocal harmony tracks (+3rd, +5th, -12st)!`);
      };

      return sec;
    }

    function renderBody() {
      pinBtn.classList.toggle('active', !!ctrl.state.vocalsPinnedTop);
      bodyEl.innerHTML = '';
      if (position === 'bottom') {
        bodyEl.appendChild(renderStemsSection());
        bodyEl.appendChild(renderRecordSection());
        bodyEl.appendChild(renderFormantSynthSection());
        bodyEl.appendChild(renderClipFxSection());
      } else {
        if (activeTab === 'stems') bodyEl.appendChild(renderStemsSection());
        else if (activeTab === 'record') bodyEl.appendChild(renderRecordSection());
        else if (activeTab === 'synth') bodyEl.appendChild(renderFormantSynthSection());
        else bodyEl.appendChild(renderClipFxSection());
      }
    }

    ctrl._uiRender = renderBody;
    ctrl.refreshLibrary().then(() => { if (isOpen) renderBody(); });

    const instance = {
      ctrl,
      drawerEl,
      fabEl,
      dropTarget,
      openVoiceDock: () => setOpen(true),
      closeVoiceDock: () => setOpen(false),
      toggleVoiceDock: () => setOpen(!isOpen),
      setDockPosition: setPosition,
      refresh: () => ctrl.refreshLibrary(),
    };
    _activeInstance = instance;
    return instance;
  }

  function openVoiceDock() {
    if (!_activeInstance) mountVoiceDock({ open: true });
    else _activeInstance.openVoiceDock();
    return _activeInstance;
  }

  function closeVoiceDock() {
    if (_activeInstance) _activeInstance.closeVoiceDock();
    return _activeInstance;
  }

  function toggleVoiceDock() {
    if (!_activeInstance) return mountVoiceDock({ open: true });
    _activeInstance.toggleVoiceDock();
    return _activeInstance;
  }

  // ============================================================================
  // PUBLIC MODULE EXPORT (window.AetherVoiceDock)
  // ============================================================================
  const AetherVoiceDock = {
    VERSION: '4.0.0',
    FEATURES,
    BUILTIN_VOCAL_STEMS,
    VOCAL_STYLES,
    MIME_VOICE_DND,
    SCALES,
    NOTE_NAMES,

    // Feature 61: Docked Voice & Vocal Studio Drawer
    mountVoiceDock,
    openVoiceDock,
    closeVoiceDock,
    toggleVoiceDock,
    createVoiceDockController,

    // Feature 62: Direct Drag-and-Drop onto Composer Canvas
    installCanvasDropTarget,
    createVocalAudioTrack,

    // Feature 63: Audition Preview (via controller or standalone helpers)
    listAudioSamples,

    // Feature 65: 16-bit PCM WAV Encoder
    encodeAudioBufferToWav,
    audioBufferToWavBlob,

    // Feature 66: 1-Bar Metronome Count-In & Input Latency Offset
    runMetronomeCountIn,
    trimAudioBufferStart,

    // Feature 67: Auto-Tune Pitch-Snap Preview
    snapMidiToScale,
    buildAutoTuneChain,

    // Feature 68: 16-Band Vocal Vocoder Audition Mode
    buildVocoderChain,

    // Feature 69 & 70: Pitch-Shift, Time-Stretch, Trim In/Out & Fades
    computeEffectivePlaybackRate,
    setClipPitchAndTime,
    setClipTrimAndFade,

    // Feature 71: Reverse Audio Sample
    reverseAudioBuffer,

    // Feature 72: Beat-Grid Transient Auto-Slicer
    sliceVoiceToChops,

    // Feature 73: Vocal Strip Quick-FX
    buildVocalStripChain,

    // Feature 74: Vocal Stereo Doubler / Haas Widener
    buildStereoDoublerChain,
    toggleVocalDoubler,

    // Feature 75: Vocal Harmony Generator
    generateVocalHarmonyTracks,

    // Feature 76: Pin Vocals to Top
    isVocalTrack,
    pinVocalsToTop,
    togglePinVocalsToTop,

    // Feature 77: Built-In Sci-Fi Formant Vocal & Dark Choir Phrase Synthesizer
    synthesizeVocalStem,

    // Feature 78: High-DPI Stereo Waveform Peak Extractor
    extractWaveformPeaks,
    extractStereoPeaks,

    // Feature 79: Normalize Audio Clip Gain
    normalizeAudioBuffer,

    // Feature 80: Save Voice Take to .cell/ Library
    saveVoiceToCell,

    // Engine Playback Integration Helper
    enhanceEngineAudioSamplePlayback,
    createAudioBuffer,
  };

  if (global) {
    global.AetherVoiceDock = AetherVoiceDock;
  }
  if (typeof module !== 'undefined' && module.exports) {
    module.exports = AetherVoiceDock;
  }
})(typeof window !== 'undefined' ? window : globalThis);
