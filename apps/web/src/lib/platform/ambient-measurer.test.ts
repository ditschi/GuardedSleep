import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { describe, expect, it } from "vitest";
import { createAmbientMeasurer } from "./ambient-measurer";
import { createSoundGate } from "./audio";
import { FakeTime } from "../../test/fake-time";
import { asContext, asStream, FakeAudioContext, FakeStream } from "./test-audio";

const flush = (): Promise<void> => new Promise((resolve) => setTimeout(resolve, 0));

function rig(over: { permission?: string; level?: number; reject?: boolean } = {}) {
  const time = new FakeTime();
  const ctx = new FakeAudioContext();
  const streams: FakeStream[] = [];
  const requests: MediaStreamConstraints[] = [];
  const measurer = createAmbientMeasurer({
    getUserMedia: (constraints) => {
      requests.push(constraints);
      if (over.reject) return Promise.reject(new DOMException("denied", "NotAllowedError"));
      const stream = new FakeStream();
      streams.push(stream);
      return Promise.resolve(asStream(stream));
    },
    gate: createSoundGate(() => asContext(ctx)),
    timers: time,
    permission: () => Promise.resolve((over.permission ?? "granted") as "granted"),
  });
  const feed = (): void => {
    for (const analyser of ctx.analysers) analyser.samples = [over.level ?? 0.08];
  };
  return { time, ctx, streams, requests, measurer, feed };
}

describe("web parent ambient measurer", () => {
  // spec: web-client/web-parent-measures
  it("returns ten values over one second and keeps nothing", async () => {
    const r = rig();
    const result = r.measurer.measure();
    await flush();
    r.feed();
    r.time.advance(1000);
    const values = await result;
    expect(values).toHaveLength(10);
    for (const v of values ?? []) expect(v).toBeCloseTo(0.08, 3);
    // spec: web-client/web-keeps-nothing
    expect(r.streams.every((s) => s.tracks.every((t) => t.stopped))).toBe(true);
    expect(r.time.pending()).toBe(0);
  });

  it("asks for raw audio, with every browser processing stage off", async () => {
    const r = rig();
    void r.measurer.measure();
    await flush();
    expect(r.requests).toHaveLength(1);
    expect(r.requests[0]?.audio).toMatchObject({
      echoCancellation: false,
      noiseSuppression: false,
      autoGainControl: false,
    });
    expect(r.requests[0]?.video).toBe(false);
  });

  // spec: web-client/permission-asked-at-the-switch
  it.each(["prompt", "denied", "unknown"])(
    "never opens the microphone when the permission is %s",
    async (permission) => {
      const r = rig({ permission });
      expect(await r.measurer.measure()).toBeNull();
      expect(r.requests).toHaveLength(0);
    },
  );

  // spec: web-client/web-permission-refused-failure
  it("answers null when the browser refuses at capture time", async () => {
    const r = rig({ reject: true });
    expect(await r.measurer.measure()).toBeNull();
  });

  it("refuses a second measurement while one runs", async () => {
    const r = rig();
    const first = r.measurer.measure();
    await flush();
    expect(await r.measurer.measure()).toBeNull();
    r.feed();
    r.time.advance(1000);
    expect(await first).toHaveLength(10);
  });

  it("stops the tracks when the window is cut short", async () => {
    const r = rig();
    const result = r.measurer.measure();
    await flush();
    r.measurer.cancel();
    expect(await result).toBeNull();
    expect(r.streams.every((s) => s.tracks.every((t) => t.stopped))).toBe(true);
    expect(r.time.pending()).toBe(0);
  });

  // spec: web-client/web-keeps-nothing
  it("has no recorder, worklet or storage in its source", () => {
    const src = readFileSync(
      resolve(process.cwd(), "src/lib/platform/ambient-measurer.ts"),
      "utf8",
    );
    for (const banned of [
      "MediaRecorder",
      "ScriptProcessor",
      "AudioWorklet",
      "localStorage",
      "sessionStorage",
      "indexedDB",
      "console.",
    ]) {
      expect(src).not.toContain(banned);
    }
  });
});
