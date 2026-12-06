import { describe, expect, it } from "vitest";
import type { AlertPresetUi, AlertSettingUi, PauseUi } from "../contract";
import { createFakeController } from "../contract/fake-controller";
import { createTranslator } from "../i18n/translate";
import {
  alertSettingName,
  alertStateLine,
  choiceSlug,
  choiceText,
  customChoices,
  includesSetting,
  pauseBannerLine,
  presetOf,
  PRESET_ROWS,
  presetsFrom,
  undoOffered,
} from "./alert-setting-view";

const t = createTranslator("en");
const PRESETS: AlertPresetUi[] = [
  "sound_and_vibration",
  "vibrate_first",
  "screen_and_sound",
  "vibrate_only",
  "screen_only",
];

/** The presets exactly as the core defines them; the web holds no table of its own. */
function corePresets(): Record<AlertPresetUi, AlertSettingUi> {
  const controller = createFakeController();
  return Object.fromEntries(PRESETS.map((name) => [name, controller.alertPreset(name)])) as Record<
    AlertPresetUi,
    AlertSettingUi
  >;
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

describe("the picker rows and Custom choices", () => {
  const presets = corePresets();

  it("lists every preset once, in the order of the picker", () => {
    expect(PRESET_ROWS.map((r) => r.preset)).toEqual(PRESETS);
    expect(presetsFrom((name) => presets[name])).toEqual(presets);
  });

  it("names a preset by its label and a Custom pair by its effects", () => {
    expect(alertSettingName(presets.vibrate_only, presets, t)).toBe("Vibrate only");
    const custom = {
      vibration: presets.screen_only.vibration,
      sound: { on: true, delayMs: 30_000 },
    };
    expect(alertSettingName(custom, presets, t)).toBe("Alerts: screen, sound after 30 s");
  });

  it("offers Off, then each delay the core lists, with the stable slugs", () => {
    const choices = customChoices([0, 30_000, 60_000]);
    expect(choices.map(choiceSlug)).toEqual(["off", "now", "after_30", "after_60"]);
    expect(choices.map((c) => choiceText(c, t))).toEqual([
      "Off",
      "Now",
      "After 30 s",
      "After 1 min",
    ]);
  });

  it("finds a setting in a list by value", () => {
    expect(includesSetting([presets.vibrate_only], { ...presets.vibrate_only })).toBe(true);
    expect(includesSetting([presets.vibrate_only], presets.screen_only)).toBe(false);
    expect(includesSetting([], presets.screen_only)).toBe(false);
  });
});
