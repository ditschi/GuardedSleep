import type { Cancel, Timers } from "./clock";
import type {
  AlarmTone,
  AlarmToneDemo,
  AlarmToneDemoKind,
  ChainToneKind,
  ToneSegment,
} from "@guardedsleep/core-wasm";
import { writable, type Readable } from "svelte/store";
import { DEFAULT_ALARM_TONE, type AlarmTonePlayback } from "../contract";
import type { AlarmToneControl, AlertSink, LinkSnapshot, NoiseKind, Notice } from "./alert-sink";
import { LEVEL2_TONE_INTERVAL_MS } from "./policy";

/** How often the analysers are read; shorter than their window so no audio is skipped. */
const METER_SAMPLE_MS = 20;
const METER_FFT_SIZE = 1024;
const PROBE_FREQ_HZ = 1000;
const PROBE_AMPLITUDE = 0.4;

/**
 * RMS over everything seen since the last `drain` (0..1). An `AnalyserNode` only exposes its latest
 * window, so it is read faster than the window length and the squares are summed; `drain` then
 * covers the whole interval, like the Android capture tap.
 */
export class RmsMeter {
  private sum = 0;
  private count = 0;
  private readonly buffer: Float32Array<ArrayBuffer>;
  private cancel: Cancel;

  constructor(
    private readonly analyser: AnalyserNode,
    timers: Timers,
  ) {
    analyser.fftSize = METER_FFT_SIZE;
    this.buffer = new Float32Array(analyser.fftSize);
    this.cancel = timers.every(() => this.sample(), METER_SAMPLE_MS);
  }

  sample(): void {
    this.analyser.getFloatTimeDomainData(this.buffer);
    let sum = 0;
    for (const x of this.buffer) sum += x * x;
    this.sum += sum;
    this.count += this.buffer.length;
  }

  /** Null when nothing was sampled since the previous call (so the core is not fed zeros). */
  drain(): number | null {
    if (this.count === 0) return null;
    const rms = Math.sqrt(this.sum / this.count);
    this.sum = 0;
    this.count = 0;
    return Math.min(1, rms);
  }

  stop(): void {
    this.cancel();
  }
}

/**
 * The page's audio context and the user-gesture gate in front of it. Browsers keep a context
 * suspended until a gesture: `unlock()` is called from click handlers (and by the controller's
 * own gesture entry points), and nothing is audible, no tone and no baby audio, before it ran.
 */
export interface SoundGate {
  context(): AudioContext;
  /** Output stage shared by playback and tones; carries the alert gain. */
  master(): GainNode;
  /** Resume the context; call it synchronously from a user gesture. */
  unlock(): Promise<boolean>;
  readonly unlocked: boolean;
  /** Called when `unlocked` changes. */
  onChange(listener: (unlocked: boolean) => void): Cancel;
}

