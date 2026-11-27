// 10+ Minute Evolving Dark-Moll Dread Symphony Conductor
// Drives 5 distinct 10.5–13 minute evolving ambient compositions through 6 Acts:
//   Act I  (0:00-2:00): Entrance — Dark Plucks + Subterranean Moog
//   Act II (2:00-4:15): Gathering Shadows — + Dark Tape Fog + Weeping Felt Piano
//   Act III(4:15-6:30): Procession of Dread — + Bowed Strings + Funeral Bell + Timpani
//   Act IV (6:30-8:45): Abyssal Choir — + Cathedral Pipe Organ + Dark Choir + Dread Brass
//   Act V  (8:45-9:45): Apex of Dread — Full Dark Symphony Crest
//   Act VI (9:45-11:00+): 65-Second Dying Reverb Swell (instruments strip away, Endless Space blooms for 65s+)

export const DREAD_TRACKS = {
  elegyOfTheDeadKing: {
    name: 'Elegy of the Dead King (Game Entry Theme • 11m 30s)',
    key: 'C# Phrygian Moll',
    bpm: 46,
    durationSec: 690, // 11m 30s (incl. 65s dying reverb swell)
    chords: [
      [49, 52, 56, 59, 61], // C#m7
      [50, 52, 57, 61, 64], // Dmaj7/C# (Phrygian bII)
      [47, 50, 53, 57, 61], // Bm7b5 (death chord)
      [44, 48, 51, 54, 57], // G#7b9
    ],
    bass: [37, 38, 35, 32],
    scale: [61, 62, 64, 66, 68, 69, 71, 73, 74, 76],
  },
  cathedralOfAsh: {
    name: 'Cathedral of Ash (D Moll Requiem • 12m 00s)',
    key: 'D Minor / Diminished',
    bpm: 44,
    durationSec: 720,
    chords: [
      [50, 53, 57, 60, 64], // Dm9
      [46, 50, 53, 57, 62], // Bbmaj7
      [40, 46, 50, 53, 57], // Eø7
      [45, 49, 52, 55, 58], // A7b9
    ],
    bass: [38, 34, 28, 33],
    scale: [62, 64, 65, 67, 69, 70, 73, 74, 76, 77],
  },
  hollowCrown: {
    name: 'The Hollow Crown (C Moll Abyss • 10m 45s)',
    key: 'C Minor Dark',
    bpm: 48,
    durationSec: 645,
    chords: [
      [48, 51, 55, 58, 62], // Cm9
      [41, 44, 48, 51, 55], // Fm9
      [44, 48, 51, 55, 58], // Abmaj9
      [43, 46, 50, 53, 56], // Gm7b9
    ],
    bass: [36, 29, 32, 31],
    scale: [60, 62, 63, 65, 67, 68, 70, 72, 74, 75],
  },
  tombOfTheBuilders: {
    name: 'Tomb of the First Builders (B Phrygian • 13m 00s)',
    key: 'B Phrygian Death',
    bpm: 42,
    durationSec: 780,
    chords: [
      [47, 50, 54, 57, 61], // Bm9
      [48, 52, 55, 59, 64], // Cmaj7/B
      [44, 47, 50, 54, 57], // G#ø7
      [42, 46, 49, 52, 55], // F#7b9
    ],
    bass: [35, 36, 32, 30],
    scale: [59, 60, 62, 64, 66, 67, 69, 71, 72, 74],
  },
  veilOfEternity: {
    name: 'Veil of Eternity (E Moll Requiem • 11m 15s)',
    key: 'E Minor Phrygian',
    bpm: 45,
    durationSec: 675,
    chords: [
      [40, 47, 52, 55, 59], // Em9
      [41, 48, 53, 57, 60], // Fmaj7/E
      [49, 52, 55, 59, 62], // C#ø7
      [47, 51, 54, 57, 60], // B7b9
    ],
    bass: [28, 29, 37, 35],
    scale: [64, 65, 67, 69, 71, 72, 74, 76, 77, 79],
  },
};

export const ACTS = [
  { id: 0, name: 'Act I: Entrance',            startFrac: 0.00, endFrac: 0.18, intensity: [0.16, 0.30], layers: ['pluck', 'moog'] },
  { id: 1, name: 'Act II: Gathering Shadows',  startFrac: 0.18, endFrac: 0.38, intensity: [0.30, 0.50], layers: ['pluck', 'moog', 'fog', 'piano'] },
  { id: 2, name: 'Act III: Procession of Dread',startFrac: 0.38, endFrac: 0.58, intensity: [0.50, 0.72], layers: ['pluck', 'moog', 'fog', 'piano', 'strings', 'bell', 'timpani'] },
  { id: 3, name: 'Act IV: Abyssal Choir',      startFrac: 0.58, endFrac: 0.78, intensity: [0.72, 0.92], layers: ['pluck', 'moog', 'fog', 'piano', 'strings', 'bell', 'timpani', 'organ', 'choir', 'brass'] },
  { id: 4, name: 'Act V: Apex of Dread',       startFrac: 0.78, endFrac: 0.88, intensity: [0.92, 1.00], layers: ['pluck', 'moog', 'fog', 'piano', 'strings', 'bell', 'timpani', 'organ', 'choir', 'brass'] },
  { id: 5, name: 'Act VI: 65s Dying Reverb Swell', startFrac: 0.88, endFrac: 1.00, intensity: [0.95, 0.00], layers: ['swell'] },
];

