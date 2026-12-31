import type { GameProgressionLevel, SkyObservationSnapshot } from '../net/protocol.ts';

/**
 * Pure WebAudio API procedural Guofeng ritual soundscape for Civilization No. 192:
 * - Marquis Yi of Zeng Bianzhong (曾侯乙编钟) pentatonic bronze dual-tone bell synthesis
 *   using authentic almond-bell partial ratios [1.0, 1.21, 2.02, 2.83] in Gong-Shang-Jue-Zhi-Yu (C-D-E-G-A)
 * - Qin Imperial cowhide war drums (秦军低频牛皮战鼓) & wooden clapper dispatch
 * - Northern wind & cryogenic Bianqing jade chime crystals (朔风编磬冰晶声)
 * Always starts muted to satisfy browser AudioContext autoplay policies.
 */
const PENTATONIC_BELL_HZ = [261.63, 293.66, 329.63, 392.0, 440.0, 523.25]; // C4 D4 E4 G4 A4 C5
const PENTATONIC_QING_HZ = [1046.5, 1174.66, 1318.51, 1567.98, 1760.0]; // C6 D6 E6 G6 A6
const BIANZHONG_PARTIALS: ReadonlyArray<{ ratio: number; weight: number; decayMult: number }> = [
  { ratio: 1.0, weight: 1.0, decayMult: 1.0 },
  { ratio: 1.21, weight: 0.42, decayMult: 0.72 }, // dual-tone bronze beat shimmer
  { ratio: 2.02, weight: 0.28, decayMult: 0.48 },
  { ratio: 2.83, weight: 0.14, decayMult: 0.32 },
];

export class ObservatorySoundscape {
  private ctx: AudioContext | null = null;
  private masterGain: GainNode | null = null;
  private noiseBuffer: AudioBuffer | null = null;

  // Persistent ambient bed nodes
  private windGain: GainNode | null = null;
  private windFilter: BiquadFilterNode | null = null;
  private thermalGain: GainNode | null = null;
  private thermalOsc: OscillatorNode | null = null;
  private thermalFilter: BiquadFilterNode | null = null;
  private droneGain: GainNode | null = null;
  private droneOscA: OscillatorNode | null = null;
  private droneOscB: OscillatorNode | null = null;

  private active = false;
  private lastMicaChimeMs = 0;
  private lastBianzhongAmbientMs = 0;
  private lastPendulumSwooshMs = 0;
  private lastExitAlertMs = 0;
  private lastIgnitionMs = 0;
  private wasExitActive = false;
  private wasFleetIgnited = false;
  private ambientBellStep = 0;

  public isActive(): boolean {
    return this.active;
  }

  public async toggle(): Promise<boolean> {
    if (this.active) {
      this.mute();
      return false;
    }
    await this.activate();
    return this.active;
  }

  public async activate(): Promise<void> {
    if (!this.ctx) {
      const AudioCtx =
        window.AudioContext ||
        (window as unknown as { webkitAudioContext: typeof AudioContext }).webkitAudioContext;
      if (!AudioCtx) return;
      this.ctx = new AudioCtx();
      this.setupGraph(this.ctx);
    }
    if (this.ctx.state === 'suspended') {
      await this.ctx.resume();
    }
    if (this.masterGain && this.ctx) {
      const now = this.ctx.currentTime;
      this.masterGain.gain.cancelScheduledValues(now);
      this.masterGain.gain.setTargetAtTime(0.42, now, 0.25);
    }
    this.active = true;
    // Welcome ritual bronze bell strike on unmute (宫音 C4)
    this.playBianzhongStrike(261.63, 0.16, 3.2);
  }

  public mute(): void {
    this.active = false;
    if (this.masterGain && this.ctx) {
      const now = this.ctx.currentTime;
      this.masterGain.gain.cancelScheduledValues(now);
      this.masterGain.gain.setTargetAtTime(0.0, now, 0.18);
    }
  }

