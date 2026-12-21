import type { LinkAction, LinkEvent, LinkInput } from "@guardedsleep/core-wasm";
import { get, writable } from "svelte/store";
import { describe, expect, it } from "vitest";
import type { AlarmToneControl } from "./alert-sink";
import { idleWatch, type PageWatch } from "./page-watch";
import { WebController, type TalkMicPort } from "./web-controller";
import {
  emit,
  flush,
  pairedParent,
  setup,
  startBabyPairing,
  type Setup,
} from "../../test/controller-fixtures";
import { elapsedAt } from "../time";

describe("WebController: talk-back, parent", () => {
  const mic = (over: Partial<TalkMicPort> = {}): TalkMicPort => ({
    supported: true,
    query: () => Promise.resolve("prompt"),
    request: () => Promise.resolve("granted"),
    ...over,
  });
  const talkInputs = (t: Setup): LinkInput[] =>
    t.core.inputs.filter((i) => i.type === "set_talk" || i.type === "alert_preempts_talk");

  /** After pairing, the script answers a press as the core does: requesting, then talking. */
  async function talkReady(options: Parameters<typeof setup>[0] = {}) {
    const t = setup({ talkMic: mic(), ...options });
    await pairedParent(t);
    t.core.script = (input) => {
      if (input.type === "set_talk" && input.pressed) {
        return [{ type: "emit", event: { type: "talk_changed", state: { state: "requesting" } } }];
      }
      return [];
    };
    return t;
  }

  it("a first press opens the permission step and sends nothing", async () => {
    const t = await talkReady();
    t.controller.setTalk(true);
    expect(get(t.controller.parent).talkPermission).toBe("needed");
    expect(talkInputs(t)).toEqual([]);
    expect(t.medias[0]?.calls).not.toContain("warm");
  });

  it("the permission step grants, then a press warms the microphone and asks the core", async () => {
    const t = await talkReady();
    t.controller.setTalk(true);
    t.controller.requestTalkPermission();
    await flush();
    expect(get(t.controller.parent).talkPermission).toBe("just_granted");
    t.controller.dismissTalkPermission();
    expect(get(t.controller.parent).talkPermission).toBe("none");
    t.controller.setTalk(true);
    expect(t.medias[0]?.calls).toContain("warm");
    expect(talkInputs(t)).toEqual([{ type: "set_talk", pressed: true }]);
    expect(get(t.controller.parent).talk.kind).toBe("requesting");
  });

  it("a refused permission sends no request and says so", async () => {
    const t = await talkReady({ talkMic: mic({ request: () => Promise.resolve("refused") }) });
    t.controller.setTalk(true);
    t.controller.requestTalkPermission();
    await flush();
    expect(get(t.controller.parent).talkPermission).toBe("refused");
    expect(talkInputs(t)).toEqual([]);
  });

  it("an already granted browser permission skips the step", async () => {
    const t = await talkReady({ talkMic: mic({ query: () => Promise.resolve("granted") }) });
    await flush();
    t.controller.setTalk(true);
    expect(talkInputs(t)).toEqual([{ type: "set_talk", pressed: true }]);
  });

  it("release ends the talk and closes a microphone that was never attached", async () => {
    const t = await talkReady({ talkMic: mic({ query: () => Promise.resolve("granted") }) });
    await flush();
    t.controller.setTalk(true);
    t.controller.setTalk(false);
    expect(talkInputs(t).at(-1)).toEqual({ type: "set_talk", pressed: false });
    expect(t.medias[0]?.calls.at(-1)).toBe("discard");
  });

  it("a release without a press does nothing", async () => {
    const t = await talkReady();
    t.controller.setTalk(false);
    t.controller.interruptTalk();
    expect(talkInputs(t)).toEqual([]);
  });

  it("the page leaving the front ends the talk", async () => {
    const guard = writable({ wakeLock: "off" as const, hidden: false, away: null });
    const page: PageWatch = { ...idleWatch(), state: guard };
    const t = await talkReady({ talkMic: mic({ query: () => Promise.resolve("granted") }), page });
    await flush();
    t.controller.setTalk(true);
    guard.set({ wakeLock: "off", hidden: true, away: null });
    expect(talkInputs(t).at(-1)).toEqual({ type: "set_talk", pressed: false });
  });

  it("an alert sound ends the talk first", async () => {
    const t = await talkReady({ talkMic: mic({ query: () => Promise.resolve("granted") }) });
    await flush();
    t.controller.setTalk(true);
    t.core.script = (input) =>
      input.type === "tick"
        ? [
            // The core announces the alert before its first report.
            {
              type: "emit",
              event: { type: "noise_alert_started", event_id: 1, soft: false, test: false },
            },
            {
              type: "emit",
              event: {
                type: "noise_alert",
                rms: 0.5,
                probe: false,
                event_id: 1,
                continued: false,
              },
            },
          ]
        : [];
    t.time.advance(250);
    expect(talkInputs(t).map((i) => i.type)).toContain("alert_preempts_talk");
  });

  it("iOS-like browsers: the button is unavailable and a press does nothing", async () => {
    const t = await talkReady({ talkMic: mic({ supported: false }) });
    expect(get(t.controller.parent).talk).toMatchObject({
      kind: "unavailable",
      reason: "unsupported",
    });
    expect(get(t.controller.webTalk).micUnsupported).toBe(true);
    t.controller.setTalk(true);
    expect(talkInputs(t)).toEqual([]);
    expect(get(t.controller.parent).talkPermission).toBe("none");
  });

  it("shows the baby's reasons before the press, from its device status", async () => {
    const t = await talkReady();
    const status = (s: object): LinkAction => ({
      type: "emit",
      event: { type: "peer_status", status: s },
    });
    t.core.script = () => [status({ talk: "off" })];
    t.time.advance(250);
    expect(get(t.controller.parent).talk).toMatchObject({ kind: "unavailable", reason: "off" });
    t.core.script = () => [status({ talk: "on", talker: "other", noise_paused: true })];
    t.time.advance(250);
    expect(get(t.controller.parent)).toMatchObject({
      talk: { kind: "unavailable", reason: "other_talking" },
      noisePause: "other",
    });
    t.core.script = () => [status({ talk: "on", talk_retry_in_ms: 8_000 })];
    t.time.advance(250);
    expect(get(t.controller.parent).talk).toMatchObject({
      kind: "unavailable",
      reason: "cooldown",
    });
    t.core.script = () => [status({ talk: "on" })];
    t.time.advance(250);
    expect(get(t.controller.parent).talk.kind).toBe("idle");
  });

  it("maps the core's talk states and the playback check", async () => {
    const t = await talkReady();
    const talk = (state: object): LinkAction => ({
      type: "emit",
      event: { type: "talk_changed", state } as LinkEvent,
    });
    t.core.script = () => [talk({ state: "talking", until_ms: 40_000 })];
    t.time.advance(250);
    expect(get(t.controller.parent).talk).toEqual({
      kind: "talking",
      untilElapsedMs: elapsedAt(40_000),
    });
    t.core.script = () => [
      talk({ state: "ended", reason: "limit" }),
      { type: "emit", event: { type: "talk_playback", result: "unconfirmed" } },
    ];
    t.time.advance(250);
    expect(get(t.controller.parent)).toMatchObject({
      talk: { kind: "idle" },
      talkEnd: "limit",
      talkUnconfirmed: true,
    });
    t.core.script = () => [];
    t.time.advance(6_000);
    expect(get(t.controller.parent).talkEnd).toBe("limit");
    t.time.advance(2_500);
    expect(get(t.controller.parent).talkEnd).toBeNull();
    // The "may not be audible" line stays until the next press, as on Android.
    t.time.advance(16_000);
    expect(get(t.controller.parent).talkUnconfirmed).toBe(true);
  });

  // spec: audio-monitoring/forgotten-open-microphone
  it("follows the core's one Listen: end time, no pulse at the end, none on Stop", async () => {
    const t = await talkReady();
    const ev = (event: LinkEvent): LinkAction => ({ type: "emit", event });
    t.core.script = () => [ev({ type: "listen_until", until_ms: 90_000 })];
    t.time.advance(250);
    expect(get(t.controller.parent).listenUntilElapsedMs).toBe(elapsedAt(90_000));
    t.core.script = () => [ev({ type: "listen_changed", enabled: false })];
    t.time.advance(250);
    expect(get(t.controller.parent).listenUntilElapsedMs).toBeNull();
    expect(t.alerts.pulses).toBe(0);
    t.core.script = () => [ev({ type: "listen_until", until_ms: 170_000 })];
    t.time.advance(250);
    t.core.script = () => [];
    t.controller.setListen("off");
    expect(get(t.controller.parent).listenUntilElapsedMs).toBeNull();
    expect(t.alerts.pulses).toBe(0);
  });

  // spec: audio-monitoring/extending-listen
  it("+1 min sends extend_listen to the core while a Listen runs", async () => {
    const t = await talkReady();
    t.controller.setListen("on");
    t.controller.extendListen();
    expect(t.core.inputs.filter((i) => i.type === "extend_listen")).toEqual([
      { type: "extend_listen" },
    ]);
  });

  // spec: audio-monitoring/forgotten-open-microphone
  it("sends no second listen-off when the core ended the Listen itself", async () => {
    const t = await talkReady();
    t.controller.setListen("on");
    t.core.script = () => [{ type: "emit", event: { type: "listen_changed", enabled: false } }];
    t.time.advance(250);
    expect(t.core.inputs.filter((i) => i.type === "set_listen" && !i.enabled)).toEqual([]);
  });
});

