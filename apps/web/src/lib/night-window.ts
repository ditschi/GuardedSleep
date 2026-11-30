/**
 * The clock-time side of night mode: a minute of the local day, the daily window between two of
 * them, and the device clock at one instant. Pure arithmetic, no storage and no settings; the
 * rules match `NightSchedule` in UiContract's `NightMode.kt`.
 */

declare const minuteOfDayBrand: unique symbol;

/** A whole minute since local midnight, 0 to 1439: it cannot be mixed up with other numbers. */
export type MinuteOfDay = number & { readonly [minuteOfDayBrand]: true };

/** The daily window `from` (inclusive) to `to` (exclusive); it wraps past midnight if `to < from`. */
export interface NightWindow {
  from: MinuteOfDay;
  to: MinuteOfDay;
}

/** The device clock at one instant: wall time and the local zone's offset from UTC, both in ms. */
export interface LocalMoment {
  wallMs: number;
  offsetMs: number;
}

const MS_PER_MINUTE = 60_000;
export const MS_PER_DAY = 24 * 60 * MS_PER_MINUTE;

/** A stored value that is a whole minute of the day, or null. */
export function parseMinuteOfDay(value: unknown): MinuteOfDay | null {
  if (typeof value !== "number" || !Number.isInteger(value)) return null;
  return value >= 0 && value < 1440 ? (value as MinuteOfDay) : null;
}

/** Clock time `hour:minute` as a minute of the day; a time that does not exist is a bug. */
export function timeOfDay(hour: number, minute = 0): MinuteOfDay {
  const result = parseMinuteOfDay(hour * 60 + minute);
  if (result === null) throw new RangeError(`not a time of day: ${hour}:${minute}`);
  return result;
}

/** The device clock at `wallMs`: the zone offset is what `Date` reports for that instant. */
export function localMoment(wallMs: number): LocalMoment {
  return { wallMs, offsetMs: -new Date(wallMs).getTimezoneOffset() * MS_PER_MINUTE };
}

/** Milliseconds since local midnight. */
function msIntoLocalDay(at: LocalMoment): number {
  return (((at.wallMs + at.offsetMs) % MS_PER_DAY) + MS_PER_DAY) % MS_PER_DAY;
}

/** The minute of the local day at `at`. */
export function minuteOfDayAt(at: LocalMoment): MinuteOfDay {
  return Math.floor(msIntoLocalDay(at) / MS_PER_MINUTE) as MinuteOfDay;
}

/**
 * Whether `minute` lies in the window. A window that ends before it starts wraps past midnight;
 * equal ends make an empty window, never on.
 */
export function windowContains(window: NightWindow, minute: MinuteOfDay): boolean {
  const { from, to } = window;
  if (from === to) return false;
  if (from < to) return minute >= from && minute < to;
  return minute >= from || minute < to;
}

/** The first window start or end strictly after `at` (wall ms), or null for an empty window. */
export function nextBoundaryWallMs(window: NightWindow, at: LocalMoment): number | null {
  if (window.from === window.to) return null;
  const now = msIntoLocalDay(at);
  const until = (boundary: MinuteOfDay): number => {
    const d = (((boundary * MS_PER_MINUTE - now) % MS_PER_DAY) + MS_PER_DAY) % MS_PER_DAY;
    return d === 0 ? MS_PER_DAY : d;
  };
  return at.wallMs + Math.min(until(window.from), until(window.to));
}
