/**
 * The default alert setting and the risky warnings the parent has seen survive a reload in
 * `localStorage`, next to the alarm tone (`alarm-tone.ts`). They are parent preferences, not
 * pairing material, so the web-storage rule of AGENTS.md section 7.2 does not apply; nothing here
 * ever holds a PSK. GREEN (rework-noise-alerting 6.2) implements these; the red tests pin them.
 */
import type { AlertSettingUi } from "./contract";

export const ALERT_SETTING_STORAGE_KEY = "guardedsleep.alertSetting";
export const RISKY_ACK_STORAGE_KEY = "guardedsleep.riskyAcknowledged";

export interface AlertSettingMemory {
  defaultSetting: AlertSettingUi | null;
  acknowledged: AlertSettingUi[];
}

export function storeAlertSettings(
  _storage: Pick<Storage, "setItem">,
  _memory: AlertSettingMemory,
): void {
  throw new Error("not implemented: rework-noise-alerting 6.2");
}

/** What was stored; a missing, malformed or unknown value reads as nothing (the default applies). */
export function readAlertSettings(_storage: Pick<Storage, "getItem">): AlertSettingMemory {
  throw new Error("not implemented: rework-noise-alerting 6.2");
}
