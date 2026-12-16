import type { LinkEvent } from "@guardedsleep/core-wasm";
import { describe, expect, it } from "vitest";
import { linkStatus } from "../../test/link-status";
import { RecordingSink } from "../../test/controller-fixtures";
import { Effects, parentModelHarness } from "../../test/parent-model-harness";

/**
 * A re-report of a running noise event (`alarm-on-intermittent-crying`, `parent-alerts` "Web
 * parent sees a cue"): the core emits `short_vibration`; the web parent shows a short cue and asks
 * the sink for one pulse (`AlertPlayer.pulseOnce` is a no-op without the Vibration API, tested in
 * `audio.test.ts`). Nothing else changes: no sound, no new alert, no step. When it is calm is the
 * core's decision.
 */

/** Long enough to be seen in a glance at the phone, short enough that it is not a second alarm. */
const CUE_MS = 6_000;

const shortVibration: LinkEvent = { type: "short_vibration", event_id: 1 };

function setup() {
  const sink = new RecordingSink();
  const effects = new Effects();
  const h = parentModelHarness(sink, effects, 0.12);
  /** Moves the clock and delivers the ticks the controller would deliver. */
  const advance = (ms: number): void => {
    for (let left = ms; left > 0; left -= 250) {
      h.time.advance(Math.min(250, left));
      h.model.onTick(h.time.elapsedMs());
    }
  };
  h.model.onStatus(linkStatus("connected"), h.time.elapsedMs());
  h.model.onEvent(
    { type: "noise_alert_started", event_id: 1, soft: false, test: false },
    h.time.elapsedMs(),
  );
  h.model.onEvent(
    { type: "noise_alert", rms: 0.5, probe: false, event_id: 1, continued: false },
    h.time.elapsedMs(),
  );
  return {
    time: h.time,
    model: h.model,
    sink,
    effects,
    advance,
    // A getter: a spread would freeze the state read at setup.
    get state() {
      return h.state;
    },
  };
}

describe("re-report cue", () => {
  // spec: parent-alerts/web-parent-sees-a-cue
  it("shows the cue and asks for one pulse, with nothing else changed", () => {
    const t = setup();
    const activeBefore = t.state.noiseAlertActive;
    const noiseCalls = t.sink.noise.length;
    t.advance(30_000);

    t.model.onEvent(shortVibration, t.time.elapsedMs());

    expect(t.state.reReportCue).toBe(true);
    expect(t.sink.pulses).toBe(1);
    expect(t.sink.vibrations).toBe(0);
    expect(t.sink.noise.length).toBe(noiseCalls);
    expect(t.state.noiseAlertActive).toBe(activeBefore);
    expect(t.state.audioMuted).toBe(true);
    expect(t.effects.mutes.every((m) => m)).toBe(true);
  });

  // spec: parent-alerts/web-parent-sees-a-cue
  it("clears the cue by itself after a few seconds", () => {
    const t = setup();
    t.model.onEvent(shortVibration, t.time.elapsedMs());
    t.advance(CUE_MS - 1_000);
    expect(t.state.reReportCue).toBe(true);
    t.advance(1_500);
    expect(t.state.reReportCue).toBe(false);
  });

  // spec: parent-alerts/web-parent-sees-a-cue
  it("shows only the cue and no pulse when vibration is off in the alert setting", () => {
    const t = setup();
    t.model.setAlertSetting({
      vibration: { on: false, delayMs: 0 },
      sound: { on: true, delayMs: 0 },
    });

    t.model.onEvent(shortVibration, t.time.elapsedMs());

    expect(t.sink.pulses).toBe(0);
    expect(t.sink.vibrations).toBe(0);
    expect(t.state.reReportCue).toBe(true);
  });

  it("has no cue before any re-report", () => {
    expect(setup().state.reReportCue).toBe(false);
  });

  it("ignores an event type it has no handler for instead of throwing", () => {
    const t = setup();
    const unknown = { type: "from_a_newer_core" } as unknown as LinkEvent;
    expect(() => t.model.onEvent(unknown, t.time.elapsedMs())).not.toThrow();
    expect(t.state.reReportCue).toBe(false);
  });
});
