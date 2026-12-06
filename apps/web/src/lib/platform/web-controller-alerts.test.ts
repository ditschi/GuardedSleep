import type { LinkInput } from "@guardedsleep/core-wasm";
import { get } from "svelte/store";
import { beforeEach, describe, expect, it } from "vitest";
import type { AlertSettingUi } from "../contract";
import {
  emit,
  everythingVisible,
  flush,
  pairedParent,
  restartMonitoring,
  setup,
} from "../../test/controller-fixtures";

/*
 * The alert setting and the pause through the web controller (`rework-noise-alerting` 4.x and 5.x
 * mirrored from `AlertSettingJourneyTest.kt`): the core decides presets, delays, risks and the
 * pause; the controller hands them over and keeps the default on this device, never a secret.
 */

type AlertInput = Extract<LinkInput, { type: "set_alert_setting" }>;

const alertInputs = (inputs: LinkInput[]): AlertInput[] =>
  inputs.filter((i): i is AlertInput => i.type === "set_alert_setting");

const VIBRATE_ONLY: AlertSettingUi = {
  vibration: { on: true, delayMs: 0 },
  sound: { on: false, delayMs: 0 },
};

beforeEach(() => window.localStorage.clear());

describe("the presets come from the core", () => {
  // spec: parent-alerts/vibrate-first-sound-after-1-minute
  it("names five presets with the core's delays", () => {
    const { controller } = setup();
    expect(controller.alertPreset("sound_and_vibration")).toEqual({
      vibration: { on: true, delayMs: 0 },
      sound: { on: true, delayMs: 0 },
    });
    expect(controller.alertPreset("vibrate_first")).toEqual({
      vibration: { on: true, delayMs: 0 },
      sound: { on: true, delayMs: 60_000 },
    });
    expect(controller.alertPreset("vibrate_only").sound.on).toBe(false);
    expect(controller.alertPreset("screen_only")).toEqual({
      vibration: { on: false, delayMs: 0 },
      sound: { on: false, delayMs: 0 },
    });
  });

  // spec: parent-alerts/no-delay-beyond-1-minute
  it("offers delays from Now to one minute and no more", () => {
    const delays = setup().controller.alertDelaysMs();
    expect(delays[0]).toBe(0);
    expect(Math.max(...delays)).toBe(60_000);
  });

  // spec: parent-alerts/both-delayed-is-refused-failure
  it("refuses a Custom setting with no channel at Now", () => {
    const { controller } = setup();
    expect(
      controller.customAlertSetting({ on: true, delayMs: 30_000 }, { on: true, delayMs: 60_000 }),
    ).toBeNull();
    expect(
      controller.customAlertSetting({ on: true, delayMs: 0 }, { on: true, delayMs: 30_000 }),
    ).toEqual({ vibration: { on: true, delayMs: 0 }, sound: { on: true, delayMs: 30_000 } });
  });

  // spec: parent-alerts/vibrate-only-warns
  it("counts a setting without sound as risky and the others as not", () => {
    const { controller } = setup();
    expect(controller.alertSettingRisky(controller.alertPreset("vibrate_only"))).toBe(true);
    expect(controller.alertSettingRisky(controller.alertPreset("screen_only"))).toBe(true);
    expect(controller.alertSettingRisky(controller.alertPreset("sound_and_vibration"))).toBe(false);
  });
});

