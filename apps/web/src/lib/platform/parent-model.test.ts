import type {
  DeviceStatus,
  LinkEvent,
  LinkQuality,
  LinkState,
  LinkStatus,
  QualityCause,
} from "@guardedsleep/core-wasm";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { ParentMonitorState } from "../contract";
import { preemptingAlerts } from "./talk-model";
import { Effects, Sink, parentModelHarness } from "../../test/parent-model-harness";
import { elapsedAt } from "../time";
import { linkStatus } from "../../test/link-status";

const status = linkStatus;

/** A `noise_alert` as the core sends it; `continued` is the core's verdict, never the model's. */
function noiseAlert(o: { probe?: boolean; continued?: boolean; eventId?: number } = {}): LinkEvent {
  return {
    type: "noise_alert",
    rms: 0.5,
    probe: o.probe ?? false,
    event_id: o.eventId ?? 1,
    continued: o.continued ?? false,
  };
}

/** A `noise_ended`: the core's event ended `endedMs` after it began, last loud at `lastLoudMs`. */
function noiseEnded(lastLoudMs: number, endedMs: number, eventId = 1): LinkEvent {
  return {
    type: "noise_ended",
    event_id: eventId,
    last_loud_ms: lastLoudMs,
    ended_ms: endedMs,
    reacted: false,
  };
}

/** A real report opens its event with a start unless it continues one that was already announced. */
function needsStart(
  e: { probe: boolean; continued: boolean; event_id: number },
  seen: Set<number>,
) {
  if (e.probe) return false;
  return !e.continued || !seen.has(e.event_id);
}

function setup(threshold = 0.12) {
  const sink = new Sink();
  const effects = new Effects();
  const h = parentModelHarness(sink, effects, threshold);
  const { time, model } = h;
  /** Moves the clock and delivers the elapsed ticks the controller would deliver. */
  const advance = (ms: number): void => {
    for (let left = ms; left > 0; left -= 250) {
      time.advance(Math.min(250, left));
      model.onTick(time.elapsedMs());
    }
  };
  const connect = (): void => model.onStatus(status("connected"), time.elapsedMs());
  const startedIds = new Set<number>();
  const event = (e: LinkEvent): void => {
    // The core announces every alert event with a start before its first report.
    if (e.type === "noise_alert" && needsStart(e, startedIds)) {
      startedIds.add(e.event_id);
      model.onEvent(
        { type: "noise_alert_started", event_id: e.event_id, soft: false, test: false },
        time.elapsedMs(),
      );
    }
    model.onEvent(e, time.elapsedMs());
  };
  return {
    time,
    sink,
    effects,
    model,
    advance,
    connect,
    event,
    get state(): ParentMonitorState {
      return h.state;
    },
  };
}

describe("status mapping onto the link ui", () => {
  const cases: Array<[string, LinkStatus, Record<string, unknown>]> = [
    ["connecting escalates", status("connecting", { level: 1 }), { phase: "connecting", level: 1 }],
    [
      "reconnecting keeps its level and cause",
      status("reconnecting", { level: 2, cause: "server_unreachable", last_alive_ms: 1500 }),
      {
        phase: "reconnecting",
        level: 2,
        causeHint: "server_unreachable",
        lastAliveElapsedMs: elapsedAt(1500),
      },
    ],
    [
      "peer_absent cause",
      status("connecting", { level: 2, cause: "peer_absent" }),
      { causeHint: "peer_absent" },
    ],
    [
      "lan_unreachable cause",
      status("connecting", { level: 2, cause: "lan_unreachable" }),
      { causeHint: "lan_unreachable" },
    ],
    [
      "media_blocked cause",
      status("reconnecting", { level: 2, cause: "media_blocked" }),
      { causeHint: "media_blocked" },
    ],
    ["connected has level 0", status("connected", { level: 3 }), { phase: "connected", level: 0 }],
    [
      "peer_stopped",
      status("peer_stopped", { last_alive_ms: 9 }),
      { phase: "peer_stopped", level: 0, lastAliveElapsedMs: elapsedAt(9) },
    ],
    ["stopped", status("stopped"), { phase: "stopped" }],
    [
      "failed carries its message key",
      status("failed_needs_user", { key: "pairing_key_mismatch" }),
      { phase: "failed_needs_user", failureKey: "pairing_key_mismatch" },
    ],
    [
      "update_required as a sticky cause is a failure key while reconnecting",
      status("reconnecting", { level: 1, cause: "update_required" }),
      { failureKey: "update_required", causeHint: null },
    ],
    [
      "acknowledged until",
      status("reconnecting", { level: 2, acknowledged_until: 5_000 }),
      { acknowledgedUntilElapsedMs: elapsedAt(5_000) },
    ],
  ];
  it.each(cases)("%s", (_name, input, expected) => {
    const t = setup();
    t.model.onStatus(input, elapsedAt(0));
    expect(t.state.link).toMatchObject(expected);
  });

  it("tells the alert sink the snapshot only when it changed", () => {
    const t = setup();
    t.model.onStatus(status("reconnecting", { level: 2 }), elapsedAt(0));
    t.model.onStatus(status("reconnecting", { level: 2 }), elapsedAt(100));
    t.model.onStatus(status("reconnecting", { level: 3 }), elapsedAt(200));
    expect(t.sink.snapshots.map((s) => s.level)).toEqual([2, 3]);
    expect(t.sink.snapshots[0]).toMatchObject({ phase: "reconnecting", wasConnected: false });
  });

  it("remembers that the link worked once", () => {
    const t = setup();
    t.connect();
    t.model.onStatus(status("failed_needs_user", { key: "pairing_key_mismatch" }), elapsedAt(10));
    expect(t.sink.snapshots.at(-1)).toMatchObject({
      phase: "failed_needs_user",
      wasConnected: true,
    });
  });

  it("the sink sees a running acknowledgement as acknowledged", () => {
    const t = setup();
    t.model.onStatus(
      status("reconnecting", { level: 2, acknowledged_until: 5_000 }),
      elapsedAt(1_000),
    );
    expect(t.sink.snapshots.at(-1)?.acknowledged).toBe(true);
    t.model.onStatus(
      status("reconnecting", { level: 2, acknowledged_until: 5_000 }),
      elapsedAt(6_000),
    );
    expect(t.sink.snapshots.at(-1)?.acknowledged).toBe(false);
  });

  it("stale pairing hint after 10 minutes of an absent peer", () => {
    const t = setup();
    t.model.onStatus(status("connecting", { level: 2, cause: "peer_absent" }), elapsedAt(0));
    t.advance(9 * 60_000);
    expect(t.state.link.stalePairingHint).toBe(false);
    t.advance(61_000);
    expect(t.state.link.stalePairingHint).toBe(true);
    t.model.onStatus(
      status("connecting", { level: 2, cause: "server_unreachable" }),
      elapsedAt(t.time.now),
    );
    expect(t.state.link.stalePairingHint).toBe(false);
  });
});