export function evaluateArc(elapsedSec, durationSec) {
  const frac = Math.max(0, Math.min(1, elapsedSec / durationSec));
  const act = ACTS.find(a => frac >= a.startFrac && frac < a.endFrac) || ACTS[ACTS.length - 1];
  const local = Math.max(0, Math.min(1, (frac - act.startFrac) / Math.max(0.001, act.endFrac - act.startFrac)));
  const intensity = act.intensity[0] + (act.intensity[1] - act.intensity[0]) * local;
  return { frac, act, local, intensity, isSwell: act.id === 5 };
}

export class DreadConductor {
  constructor(hooks) {
    // hooks: { playVoice(preset, midi, vel, dur, when, gain), playDrum(kind, when, gain), playBell(when, gain), setSwell(on, wetness), onUpdate(info) }
    this.hooks = hooks;
    this.trackKey = 'elegyOfTheDeadKing';
    this.running = false;
    this.elapsed = 0;
    this.barIndex = 0;
    this.timer = null;
    this.lastTickMs = 0;
    this.nextBarIn = 0;
    this.swellFinalPlayed = false;
    this.dnbSidechain = true;
  }

  start(trackKey = this.trackKey, startActIdx = 0) {
    this.stop();
    this.trackKey = DREAD_TRACKS[trackKey] ? trackKey : 'elegyOfTheDeadKing';
    const tr = DREAD_TRACKS[this.trackKey];
    const act = ACTS[startActIdx] || ACTS[0];
    this.elapsed = act.startFrac * tr.durationSec;
    this.barIndex = Math.floor(this.elapsed / ((60 / tr.bpm) * 4));
    this.running = true;
    this.swellFinalPlayed = false;
    this.lastTickMs = performance.now();
    this.nextBarIn = 0.05;
    this.timer = setInterval(() => this.tick(), 120);
    this.tick();
  }

  jumpToAct(actIdx) {
    const tr = DREAD_TRACKS[this.trackKey];
    const act = ACTS[actIdx] || ACTS[0];
    this.elapsed = act.startFrac * tr.durationSec;
    this.swellFinalPlayed = false;
    this.nextBarIn = 0.05;
    if (!this.running) this.start(this.trackKey, actIdx);
  }

  stop() {
    this.running = false;
    if (this.timer) { clearInterval(this.timer); this.timer = null; }
    this.hooks.setSwell?.(false, 0.92);
  }

  tick() {
    if (!this.running) return;
    const nowMs = performance.now();
    const dt = Math.min(0.5, (nowMs - this.lastTickMs) / 1000);
    this.lastTickMs = nowMs;
    const tr = DREAD_TRACKS[this.trackKey];
    this.elapsed += dt;
    const arc = evaluateArc(this.elapsed, tr.durationSec);
    this.hooks.onUpdate?.({ track: tr, trackKey: this.trackKey, elapsed: this.elapsed, ...arc });

    if (this.elapsed >= tr.durationSec) {
      this.stop();
      return;
    }

    this.nextBarIn -= dt;
    if (this.nextBarIn > 0) return;

    const beat = 60 / tr.bpm;
    const barDur = beat * 4;
    this.nextBarIn = barDur;
    this.scheduleBar(tr, arc, barDur, beat);
    this.barIndex++;
  }