describe("the setting of a monitoring run", () => {
  // spec: parent-alerts/default-chosen-in-settings
  it("starts with the default and hands it to the core", async () => {
    const t = setup();
    await pairedParent(t);
    expect(alertInputs(t.core.inputs)[0]).toEqual({
      type: "set_alert_setting",
      vibration: { on: true, delay_ms: 0 },
      sound: { on: true, delay_ms: 0 },
    });
    expect(get(t.controller.parent).alertSetting).toEqual(
      get(t.controller.settings).defaultAlertSetting,
    );
  });

  // spec: parent-alerts/default-chosen-in-settings
  it("uses a changed default at the next start and keeps it on this device", async () => {
    const t = setup();
    await pairedParent(t);
    const first = t.controller.alertPreset("vibrate_first");
    t.controller.updateSettings((s) => ({ ...s, defaultAlertSetting: first }));
    await restartMonitoring(t);
    expect(alertInputs(t.core.inputs).at(-1)).toEqual({
      type: "set_alert_setting",
      vibration: { on: true, delay_ms: 0 },
      sound: { on: true, delay_ms: 60_000 },
    });
    // A new page load reads the default back from this device's storage.
    expect(get(setup().controller.settings).defaultAlertSetting).toEqual(first);
  });

  it("keeps the default free of pairing material", async () => {
    const t = setup();
    await pairedParent(t);
    t.controller.updateSettings((s) => ({
      ...s,
      defaultAlertSetting: t.controller.alertPreset("vibrate_first"),
    }));
    const psk = t.core.configs[0]?.psk_b64url ?? "";
    expect(psk).not.toBe("");
    const stored = Object.entries(window.localStorage).filter(([k]) => /alert|risky/i.test(k));
    expect(stored.length).toBeGreaterThan(0);
    for (const [, value] of stored) expect(value).not.toContain(psk);
    for (const seen of everythingVisible(t)) expect(seen).not.toContain(psk);
  });

  // spec: parent-alerts/switch-lasts-for-the-session-failure
  it("switches the running session without changing the default", async () => {
    const t = setup();
    await pairedParent(t);
    t.controller.switchSessionAlertSetting(VIBRATE_ONLY);
    expect(alertInputs(t.core.inputs).at(-1)).toEqual({
      type: "set_alert_setting",
      vibration: { on: true, delay_ms: 0 },
      sound: { on: false, delay_ms: 0 },
    });
    expect(get(t.controller.parent).alertSetting).toEqual(VIBRATE_ONLY);
    expect(get(t.controller.settings).defaultAlertSetting.sound.on).toBe(true);
    await restartMonitoring(t);
    expect(get(t.controller.parent).alertSetting?.sound.on).toBe(true);
  });

  // spec: parent-alerts/test-before-going-to-bed
  it("tests with the active setting: the setting reaches the core before the probe", async () => {
    const t = setup();
    await pairedParent(t);
    t.controller.switchSessionAlertSetting(VIBRATE_ONLY);
    t.controller.requestTestAlert();
    const types = t.core.types().filter((x) => x !== "tick");
    expect(types.lastIndexOf("set_alert_setting")).toBeLessThan(types.lastIndexOf("request_probe"));
  });

  it("no longer has the old alert style or the discreet escalation", () => {
    const settings = get(setup().controller.settings) as unknown as Record<string, unknown>;
    expect(settings).not.toHaveProperty("alertStyle");
    expect(settings).not.toHaveProperty("discreetEscalation");
  });
});

describe("pause, undo and the banner", () => {
  // spec: parent-alerts/one-tap-pauses-for-10-minutes
  it("sends the core a pause with the length and the undo mode", async () => {
    const t = setup();
    await pairedParent(t);
    t.controller.startPause(10, false);
    t.controller.startPause(10, true);
    t.controller.changePause(30);
    t.controller.undoPause();
    t.controller.endPause();
    const sent = t.core.inputs.filter((i) => /pause/.test(i.type));
    expect(sent).toEqual([
      { type: "start_pause", duration_ms: 600_000, undo_extended: false },
      { type: "start_pause", duration_ms: 600_000, undo_extended: true },
      { type: "change_pause", duration_ms: 1_800_000 },
      { type: "undo_pause" },
      { type: "end_pause" },
    ]);
  });

  // spec: parent-alerts/monitor-view-during-a-pause
  it("shows the pause only once the core confirms it, and not after it ends", async () => {
    const t = setup();
    await pairedParent(t);
    t.controller.startPause(10, false);
    expect(get(t.controller.parent).pause).toBeNull();
    const now = t.time.elapsedMs();
    t.core.script = () => [
      emit({ type: "pause_started", until_ms: now + 600_000, undo_until_ms: now + 10_000 }),
    ];
    t.time.advance(250);
    await flush();
    expect(get(t.controller.parent).pause?.undoUntilWallMs).not.toBeNull();
    t.core.script = () => [emit({ type: "pause_ended", reason: "manual" })];
    t.time.advance(250);
    await flush();
    expect(get(t.controller.parent).pause).toBeNull();
  });

  it("keeps no pause of the old snooze kind", () => {
    const parent = get(setup().controller.parent) as unknown as Record<string, unknown>;
    expect(parent).not.toHaveProperty("snoozedUntilWallMs");
  });
});

