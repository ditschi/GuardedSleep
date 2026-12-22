import { describe, expect, it } from "vitest";
import {
  NIGHT_STORAGE_KEY,
  nightActive,
  parseNightSettings,
  persistNightSettings,
  readNightSettings,
  storeNightSettings,
  withNightMode,
  withNightWindow,
  type NightSettings,
} from "./night-mode";
import {
  nextBoundaryWallMs,
  parseMinuteOfDay,
  timeOfDay,
  windowContains,
  type LocalMoment,
  type NightWindow,
} from "./night-window";

const MIN = 60_000;
const DAY = 24 * 60 * MIN;
const FROM = timeOfDay(21);
const TO = timeOfDay(7);
const NIGHT: NightWindow = { from: FROM, to: TO };

/** The device clock at `wallMs` in a zone `offsetMs` ahead of UTC. */
const local = (wallMs: number, offsetMs = 0): LocalMoment => ({ wallMs, offsetMs });

/** Local clock time on day `day` (UTC, offset 0). */
const at = (day: number, hour: number, minute = 0, second = 0): number =>
  day * DAY + (hour * 60 + minute) * MIN + second * 1000;

const base: NightSettings = {
  nightMode: "off",
  nightFromMinute: FROM,
  nightToMinute: TO,
};
const auto = (): NightSettings => ({ ...base, nightMode: "auto" });

describe("the window", () => {
  it("refuses a time that does not exist", () => {
    expect(() => timeOfDay(24)).toThrow(RangeError);
    expect(() => timeOfDay(1, -61)).toThrow(RangeError);
    expect(() => timeOfDay(1, 0.5)).toThrow(RangeError);
  });

  it("wraps past midnight when it ends before it starts", () => {
    const on = (h: number, m = 0): boolean => windowContains(NIGHT, timeOfDay(h, m));
    expect([on(21), on(23, 59), on(0), on(3), on(6, 59)]).toEqual([true, true, true, true, true]);
    expect([on(7), on(12), on(20, 59)]).toEqual([false, false, false]);
  });

  it("does not wrap inside one day, and an empty window is never on", () => {
    const day = { from: timeOfDay(13), to: timeOfDay(15) };
    expect(windowContains(day, timeOfDay(14))).toBe(true);
    expect(windowContains(day, timeOfDay(15))).toBe(false);
    const empty = { from: timeOfDay(8), to: timeOfDay(8) };
    expect(windowContains(empty, timeOfDay(8))).toBe(false);
    expect(nextBoundaryWallMs(empty, local(at(3, 8)))).toBeNull();
  });

  it("finds the next start or end strictly after now", () => {
    const next = (now: number): number | null => nextBoundaryWallMs(NIGHT, local(now));
    expect(next(at(5, 12))).toBe(at(5, 21));
    expect(next(at(5, 22))).toBe(at(6, 7));
    expect(next(at(5, 3))).toBe(at(5, 7));
    expect(next(at(5, 7))).toBe(at(5, 21));
    expect(next(at(5, 21))).toBe(at(6, 7));
    expect(next(at(5, 20, 59, 59))).toBe(at(5, 21));
  });

  it("follows the local zone offset", () => {
    const plus2 = 2 * 60 * MIN;
    expect(nightActive(auto(), local(at(5, 19), plus2))).toBe(true);
    expect(nightActive(auto(), local(at(5, 18, 59), plus2))).toBe(false);
    expect(nextBoundaryWallMs(NIGHT, local(at(5, 12), plus2))).toBe(at(5, 19));
    expect(nightActive(auto(), local(-3 * 60 * MIN))).toBe(true);
  });

  it("is off and on whatever the clock says, outside Automatic", () => {
    expect(nightActive(base, local(at(5, 22)))).toBe(false);
    expect(nightActive({ ...base, nightMode: "on" }, local(at(5, 12)))).toBe(true);
  });
});

describe("picking a mode or window", () => {
  it("changes only that part", () => {
    expect(withNightMode(auto(), "on")).toMatchObject({ nightMode: "on", nightFromMinute: FROM });
    expect(withNightWindow(auto(), { from: timeOfDay(22), to: timeOfDay(6) })).toMatchObject({
      nightMode: "auto",
      nightFromMinute: timeOfDay(22),
      nightToMinute: timeOfDay(6),
    });
  });
});

describe("storage", () => {
  const fake = (): Storage => {
    const map = new Map<string, string>();
    return {
      getItem: (k: string) => map.get(k) ?? null,
      setItem: (k: string, v: string) => void map.set(k, v),
    } as unknown as Storage;
  };

  it("round-trips the choice and the window", () => {
    const storage = fake();
    const chosen = auto();
    storeNightSettings(storage, {
      ...chosen,
      nightFromMinute: timeOfDay(22, 30),
      nightToMinute: timeOfDay(6),
    });
    expect(readNightSettings(storage)).toEqual({
      ...chosen,
      nightFromMinute: timeOfDay(22, 30),
      nightToMinute: timeOfDay(6),
    });
  });

  it("ignores an override stored by an older version and does not write one", () => {
    const storage = fake();
    storage.setItem(
      NIGHT_STORAGE_KEY,
      JSON.stringify({ mode: "auto", from: 1260, to: 420, override: { active: true, until: 9 } }),
    );
    const read = readNightSettings(storage);
    expect(read).toEqual({ nightMode: "auto", nightFromMinute: FROM, nightToMinute: TO });
    storeNightSettings(storage, { ...auto(), nightToMinute: timeOfDay(6) });
    expect(storage.getItem(NIGHT_STORAGE_KEY)).not.toContain("override");
  });

  it("reads nothing for garbage, and defaults a bad minute", () => {
    const storage = fake();
    storage.setItem(NIGHT_STORAGE_KEY, "not json");
    expect(readNightSettings(storage)).toBeNull();
    expect(parseNightSettings({ mode: "twilight" })).toBeNull();
    expect(parseNightSettings({ mode: "auto", from: 9999, to: -5 })).toMatchObject({
      nightFromMinute: FROM,
      nightToMinute: TO,
    });
    expect(parseMinuteOfDay(1440)).toBeNull();
    expect(
      readNightSettings({
        getItem: () => {
          throw new DOMException("blocked", "SecurityError");
        },
      }),
    ).toBeNull();
  });

  it("stores nothing for the defaults and writes when something changes", () => {
    const storage = fake();
    persistNightSettings(storage, base);
    expect(storage.getItem(NIGHT_STORAGE_KEY)).toBeNull();
    persistNightSettings(storage, { ...base, nightMode: "on" });
    expect(readNightSettings(storage)?.nightMode).toBe("on");
    persistNightSettings(storage, base);
    expect(readNightSettings(storage)?.nightMode).toBe("off");
  });
});