  private setupGraph(ctx: AudioContext): void {
    const master = ctx.createGain();
    master.gain.value = 0.0;
    master.connect(ctx.destination);
    this.masterGain = master;

    // Generate 3-second seamless pink/brown hybrid noise buffer for northern wind & drums
    const sampleRate = ctx.sampleRate;
    const len = sampleRate * 3;
    const buffer = ctx.createBuffer(1, len, sampleRate);
    const data = buffer.getChannelData(0);
    let b0 = 0;
    let b1 = 0;
    let b2 = 0;
    for (let i = 0; i < len; i++) {
      const white = Math.random() * 2 - 1;
      b0 = 0.997 * b0 + white * 0.029;
      b1 = 0.985 * b1 + white * 0.032;
      b2 = 0.950 * b2 + white * 0.048;
      data[i] = Math.max(-1, Math.min(1, (b0 + b1 + b2 + white * 0.08) * 1.4));
    }
    this.noiseBuffer = buffer;

    // Layer 1: Northern wind & cryogenic air stream (朔风寒雾)
    const windSrc = ctx.createBufferSource();
    windSrc.buffer = buffer;
    windSrc.loop = true;
    const windFilter = ctx.createBiquadFilter();
    windFilter.type = 'bandpass';
    windFilter.frequency.value = 390;
    windFilter.Q.value = 2.0;
    const windGain = ctx.createGain();
    windGain.gain.value = 0.10;
    windSrc.connect(windFilter);
    windFilter.connect(windGain);
    windGain.connect(master);
    windSrc.start();
    this.windFilter = windFilter;
    this.windGain = windGain;

    // Layer 2: Thermal furnace rumble (巨日烈焰炉啸)
    const thermalOsc = ctx.createOscillator();
    thermalOsc.type = 'sawtooth';
    thermalOsc.frequency.value = 44;
    const thermalFilter = ctx.createBiquadFilter();
    thermalFilter.type = 'lowpass';
    thermalFilter.frequency.value = 92;
    thermalFilter.Q.value = 2.4;
    const thermalGain = ctx.createGain();
    thermalGain.gain.value = 0.0;
    thermalOsc.connect(thermalFilter);
    thermalFilter.connect(thermalGain);
    thermalGain.connect(master);
    thermalOsc.start();
    this.thermalOsc = thermalOsc;
    this.thermalFilter = thermalFilter;
    this.thermalGain = thermalGain;

    // Layer 3: Ancient bronze Gong-Zhi (宫-徵 C2 + G2) meditative fifth drone
    const droneOscA = ctx.createOscillator();
    droneOscA.type = 'sine';
    droneOscA.frequency.value = 65.41; // C2 宫
    const droneOscB = ctx.createOscillator();
    droneOscB.type = 'triangle';
    droneOscB.frequency.value = 98.0; // G2 徵
    const droneFilter = ctx.createBiquadFilter();
    droneFilter.type = 'lowpass';
    droneFilter.frequency.value = 260;
    const droneGain = ctx.createGain();
    droneGain.gain.value = 0.055;
    droneOscA.connect(droneFilter);
    droneOscB.connect(droneFilter);
    droneFilter.connect(droneGain);
    droneGain.connect(master);
    droneOscA.start();
    droneOscB.start();
    this.droneOscA = droneOscA;
    this.droneOscB = droneOscB;
    this.droneGain = droneGain;
  }

  /**
   * Synthesizes a single Marquis Yi of Zeng bronze Bianzhong bell strike
   * with characteristic [1.0, 1.21, 2.02, 2.83] overtone decay.
   */
  private playBianzhongStrike(
    fundamentalHz: number,
    volume = 0.14,
    decaySec = 3.0,
    delaySec = 0,
  ): void {
    if (!this.ctx || !this.masterGain) return;
    const start = this.ctx.currentTime + delaySec;

    for (const partial of BIANZHONG_PARTIALS) {
      const osc = this.ctx.createOscillator();
      osc.type = partial.ratio === 1.0 ? 'triangle' : 'sine';
      osc.frequency.setValueAtTime(fundamentalHz * partial.ratio, start);

      const g = this.ctx.createGain();
      const peak = Math.max(0.0005, volume * partial.weight);
      const dur = Math.max(0.35, decaySec * partial.decayMult);
      g.gain.setValueAtTime(0.0001, start);
      g.gain.exponentialRampToValueAtTime(peak, start + 0.012);
      g.gain.exponentialRampToValueAtTime(0.0001, start + dur);

      osc.connect(g);
      g.connect(this.masterGain);
      osc.start(start);
      osc.stop(start + dur + 0.05);
    }

    // Subtle wooden mallet strike transient
    if (this.noiseBuffer) {
      const hit = this.ctx.createBufferSource();
      hit.buffer = this.noiseBuffer;
      const bp = this.ctx.createBiquadFilter();
      bp.type = 'bandpass';
      bp.frequency.setValueAtTime(fundamentalHz * 3.1, start);
      bp.Q.value = 3.8;
      const hg = this.ctx.createGain();
      hg.gain.setValueAtTime(0.0001, start);
      hg.gain.exponentialRampToValueAtTime(volume * 0.42, start + 0.004);
      hg.gain.exponentialRampToValueAtTime(0.0001, start + 0.045);
      hit.connect(bp);
      bp.connect(hg);
      hg.connect(this.masterGain);
      hit.start(start);
      hit.stop(start + 0.06);
    }
  }