describe("events", () => {
  let t: ReturnType<typeof setup>;
  beforeEach(() => {
    t = setup();
    t.connect();
  });

  it("link_lost goes to the sink", () => {
    t.event({ type: "link_lost", down_ms: 61_000 });
    expect(t.sink.log).toContain("linkLost:61000");
  });

  it("link_restored keeps the restored card until OK, with a sound result", () => {
    t.event({ type: "link_restored", down_ms: 75_000 });
    expect(t.state.restoredAfterMs).toBe(75_000);
    expect(t.sink.notices.at(-1)).toEqual({ type: "link_restored", downMs: 75_000 });
    // The card never dismisses itself.
    t.advance(60_000);
    expect(t.state.restoredAfterMs).toBe(75_000);
    t.model.dismissRestored();
    expect(t.state.restoredAfterMs).toBeNull();
  });

  it("a new outage replaces the restored card", () => {
    t.model.onStatus(status("connected"), elapsedAt(0));
    t.event({ type: "link_restored", down_ms: 75_000 });
    t.model.onStatus(status("reconnecting", { level: 0 }), elapsedAt(10_000));
    expect(t.state.restoredAfterMs).toBeNull();
    expect(t.state.missed).toBeNull();
  });

  it("security_warning sets the flag and notifies", () => {
    t.event({ type: "security_warning", key: "wrong_key_attempt" });
    expect(t.state.securityWarning).toBe(true);
    expect(t.sink.notices.at(-1)).toEqual({ type: "security_warning" });
  });

  it("peer_stopped notifies once", () => {
    t.event({ type: "peer_stopped" });
    expect(t.sink.notices).toEqual([{ type: "peer_stopped" }]);
  });

  it("alarm_acknowledged re-publishes the link snapshot", () => {
    t.model.onStatus(
      status("reconnecting", { level: 2, acknowledged_until: 400_000 }),
      elapsedAt(0),
    );
    const before = t.sink.snapshots.length;
    t.event({ type: "alarm_acknowledged", until_ms: 400_000 });
    expect(t.sink.snapshots.length).toBe(before); // unchanged snapshot is not repeated
    expect(t.state.link.acknowledgedUntilElapsedMs).toBe(400_000);
  });

  it("low_battery and charger_unplugged notify with their data", () => {
    t.event({ type: "low_battery", pct: 15, critical: false });
    t.event({ type: "low_battery", pct: 5, critical: true });
    t.event({ type: "charger_unplugged" });
    expect(t.sink.notices).toEqual([
      { type: "low_battery", pct: 15, critical: false },
      { type: "low_battery", pct: 5, critical: true },
      { type: "charger_unplugged" },
    ]);
  });

  it("noise_gate_changed, status and failed leave the parent state alone", () => {
    const before = t.state;
    t.event({
      type: "noise_gate_changed",
      threshold: 0.3,
      hold_ms: 2000,
      window_ms: 20_000,
      source: "local",
    });
    t.event({ type: "noise_alert_sent", rms: 0.2 });
    t.event({ type: "failed", reason: "x" });
    t.event({ type: "status", status: status("connected") });
    expect(t.state).toEqual(before);
    expect(t.sink.notices).toEqual([]);
  });

  describe("noise_alert", () => {
    it("starts an event: active, since, sink gets a new full alert, the alert itself does not unmute", () => {
      t.advance(1_000);
      t.event(noiseAlert());
      expect(t.state.noiseAlertActive).toBe(true);
      expect(t.state.noiseSinceWallMs).toBe(t.time.wallMs());
      expect(t.state.quietSinceWallMs).toBeNull();
      expect(t.state.noiseIsTest).toBe(false);
      expect(t.sink.noise).toEqual([["new", false]]);
      // The audio plays only from the sound channel of the core, not from the loud report.
      expect(t.effects.log.at(-1)).toBe("mute:true");
    });

    it("a probe is a test alert: it records the test time, not a sound event", () => {
      t.event(noiseAlert({ probe: true }));
      expect(t.state.noiseIsTest).toBe(true);
      expect(t.effects.log).toContain(`test:${t.time.wallMs()}`);
      // Not a detected sound: no event, no last sound, no event start time.
      expect(t.state.noiseAlertActive).toBe(false);
      expect(t.state.lastSound).toBeNull();
      expect(t.state.noiseSinceWallMs).toBeNull();
      // The same sink call as a real alert, flagged as a test.
      expect(t.sink.noise).toEqual([["new", true]]);
      t.advance(31_000);
      t.model.onTick(elapsedAt(t.time.now));
      expect(t.state.noiseIsTest).toBe(false);
      expect(t.state.lastSound).toBeNull();
    });

    it("a real alert during a test still raises as usual", () => {
      t.event(noiseAlert({ probe: true }));
      t.event(noiseAlert());
      expect(t.state.noiseAlertActive).toBe(true);
      expect(t.state.noiseIsTest).toBe(false);
      expect(t.state.lastSound).not.toBeNull();
      expect(t.sink.noise.at(-1)).toEqual(["new", false]);
    });

    it("the core's continued flag picks the alert kind", () => {
      t.event(noiseAlert());
      t.advance(30_000);
      t.event(noiseAlert({ continued: true }));
      expect(t.sink.noise.map((n) => n[0])).toEqual(["new", "continue"]);
    });

    it("noise after the event ended is a new full alert", () => {
      // spec: parent-alerts/noise-after-the-event-ended-failure
      t.event(noiseAlert());
      t.advance(10_000);
      t.event(noiseEnded(0, 120_000));
      expect(t.state.noiseAlertActive).toBe(false);
      expect(t.sink.log).toContain("noiseEnded");
      t.advance(119_000);
      t.event(noiseAlert({ continued: false, eventId: 2 }));
      expect(t.sink.noise.at(-1)).toEqual(["new", false]);
      expect(t.state.noiseAlertActive).toBe(true);
    });

    it("noise just before the event ends continues it", () => {
      // spec: parent-alerts/noise-just-before-the-event-ends
      t.event(noiseAlert());
      t.advance(119_999);
      t.event(noiseAlert({ continued: true }));
      expect(t.sink.noise.at(-1)?.[0]).toBe("continue");
    });

    it("a restarted model shows the core's running event but raises nothing without a start", () => {
      const fresh = setup();
      fresh.connect();
      fresh.model.onEvent(noiseAlert({ continued: true, eventId: 7 }), fresh.time.elapsedMs());
      expect(fresh.sink.noise).toEqual([]);
      expect(fresh.state.noiseAlertActive).toBe(true);
    });

    it("the model has no end-of-event timer of its own", () => {
      t.event(noiseAlert());
      t.advance(10 * 60_000);
      expect(t.state.noiseAlertActive).toBe(true);
      expect(t.sink.log).not.toContain("noiseEnded");
      t.event(noiseAlert({ continued: true }));
      expect(t.sink.noise.map((n) => n[0])).toEqual(["new", "continue"]);
    });

    it("loud received audio extends the event's duration", () => {
      t.event(noiseAlert());
      t.advance(60_000);
      t.model.onRemoteLevel(0.5, elapsedAt(t.time.now));
      expect(t.state.lastSound?.durationMs).toBe(60_000);
    });

    it("quiet since restarts at the core's last loud moment when the event ends", () => {
      t.event(noiseAlert());
      t.advance(125_000);
      t.event(noiseEnded(5_000, 125_000));
      expect(t.state.quietSinceWallMs).toBe(t.time.wallMs() - 120_000);
    });

    it("an ended event while not connected leaves no quiet since", () => {
      const off = setup();
      off.event(noiseAlert());
      off.event(noiseEnded(0, 120_000));
      expect(off.state.quietSinceWallMs).toBeNull();
    });
  });

  describe("an unknown level", () => {
    const beat = (rms: number | null) =>
      t.event({ type: "peer_heartbeat", seq: 1, rms, active: false });

    // spec: audio-monitoring/web-shows-an-unknown-level
    it("is unknown after a heartbeat without a level, not zero", () => {
      t.connect();
      beat(0.0312);
      expect(t.state.levelKnown).toBe(true);
      t.advance(10_000);
      beat(null);
      expect(t.state.levelKnown).toBe(false);
    });

    // spec: audio-monitoring/before-the-first-heartbeat
    it("is unknown before the first heartbeat", () => {
      t.connect();
      expect(t.state.levelKnown).toBe(false);
    });

    // spec: audio-monitoring/web-shows-an-unknown-level
    it("is known again from the next heartbeat with a level", () => {
      t.connect();
      beat(null);
      expect(t.state.levelKnown).toBe(false);
      t.advance(10_000);
      beat(0.02);
      expect(t.state.levelKnown).toBe(true);
      expect(t.state.level).toBeCloseTo(0.02);
    });

    // spec: audio-monitoring/web-shows-an-unknown-level
    it("holds until 12 s without a heartbeat, then is unknown", () => {
      t.connect();
      beat(0.4);
      t.advance(11_750);
      expect(t.state.levelKnown).toBe(true);
      t.advance(250);
      expect(t.state.levelKnown).toBe(false);
    });

    // spec: audio-monitoring/web-shows-an-unknown-level
    it("stays known for 400 ms of streaming audio without a heartbeat, then is unknown", () => {
      t.connect();
      t.model.onRemoteLevel(0.3, elapsedAt(t.time.now));
      t.advance(400);
      expect(t.state.levelKnown).toBe(true);
      t.advance(1);
      expect(t.state.levelKnown).toBe(false);
    });

    // spec: audio-monitoring/web-shows-an-unknown-level
    it("stays known while the parent talks, whatever the heartbeats carry", () => {
      t.connect();
      beat(0.1);
      t.event({
        type: "talk_changed",
        state: { state: "talking", until_ms: t.time.now + 30_000 },
      });
      t.advance(10_000);
      beat(null);
      expect(t.state.levelKnown).toBe(true);
    });
  });

  describe("peer_heartbeat and the meter", () => {
    it("shows the heartbeat level for 12 s and the remote level with a decay", () => {
      t.event({ type: "peer_heartbeat", seq: 1, rms: 0.3, active: false });
      expect(t.state.level).toBeCloseTo(0.3);
      t.advance(12_500);
      expect(t.state.level).toBeLessThan(0.01);
      t.model.onRemoteLevel(0.6, elapsedAt(t.time.now));
      expect(t.state.level).toBeCloseTo(0.6);
      t.advance(1_000);
      expect(t.state.level).toBeLessThan(0.5);
      t.advance(10_000);
      expect(t.state.level).toBeLessThan(0.01);
    });

    it("is zero while not connected", () => {
      t.model.onRemoteLevel(0.6, elapsedAt(t.time.now));
      t.model.onStatus(status("reconnecting", { level: 1 }), elapsedAt(t.time.now));
      expect(t.state.level).toBe(0);
    });
  });

  describe("peer_status", () => {
    const base: DeviceStatus = {
      battery_pct: 80,
      charging: true,
      ringer: "normal",
      dnd: "off",
      dnd_access: true,
      alarms_allowed: true,
      next_alarm_min: 45,
      noise_threshold: 0.2,
      unit_warnings: ["page_hidden"],
    };
    const cases: Array<[string, DeviceStatus, Record<string, unknown>]> = [
      ["normal ringer may ring", base, { silence: "may_ring", isWebClient: false }],
      ["vibrate may buzz", { ...base, ringer: "vibrate" }, { silence: "may_buzz" }],
      [
        "ringer silent: screen may light",
        { ...base, ringer: "silent" },
        { silence: "screen_may_light" },
      ],
      [
        "dnd alarms only: screen may light",
        { ...base, dnd: "alarms_only" },
        { silence: "screen_may_light" },
      ],
      ["dnd total: screen may light", { ...base, dnd: "total" }, { silence: "screen_may_light" }],
      ["can make noise without access", { ...base, dnd_access: false }, { silence: "no_access" }],
      ["our own rule is silent", { ...base, quiet_active: true }, { silence: "silent" }],
      ["unknown ringer is unknown", { ...base, ringer: "unknown" }, { silence: "unknown" }],
      [
        "a browser baby reports no ringer, dnd or access: unknown and flagged",
        { battery_pct: 60, unit_warnings: ["wake_lock_off"] },
        { silence: "unknown", isWebClient: true, unitWarnings: ["wake_lock_off"], batteryPct: 60 },
      ],
    ];
    it.each(cases)("%s", (_name, input, expected) => {
      t.event({ type: "peer_status", status: input });
      expect(t.state.peer).toMatchObject(expected);
    });

    // spec: audio-monitoring/audio-does-not-resume
    it("maps the core's no_sound flag, and keeps it apart from the silent microphone", () => {
      t.event({ type: "peer_status", status: { ...base, no_sound: true } });
      expect(t.state.peer).toMatchObject({ noSound: true, micSilent: null });
      t.event({ type: "peer_status", status: { ...base, mic_silent: true } });
      expect(t.state.peer).toMatchObject({ noSound: false, micSilent: true });
    });

    it("carries the battery, charging, alarm and microphone fields and the baby's threshold", () => {
      t.event({ type: "peer_status", status: { ...base, mic_silent: true } });
      expect(t.state.peer).toMatchObject({
        batteryPct: 80,
        charging: true,
        alarmsAllowed: true,
        nextAlarmMinutes: 45,
        micSilent: true,
        unitWarnings: ["page_hidden"],
      });
      expect(t.state.babyThreshold).toBe(0.2);
    });

    it("applies a pending silence request when the baby reports the rule", () => {
      t.model.requestSilence(elapsedAt(t.time.now));
      expect(t.state.silenceRequest).toBe("pending");
      t.event({ type: "peer_status", status: { ...base, quiet_active: true } });
      expect(t.state.silenceRequest).toBe("applied");
      t.advance(6_500);
      expect(t.state.silenceRequest).toBe("idle");
    });

    // spec: audio-monitoring/no-do-not-disturb-access-on-the-baby
    it("fails a silence request at the core's window and not a millisecond before", () => {
      t.model.requestSilence(elapsedAt(t.time.now));
      t.advance(10_750);
      expect(t.state.silenceRequest).toBe("pending");
      t.advance(250);
      expect(t.state.silenceRequest).toBe("failed");
    });

    // spec: audio-monitoring/failed-request-answer-and-a-wait-for-the-window
    it("leaves a pending request pending when the answer says quiet mode is off", () => {
      t.model.requestSilence(elapsedAt(t.time.now));
      t.event({ type: "peer_status", status: { ...base, quiet_active: false } });
      const seen = new Set<string>();
      for (let ms = 0; ms < 10_500; ms += 250) {
        t.advance(250);
        seen.add(t.state.silenceRequest);
      }
      expect(t.state.silenceRequest).toBe("pending");
      t.advance(500);
      seen.add(t.state.silenceRequest);
      expect(t.state.silenceRequest).toBe("failed");
      expect(seen.has("applied")).toBe(false);
    });
  });

  describe("room activity", () => {
    const heartbeat = (active: boolean): void =>
      t.event({ type: "peer_heartbeat", seq: 1, rms: 0.01, active });

    // spec: audio-monitoring/parent-sees-room-activity
    it("starts with the heartbeat flag, is kept while it stays true and ends with false", () => {
      expect(t.state.roomActiveSinceWallMs).toBeNull();
      heartbeat(true);
      const since = t.time.wallMs();
      expect(t.state.roomActiveSinceWallMs).toBe(since);
      t.advance(10_000);
      heartbeat(true);
      expect(t.state.roomActiveSinceWallMs).toBe(since);
      heartbeat(false);
      expect(t.state.roomActiveSinceWallMs).toBeNull();
    });

    // spec: audio-monitoring/activity-ends-with-the-link
    it("ends with the link and the first heartbeat after recovery decides again", () => {
      heartbeat(true);
      t.model.onStatus(status("reconnecting", { level: 1 }), elapsedAt(t.time.now));
      expect(t.state.roomActiveSinceWallMs).toBeNull();
      t.model.onStatus(status("connected"), elapsedAt(t.time.now));
      expect(t.state.roomActiveSinceWallMs).toBeNull();
      heartbeat(true);
      expect(t.state.roomActiveSinceWallMs).not.toBeNull();
    });

    // spec: audio-monitoring/activity-ends-with-the-link
    it("is cleared by any non-connected state, a stop included", () => {
      heartbeat(true);
      t.model.onStatus(status("stopped"), elapsedAt(t.time.now));
      expect(t.state.roomActiveSinceWallMs).toBeNull();
    });

    // spec: audio-monitoring/activity-is-no-alarm
    it("ten minutes of activity raise no alert, sound or notice", () => {
      for (let i = 0; i < 60; i++) {
        heartbeat(true);
        t.advance(10_000);
      }
      expect(t.state.roomActiveSinceWallMs).not.toBeNull();
      expect(t.state.noiseAlertActive).toBe(false);
      expect(t.sink.noise).toEqual([]);
      expect(t.sink.notices).toEqual([]);
      expect(t.sink.log).not.toContain("noiseAlert");
      expect(t.sink.log).not.toContain("stopNoiseSound");
    });
  });

  describe("missed_events and quiet since", () => {
    function outage(): void {
      t.advance(5_000);
      t.model.onStatus(status("reconnecting", { level: 1 }), elapsedAt(t.time.now));
      t.advance(20_000);
      t.model.onStatus(status("connected"), elapsedAt(t.time.now));
    }

    it("a complete empty summary restores the quiet time from before the outage", () => {
      const quietBefore = t.state.quietSinceWallMs;
      outage();
      expect(t.state.quietSinceWallMs).toBeNull(); // earned, not assumed
      t.event({ type: "missed_events", count: 0, max_rms: 0, complete: true, down_ms: 20_000 });
      expect(t.state.quietSinceWallMs).toBe(quietBefore);
      expect(t.state.missed).toEqual({
        downMs: 20_000,
        count: 0,
        complete: true,
        endWallMs: null,
        loudest: 0,
      });
      expect(t.sink.notices.at(-1)).toEqual({ type: "missed_events", count: 0, downMs: 20_000 });
    });

    it("a summary with events restarts quiet at the reconnect", () => {
      outage();
      const reconnectWall = t.time.wallMs();
      t.event({ type: "missed_events", count: 3, max_rms: 0.7, complete: true, down_ms: 20_000 });
      expect(t.state.quietSinceWallMs).toBe(reconnectWall);
      expect(t.state.missed).toMatchObject({ count: 3, loudest: 0.7 });
    });

    it("an incomplete summary hides the count and the loudest level", () => {
      outage();
      t.event({ type: "missed_events", count: 2, max_rms: 0.7, complete: false, down_ms: 20_000 });
      expect(t.state.missed).toMatchObject({ count: null, complete: false, loudest: null });
      expect(t.sink.notices.at(-1)).toEqual({ type: "missed_events", count: null, downMs: 20_000 });
    });

    it("no summary within 5 s falls back to the reconnect time", () => {
      outage();
      const reconnectWall = t.time.wallMs();
      expect(t.state.quietSinceWallMs).toBeNull();
      t.advance(5_500);
      expect(t.state.quietSinceWallMs).toBe(reconnectWall);
    });

    it("dismiss clears the summary", () => {
      t.event({ type: "missed_events", count: 1, max_rms: 0.3, complete: true, down_ms: 1 });
      t.model.dismissMissed();
      expect(t.state.missed).toBeNull();
    });

    it("a first connection is quiet from the start", () => {
      const fresh = setup();
      fresh.connect();
      expect(fresh.state.quietSinceWallMs).toBe(fresh.time.wallMs());
    });
  });

  describe("listen", () => {
    it("is refused while not connected", () => {
      const off = setup();
      off.model.onStatus(status("reconnecting", { level: 1 }), elapsedAt(0));
      expect(off.model.setListen("on", elapsedAt(0))).toBe(false);
      expect(off.state.listen).toBe("off");
    });

    it("unmutes the playout and follows the mode", () => {
      expect(t.model.setListen("on", elapsedAt(t.time.now))).toBe(true);
      expect(t.state.listen).toBe("on");
      expect(t.effects.log).toContain("mute:false");
    });

    it("the baby ending listen resets the mode", () => {
      t.model.setListen("on", elapsedAt(t.time.now));
      t.event({ type: "listen_changed", enabled: false });
      expect(t.state.listen).toBe("off");
      expect(t.effects.log).toContain("listenStopped");
    });

    // spec: audio-monitoring/forgotten-open-microphone
    it("keeps the end of the core's Listen and counts no time of its own", () => {
      t.model.setListen("on", elapsedAt(t.time.now));
      t.event({ type: "listen_until", until_ms: t.time.now + 60_000 });
      expect(t.state.listenUntilElapsedMs).toBe(elapsedAt(t.time.now + 60_000));
      t.advance(2 * 60 * 60_000);
      expect(t.state.listen).toBe("on");
    });

    // spec: audio-monitoring/extending-listen
    it("follows a later end after +1 min", () => {
      t.model.setListen("on", elapsedAt(t.time.now));
      t.event({ type: "listen_until", until_ms: t.time.now + 60_000 });
      t.event({ type: "listen_until", until_ms: t.time.now + 120_000 });
      expect(t.state.listenUntilElapsedMs).toBe(elapsedAt(t.time.now + 120_000));
    });

    // spec: talk-back/parent-was-listening
    it("a Listen the core started after a talk release turns the mode on and unmutes", () => {
      t.event({ type: "listen_changed", enabled: true });
      t.event({ type: "listen_until", until_ms: t.time.now + 60_000 });
      expect(t.state.listen).toBe("on");
      expect(t.effects.log).toContain("mute:false");
    });

    // spec: audio-monitoring/forgotten-open-microphone
    it("the end of the Listen clears the end time", () => {
      t.model.setListen("on", elapsedAt(t.time.now));
      t.event({ type: "listen_until", until_ms: t.time.now + 60_000 });
      t.event({ type: "listen_changed", enabled: false });
      expect(t.state.listen).toBe("off");
      expect(t.state.listenUntilElapsedMs).toBeNull();
    });
  });

  describe("link rating of the core", () => {
    const quality = (q: LinkQuality, cause: QualityCause | null = null): LinkEvent => ({
      type: "quality_changed",
      quality: q,
      cause,
    });

    // spec: connection-status/slow-link
    it("shows a slow link with its expected delay and cause", () => {
      t.connect();
      t.event(quality({ kind: "slow", expected_delay_s: 8 }, "mobile_data"));
      expect(t.state.link.quality).toBe("slow");
      expect(t.state.link.slowCause).toBe("mobile_data");
      expect(t.state.link.slowDelaySeconds).toBe(8);
    });

    it("maps good and poor from the core and keeps no loss rule of its own", () => {
      t.connect();
      t.event(quality({ kind: "poor" }));
      expect(t.state.link.quality).toBe("poor");
      t.event(quality({ kind: "good" }));
      expect(t.state.link.quality).toBe("good");
      expect(t.state.link.slowCause).toBeNull();
    });

    it("forgets the rating when the link leaves connected", () => {
      t.connect();
      t.event(quality({ kind: "poor" }));
      t.model.onStatus(status("reconnecting", { level: 1 }), elapsedAt(t.time.now));
      t.connect();
      expect(t.state.link.quality).toBe("unknown");
    });
  });

  describe("liveness", () => {
    // spec: connection-status/quiet-room
    it("counts from the last baby heartbeat while connected", () => {
      t.connect();
      t.advance(3_000);
      t.event({ type: "peer_heartbeat", seq: 1, rms: 0.01, active: true });
      expect(t.state.link.lastAliveElapsedMs).toBe(t.time.elapsedMs());
    });
  });

  describe("diagnostics", () => {
    it("takes the round-trip time from the platform's stats", () => {
      t.connect();
      t.model.onIceStats({ rttMs: 80 }, elapsedAt(t.time.now));
      expect(t.state.link.rttMs).toBe(80);
    });

    it("shows the baby's send leak from its status", () => {
      t.connect();
      t.event({ type: "peer_status", status: { battery_pct: 50, send_leak_kbps: 24 } });
      expect(t.state.peer.sendLeakKbps).toBe(24);
    });
  });

  it("monitoring since is set when the run starts and cleared at reset", () => {
    expect(t.state.monitoringSinceElapsedMs).toBeNull();
    t.time.advance(1_000);
    t.model.beginRun(t.time.elapsedMs());
    expect(t.state.monitoringSinceElapsedMs).toBe(1_000);
    t.model.reset();
    expect(t.state.monitoringSinceElapsedMs).toBeNull();
  });

  describe("quiet since after a talk", () => {
    const talkEnded = (): LinkEvent => ({
      type: "talk_changed",
      state: { state: "ended", reason: "released" },
    });

    // spec: audio-monitoring/after-a-talk
    it("restarts when a talk ends while connected and quiet", () => {
      t.connect();
      t.advance(10 * 60_000);
      const before = t.state.quietSinceWallMs;
      t.event(talkEnded());
      expect(t.state.quietSinceWallMs).toBe(t.time.wallMs());
      expect(t.state.quietSinceWallMs).not.toBe(before);
    });

    it("does not touch a running noise event", () => {
      t.connect();
      t.event(noiseAlert());
      t.event(talkEnded());
      expect(t.state.quietSinceWallMs).toBeNull();
    });

    it("waits for the missed-sound report after an outage", () => {
      t.connect();
      t.model.onStatus(status("reconnecting", { level: 1 }), elapsedAt(t.time.now));
      t.connect();
      expect(t.state.quietSinceWallMs).toBeNull();
      // The report is still pending: a talk must not make the outage look quiet.
      t.event(talkEnded());
      expect(t.state.quietSinceWallMs).toBeNull();
    });

    it("does not invent quiet while not connected", () => {
      const off = setup();
      off.event(talkEnded());
      expect(off.state.quietSinceWallMs).toBeNull();
    });
  });

  it("readiness is passed through", () => {
    t.model.setReadiness(["headphones_connected"], 40);
    expect(t.state.readiness).toEqual(["headphones_connected"]);
    expect(t.state.ownBatteryPct).toBe(40);
  });

  it("reset forgets the run but keeps readiness", () => {
    t.model.setReadiness(["never_tested"]);
    t.event(noiseAlert());
    t.model.reset();
    expect(t.state.noiseAlertActive).toBe(false);
    expect(t.state.link.phase).toBe("idle");
    expect(t.state.readiness).toEqual(["never_tested"]);
  });
});

