/**
 * The default alert setting and the risky warnings the parent has seen survive a reload in
 * `localStorage`, next to the alarm tone (`alarm-tone.ts`). They are parent preferences, not
 * pairing material, so the web-storage rule of AGENTS.md section 7.2 does not apply; nothing here
 * ever holds a PSK.
 */
import type { AlertSettingUi, ChannelPlanUi } from "./contract";

export const ALERT_SETTING_STORAGE_KEY = "guardedsleep.alertSetting";
export const RISKY_ACK_STORAGE_KEY = "guardedsleep.riskyAcknowledged";

export interface AlertSettingMemory {
  defaultSetting: AlertSettingUi | null;
  acknowledged: AlertSettingUi[];
}

const NOTHING: AlertSettingMemory = { defaultSetting: null, acknowledged: [] };

function isDelay(value: unknown): value is number {
  return typeof value === "number" && Number.isInteger(value) && value >= 0;
}

function parsePlan(raw: unknown): ChannelPlanUi | null {
  if (typeof raw !== "object" || raw === null) return null;
  const { on, delayMs } = raw as Record<string, unknown>;
  if (typeof on !== "boolean") return null;
  if (!isDelay(delayMs)) return null;
  return { on, delayMs };
}

function parseSetting(raw: unknown): AlertSettingUi | null {
  if (typeof raw !== "object" || raw === null) return null;
  const { vibration, sound } = raw as Record<string, unknown>;
  const v = parsePlan(vibration);
  const s = parsePlan(sound);
  return v && s ? { vibration: v, sound: s } : null;
}

export function storeAlertSettings(
  storage: Pick<Storage, "setItem">,
  memory: AlertSettingMemory,
): void {
  try {
    if (memory.defaultSetting) {
      storage.setItem(ALERT_SETTING_STORAGE_KEY, JSON.stringify(memory.defaultSetting));
    }
    storage.setItem(RISKY_ACK_STORAGE_KEY, JSON.stringify(memory.acknowledged));
  } catch {
    // Storage may be blocked or full; the setting then lasts until the page closes.
  }
}

function readJson(storage: Pick<Storage, "getItem">, key: string): unknown {
  const text = storage.getItem(key);
  return text === null ? null : (JSON.parse(text) as unknown);
}

/** What was stored; a missing, malformed or unknown value reads as nothing (the default applies). */
export function readAlertSettings(storage: Pick<Storage, "getItem">): AlertSettingMemory {
  try {
    const defaultSetting = parseSetting(readJson(storage, ALERT_SETTING_STORAGE_KEY));
    const list = readJson(storage, RISKY_ACK_STORAGE_KEY);
    const parsed = Array.isArray(list) ? list.map(parseSetting) : [];
    const acknowledged = parsed.filter((s): s is AlertSettingUi => s !== null);
    if (Array.isArray(list) && acknowledged.length !== parsed.length) return { ...NOTHING };
    return { defaultSetting, acknowledged };
  } catch {
    return { defaultSetting: null, acknowledged: [] };
  }
}
