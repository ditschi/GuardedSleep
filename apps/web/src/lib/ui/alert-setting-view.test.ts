import { describe, expect, it } from "vitest";
import type { AlertPresetUi, AlertSettingUi, PauseUi } from "../contract";
import { createTranslator } from "../i18n/translate";
import { alertStateLine, pauseBannerLine, presetOf, undoOffered } from "./alert-setting-view";

const t = createTranslator("en");
const PRESETS: AlertPresetUi[] = [
  "sound_and_vibration",
  "vibrate_first",
  "screen_and_sound",
  "vibrate_only",
  "screen_only",
];

const plan = (on: boolean, delayMs = 0) => ({ on, delayMs });

/** The values the core defines for the presets (`web-controller-alerts.test.ts` checks them live). */
function corePresets(): Record<AlertPresetUi, AlertSettingUi> {
  return {
    sound_and_vibration: { vibration: plan(true), sound: plan(true) },
    vibrate_first: { vibration: plan(true), sound: plan(true, 60_000) },
    screen_and_sound: { vibration: plan(false), sound: plan(true) },
    vibrate_only: { vibration: plan(true), sound: plan(false) },
    screen_only: { vibration: plan(false), sound: plan(false) },
  };
}

describe("the alert state line", () => {
  const presets = corePresets();

  // spec: parent-alerts/state-line-names-the-effect
  it.each([
    ["sound_and_vibration", "Alerts: screen, vibration, sound"],
    ["vibrate_first", "Alerts: screen, vibration, sound after 1 min"],
    ["vibrate_only", "Alerts: screen, vibration"],
    ["screen_only", "Alerts: screen"],
  ] as const)("%s reads %s", (preset, line) => {
    expect(alertStateLine(presets[preset], t)).toBe(line);
  });

  // spec: parent-alerts/web-makes-no-route-claim
  it("names no output route for any setting", () => {
    for (const preset of PRESETS) {
      expect(alertStateLine(presets[preset], t)).not.toMatch(
        /headphone|bluetooth|usb|speaker|phone/i,
      );
    }
  });
});

describe("which preset a setting is", () => {
  const presets = corePresets();

  it("recognises each preset by comparing with the core's value", () => {
    for (const preset of PRESETS) expect(presetOf(presets[preset], presets)).toBe(preset);
  });

  it("calls anything else Custom", () => {
    const custom: AlertSettingUi = {
      vibration: { on: true, delayMs: 0 },
      sound: { on: true, delayMs: 30_000 },
    };
    expect(presetOf(custom, presets)).toBe("custom");
  });
});

describe("the pause banner", () => {
  const pause: PauseUi = {
    untilWallMs: 2_000_000,
    quietMs: 120_000,
    undoUntilWallMs: 1_010_000,
    noiseSeen: false,
  };

  // spec: parent-alerts/banner-sentence-names-the-time
  it("names the time and the quiet minutes", () => {
    expect(pauseBannerLine(pause, "21:40", t)).toBe("Paused until 21:40, or after 2 min of quiet");
  });

  it("offers the Undo only inside the core's window", () => {
    expect(undoOffered(pause, 1_000_000)).toBe(true);
    expect(undoOffered(pause, 1_010_000)).toBe(false);
    expect(undoOffered({ ...pause, undoUntilWallMs: null }, 1_000_000)).toBe(false);
    expect(undoOffered(null, 1_000_000)).toBe(false);
  });
});