  /**
   * Modulates ambient soundbed smoothly from live telemetry snapshot.
   * Safe to invoke inside `requestAnimationFrame` or telemetry handlers.
   */
  public updateState(
    snapshot: SkyObservationSnapshot,
    progressionLevel: GameProgressionLevel,
    nowMs: number,
  ): void {
    const exitTransition = snapshot.exit_portal_active && !this.wasExitActive;
    const ignitionTransition = snapshot.exodus_fleet_ignited && !this.wasFleetIgnited;
    this.wasExitActive = snapshot.exit_portal_active;
    this.wasFleetIgnited = snapshot.exodus_fleet_ignited;

    if (!this.active || !this.ctx || !this.masterGain) return;
    const now = this.ctx.currentTime;

    const isEternalNight =
      snapshot.active_catastrophe === 'ETERNAL_NIGHT' ||
      snapshot.snow_phase === 'SOLID_OXYGEN_NITROGEN_SNOW' ||
      snapshot.snow_phase === 'DRY_ICE_SNOW';
    const isInferno =
      snapshot.active_catastrophe === 'GIANT_SUN_INFERNO' ||
      snapshot.active_catastrophe === 'DUAL_SUN_ZENITH' ||
      snapshot.active_catastrophe === 'TRI_SOLAR_ZENITH' ||
      snapshot.surface_temp_kelvin > 380;
    const isPivot192 = progressionLevel === 'PIVOT192_CHAOS_UNSOLVABLE';

    // Northern wind shaping
    if (this.windFilter && this.windGain) {
      const targetFreq = isEternalNight
        ? 250 + Math.sin(now * 0.36) * 85
        : isInferno
          ? 700
          : 440 + Math.sin(now * 0.22) * 55;
      const targetQ = isEternalNight ? 4.4 : isInferno ? 1.2 : 2.1;
      const targetGain = isEternalNight ? 0.32 : isInferno ? 0.18 : 0.095;
      this.windFilter.frequency.setTargetAtTime(targetFreq, now, 0.45);
      this.windFilter.Q.setTargetAtTime(targetQ, now, 0.45);
      this.windGain.gain.setTargetAtTime(targetGain, now, 0.45);
    }

    // Thermal rumble shaping
    if (this.thermalGain && this.thermalOsc && this.thermalFilter) {
      const heatRatio = Math.max(0, Math.min(1, (snapshot.surface_temp_kelvin - 320) / 360));
      const gain = isInferno ? 0.14 + heatRatio * 0.16 : 0.0;
      this.thermalGain.gain.setTargetAtTime(gain, now, 0.5);
      this.thermalOsc.frequency.setTargetAtTime(42 + heatRatio * 16, now, 0.5);
      this.thermalFilter.frequency.setTargetAtTime(84 + heatRatio * 115, now, 0.5);
    }

    // Pentatonic bronze drone shaping (宫-徵)
    if (this.droneGain && this.droneOscA && this.droneOscB) {
      if (snapshot.exodus_fleet_ignited) {
        this.droneOscA.frequency.setTargetAtTime(130.81, now, 1.2); // C3
        this.droneOscB.frequency.setTargetAtTime(196.0, now, 1.2); // G3
        this.droneGain.gain.setTargetAtTime(0.11, now, 1.2);
      } else if (isEternalNight) {
        this.droneOscA.frequency.setTargetAtTime(82.41, now, 1.0); // E2 角
        this.droneOscB.frequency.setTargetAtTime(123.47, now, 1.0);
        this.droneGain.gain.setTargetAtTime(0.06, now, 1.0);
      } else {
        this.droneOscA.frequency.setTargetAtTime(65.41, now, 1.0); // C2 宫
        this.droneOscB.frequency.setTargetAtTime(98.0, now, 1.0); // G2 徵
        this.droneGain.gain.setTargetAtTime(0.055, now, 1.0);
      }
    }

    // Ambient imperial Bianzhong time-keeping bell (spaced pentatonic motif)
    if (!isInferno && nowMs - this.lastBianzhongAmbientMs > 15_500) {
      this.lastBianzhongAmbientMs = nowMs;
      const motif = [0, 3, 4, 2, 1, 3]; // C - G - A - E - D - G
      const idx = motif[this.ambientBellStep % motif.length];
      this.ambientBellStep += 1;
      this.playBianzhongStrike(PENTATONIC_BELL_HZ[idx] * 0.5, 0.085, 4.2);
    }

    // Cryogenic Bianqing jade chime crystals during solid O2/N2 snow or Eternal Night
    if (
      (snapshot.snow_phase === 'SOLID_OXYGEN_NITROGEN_SNOW' || isEternalNight) &&
      nowMs - this.lastMicaChimeMs > 3_200 + Math.random() * 2_400
    ) {
      this.lastMicaChimeMs = nowMs;
      this.playMicaChime();
    }

    // Heavy bronze pendulum sweep at Pivot #192
    if (isPivot192 && nowMs - this.lastPendulumSwooshMs > 4_600) {
      this.lastPendulumSwooshMs = nowMs;
      this.playPendulumSwoosh();
    }

    // One-shot transitions
    if (exitTransition && nowMs - this.lastExitAlertMs > 5_000) {
      this.lastExitAlertMs = nowMs;
      this.playExitPortalAlert();
    }
    if (ignitionTransition) {
      this.playExodusIgnition();
    }
  }

