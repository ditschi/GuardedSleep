import type { LinkInput } from "@guardedsleep/core-wasm";
import { describe, expect, it } from "vitest";
import { QUIET_SEND_CHECK_MS, RESUME_CHECK_MS } from "./policy";
import { SendGate } from "./send-gate";
import { FakeTime } from "../../test/fake-time";

// Tasks 3.1 of `quiet-link-no-rtp`: mute detaches the track from the sender and keeps it
// disabled, through one serialised queue; the self-checks read the sender's own counters.

const flush = async (): Promise<void> => {
  for (let i = 0; i < 20; i++) await Promise.resolve();
};

class FakePort {
  readonly attached: boolean[] = [];
  inFlight = 0;
  maxInFlight = 0;
  /** While set, `setSendAttached` waits for it (a slow `replaceTrack`). */
  hold: Promise<void> | null = null;
  stats = { packetsSent: 0, bytesSent: 0 };
  setSendAttached(attached: boolean): Promise<boolean> {
    this.attached.push(attached);
    this.inFlight++;
    this.maxInFlight = Math.max(this.maxInFlight, this.inFlight);
    return (this.hold ?? Promise.resolve()).then(() => {
      this.inFlight--;
      return true;
    });
  }
  outboundAudioStats(): Promise<{ packetsSent: number; bytesSent: number }> {
    return Promise.resolve({ ...this.stats });
  }
}

function setup(port: FakePort | null = new FakePort()) {
  const time = new FakeTime();
  const inputs: LinkInput[] = [];
  const mic: boolean[] = [];
  const gate = new SendGate({
    setMicEnabled: (enabled) => mic.push(enabled),
    livePort: () => port,
    timers: time,
    dispatch: (input) => inputs.push(input),
  });
  return { time, inputs, mic, gate, port };
}

describe("SendGate", () => {
  // spec: audio-monitoring/quiet-night
  it("mutes by disabling the track at once and detaching it from the sender", async () => {
    const t = setup();
    t.gate.set(false);
    expect(t.mic).toEqual([false]);
    await flush();
    expect(t.port?.attached).toEqual([false]);
  });

  it("resumes by attaching the track again", async () => {
    const t = setup();
    t.gate.set(false);
    t.gate.set(true);
    await flush();
    expect(t.mic).toEqual([false, true]);
    expect(t.port?.attached).toEqual([false, true]);
  });

  it("runs quick toggles one after the other, in order, never two at once", async () => {
    const port = new FakePort();
    let release: () => void = () => undefined;
    port.hold = new Promise((resolve) => (release = resolve));
    const t = setup(port);
    t.gate.set(false);
    t.gate.set(true);
    t.gate.set(false);
    await flush();
    // The first call is still waiting: the others have not started.
    expect(port.attached).toEqual([false]);
    port.hold = null;
    release();
    await flush();
    expect(port.attached).toEqual([false, true, false]);
    expect(port.maxInFlight).toBe(1);
  });

  it("detaches a new live attempt that appears while muted", async () => {
    const t = setup();
    t.gate.set(false);
    await flush();
    t.gate.reapply();
    await flush();
    expect(t.port?.attached).toEqual([false, false]);
  });

  describe("quiet-send self-check", () => {
    // spec: audio-monitoring/browser-that-keeps-sending
    // 30 000 bytes in 10 s are 24 kbit/s; a few bytes still report 1, like Android.
    it.each([
      { bytesSent: 30_000, kbps: 24 },
      { bytesSent: 40, kbps: 1 },
    ])(
      "reports $kbps kbit/s when the packet count still grows 10 s after muting",
      async ({ bytesSent, kbps }) => {
        const t = setup();
        t.gate.set(false);
        await flush();
        if (t.port) t.port.stats = { packetsSent: 170, bytesSent };
        t.time.advance(QUIET_SEND_CHECK_MS);
        await flush();
        expect(t.inputs).toEqual([{ type: "quiet_send_leak", kbps }]);
      },
    );

    it("says nothing when the sender stays silent", async () => {
      const t = setup();
      t.gate.set(false);
      await flush();
      t.time.advance(QUIET_SEND_CHECK_MS);
      await flush();
      expect(t.inputs).toEqual([]);
    });

    it("drops the check when the microphone opens before the 10 s are over", async () => {
      const t = setup();
      t.gate.set(false);
      await flush();
      t.time.advance(4_000);
      t.gate.set(true);
      await flush();
      if (t.port) t.port.stats = { packetsSent: 500, bytesSent: 90_000 };
      t.time.advance(QUIET_SEND_CHECK_MS);
      await flush();
      expect(t.inputs.filter((i) => i.type === "quiet_send_leak")).toEqual([]);
    });
  });

  describe("resume check", () => {
    // spec: audio-monitoring/audio-does-not-resume
    it("reports a failed resume when no packet leaves within the window", async () => {
      const t = setup();
      t.gate.set(false);
      await flush();
      t.gate.set(true);
      await flush();
      t.time.advance(RESUME_CHECK_MS);
      await flush();
      expect(t.inputs).toEqual([{ type: "audio_resume_failed" }]);
    });

    it("is quiet when packets flow after the attach", async () => {
      const t = setup();
      t.gate.set(false);
      await flush();
      t.gate.set(true);
      await flush();
      if (t.port) t.port.stats = { packetsSent: 17, bytesSent: 2_000 };
      t.time.advance(RESUME_CHECK_MS);
      await flush();
      expect(t.inputs).toEqual([]);
    });

    it("drops the check when the microphone closes again within the window", async () => {
      const t = setup();
      t.gate.set(true);
      await flush();
      t.time.advance(RESUME_CHECK_MS / 2);
      t.gate.set(false);
      await flush();
      t.time.advance(RESUME_CHECK_MS);
      await flush();
      expect(t.inputs.filter((i) => i.type === "audio_resume_failed")).toEqual([]);
    });
  });
});