  scheduleBar(tr, arc, barDur, beat) {
    const { act, intensity, isSwell, local } = arc;
    const h = this.hooks;
    const ci = this.barIndex % tr.chords.length;
    const chord = tr.chords[ci];
    const bassMidi = tr.bass[ci];
    const sc = tr.scale;
    const has = (l) => act.layers.includes(l);

    // Act VI: 65+ Second Huge Dying Reverb Swell!
    if (isSwell) {
      h.setSwell?.(true, Math.min(0.99, 0.94 + local * 0.05));
      if (!this.swellFinalPlayed) {
        this.swellFinalPlayed = true;
        // One final massive cavernous organ + choir + subterranean Moog sigh, then pure 65s decaying cloud!
        h.playVoice('moogBass', bassMidi - 12, 0.85, 8.0, 0.0, 0.42);
        chord.slice(0, 3).forEach((m, i) => h.playVoice('celestialChoir', m, 0.72, 9.0, i * 0.25, 0.26));
        h.playVoice('alphaPluck', sc[0], 0.75, 4.0, 1.5, 0.36);
        h.playBell?.(0.2, 0.24);
      }
      return;
    }

    h.setSwell?.(false, 0.90 + intensity * 0.07);

    // 1. Subterranean Dark Moog Bass (drops an octave deeper in Act III+, gets louder when DnB Sidechain is ON!)
    if (has('moog')) {
      const octDrop = intensity > 0.55 ? -12 : 0;
      const bassBoost = this.dnbSidechain ? 1.38 : 1.0;
      h.playVoice('moogBass', bassMidi + octDrop, 0.78 + intensity * 0.2, barDur * 0.95, 0.0, (0.34 + intensity * 0.18) * bassBoost);
    }

    // 1b. Rolling DnB Breakbeat + Sidechain Pump locked to exact 4× Dread tempo (168–184 BPM)!
    if (this.dnbSidechain) {
      const dnbBeat = beat / 4; // 1 Dread beat = 1 full 4-beat DnB bar!
      for (let sub = 0; sub < 4; sub++) {
        const t0 = sub * beat;
        // Classic two-step DnB sub-kick (beats 0 & 2.5) + strong sidechain duck
        h.playDnbDrum?.(1, t0, 0.88);
        h.triggerSidechain?.(t0, 0.76);
        h.playDnbDrum?.(1, t0 + dnbBeat * 2.5, 0.84);
        h.triggerSidechain?.(t0 + dnbBeat * 2.5, 0.72);
        // Tight crisp DnB snare (beats 1 & 3) + sidechain duck
        h.playDnbDrum?.(2, t0 + dnbBeat * 1.0, 0.74);
        h.triggerSidechain?.(t0 + dnbBeat * 1.0, 0.58);
        h.playDnbDrum?.(2, t0 + dnbBeat * 3.0, 0.74);
        h.triggerSidechain?.(t0 + dnbBeat * 3.0, 0.58);
        // Subtle ghost snare on 3.75 every other sub-bar
        if (sub % 2 === 1) h.playDnbDrum?.(2, t0 + dnbBeat * 3.75, 0.30);
        // Soft rolling 8th-note shuffle hi-hats
        for (let hi = 0; hi < 8; hi++) {
          h.playDnbDrum?.(4, t0 + hi * dnbBeat * 0.5, hi % 2 === 0 ? 0.24 : 0.14);
        }
      }
    }

    // 2. Shadowed Mysterious Dark Plucks (evolving density with intensity)
    if (has('pluck')) {
      const steps = intensity > 0.7 ? [0, 1, 2, 3] : [0, 1.5, 2.75];
      steps.forEach((bOff, k) => {
        const note = sc[(this.barIndex * 3 + k * 2) % sc.length];
        h.playVoice('alphaPluck', note, 0.62 + (k === 0 ? 0.2 : 0), 2.2, bOff * beat, 0.30 + intensity * 0.12);
      });
    }

    // 3. Act II+: Dark Tape Fog Pad & Weeping Felt Piano
    if (has('fog')) {
      [chord[0], chord[1], chord[2]].forEach((m, i) => {
        h.playVoice('darkTapePad', m, 0.62, barDur * 1.05, i * 0.18, 0.16 + intensity * 0.10);
      });
    }
    if (has('piano') && this.barIndex % 2 === 0) {
      const pn = sc[(this.barIndex + 4) % sc.length];
      h.playVoice('feltPiano', pn - 12, 0.68, 4.5, beat * 0.5, 0.28);
      h.playVoice('feltPiano', pn, 0.56, 4.0, beat * 2.5, 0.24);
    }

    // 4. Act III+: Bowed Strings, Funeral Bell & Orchestral Timpani
    if (has('strings')) {
      h.playVoice('symphonyStrings', chord[0] - 12, 0.72, barDur * 1.1, 0.1, 0.22 + intensity * 0.12);
      h.playVoice('symphonyStrings', chord[3], 0.64, barDur * 1.1, 0.35, 0.18 + intensity * 0.10);
    }
    if (has('bell') && ci === 0) {
      h.playBell?.(0.05, 0.18 + intensity * 0.12);
    }
    if (has('timpani')) {
      h.playDrum?.(6, 0.0, 0.28 + intensity * 0.24);
      if (intensity > 0.78) h.playDrum?.(6, beat * 2.5, 0.22 + intensity * 0.18);
    }

    // 5. Act IV & V: Cathedral Pipe Organ, Abyssal Choir & Dread Brass
    if (has('organ')) {
      h.playVoice('cathedralOrgan', chord[0] - 12, 0.76, barDur * 1.05, 0.08, 0.20 + intensity * 0.14);
    }
    if (has('choir')) {
      h.playVoice('celestialChoir', chord[2], 0.70, barDur * 1.15, 0.22, 0.20 + intensity * 0.14);
      h.playVoice('celestialChoir', chord[4], 0.66, barDur * 1.15, 0.45, 0.16 + intensity * 0.12);
    }
    if (has('brass') && (ci === 0 || ci === 2)) {
      h.playVoice('emberBrass', bassMidi + 12, 0.78, barDur * 0.9, 0.12, 0.22 + intensity * 0.16);
    }
  }
}
