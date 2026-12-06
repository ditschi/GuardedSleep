import type { LinkEvent } from "@guardedsleep/core-wasm";
import { describe, expect, it } from "vitest";
import type { ParentMonitorState } from "../contract";
import type { AlertSink, LinkSnapshot, NoiseKind, Notice } from "./alert-sink";
import { ParentModel, type ParentEffects } from "./parent-model";
import { FakeTime } from "../../test/fake-time";
import { linkStatus } from "../../test/link-status";

/*
 * The alert sequence on the web, driven only by the core's events (`rework-noise-alerting` 5.x
 * mirrored from `MuteStateTest.kt`, `MissedAlertTest.kt` and the pause tests of the Android model):
 * the model starts no channel and decides no mute by itself.
 */

class Sink implements AlertSink {
  log: string[] = [];
  notices: Notice[] = [];
  linkState(_s: LinkSnapshot): void {}
  linkLost(): void {}
  noiseAlert(_kind: NoiseKind, _probe: boolean, _snoozed: boolean): void {
    this.log.push("noiseAlert");
  }
  noiseEnded(): void {
    this.log.push("noiseEnded");
  }
  vibrate(): void {
    this.log.push("vibrate");
  }
  stopNoiseSound(): void {
    this.log.push("stopNoiseSound");
  }
  notice(n: Notice): void {
    this.notices.push(n);
  }
  clear(): void {}
}

class Effects implements ParentEffects {
  /** Every mute the engine was told, in order. */
  mutes: boolean[] = [];
  log: string[] = [];
  muteRemote(muted: boolean): void {
    this.mutes.push(muted);
  }
  listenStopped(): void {}
  testAlertArrived(): void {}
  snoozeEnded(): void {}
  alertEnded(): void {
    this.log.push("alertEnded");
  }
  pauseChanged(untilWallMs: number | null): void {
    this.log.push(`pause:${untilWallMs}`);
  }
}

function setup() {
  const time = new FakeTime();
  const sink = new Sink();
  const effects = new Effects();
  let state: ParentMonitorState | null = null;
  const model = new ParentModel({
    clock: time,
    sink,
    effects,
    threshold: () => 0.12,
    onChange: (s) => (state = s),
  });
  model.onStatus(linkStatus("connected"), time.elapsedMs());
  const event = (e: LinkEvent): void => model.onEvent(e, time.elapsedMs());
  return {
    time,
    sink,
    effects,
    model,
    event,
    get state(): ParentMonitorState {
      if (!state) throw new Error("nothing published yet");
      return state;
    },
    /** What the engine was last told: true = muted. Nothing told means the initial mute. */
    get muted(): boolean {
      return effects.mutes[effects.mutes.length - 1] ?? true;
    },
  };
}

type T = ReturnType<typeof setup>;

const started = (eventId = 1, test = false): LinkEvent => ({
  type: "noise_alert_started",
  event_id: eventId,
  soft: false,
  test,
});
const loud = (eventId = 1): LinkEvent => ({
  type: "noise_alert",
  rms: 0.5,
  probe: false,
  snoozed: false,
  event_id: eventId,
  continued: false,
});
const step = (index: number, eventId = 1): LinkEvent => ({
  type: "alert_volume_step",
  event_id: eventId,
  index,
});
const ended = (reacted: boolean, eventId = 1): LinkEvent => ({
  type: "noise_ended",
  event_id: eventId,
  last_loud_ms: 1_000,
  ended_ms: 6_000,
  reacted,
});

/** A running event whose sound channel has started (the core sent the first volume step). */
function soundRuns(t: T): void {
  t.event(started());
  t.event(loud());
  t.event(step(0));
}

