import type { LinkEvent } from "@guardedsleep/core-wasm";
import { describe, expect, it, vi } from "vitest";
import type { AlertSink } from "./alert-sink";
import { BabyTalkModel, ParentTalkModel, preemptingAlerts } from "./talk-model";
import { FakeTime } from "../../test/fake-time";
import { durationOf, elapsedAt } from "../time";

const sink = (): AlertSink => ({
  linkState: vi.fn(),
  linkLost: vi.fn(),
  noiseAlert: vi.fn(),
  noiseEnded: vi.fn(),
  vibrate: vi.fn(),
  stopNoiseSound: vi.fn(),
  chainTone: vi.fn(),
  connectedChime: vi.fn(),
  notice: vi.fn(),
  clear: vi.fn(),
});

describe("preemptingAlerts", () => {
  it("ends a talk before a sound alert and passes everything on", () => {
    const inner = sink();
    const onSound = vi.fn();
    const alerts = preemptingAlerts(inner, onSound);
    alerts.noiseAlert("new", false);
    expect(onSound).toHaveBeenCalledTimes(1);
    expect(inner.noiseAlert).toHaveBeenCalledWith("new", false);
    alerts.notice({ type: "peer_stopped" });
    expect(onSound).toHaveBeenCalledTimes(2);
    alerts.linkState({
      phase: "reconnecting",
      level: 3,
      acknowledged: false,
      causeHint: null,
      wasConnected: true,
    });
    expect(onSound).toHaveBeenCalledTimes(3);
  });

  it("stays quiet for events that make no sound", () => {
    const onSound = vi.fn();
    const alerts = preemptingAlerts(sink(), onSound);
    alerts.notice({ type: "low_battery", pct: 10, critical: false });
    alerts.linkState({
      phase: "connected",
      level: 0,
      acknowledged: false,
      causeHint: null,
      wasConnected: true,
    });
    alerts.linkState({
      phase: "reconnecting",
      level: 1,
      acknowledged: false,
      causeHint: null,
      wasConnected: true,
    });
    expect(onSound).not.toHaveBeenCalled();
  });
});

describe("ParentTalkModel: own microphone hint", () => {
  function talking() {
    const time = new FakeTime();
    const model = new ParentTalkModel(time, () => undefined);
    model.setConnected(true);
    model.onEvent(
      { type: "talk_changed", state: { state: "talking", until_ms: time.now + 30_000 } },
      elapsedAt(time.now),
    );
    return { time, model };
  }

  it("shows after 2 s without sound while talking, and clears with sound or the end", () => {
    const { time, model } = talking();
    model.onMicLevel(0, elapsedAt(time.now));
    time.advance(1_900);
    model.onMicLevel(0.001, elapsedAt(time.now));
    expect(model.state.talkMicSilent).toBe(false);
    time.advance(200);
    model.onMicLevel(0, elapsedAt(time.now));
    expect(model.state.talkMicSilent).toBe(true);
    model.onMicLevel(0.3, elapsedAt(time.now));
    expect(model.state.talkMicSilent).toBe(false);
    time.advance(2_000);
    model.onMicLevel(0, elapsedAt(time.now));
    time.advance(2_000);
    model.onMicLevel(0, elapsedAt(time.now));
    expect(model.state.talkMicSilent).toBe(true);
    model.onEvent(
      { type: "talk_changed", state: { state: "ended", reason: "released" } },
      elapsedAt(time.now),
    );
    expect(model.state.talkMicSilent).toBe(false);
  });

  it("ignores levels outside a talk", () => {
    const time = new FakeTime();
    const model = new ParentTalkModel(time, () => undefined);
    model.onMicLevel(0, elapsedAt(time.now));
    time.advance(5_000);
    model.onMicLevel(0, elapsedAt(time.now));
    expect(model.state.talkMicSilent).toBe(false);
  });
});

