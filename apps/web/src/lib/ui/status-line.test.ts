import { describe, expect, it } from "vitest";
import {
  SOUND_AND_VIBRATION,
  defaultLinkUi,
  defaultParentMonitor,
  type AlertSettingUi,
  type ParentMonitorState,
} from "../contract";
import { statusLineOf } from "./status-line";

// The cases mirror `StatusLineTest.kt` (the Android table).
const NOW = 10_000_000;
const state = (over: Partial<ParentMonitorState> = {}): ParentMonitorState => ({
  ...defaultParentMonitor(),
  ...over,
});
const up = (over: Partial<ParentMonitorState> = {}) =>
  state({ link: { ...defaultLinkUi(), phase: "connected" }, ...over });
const pause = (untilWallMs: number) => ({ untilWallMs });

describe("statusLineOf", () => {
  it("watching with the default setting alerts at once", () => {
    expect(statusLineOf(up(), SOUND_AND_VIBRATION, NOW)).toEqual({ kind: "at_once" });
  });

  it("the session setting wins over the stored default", () => {
    const screenOnly: AlertSettingUi = {
      vibration: { on: false, delayMs: 0 },
      sound: { on: false, delayMs: 0 },
    };
    expect(statusLineOf(up({ alertSetting: screenOnly }), SOUND_AND_VIBRATION, NOW)).toEqual({
      kind: "screen_only",
    });
  });

  it("a delayed channel names the setting", () => {
    const vibrateFirst: AlertSettingUi = {
      vibration: { on: true, delayMs: 0 },
      sound: { on: true, delayMs: 60_000 },
    };
    expect(statusLineOf(up(), vibrateFirst, NOW)).toEqual({
      kind: "custom",
      setting: vibrateFirst,
    });
  });

  // spec: parent-alerts/quiet-with-no-alert-running
  it("Quiet names its end time and nothing else", () => {
    expect(statusLineOf(up({ pause: pause(NOW + 600_000) }), SOUND_AND_VIBRATION, NOW)).toEqual({
      kind: "paused",
      untilWallMs: NOW + 600_000,
    });
  });

  it("an ended pause is watching again", () => {
    expect(statusLineOf(up({ pause: pause(NOW - 1) }), SOUND_AND_VIBRATION, NOW)).toEqual({
      kind: "at_once",
    });
  });

  it("listen says what the room sound does", () => {
    expect(statusLineOf(up({ listen: "on" }), SOUND_AND_VIBRATION, NOW)).toEqual({
      kind: "listening",
    });
  });

  // spec: parent-alerts/quiet-ends-at-its-time-in-a-quiet-room
  it("the gentle start names its end", () => {
    expect(
      statusLineOf(up({ softWindowUntilWallMs: NOW + 300_000 }), SOUND_AND_VIBRATION, NOW),
    ).toEqual({ kind: "gentle", untilWallMs: NOW + 300_000 });
  });

  it("a running noise alert outranks the gentle start", () => {
    expect(
      statusLineOf(
        up({ softWindowUntilWallMs: NOW + 300_000, noiseAlertActive: true }),
        SOUND_AND_VIBRATION,
        NOW,
      ),
    ).toEqual({ kind: "noise_now" });
  });

  it("a running noise alert says so", () => {
    expect(statusLineOf(up({ noiseAlertActive: true }), SOUND_AND_VIBRATION, NOW)).toEqual({
      kind: "noise_now",
    });
  });

  it("without a link there is nothing to promise", () => {
    expect(statusLineOf(state(), SOUND_AND_VIBRATION, NOW)).toBeNull();
  });

  it("a pause still shows while the link is down", () => {
    expect(statusLineOf(state({ pause: pause(NOW + 60_000) }), SOUND_AND_VIBRATION, NOW)).toEqual({
      kind: "paused",
      untilWallMs: NOW + 60_000,
    });
  });

  // spec: parent-alerts/a-web-parent-follows-the-state
  it("the other parent's state outranks Quiet and Listen but not an alert", () => {
    const other = { mode: "visit", name: "Anna", untilWallMs: NOW + 300_000 } as const;
    const line = (over: Partial<ParentMonitorState>) =>
      statusLineOf(up({ otherChildState: other, ...over }), SOUND_AND_VIBRATION, NOW);
    const otherLine = { kind: "other_child", ...other };
    expect(line({})).toEqual(otherLine);
    expect(line({ listen: "on" })).toEqual(otherLine);
    expect(line({ pause: pause(NOW + 600_000) })).toEqual({
      kind: "other_child",
      mode: "visit",
      name: "Anna",
      untilWallMs: NOW + 300_000,
    });
    expect(line({ noiseAlertActive: true })).toEqual({ kind: "noise_now" });
  });

  // spec: parent-alerts/a-web-parent-follows-the-state
  it("an end line stands in for the line until it goes", () => {
    expect(
      statusLineOf(up({ otherChildEnd: { kind: "lost", name: null } }), SOUND_AND_VIBRATION, NOW),
    ).toEqual({ kind: "child_end", end: "lost", name: null });
  });
});