describe("the gentle-alert window", () => {
  // spec: parent-alerts/gentle-alerts-banner
  it("reaches the contract as a wall-clock end when the core opens it", () => {
    const t = setup();
    t.connect();
    expect(t.state.softWindowUntilWallMs).toBeNull();
    t.event({ type: "soft_window_opened", until_ms: t.time.elapsedMs() + 300_000 });
    expect(t.state.softWindowUntilWallMs).toBe(t.time.wallMs() + 300_000);
  });

  // spec: parent-alerts/pause-during-the-gentle-window-shows-one-banner
  it("is gone when the core closes it for a pause", () => {
    const t = setup();
    t.connect();
    t.event({ type: "soft_window_opened", until_ms: t.time.elapsedMs() + 300_000 });
    t.event({ type: "soft_window_closed" });
    expect(t.state.softWindowUntilWallMs).toBeNull();
  });
});

describe("Quiet that ends is announced", () => {
  const pauseStarted: LinkEvent = {
    type: "pause_started",
    until_ms: 600_000,
  };

  // spec: parent-alerts/quiet-ends-at-its-time-in-a-quiet-room
  it("shows the note for 10 s after the step when Quiet ran out", () => {
    const t = setup();
    t.connect();
    t.event(pauseStarted);
    t.event({ type: "pause_ended", reason: "duration" });
    expect(t.state.pauseEndedNoteUntilWallMs).toBeNull();
    t.model.onBatchEnd(t.time.elapsedMs());
    expect(t.state.pauseEndedNoteUntilWallMs).toBe(t.time.wallMs() + 10_000);
    expect(t.state.pauseEndedByTap).toBe(false);
  });

  // spec: parent-alerts/a-tap-on-the-quiet-chip-ends-quiet
  it("says so after the parent's own tap, with nothing vibrating", () => {
    const t = setup();
    t.connect();
    t.event(pauseStarted);
    t.event({ type: "pause_ended", reason: "manual" });
    t.model.onBatchEnd(t.time.elapsedMs());
    expect(t.state.pauseEndedNoteUntilWallMs).toBe(t.time.wallMs() + 10_000);
    expect(t.state.pauseEndedByTap).toBe(true);
  });

  // spec: parent-alerts/tap-starts-quiet-for-10-minutes
  it("carries only the end of Quiet", () => {
    const t = setup();
    t.connect();
    t.event(pauseStarted);
    expect(t.state.pause).toEqual({ untilWallMs: t.time.wallMs() + 600_000 });
  });
});