describe("ParentTalkModel: result notices", () => {
  function model() {
    const time = new FakeTime();
    const m = new ParentTalkModel(time, () => undefined);
    m.setConnected(true);
    return { time, m };
  }
  const wait = (time: FakeTime, m: ParentTalkModel, ms: number): void => {
    time.advance(ms);
    m.onTick(elapsedAt(time.now));
  };
  const ended = (m: ParentTalkModel, now: number, reason: "no_answer" | "released" | "stopped") =>
    m.onEvent({ type: "talk_changed", state: { state: "ended", reason } }, elapsedAt(now));

  it("shows an end reason for 8 s", () => {
    const { time, m } = model();
    ended(m, time.now, "no_answer");
    wait(time, m, 7_999);
    expect(m.state.talkEnd).toBe("no_answer");
    wait(time, m, 1);
    expect(m.state.talkEnd).toBeNull();
  });

  it("shows a denial for 8 s", () => {
    const { time, m } = model();
    m.onEvent(
      { type: "talk_changed", state: { state: "denied", reason: { kind: "off" } } },
      elapsedAt(time.now),
    );
    wait(time, m, 7_999);
    expect(m.state.talk.kind).toBe("denied");
    wait(time, m, 1);
    expect(m.state.talk.kind).not.toBe("denied");
  });

  // spec: talk-back/budget-used-up
  it("shows a budget denial and an old baby's cooldown denial as one wait with its retry time", () => {
    const { time, m } = model();
    const deny = (reason: object) =>
      m.onEvent(
        { type: "talk_changed", state: { state: "denied", reason } } as LinkEvent,
        elapsedAt(time.now),
      );
    deny({ kind: "budget", retry_in_ms: 30_000 });
    expect(m.state.talk).toEqual({
      kind: "denied",
      reason: "budget",
      retryAtElapsedMs: elapsedAt(time.now + 30_000),
    });
    deny({ kind: "cooldown", retry_in_ms: 12_000 });
    expect(m.state.talk).toEqual({
      kind: "denied",
      reason: "budget",
      retryAtElapsedMs: elapsedAt(time.now + 12_000),
    });
  });

  it("starts no timer for a release or a stop", () => {
    const { time, m } = model();
    ended(m, time.now, "released");
    wait(time, m, 60_000);
    // Nothing is shown for these reasons (the screen maps them to no line); the value stays.
    expect(m.state.talkEnd).toBe("released");
    ended(m, time.now, "stopped");
    wait(time, m, 60_000);
    expect(m.state.talkEnd).toBe("stopped");
  });

  it("keeps 'may not be audible' until the next press", () => {
    const { time, m } = model();
    m.onEvent({ type: "talk_playback", result: "unconfirmed" }, elapsedAt(time.now));
    ended(m, time.now, "released");
    wait(time, m, 10 * 60_000);
    expect(m.state.talkUnconfirmed).toBe(true);
    m.onEvent({ type: "talk_changed", state: { state: "requesting" } }, elapsedAt(time.now));
    expect(m.state.talkUnconfirmed).toBe(false);
  });
});

describe("BabyTalkModel", () => {
  it("keeps the last talk with the parent's name across runs", () => {
    const time = new FakeTime();
    const model = new BabyTalkModel(
      time,
      () => "Chrome on Android",
      () => undefined,
    );
    model.onEvent({ type: "talk_active", active: true, duration_ms: 0 });
    expect(model.state.parentTalking).toBe(true);
    time.advance(5_000);
    model.onEvent({ type: "talk_active", active: false, duration_ms: 5_000 });
    expect(model.state.lastTalk).toMatchObject({
      name: "Chrome on Android",
      durationMs: durationOf(5_000),
      // The time is the talk's start, not its end.
      atWallMs: time.wallMs() - 5_000,
    });
    model.reset();
    expect(model.state.parentTalking).toBe(false);
    expect(model.state.lastTalk).not.toBeNull();
  });
});

describe("ParentTalkModel: the after-talk listen (talk-then-listen D3)", () => {
  function model(onEnded: () => void = () => undefined) {
    const time = new FakeTime();
    const m = new ParentTalkModel(time, () => undefined, onEnded);
    m.setConnected(true);
    return { time, m };
  }
  const started = (m: ParentTalkModel, until: number) =>
    m.onEvent({ type: "after_talk_listen_started", until_ms: until }, elapsedAt(0));

  // spec: talk-back/web-shows-after-talk-listening
  it("takes the end of the window from the core's event and adds nothing", () => {
    const { m } = model();
    started(m, 90_000);
    expect(m.state.afterTalkListenUntilElapsedMs).toBe(elapsedAt(90_000));
  });

  // spec: talk-back/talk-again-while-listening
  it("restarts on a second started event", () => {
    const { m } = model();
    started(m, 90_000);
    started(m, 170_000);
    expect(m.state.afterTalkListenUntilElapsedMs).toBe(elapsedAt(170_000));
  });

  // spec: talk-back/end-of-the-listen-is-felt
  it("closes the window on the end event and tells the platform once", () => {
    const onEnded = vi.fn();
    const { m } = model(onEnded);
    started(m, 90_000);
    m.onEvent({ type: "after_talk_listen_ended" }, elapsedAt(90_000));
    expect(m.state.afterTalkListenUntilElapsedMs).toBeNull();
    expect(onEnded).toHaveBeenCalledOnce();
  });

  // spec: talk-back/stop-the-after-talk-listen
  it("closes the window at once on Stop, without the end signal", () => {
    const onEnded = vi.fn();
    const { m } = model(onEnded);
    started(m, 90_000);
    m.clearAfterListen();
    expect(m.state.afterTalkListenUntilElapsedMs).toBeNull();
    expect(onEnded).not.toHaveBeenCalled();
  });

  // spec: talk-back/talk-again-while-listening
  it("closes the window when a new talk starts", () => {
    const { m } = model();
    started(m, 90_000);
    m.onEvent({ type: "talk_changed", state: { state: "requesting" } }, elapsedAt(1_000));
    expect(m.state.afterTalkListenUntilElapsedMs).toBeNull();
  });
});