export function createSoundGate(create: () => AudioContext): SoundGate {
  let ctx: AudioContext | null = null;
  let masterNode: GainNode | null = null;
  const listeners = new Set<(unlocked: boolean) => void>();
  let unlocked = false;
  // A context that stops running (phone call, tab freeze) must be unlocked again by a gesture.
  let unlockedOnce = false;

  const set = (value: boolean): void => {
    if (value === unlocked) return;
    unlocked = value;
    for (const l of listeners) l(value);
  };
  const context = (): AudioContext => {
    if (!ctx) {
      const made = create();
      ctx = made;
      made.addEventListener("statechange", () => {
        if (made.state !== "running") set(false);
        else if (unlockedOnce) set(true);
      });
    }
    return ctx;
  };

  return {
    context,
    master() {
      if (!masterNode) {
        const c = context();
        masterNode = c.createGain();
        masterNode.connect(c.destination);
      }
      return masterNode;
    },
    async unlock() {
      const c = context();
      try {
        await c.resume();
      } catch {
        return false;
      }
      if (c.state !== "running") return false;
      unlockedOnce = true;
      set(true);
      return true;
    },
    get unlocked() {
      return unlocked;
    },
    onChange(listener) {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
  };
}

/** Baby: microphone capture with a gate in front of the outgoing track. */
export interface MicCapture {
  /** The outgoing stream (its track is `sendonly` in the offer). */
  readonly stream: MediaStream;
  readonly track: MediaStreamTrack;
  /** Gate the outgoing audio; closed until the core opens it for noise or listen. */
  setEnabled(enabled: boolean): void;
  /**
   * Add a sine to the outgoing audio only, behind the analyser: the level the core's noise gate
   * sees stays the real microphone's. `rms` is the level of the sine (amplitude `rms * sqrt(2)`).
   */
  startTone(hz: number, ms: number, rms: number): void;
  /** RMS of the real microphone since the last call; null when none. */
  drainRms(): number | null;
  release(): void;
}

export interface MicDeps {
  getUserMedia(constraints: MediaStreamConstraints): Promise<MediaStream>;
  gate: SoundGate;
  timers: Timers;
}

/**
 * Opens the microphone. Rejects when the permission is refused or no input exists; the caller
 * shows that as a failure that needs the user. Echo cancellation, noise suppression and auto gain
 * are off: they would change the level the core's noise gate looks at.
 */
export async function openMicCapture(deps: MicDeps): Promise<MicCapture> {
  const mic = await deps.getUserMedia({
    audio: {
      echoCancellation: false,
      noiseSuppression: false,
      autoGainControl: false,
      channelCount: 1,
    },
    video: false,
  });
  const ctx = deps.gate.context();
  const source = ctx.createMediaStreamSource(mic);
  const analyser = ctx.createAnalyser();
  const meter = new RmsMeter(analyser, deps.timers);
  const gate = ctx.createGain();
  gate.gain.value = 0;
  const destination = ctx.createMediaStreamDestination();
  source.connect(analyser);
  source.connect(gate);
  gate.connect(destination);
  const [track] = destination.stream.getAudioTracks();
  if (!track) throw new Error("no outgoing audio track");

  return {
    stream: destination.stream,
    track,
    setEnabled(enabled) {
      gate.gain.value = enabled ? 1 : 0;
      // The track too: with the sender detached nothing is sent, and a disabled track cannot leak
      // audio if the browser ignores the detach.
      track.enabled = enabled;
    },
    startTone(hz, ms, rms) {
      const osc = ctx.createOscillator();
      const level = ctx.createGain();
      osc.frequency.value = hz;
      level.gain.value = Math.min(1, rms * Math.SQRT2);
      osc.connect(level);
      // Into the gate, so a closed microphone stays silent; the core opens it for the tone.
      level.connect(gate);
      osc.start();
      osc.stop(ctx.currentTime + ms / 1000);
      osc.onended = () => {
        osc.disconnect();
        level.disconnect();
      };
    },
    drainRms: () => meter.drain(),
    release() {
      meter.stop();
      source.disconnect();
      gate.disconnect();
      for (const t of mic.getTracks()) t.stop();
    },
  };
}

/** Parent: playout of the received baby audio, with a mute ("Stop sound") and a gain. */
export interface RemotePlayback {
  /** Attach the received stream (once per attempt; a new attempt replaces the old one). */
  play(stream: MediaStream): void;
  setMuted(muted: boolean): void;
  /**
   * Half duplex: silence only the baby's audio while the talk button is held. Separate from
   * `setMuted` so the two never undo each other; the meter stays live and alerts are not affected.
   */
  setDucked(ducked: boolean): void;
  /** Gain in percent for everything this device plays (25..150). */
  setGainPct(pct: number): void;
  drainRms(): number | null;
  release(): void;
}

export interface PlaybackDeps {
  gate: SoundGate;
  timers: Timers;
  /** Chromium delivers a remote WebRTC stream to Web Audio only while a media element holds it. */
  createSink(): { srcObject: MediaProvider | null; muted: boolean; play(): Promise<void> };
}

export function createRemotePlayback(deps: PlaybackDeps): RemotePlayback {
  const ctx = deps.gate.context();
  const analyser = ctx.createAnalyser();
  const meter = new RmsMeter(analyser, deps.timers);
  const mute = ctx.createGain();
  const duck = ctx.createGain();
  // The analyser sits in front of both gains: the level meter stays live while talking.
  analyser.connect(duck);
  duck.connect(mute);
  mute.connect(deps.gate.master());
  let current: {
    source: MediaStreamAudioSourceNode;
    sink: { srcObject: MediaProvider | null };
  } | null = null;

  const detach = (): void => {
    if (!current) return;
    current.source.disconnect();
    current.sink.srcObject = null;
    current = null;
  };

  return {
    play(stream) {
      detach();
      const sink = deps.createSink();
      sink.muted = true; // the sound goes through Web Audio; the element only keeps the stream alive
      sink.srcObject = stream;
      void sink.play().catch(() => undefined);
      const source = ctx.createMediaStreamSource(stream);
      source.connect(analyser);
      current = { source, sink };
    },
    setMuted(value) {
      mute.gain.value = value ? 0 : 1;
    },
    setDucked(value) {
      duck.gain.value = value ? 0 : 1;
    },
    setGainPct(pct) {
      deps.gate.master().gain.value = Math.min(150, Math.max(25, pct)) / 100;
    },
    drainRms: () => meter.drain(),
    release() {
      detach();
      meter.stop();
      duck.disconnect();
      mute.disconnect();
    },
  };
}

interface TonePlan {
  /** A soft tone every this many ms (level 2). */
  toneEveryMs: number | null;
  /** The two-tone alarm loops (level 3). */
  continuousAlarm: boolean;
}

/**
 * What the parent device sounds for the current connection level (ADR-017 section 7). Level 1 is
 * visual only; level 2 repeats a soft tone; level 3 loops the alarm; "I'm checking" mutes both.
 * A terminal failure of a link that worked before is never silent.
 */
export function tonePlanForLink(snapshot: LinkSnapshot): TonePlan {
  const none: TonePlan = { toneEveryMs: null, continuousAlarm: false };
  const { phase, level, acknowledged } = snapshot;
  if (snapshot.toneless) return none;
  if (phase === "failed_needs_user" && snapshot.wasConnected) {
    return tonePlanForLink({ ...snapshot, phase: "reconnecting", level: 2 });
  }
  if (phase !== "connecting" && phase !== "reconnecting") return none;
  if (level <= 1 || acknowledged) return none;
  if (level === 2) return { toneEveryMs: LEVEL2_TONE_INTERVAL_MS, continuousAlarm: false };
  return { toneEveryMs: null, continuousAlarm: true };
}

/** Vibrate, pause, vibrate: short enough not to be mistaken for a call. */
const VIBRATION_PATTERN_MS = [400, 200, 400];
/** One short pulse, felt in a pocket without being mistaken for the alert. */
const PULSE_MS = [150];

export interface AlertPlayerDeps {
  gate: SoundGate;
  timers: Timers;
  /** The core's `resolve_alarm_tone`: an unknown id gives the default tone, never silence. */
  resolveTone(id: string): AlarmTone;
  /** The core's `alarm_tone_demo`: the preview or test sequence of a tone. */
  alarmToneDemo(id: string, kind: AlarmToneDemoKind): AlarmToneDemo;
  /** The core's `urgent_tone`: the fixed tone of the 5-minute prompt. */
  urgentTone(): readonly ToneSegment[];
  /** The core's `connected_chime`: the short positive tone on a connection. */
  connectedChime(): readonly ToneSegment[];
  /** `navigator.vibrate` where the browser has it; absent elsewhere (no haptics, no error). */
  vibrate?(pattern: number[]): boolean;
}

/** The oscillator and envelope of one sounding sine, kept so a preview can be cut short. */
type SineNodes = { osc: OscillatorNode; env: GainNode };

/** One sine of a tone: its pitch, its peak level, its length and the fade in and out. */
interface Sine {
  freqHz: number;
  amplitude: number;
  seconds: number;
  fadeSeconds: number;
}

const segmentsMs = (segments: readonly ToneSegment[]): number =>
  segments.reduce((sum, s) => sum + s.ms, 0);

/** The notices that get the one soft tone. */
const SOFT_NOTICES: ReadonlySet<Notice["type"]> = new Set([
  "peer_stopped",
  "places_full",
  "removed",
]);

/**
 * Parent alert tones. The baby's own audio is the noise alert (parent-alerts spec), so a noise
 * event adds no tone; tones are for the connection levels, a stopped baby device and the local
 * test. Nothing sounds before the unlock gesture; a loop that began before it starts sounding at
 * its next beat after the unlock. The recipes come from the core (`alarm_tone`); this class only
 * schedules their sine segments. A real tone always stops a preview or test first.
 */
export class AlertPlayer implements AlertSink, AlarmToneControl {
  private plan: TonePlan = { toneEveryMs: null, continuousAlarm: false };
  private toneLoop: Cancel | null = null;
  private alarmLoop: Cancel | null = null;
  private tone: AlarmTone;
  private demo: { stop: Cancel; nodes: SineNodes[] } | null = null;
  private readonly playbackStore = writable<AlarmTonePlayback>({ kind: "idle" });
  readonly playback: Readable<AlarmTonePlayback> = this.playbackStore;

  constructor(private readonly deps: AlertPlayerDeps) {
    this.tone = deps.resolveTone(DEFAULT_ALARM_TONE);
  }

  /** The stored choice changed; a running alarm switches at the start of its next cycle. */
  setAlarmTone(id: string): void {
    this.tone = this.deps.resolveTone(id);
  }

  linkState(snapshot: LinkSnapshot): void {
    const next = tonePlanForLink(snapshot);
    if (next.toneEveryMs !== this.plan.toneEveryMs) this.restartToneLoop(next.toneEveryMs);
    if (next.continuousAlarm !== this.plan.continuousAlarm) this.restartAlarm(next.continuousAlarm);
    this.plan = next;
  }

  /** The soft tone repeats every `everyMs`, or not at all for null; the first one sounds now. */
  private restartToneLoop(everyMs: number | null): void {
    this.toneLoop?.();
    this.toneLoop = null;
    if (everyMs === null) return;
    this.softTone();
    this.toneLoop = this.deps.timers.every(() => this.softTone(), everyMs);
  }

  private restartAlarm(continuous: boolean): void {
    this.alarmLoop?.();
    this.alarmLoop = null;
    if (continuous) this.alarmBeat();
  }

  linkLost(): void {}

  /**
   * The not-connected chain's tone (`connection-status`): soft on the soft output, urgent the fixed
   * core recipe whatever tone pair is chosen. One shot, never a loop; the model asks for the one
   * short vibration of the urgent tone.
   */
  chainTone(kind: ChainToneKind): void {
    this.playOnce(kind === "urgent" ? this.deps.urgentTone() : this.tone.soft);
  }

  /** The short positive tone on a connection, on the soft output and without vibration. */
  connectedChime(): void {
    this.playOnce(this.deps.connectedChime());
  }

  private playOnce(segments: readonly ToneSegment[]): void {
    if (!this.deps.gate.unlocked) return;
    this.stopDemo();
    this.schedule(segments, 1);
  }

  noiseAlert(_kind: NoiseKind, probe: boolean): void {
    // The baby's audio is the alert. A test alert without a link has no audio: play the bundled
    // test tone so the chain can still be heard on this device.
    if (probe) this.testTone();
  }

  noiseEnded(): void {}

  /** The core's vibration channel is due: one haptic pattern, nothing where the browser has none. */
  vibrate(): void {
    try {
      this.deps.vibrate?.(VIBRATION_PATTERN_MS);
    } catch {
      // A browser may refuse haptics (no user activation yet); the other channels still run.
    }
  }

  /** One short pulse where the browser has haptics; nothing, and no error, elsewhere. */
  pulseOnce(): void {
    try {
      this.deps.vibrate?.(PULSE_MS);
    } catch {
      // Refused haptics change nothing else.
    }
  }

  stopNoiseSound(): void {}

  notice(notice: Notice): void {
    // One soft tone, no loop: the baby device stopped on purpose.
    if (SOFT_NOTICES.has(notice.type)) this.softTone();
  }

  clear(): void {
    this.toneLoop?.();
    this.alarmLoop?.();
    this.toneLoop = this.alarmLoop = null;
    this.plan = { toneEveryMs: null, continuousAlarm: false };
  }

  /** The test tone of a local test alert. */
  testTone(): void {
    this.stopDemo();
    this.sine({ freqHz: PROBE_FREQ_HZ, amplitude: 0.4, seconds: 0.8, fadeSeconds: 0.05 });
  }

  /** Preview: the soft tone, then two alarm cycles, at reduced volume. Needs the sound gate. */
  preview(id: string): void {
    this.startDemo("preview", this.deps.alarmToneDemo(id, "preview"));
  }

  /** Test: the soft tone, then the alarm for about 8 seconds, at full volume. Needs the gate. */
  test(id: string): void {
    this.startDemo("test", this.deps.alarmToneDemo(id, "test"));
  }

  /** Stops a running preview or test at once. */
  stopDemo(): void {
    const demo = this.demo;
    if (!demo) return;
    this.demo = null;
    demo.stop();
    for (const { osc, env } of demo.nodes) {
      try {
        osc.stop();
      } catch {
        // Already ended.
      }
      osc.disconnect();
      env.disconnect();
    }
    this.playbackStore.set({ kind: "idle" });
  }

  private startDemo(kind: "preview" | "test", demo: AlarmToneDemo): void {
    const { id, segments, gain } = demo;
    // Silent before the unlock gesture, and never over a real alarm.
    if (!this.deps.gate.unlocked || this.alarmLoop) return;
    this.stopDemo();
    const nodes: SineNodes[] = [];
    this.schedule(segments, gain, nodes);
    const stop = this.deps.timers.after(() => {
      if (this.demo?.nodes === nodes) this.stopDemo();
    }, segmentsMs(segments));
    this.demo = { stop, nodes };
    this.playbackStore.set({ kind, id });
  }

  private softTone(): void {
    this.stopDemo();
    this.schedule(this.tone.soft, 1);
  }

  /** One alarm cycle now; the next one is planned with the then-current tone's length. */
  private alarmBeat(): void {
    this.stopDemo();
    this.schedule(this.tone.alarm, 1);
    this.alarmLoop = this.deps.timers.after(
      () => this.alarmBeat(),
      Math.max(1, segmentsMs(this.tone.alarm)),
    );
  }

  /** Schedules the segments one after another, starting now. */
  private schedule(segments: readonly ToneSegment[], gain: number, track?: SineNodes[]): void {
    let at = 0;
    for (const segment of segments) {
      const seconds = segment.ms / 1000;
      for (const partial of segment.partials) {
        const sine = {
          freqHz: partial.freq_hz,
          amplitude: partial.amplitude * gain,
          seconds,
          fadeSeconds: segment.fade_ms / 1000,
        };
        this.sine(sine, at, track);
      }
      at += seconds;
    }
  }

  private sine(tone: Sine, delay = 0, track?: SineNodes[]): void {
    const { freqHz, amplitude, seconds, fadeSeconds: fade } = tone;
    if (!this.deps.gate.unlocked) return;
    const ctx = this.deps.gate.context();
    const osc = ctx.createOscillator();
    const env = ctx.createGain();
    const t0 = ctx.currentTime + delay;
    osc.frequency.value = freqHz;
    // A short fade in and out so a tone never clicks.
    env.gain.setValueAtTime(0, t0);
    env.gain.linearRampToValueAtTime(amplitude, t0 + fade);
    env.gain.setValueAtTime(amplitude, t0 + seconds - fade);
    env.gain.linearRampToValueAtTime(0, t0 + seconds);
    osc.connect(env);
    env.connect(this.deps.gate.master());
    osc.start(t0);
    osc.stop(t0 + seconds);
    track?.push({ osc, env });
    osc.onended = () => {
      osc.disconnect();
      env.disconnect();
    };
  }
}