describe("WebController: talk-back, baby", () => {
  async function babyRun() {
    const t = setup();
    await startBabyPairing(t);
    return t;
  }

  it("says it captures raw and reports the audio state at the start", async () => {
    const t = await babyRun();
    expect(t.core.inputs).toContainEqual({ type: "set_raw_capture", raw: true });
    // Starting pairing is the gesture that unlocks the audio context.
    expect(t.core.inputs).toContainEqual({ type: "set_talk_muted", muted: false });
    expect(get(t.controller.webTalk).soundSuspended).toBe(false);
  });

  it("a suspended audio context reports muted, a tap turns it back on", async () => {
    const t = await babyRun();
    t.ctx.setState("suspended");
    expect(t.core.inputs.at(-1)).toEqual({ type: "set_talk_muted", muted: true });
    expect(get(t.controller.webTalk).soundSuspended).toBe(true);
    t.controller.unlockSound();
    await flush();
    expect(t.core.inputs.at(-1)).toEqual({ type: "set_talk_muted", muted: false });
    expect(get(t.controller.webTalk).soundSuspended).toBe(false);
  });

  it("settings stay on this page and reach the core as set_talk_back", async () => {
    const t = await babyRun();
    t.controller.updateSettings((s) => ({ ...s, talkVolumePct: 70, talkChime: false }));
    expect(t.core.inputs.at(-1)).toEqual({
      type: "set_talk_back",
      enabled: true,
      level: 70,
      chime: false,
    });
    t.controller.updateSettings((s) => ({ ...s, talkBackEnabled: false }));
    expect(get(t.controller.settings)).toMatchObject({
      talkBackEnabled: false,
      talkVolumePct: 70,
      talkChime: false,
    });
    t.controller.talkSettingsOpened();
    expect(t.core.inputs.at(-1)).toEqual({ type: "talk_settings_opened" });
  });

  it("shows the indicator while a voice plays and the last talk afterwards", async () => {
    const t = await babyRun();
    const active = (a: boolean, d: number): LinkAction => ({
      type: "emit",
      event: { type: "talk_active", active: a, duration_ms: d },
    });
    t.core.script = () => [active(true, 0)];
    t.time.advance(250);
    expect(get(t.controller.baby).parentTalking).toBe(true);
    t.core.script = () => [active(false, 12_000)];
    t.time.advance(250);
    const ui = get(t.controller.baby);
    expect(ui.parentTalking).toBe(false);
    expect(ui.lastTalk?.durationMs).toBe(12_000);
  });

  it("plays the sample chime at the chosen level", async () => {
    const t = await babyRun();
    t.controller.updateSettings((s) => ({ ...s, talkVolumePct: 50 }));
    t.controller.playTalkChimeSample();
    expect(t.medias[0]?.calls).toContain("chime:50");
  });
});

