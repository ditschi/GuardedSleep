/**
 * Night mode (`ui-appearance` "Night mode", "Automatic night mode by time"): Off, On or Automatic
 * with a daily window, resolved against the device clock. The same rules as `NightSchedule` in
 * UiContract's `NightMode.kt`. `public/theme-boot.js` repeats `nightActive` in plain JavaScript so
 * the first paint already has the right scheme; `theme.test.ts` runs the boot script against `nightActive` and compares.
 * Presentation only: nothing here reaches the core, and no sensor is read.
 */

import {
  MS_PER_DAY,
  minuteOfDayAt,
  nextBoundaryWallMs,
  parseMinuteOfDay,
  timeOfDay,
  windowContains,
  type LocalMoment,
  type MinuteOfDay,
  type NightWindow,
} from "./night-window";

export type NightMode = "off" | "on" | "auto";

/** A manual change under Automatic: it wins until `untilWallMs`, the next window boundary. */
export interface NightOverride {
  active: boolean;
  untilWallMs: number;
}

/** The slice of `SettingsState` the window logic reads. */
export interface NightSettings {
  nightMode: NightMode;
  nightFromMinute: MinuteOfDay;
  nightToMinute: MinuteOfDay;
  nightOverride: NightOverride | null;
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

/** A manual change still holds: it has not run out, and was not written under another clock. */
function overrideHolds(o: NightOverride, at: LocalMoment): boolean {
  // An override further away than a day was written under another clock.
  return at.wallMs < o.untilWallMs && o.untilWallMs - at.wallMs <= MS_PER_DAY;
}

/** Whether night mode is on right now. */
export function nightActive(s: NightSettings, at: LocalMoment): boolean {
  if (s.nightMode === "off") return false;
  if (s.nightMode === "on") return true;
  const o = s.nightOverride;
  if (o !== null && overrideHolds(o, at)) return o.active;
  return windowContains(windowOf(s), minuteOfDayAt(at));
}

/**
 * The settings after the night switch is tapped: off while on and on while off. Under Automatic
 * the choice becomes an override until the next window boundary; otherwise the mode itself flips.
 */
export function toggledNight<T extends NightSettings>(s: T, at: LocalMoment): T {
  const target = !nightActive(s, at);
  if (s.nightMode === "auto") {
    const until = nextBoundaryWallMs(windowOf(s), at);
    // An empty window has no boundary to hold an override until: the choice becomes the mode.
    if (until === null) return { ...s, nightMode: target ? "on" : "off", nightOverride: null };
    return { ...s, nightOverride: { active: target, untilWallMs: until } };
  }
  return { ...s, nightMode: target ? "on" : "off", nightOverride: null };
}

/** The settings after the user picks a mode: an override never survives. */
export function withNightMode<T extends NightSettings>(s: T, nightMode: NightMode): T {
  return { ...s, nightMode, nightOverride: null };
}

/** The settings after the window changes: the old boundary no longer applies. */
export function withNightWindow<T extends NightSettings>(s: T, window: NightWindow): T {
  return { ...s, nightFromMinute: window.from, nightToMinute: window.to, nightOverride: null };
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

/** A stored override, or null when it is missing or malformed. */
function parseOverride(value: unknown): NightOverride | null {
  if (typeof value !== "object" || value === null) return null;
  const r = value as Record<string, unknown>;
  if (typeof r.active !== "boolean" || typeof r.until !== "number") return null;
  return Number.isFinite(r.until) ? { active: r.active, untilWallMs: r.until } : null;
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
    nightOverride: parseOverride(v.override),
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
        override:
          s.nightOverride === null
            ? null
            : { active: s.nightOverride.active, until: s.nightOverride.untilWallMs },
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
  nightOverride: null,
};

function sameNight(a: NightSettings, b: NightSettings): boolean {
  return (
    a.nightMode === b.nightMode &&
    a.nightFromMinute === b.nightFromMinute &&
    a.nightToMinute === b.nightToMinute &&
    a.nightOverride?.active === b.nightOverride?.active &&
    a.nightOverride?.untilWallMs === b.nightOverride?.untilWallMs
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