describe("the alert sequence follows the core's events", () => {
  // spec: parent-alerts/vibrate-only
  it("vibrates only on the vibration channel event", () => {
    const t = setup();
    t.event(started());
    t.event(loud());
    expect(t.sink.log).not.toContain("vibrate");
    t.event({ type: "alert_channel_due", event_id: 1, channel: "sound" });
    expect(t.sink.log).not.toContain("vibrate");
    t.event({ type: "alert_channel_due", event_id: 1, channel: "vibration" });
    expect(t.sink.log.filter((l) => l === "vibrate")).toHaveLength(1);
  });

  describe("one derived mute state", () => {
    it("is muted before anything plays, also while the loud report arrives", () => {
      const t = setup();
      t.event(started());
      t.event(loud());
      expect(t.muted).toBe(true);
      expect(t.effects.mutes).not.toContain(false);
      expect(t.state.audioMuted).toBe(true);
    });

    // spec: parent-alerts/tone-then-the-nursery
    it("is audible once the sound channel of the running event has started", () => {
      const t = setup();
      soundRuns(t);
      expect(t.muted).toBe(false);
      expect(t.state.audioMuted).toBe(false);
    });

    it("mutes again when the event ends", () => {
      const t = setup();
      soundRuns(t);
      t.event(ended(false));
      expect(t.muted).toBe(true);
      expect(t.state.audioMuted).toBe(true);
    });

    it("mutes when the parent reacted", () => {
      const t = setup();
      soundRuns(t);
      t.event(ended(true));
      expect(t.muted).toBe(true);
    });

    // spec: parent-alerts/listening-while-paused
    it("mutes when a pause starts and a loud report does not unmute it", () => {
      const t = setup();
      soundRuns(t);
      t.event({ type: "pause_started", until_ms: 900_000, undo_until_ms: null });
      expect(t.muted).toBe(true);
      expect(t.effects.log).toContain("alertEnded");
      t.model.onRemoteLevel(0.9, t.time.elapsedMs());
      t.event(loud());
      expect(t.muted).toBe(true);
    });

    // spec: parent-alerts/listen-before-the-delayed-sound
    it("stays audible while Listen is on and returns to muted when it is off", () => {
      const t = setup();
      t.model.setListen("on", t.time.elapsedMs());
      expect(t.muted).toBe(false);
      soundRuns(t);
      t.event(ended(false));
      expect(t.muted).toBe(false);
      t.model.setListen("off", t.time.elapsedMs());
      expect(t.muted).toBe(true);
    });

    it("does not tell the engine the same mute twice", () => {
      const t = setup();
      soundRuns(t);
      expect(t.muted).toBe(false);
      t.event(step(1));
      t.event(step(2));
      expect(t.effects.mutes.filter((m) => !m)).toHaveLength(1);
    });
  });

  describe("the pause is rendered from the core's events", () => {
    // spec: parent-alerts/monitor-view-during-a-pause
    it("shows the end and the undo window on the wall clock", () => {
      const t = setup();
      t.time.advance(2_000);
      const now = t.time.elapsedMs();
      t.event({ type: "pause_started", until_ms: now + 900_000, undo_until_ms: now + 10_000 });
      expect(t.state.pause).toEqual({
        untilWallMs: t.time.wallMs() + 900_000,
        quietMs: 120_000,
        undoUntilWallMs: t.time.wallMs() + 10_000,
        noiseSeen: false,
      });
      expect(t.effects.log).toContain(`pause:${t.time.wallMs() + 900_000}`);
    });

    // spec: parent-alerts/banner-sentence-names-the-time
    it("moves the end when the core changes it and clears at its end", () => {
      const t = setup();
      const now = t.time.elapsedMs();
      t.event({ type: "pause_started", until_ms: now + 900_000, undo_until_ms: null });
      t.event({ type: "pause_changed", until_ms: now + 1_800_000 });
      expect(t.state.pause?.untilWallMs).toBe(t.time.wallMs() + 1_800_000);
      t.event({ type: "pause_ended", reason: "manual" });
      expect(t.state.pause).toBeNull();
      expect(t.effects.log).toContain("pause:null");
    });

    it("marks loud sound heard during the pause, for display only", () => {
      const t = setup();
      const now = t.time.elapsedMs();
      t.event({ type: "pause_started", until_ms: now + 900_000, undo_until_ms: null });
      t.model.onRemoteLevel(0.9, t.time.elapsedMs());
      expect(t.state.pause?.noiseSeen).toBe(true);
    });

    // spec: parent-alerts/pause-from-a-running-alert
    it("offers no undo for a pause the core started from an alert", () => {
      const t = setup();
      soundRuns(t);
      const now = t.time.elapsedMs();
      t.event({ type: "pause_started", until_ms: now + 900_000, undo_until_ms: null });
      expect(t.state.pause?.undoUntilWallMs).toBeNull();
    });
  });

  describe("the missed alert", () => {
    // spec: parent-alerts/unreacted-event-leaves-a-notification
    it("is posted when an alert ran and nobody reacted", () => {
      const t = setup();
      t.time.advance(1_000);
      t.event(started());
      t.event(loud());
      t.event(ended(false));
      expect(t.sink.notices).toContainEqual({
        type: "missed_alert",
        startedWallMs: expect.any(Number) as number,
      });
    });

    // spec: parent-alerts/reacted-event-leaves-none
    it("is not posted after a reaction", () => {
      const t = setup();
      t.event(started());
      t.event(loud());
      t.event(ended(true));
      expect(t.sink.notices.map((n) => n.type)).not.toContain("missed_alert");
    });
  });

  describe("the test alert", () => {
    // spec: parent-alerts/test-before-going-to-bed
    it("is no noise event and posts no missed alert", () => {
      const t = setup();
      t.event(started(7, true));
      expect(t.state.noiseAlertActive).toBe(false);
      expect(t.state.noiseIsTest).toBe(true);
      t.event(step(0, 7));
      t.event(ended(false, 7));
      expect(t.sink.notices.map((n) => n.type)).not.toContain("missed_alert");
      expect(t.state.noiseIsTest).toBe(false);
      expect(t.state.lastSound).toBeNull();
      expect(t.muted).toBe(true);
    });
  });
});
