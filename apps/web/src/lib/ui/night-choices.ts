import type { ConnectionPath } from "../contract";
import type { MessageKey } from "../i18n/keys";
import type { NightMode } from "../night-mode";
import { timeOfDay, type MinuteOfDay } from "../night-window";

/** The three night mode choices with their copy, shared by Settings and the monitor's More sheet. */
export const NIGHT_MODE_CHOICES: ReadonlyArray<{ value: NightMode; label: MessageKey }> = [
  { value: "off", label: "native.ui.settings.night.off" },
  { value: "on", label: "native.ui.settings.night.on" },
  { value: "auto", label: "native.ui.settings.night.auto" },
];

/** `HH:MM` for `<input type="time">`. */
export function minuteToTimeValue(minute: MinuteOfDay): string {
  const h = Math.floor(minute / 60);
  const m = minute % 60;
  return `${String(h).padStart(2, "0")}:${String(m).padStart(2, "0")}`;
}

/** The minute from an `<input type="time">` value, or null for an empty or bad one. */
export function timeValueToMinute(value: string): MinuteOfDay | null {
  const match = /^(\d{2}):(\d{2})/.exec(value);
  if (match === null) return null;
  const h = Number(match[1]);
  const m = Number(match[2]);
  return h < 24 && m < 60 ? timeOfDay(h, m) : null;
}

/** Extra data per night for a constant send rate (same figure as the core, 4.5 MB per kbit/s). */
export const MB_PER_NIGHT_PER_KBPS = 4.5;

/** The diagnostics line for the path of the last verified link (`diag_connection_path`). */
export const CONNECTION_PATH_KEY: Record<ConnectionPath, MessageKey> = {
  lan: "webScreens.parent.connectionPath.lan",
  internet: "webScreens.parent.connectionPath.internet",
  relayed: "webScreens.parent.connectionPath.relayed",
};
