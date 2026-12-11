import type { LinkInput } from "@guardedsleep/core-wasm";
import { get } from "svelte/store";
import { beforeEach, describe, expect, it } from "vitest";
import { pairedParent, restartMonitoring, setup } from "../../test/controller-fixtures";
import { ALERT_SETTING_STORAGE_KEY } from "../alert-setting";

/*
 * `web-client` "Browser parent keeps the sound alert style": the browser parent has no alert style
 * choice; whatever an older build stored, the core gets a preset with the sound on at once.
 */

type AlertInput = Extract<LinkInput, { type: "set_alert_setting" }>;

const alertInputs = (inputs: LinkInput[]): AlertInput[] =>
  inputs.filter((i): i is AlertInput => i.type === "set_alert_setting");

const STORED_VIBRATE_ONLY = {
  vibration: { on: true, delayMs: 0 },
  sound: { on: false, delayMs: 0 },
};

beforeEach(() => {
  window.localStorage.clear();
  window.localStorage.setItem(ALERT_SETTING_STORAGE_KEY, JSON.stringify(STORED_VIBRATE_ONLY));
});

// spec: web-client/browser-parent-sound-alert
describe("a browser parent with an old vibrate-only default", () => {
  it("hands the core sound and vibration at once where the browser can vibrate", async () => {
    const t = setup({ canVibrate: true });
    await pairedParent(t);
    expect(alertInputs(t.core.inputs)[0]).toMatchObject({
      vibration: { on: true, delay_ms: 0 },
      sound: { on: true, delay_ms: 0 },
    });
    expect(get(t.controller.parent).alertSetting).toEqual(
      t.controller.alertPreset("sound_and_vibration"),
    );
  });

  it("hands the core screen and sound at once where it cannot", async () => {
    const t = setup({ canVibrate: false });
    await pairedParent(t);
    const wanted = t.controller.alertPreset("screen_and_sound");
    expect(alertInputs(t.core.inputs)[0]).toMatchObject({
      vibration: { on: wanted.vibration.on, delay_ms: 0 },
      sound: { on: true, delay_ms: 0 },
    });
    expect(get(t.controller.parent).alertSetting).toEqual(wanted);
  });

  it("keeps it after a session switch to vibrate only and a restart", async () => {
    const t = setup({ canVibrate: false });
    await pairedParent(t);
    t.controller.switchSessionAlertSetting(t.controller.alertPreset("vibrate_only"));
    expect(alertInputs(t.core.inputs).at(-1)?.sound).toEqual({ on: true, delay_ms: 0 });
    await restartMonitoring(t);
    expect(alertInputs(t.core.inputs).at(-1)?.sound).toEqual({ on: true, delay_ms: 0 });
    expect(get(t.controller.parent).alertSetting?.sound.on).toBe(true);
  });
});