describe("the core decides when an alert is raised", () => {
  const pauseStarted: LinkEvent = {
    type: "pause_started",
    until_ms: 600_000,
  };

  /** Quiet ends for `reason` and its alert starts in the same core step. */
  function endAndAlert(reason: "duration" | "breakthrough") {
    const t = setup();
    t.connect();
    t.event(pauseStarted);
    t.event({ type: "pause_ended", reason });
    t.event({ type: "noise_alert_started", event_id: 2, soft: reason === "duration", test: false });
    t.model.onBatchEnd(t.time.elapsedMs());
    return t;
  }

  // spec: parent-alerts/sustained-crying-breaks-through-quiet
  it("raises the alert on a start after a breakthrough, with the breakthrough note beside it", () => {
    const t = endAndAlert("breakthrough");
    expect(t.state.pauseEndedNoteUntilWallMs).not.toBeNull();
    expect(t.state.pauseEndedByTap).toBe(false);
    expect(t.sink.log.filter((l) => l === "noiseAlert")).toHaveLength(1);
  });

  // spec: parent-alerts/quiet-ends-at-its-time-in-a-quiet-room
  it("drops the note of a time end when its alert starts in the same step", () => {
    expect(endAndAlert("duration").state.pauseEndedNoteUntilWallMs).toBeNull();
  });

  it("raises nothing for a noise report during a pause (no start)", () => {
    const t = setup();
    t.connect();
    t.event(pauseStarted);
    // Straight to the model: the core sends no start during a pause.
    t.model.onEvent(noiseAlert({ eventId: 5 }), t.time.elapsedMs());
    expect(t.sink.noise).toEqual([]);
  });

  it("does not end an active talk for a noise report during a pause", () => {
    const onSound = vi.fn();
    const sink = preemptingAlerts(new Sink(), onSound);
    const h = parentModelHarness(sink, new Effects(), 0.12);
    h.model.onStatus(status("connected"), h.time.elapsedMs());
    h.model.onEvent(pauseStarted, h.time.elapsedMs());
    h.model.onEvent(noiseAlert({ eventId: 5 }), h.time.elapsedMs());
    expect(onSound).not.toHaveBeenCalled();
  });
});

