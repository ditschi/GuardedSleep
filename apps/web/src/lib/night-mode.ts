/**
 * Night mode (`ui-appearance` "Night mode", "Automatic night mode by time"): Off, On or Automatic
 * with a daily window, resolved against the device clock. The same rules as `NightSchedule` in
 * UiContract's `NightMode.kt`. `public/theme-boot.js` repeats `nightActive` in plain JavaScript so
 * the first paint already has the right scheme; `theme.test.ts` runs the boot script against `nightActive` and compares.
 * Presentation only: nothing here reaches the core, and no sensor is read.
 */

import {
  minuteOfDayAt,
  parseMinuteOfDay,
  timeOfDay,
  windowContains,
  type LocalMoment,
  type MinuteOfDay,
  type NightWindow,
} from "./night-window";

export type NightMode = "off" | "on" | "auto";

/** The slice of `SettingsState` the window logic reads. */
export interface NightSettings {
  nightMode: NightMode;
  nightFromMinute: MinuteOfDay;
  nightToMinute: MinuteOfDay;
}

export const NIGHT_DEFAULT_FROM_MINUTE = timeOfDay(21);
export const NIGHT_DEFAULT_TO_MINUTE = timeOfDay(7);

/** Night mode is a presentation preference, not secret; `theme-boot.js` reads this one key. */
export const NIGHT_STORAGE_KEY = "guardedsleep.night";

export function isNightMode(value: unknown): value is NightMode {
  return value === "off" || value === "on" || value === "auto";
}

/** The daily window of the settings. */
export function windowOf(s: NightSettings): NightWindow {
  return { from: s.nightFromMinute, to: s.nightToMinute };
}

/** Whether night mode is on right now. */
export function nightActive(s: NightSettings, at: LocalMoment): boolean {
  if (s.nightMode === "off") return false;
  if (s.nightMode === "on") return true;
  return windowContains(windowOf(s), minuteOfDayAt(at));
}

/** The settings after the user picks a mode. */
export function withNightMode<T extends NightSettings>(s: T, nightMode: NightMode): T {
  return { ...s, nightMode };
}

/** The settings after the window changes. */
export function withNightWindow<T extends NightSettings>(s: T, window: NightWindow): T {
  return { ...s, nightFromMinute: window.from, nightToMinute: window.to };
}

/** The remembered night settings, or null when none (or garbage) is stored. */
export function readNightSettings(storage: Pick<Storage, "getItem">): NightSettings | null {
  try {
    const raw = storage.getItem(NIGHT_STORAGE_KEY);
    if (raw === null) return null;
    return parseNightSettings(JSON.parse(raw) as unknown);
  } catch {
    return null;
  }
}

/** Validates a parsed stored value; unknown parts fall back to the defaults. */
export function parseNightSettings(value: unknown): NightSettings | null {
  if (typeof value !== "object" || value === null) return null;
  const v = value as Record<string, unknown>;
  if (!isNightMode(v.mode)) return null;
  return {
    nightMode: v.mode,
    nightFromMinute: parseMinuteOfDay(v.from) ?? NIGHT_DEFAULT_FROM_MINUTE,
    nightToMinute: parseMinuteOfDay(v.to) ?? NIGHT_DEFAULT_TO_MINUTE,
  };
}

/**
 * Remembers the night settings for the next visit: `theme-boot.js` reads them before first paint.
 * Storage can be blocked; the choice then lasts for this page only.
 */
export function storeNightSettings(storage: Pick<Storage, "setItem">, s: NightSettings): void {
  try {
    storage.setItem(
      NIGHT_STORAGE_KEY,
      JSON.stringify({
        mode: s.nightMode,
        from: s.nightFromMinute,
        to: s.nightToMinute,
      }),
    );
  } catch {
    // Private window or site data off: nothing to do.
  }
}

const DEFAULT_NIGHT: NightSettings = {
  nightMode: "off",
  nightFromMinute: NIGHT_DEFAULT_FROM_MINUTE,
  nightToMinute: NIGHT_DEFAULT_TO_MINUTE,
};

function sameNight(a: NightSettings, b: NightSettings): boolean {
  return (
    a.nightMode === b.nightMode &&
    a.nightFromMinute === b.nightFromMinute &&
    a.nightToMinute === b.nightToMinute
  );
}

/**
 * Writes the night settings when they differ from what is stored, so a default install stores
 * nothing until the user changes something. Called on every settings change (Display page, the
 * monitor's night switch), so no screen persists the choice on its own.
 */
export function persistNightSettings(
  storage: Pick<Storage, "getItem" | "setItem">,
  s: NightSettings,
): void {
  const stored = readNightSettings(storage) ?? DEFAULT_NIGHT;
  if (!sameNight(stored, s)) storeNightSettings(storage, s);
}
