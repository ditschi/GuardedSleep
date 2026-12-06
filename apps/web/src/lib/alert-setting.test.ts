import { describe, expect, it } from "vitest";
import {
  ALERT_SETTING_STORAGE_KEY,
  RISKY_ACK_STORAGE_KEY,
  readAlertSettings,
  storeAlertSettings,
} from "./alert-setting";
import type { AlertSettingUi } from "./contract";

const VIBRATE_ONLY: AlertSettingUi = {
  vibration: { on: true, delayMs: 0 },
  sound: { on: false, delayMs: 0 },
};

function memoryStorage() {
  const store = new Map<string, string>();
  return {
    store,
    setItem: (k: string, v: string) => void store.set(k, v),
    getItem: (k: string) => store.get(k) ?? null,
  };
}

describe("the default alert setting survives a reload", () => {
  // spec: parent-alerts/default-chosen-in-settings
  it("reads back what was stored", () => {
    const storage = memoryStorage();
    expect(readAlertSettings(storage)).toEqual({ defaultSetting: null, acknowledged: [] });
    storeAlertSettings(storage, { defaultSetting: VIBRATE_ONLY, acknowledged: [VIBRATE_ONLY] });
    expect(storage.store.has(ALERT_SETTING_STORAGE_KEY)).toBe(true);
    expect(storage.store.has(RISKY_ACK_STORAGE_KEY)).toBe(true);
    expect(readAlertSettings(storage)).toEqual({
      defaultSetting: VIBRATE_ONLY,
      acknowledged: [VIBRATE_ONLY],
    });
  });

  it("reads a malformed or unknown value as nothing, never as a setting", () => {
    const storage = memoryStorage();
    storage.setItem(ALERT_SETTING_STORAGE_KEY, "{not json");
    storage.setItem(RISKY_ACK_STORAGE_KEY, '[{"vibration":"x"}]');
    expect(readAlertSettings(storage)).toEqual({ defaultSetting: null, acknowledged: [] });
  });

  it("survives storage that throws", () => {
    const broken = {
      setItem: () => {
        throw new Error("blocked");
      },
      getItem: () => {
        throw new Error("blocked");
      },
    };
    expect(() =>
      storeAlertSettings(broken, { defaultSetting: VIBRATE_ONLY, acknowledged: [] }),
    ).not.toThrow();
    expect(readAlertSettings(broken)).toEqual({ defaultSetting: null, acknowledged: [] });
  });
});