describe("the soft alert setting", () => {
  type SoftInput = Extract<LinkInput, { type: "set_soft_alert" }>;
  const softInputs = (inputs: LinkInput[]): SoftInput[] =>
    inputs.filter((i): i is SoftInput => i.type === "set_soft_alert");

  it("is on with ten minutes and reaches the core at the link start", async () => {
    const t = setup();
    await pairedParent(t);
    expect(softInputs(t.core.inputs)[0]).toEqual({
      type: "set_soft_alert",
      enabled: true,
      window_ms: 600_000,
    });
  });

  it("reaches the running core at once when it changes", async () => {
    const t = setup();
    await pairedParent(t);
    t.controller.updateSettings((s) => ({ ...s, softAlertEnabled: false, softAlertWindowMin: 20 }));
    expect(softInputs(t.core.inputs).at(-1)).toEqual({
      type: "set_soft_alert",
      enabled: false,
      window_ms: 1_200_000,
    });
  });

  it("uses the changed setting at the next start", async () => {
    const t = setup();
    await pairedParent(t);
    t.controller.updateSettings((s) => ({ ...s, softAlertWindowMin: 30 }));
    await restartMonitoring(t);
    expect(softInputs(t.core.inputs).at(-1)?.window_ms).toBe(1_800_000);
  });
});

describe("the risky chip dismiss (`risky-chip-warn-dismiss`)", () => {
  // spec: parent-alerts/dismiss-hides-the-chip-for-the-session
  it("hides the chip for the run and keeps the setting", async () => {
    const t = setup();
    await pairedParent(t);
    t.controller.switchSessionAlertSetting(VIBRATE_ONLY);
    expect(get(t.controller.parent).riskyChipDismissed).toBe(false);
    t.controller.dismissRiskyChip();
    expect(get(t.controller.parent).riskyChipDismissed).toBe(true);
    expect(get(t.controller.parent).alertSetting).toEqual(VIBRATE_ONLY);
  });

  // spec: parent-alerts/chip-returns-at-the-next-start
  it("shows the chip again after stop and start", async () => {
    const t = setup();
    await pairedParent(t);
    t.controller.switchSessionAlertSetting(VIBRATE_ONLY);
    t.controller.dismissRiskyChip();
    expect(get(t.controller.parent).riskyChipDismissed).toBe(true);
    await restartMonitoring(t);
    expect(get(t.controller.parent).riskyChipDismissed).toBe(false);
  });

  // spec: parent-alerts/chip-returns-after-a-switch-back-to-a-risky-setting
  it("shows the chip again after a switch away and back to a risky setting", async () => {
    const t = setup();
    await pairedParent(t);
    t.controller.switchSessionAlertSetting(VIBRATE_ONLY);
    t.controller.dismissRiskyChip();
    expect(get(t.controller.parent).riskyChipDismissed).toBe(true);
    t.controller.switchSessionAlertSetting(t.controller.alertPreset("sound_and_vibration"));
    t.controller.switchSessionAlertSetting(VIBRATE_ONLY);
    expect(get(t.controller.parent).riskyChipDismissed).toBe(false);
  });

  // spec: parent-alerts/dismiss-is-never-stored-failure
  it("never stores the dismiss", async () => {
    const t = setup();
    await pairedParent(t);
    const before = JSON.stringify(Object.entries(window.localStorage));
    t.controller.dismissRiskyChip();
    expect(get(t.controller.parent).riskyChipDismissed).toBe(true);
    expect(JSON.stringify(Object.entries(window.localStorage))).toBe(before);
  });
});