  /** High pentatonic jade chime stone (编磬冰晶声). */
  private playMicaChime(): void {
    if (!this.ctx || !this.masterGain) return;
    const now = this.ctx.currentTime;
    const freq = PENTATONIC_QING_HZ[Math.floor(Math.random() * PENTATONIC_QING_HZ.length)];

    const partials = [1.0, 2.76];
    for (let i = 0; i < partials.length; i++) {
      const osc = this.ctx.createOscillator();
      osc.type = 'sine';
      osc.frequency.setValueAtTime(freq * partials[i], now);
      const g = this.ctx.createGain();
      const peak = i === 0 ? 0.055 : 0.018;
      g.gain.setValueAtTime(0.0001, now);
      g.gain.exponentialRampToValueAtTime(peak, now + 0.015);
      g.gain.exponentialRampToValueAtTime(0.0001, now + (i === 0 ? 2.6 : 1.1));
      osc.connect(g);
      g.connect(this.masterGain);
      osc.start(now);
      osc.stop(now + 2.7);
    }
  }

  private playPendulumSwoosh(): void {
    if (!this.ctx || !this.masterGain || !this.noiseBuffer) return;
    const now = this.ctx.currentTime;
    const src = this.ctx.createBufferSource();
    src.buffer = this.noiseBuffer;
    const filter = this.ctx.createBiquadFilter();
    filter.type = 'bandpass';
    filter.Q.value = 3.2;
    filter.frequency.setValueAtTime(68, now);
    filter.frequency.exponentialRampToValueAtTime(320, now + 0.42);
    filter.frequency.exponentialRampToValueAtTime(62, now + 1.05);

    const g = this.ctx.createGain();
    g.gain.setValueAtTime(0.0001, now);
    g.gain.exponentialRampToValueAtTime(0.26, now + 0.42);
    g.gain.exponentialRampToValueAtTime(0.0001, now + 1.1);

    src.connect(filter);
    filter.connect(g);
    g.connect(this.masterGain);
    src.start(now);
    src.stop(now + 1.15);

    // Low bronze gong sub-pulse (C2)
    this.playBianzhongStrike(65.41, 0.14, 2.2, 0.22);
  }