describe("WebController: connection alarm tone", () => {
  function fakeTones() {
    const calls: string[] = [];
    const tones: AlarmToneControl = {
      setAlarmTone: (id) => calls.push(`set:${id}`),
      preview: (id) => calls.push(`preview:${id}`),
      test: (id) => calls.push(`test:${id}`),
      stopDemo: () => calls.push("stop"),
      playback: writable({ kind: "idle" as const }),
    };
    return { calls, tones };
  }

  it("starts with the classic tone and hands a choice to the player", () => {
    const { calls, tones } = fakeTones();
    const t = setup({ tones });
    expect(get(t.controller.settings).connectionAlarmTone).toBe("classic");
    t.controller.updateSettings((s) => ({ ...s, connectionAlarmTone: "beacon" }));
    expect(get(t.controller.settings).connectionAlarmTone).toBe("beacon");
    expect(calls).toEqual(["set:beacon"]);
  });

  it("resolves an unknown stored value through the core to classic", () => {
    const { calls, tones } = fakeTones();
    const t = setup({ tones });
    t.controller.updateSettings((s) => ({ ...s, connectionAlarmTone: "silent" }));
    expect(get(t.controller.settings).connectionAlarmTone).toBe("classic");
    expect(calls).toEqual([]);
    t.controller.updateSettings((s) => ({ ...s, connectionAlarmTone: "chime" }));
    t.controller.updateSettings((s) => ({ ...s, connectionAlarmTone: "x".repeat(1024) }));
    expect(get(t.controller.settings).connectionAlarmTone).toBe("classic");
    expect(calls).toEqual(["set:chime", "set:classic"]);
  });

  it("a preview or test unlocks the sound first, then plays; stop ends it", async () => {
    const { calls, tones } = fakeTones();
    const t = setup({ tones });
    t.controller.previewAlarmTone("low");
    expect(calls).toEqual([]);
    await flush();
    expect(t.gate.unlocked).toBe(true);
    t.controller.testAlarmTone("low");
    await flush();
    t.controller.stopAlarmTone();
    expect(calls).toEqual(["preview:low", "test:low", "stop"]);
  });
});