describe("the not-connected chain (quiet-until-first-connection)", () => {
  const prompt: LinkEvent = { type: "chain_prompt" };
  const tone = (kind: "soft" | "urgent"): LinkEvent => ({ type: "chain_tone", tone: kind });

  // spec: connection-status/dad-forgot-the-baby-device
  it("hands a soft chain tone to the alert layer, with no vibration and no loud alert", () => {
    const t = setup();
    t.model.onStatus(status("connecting", { level: 1, cause: "peer_absent" }), t.time.elapsedMs());
    t.event(tone("soft"));
    expect(t.sink.log).toContain("chainTone:soft");
    expect(t.sink.log).not.toContain("vibrate");
    expect(t.sink.log).not.toContain("noiseAlert");
    expect(t.sink.log).not.toContain("linkLost:0");
  });

  // spec: connection-status/vibration-with-the-urgent-tone-only
  it("vibrates once with the urgent tone, never with a soft one", () => {
    const t = setup();
    t.event(tone("soft"));
    expect(t.sink.log.filter((l) => l === "vibrate")).toHaveLength(0);
    t.event(tone("urgent"));
    expect(t.sink.log.filter((l) => l === "chainTone:urgent")).toHaveLength(1);
    expect(t.sink.log.filter((l) => l === "vibrate")).toHaveLength(1);
  });

  // spec: connection-status/urgent-tone-and-prompt-at-5-minutes
  it("shows the prompt card when the core asks the question", () => {
    const t = setup();
    t.model.onStatus(status("connecting", { level: 1, cause: "peer_absent" }), t.time.elapsedMs());
    expect(t.state.connectionPrompt).toBe(false);
    t.event(tone("urgent"));
    t.event(prompt);
    expect(t.state.connectionPrompt).toBe(true);
  });

  // spec: connection-status/keep-trying-keeps-the-orange-state
  it("closes the prompt on Keep trying and keeps the link state as it was", () => {
    const t = setup();
    t.model.onStatus(status("connecting", { level: 1, cause: "peer_absent" }), t.time.elapsedMs());
    t.event(prompt);
    expect(t.state.connectionPrompt).toBe(true);
    const before = t.state.link;
    t.model.keepTrying();
    expect(t.state.connectionPrompt).toBe(false);
    expect(t.state.link).toEqual(before);
  });

  // spec: connection-status/chain-ends-on-connect
  it("drops the prompt when the link connects", () => {
    const t = setup();
    t.model.onStatus(status("connecting", { level: 1 }), t.time.elapsedMs());
    t.event(prompt);
    expect(t.state.connectionPrompt).toBe(true);
    t.connect();
    // The core's chime follows the connected status on every parent connect; it closes the card.
    t.event({ type: "connected_chime" });
    expect(t.state.connectionPrompt).toBe(false);
  });

  // spec: connection-status/baby-device-started-later
  it("plays the chime once for the core's connected_chime", () => {
    const t = setup();
    t.model.onStatus(status("connecting", { level: 1 }), t.time.elapsedMs());
    t.event(prompt);
    t.connect();
    t.event({ type: "connected_chime" });
    expect(t.sink.log.filter((l) => l === "connectedChime")).toHaveLength(1);
    expect(t.state.connectionPrompt).toBe(false);
  });

  // spec: connection-status/chain-ends-on-stop
  it("drops the prompt and raises no further chain tone once monitoring stops", () => {
    const t = setup();
    t.model.onStatus(status("connecting", { level: 1, cause: "peer_absent" }), t.time.elapsedMs());
    t.event(tone("urgent"));
    t.event(prompt);
    t.model.reset();
    t.model.onStatus(status("stopped"), t.time.elapsedMs());
    expect(t.state.connectionPrompt).toBe(false);
    expect(t.sink.log.filter((l) => l === "chainTone:urgent")).toHaveLength(1);
  });

  // spec: connection-status/calm-start
  it("plays the chime on a connection that no warning came before", () => {
    const t = setup();
    t.model.onStatus(status("connecting", { level: 0 }), t.time.elapsedMs());
    t.connect();
    t.event({ type: "connected_chime" });
    expect(t.sink.log.filter((l) => l === "connectedChime")).toHaveLength(1);
    expect(t.sink.log.some((l) => l.startsWith("chainTone:"))).toBe(false);
  });
});