  /** One-shot cue: Qin Imperial cowhide war-drum + wooden clapper + command bronze bell. */
  public playQin1DrumDispatch(): void {
    if (!this.active || !this.ctx || !this.masterGain) return;
    const now = this.ctx.currentTime;

    // Deep Qin cowhide war-drum membrane thump (牛皮战鼓)
    const drum = this.ctx.createOscillator();
    drum.type = 'sine';
    drum.frequency.setValueAtTime(104, now);
    drum.frequency.exponentialRampToValueAtTime(38, now + 0.28);
    const dg = this.ctx.createGain();
    dg.gain.setValueAtTime(0.001, now);
    dg.gain.exponentialRampToValueAtTime(0.48, now + 0.012);
    dg.gain.exponentialRampToValueAtTime(0.0001, now + 0.56);
    drum.connect(dg);
    dg.connect(this.masterGain);
    drum.start(now);
    drum.stop(now + 0.6);

    // Secondary drum body harmonic
    const body = this.ctx.createOscillator();
    body.type = 'triangle';
    body.frequency.setValueAtTime(156, now);
    body.frequency.exponentialRampToValueAtTime(64, now + 0.16);
    const bg = this.ctx.createGain();
    bg.gain.setValueAtTime(0.001, now);
    bg.gain.exponentialRampToValueAtTime(0.18, now + 0.008);
    bg.gain.exponentialRampToValueAtTime(0.0001, now + 0.22);
    body.connect(bg);
    bg.connect(this.masterGain);
    body.start(now);
    body.stop(now + 0.25);

    // Crisp bamboo/hardwood banner clapper (军阵梆子)
    if (this.noiseBuffer) {
      const click = this.ctx.createBufferSource();
      click.buffer = this.noiseBuffer;
      const bp = this.ctx.createBiquadFilter();
      bp.type = 'bandpass';
      bp.frequency.value = 1520;
      bp.Q.value = 4.5;
      const cg = this.ctx.createGain();
      cg.gain.setValueAtTime(0.22, now);
      cg.gain.exponentialRampToValueAtTime(0.0001, now + 0.055);
      click.connect(bp);
      bp.connect(cg);
      cg.connect(this.masterGain);
      click.start(now);
      click.stop(now + 0.065);
    }

    // Command confirmation bronze chime (徵音 G4)
    this.playBianzhongStrike(392.0, 0.11, 1.8, 0.06);
  }

  /** One-shot cue: Deep-crust stone monolith chisel & resonant stone-tablet ring (勒石刻碑). */
  public playMonolithChisel(): void {
    if (!this.active || !this.ctx || !this.masterGain) return;
    const now = this.ctx.currentTime;
    const partials = [440, 916, 1720];
    for (let i = 0; i < partials.length; i++) {
      const osc = this.ctx.createOscillator();
      osc.type = i === 0 ? 'triangle' : 'sine';
      osc.frequency.setValueAtTime(partials[i], now);
      osc.frequency.exponentialRampToValueAtTime(partials[i] * 0.94, now + 0.45);
      const g = this.ctx.createGain();
      const peak = 0.13 / (i + 1);
      g.gain.setValueAtTime(0.0001, now);
      g.gain.exponentialRampToValueAtTime(peak, now + 0.006);
      g.gain.exponentialRampToValueAtTime(0.0001, now + 0.58 - i * 0.12);
      osc.connect(g);
      g.connect(this.masterGain);
      osc.start(now);
      osc.stop(now + 0.65);
    }
    // Resonant jade stone overtone (角音 E5)
    this.playBianzhongStrike(659.25, 0.08, 2.0, 0.04);
  }

  /** One-shot cue: Urgent double bronze bell warning on Red EXIT portal activation. */
  public playExitPortalAlert(): void {
    if (!this.active || !this.ctx || !this.masterGain) return;
    this.playBianzhongStrike(293.66, 0.16, 1.8, 0.0); // D4
    this.playBianzhongStrike(311.13, 0.14, 1.8, 0.08); // tense minor-second bronze clash
    this.playBianzhongStrike(220.0, 0.17, 2.4, 0.42); // A3 solemn echo
  }

  /** One-shot cue: Grand cascading Marquis Yi of Zeng pentatonic Bianzhong ensemble for Exodus ignition. */
  public playExodusIgnition(): void {
    if (!this.active || !this.ctx || !this.masterGain) return;
    const nowMs = performance.now();
    if (nowMs - this.lastIgnitionMs < 6_000) return;
    this.lastIgnitionMs = nowMs;

    // Cascading pentatonic Gong-Shang-Jue-Zhi-Yu bronze bell arpeggio
    const sequence = [130.81, 196.0, 261.63, 293.66, 329.63, 392.0, 440.0, 523.25, 659.25, 783.99];
    for (let i = 0; i < sequence.length; i++) {
      this.playBianzhongStrike(sequence[i], 0.12, 4.4, i * 0.16);
    }

    // Majestic low war-drum punctuation
    this.playQin1DrumDispatch();
  }
}
