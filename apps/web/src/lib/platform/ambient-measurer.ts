/*
 * The web parent's room measurement (`web-client` "Web parent measures the surroundings briefly").
 * One microphone stream is opened only for the ten 100 ms frames the core asked for, then every
 * track is stopped. The levels are numbers in memory that go straight to the core: no recorder, no
 * worklet, no retained buffer, no storage and no log. The permission is never asked here: it is
 * asked once at the setting's switch, and without a grant this answers null at once, so an alert
 * never causes a browser prompt.
 */
import type { SoundGate } from "./audio";
import type { Cancel, Timers } from "./clock";
import type { MicrophonePermission } from "./talk-audio";

/** Fixed by the core's `start_step`: ten frames of 100 ms. */
const FRAME_MS = 100;
const FRAMES = 10;
const FFT_SIZE = 2048;

export interface AmbientMeasurer {
  /** Ten RMS values (0..1), or null when no usable measurement could be made. */
  measure(): Promise<number[] | null>;
  /** Cuts a running measurement short (the run ended); its answer is null. */
  cancel(): void;
}

export interface AmbientMeasurerDeps {
  getUserMedia(constraints: MediaStreamConstraints): Promise<MediaStream>;
  gate: SoundGate;
  timers: Timers;
  permission(): Promise<MicrophonePermission>;
}

export function createAmbientMeasurer(deps: AmbientMeasurerDeps): AmbientMeasurer {
  let busy = false;
  let abort: (() => void) | null = null;

  async function open(): Promise<MediaStream | null> {
    if ((await deps.permission()) !== "granted") return null;
    try {
      return await deps.getUserMedia({
        audio: {
          echoCancellation: false,
          noiseSuppression: false,
          autoGainControl: false,
          channelCount: 1,
        },
        video: false,
      });
    } catch {
      return null;
    }
  }

  function readFrames(stream: MediaStream): Promise<number[] | null> {
    const ctx = deps.gate.context();
    const source = ctx.createMediaStreamSource(stream);
    const analyser = ctx.createAnalyser();
    analyser.fftSize = FFT_SIZE;
    source.connect(analyser);
    const buffer = new Float32Array(analyser.fftSize);
    const values: number[] = [];
    return new Promise((resolve) => {
      let stop: Cancel = () => undefined;
      const finish = (result: number[] | null): void => {
        stop();
        source.disconnect();
        resolve(result);
      };
      abort = () => finish(null);
      stop = deps.timers.every(() => {
        analyser.getFloatTimeDomainData(buffer);
        let sum = 0;
        for (const x of buffer) sum += x * x;
        values.push(Math.min(1, Math.sqrt(sum / buffer.length)));
        if (values.length === FRAMES) finish(values);
      }, FRAME_MS);
    });
  }

  return {
    async measure() {
      if (busy) return null;
      busy = true;
      let stream: MediaStream | null = null;
      try {
        stream = await open();
        return stream ? await readFrames(stream) : null;
      } finally {
        abort = null;
        for (const track of stream?.getTracks() ?? []) track.stop();
        busy = false;
      }
    },
    cancel() {
      abort?.();
    },
  };
}
