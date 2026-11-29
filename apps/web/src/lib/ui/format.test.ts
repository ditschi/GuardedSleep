import contract from "../../../../android/ui-contract/src/main/kotlin/org/guardedsleep/app/ui/model/UiContract.kt?raw";
import { describe, expect, it } from "vitest";
import { createTranslator } from "../i18n/translate";
import {
  formatClock,
  formatCountdown,
  formatDuration,
  formatDurationWords,
  formatElapsed,
  LEVEL_LOUD_FROM,
  LEVEL_SOME_FROM,
  levelWordKey,
  remainingMs,
  spokenDuration,
} from "./format";
import { durationOf } from "../time";
import { elapsedAt } from "../time";

describe("formatCountdown", () => {
  it.each([
    [300_000, "5:00"],
    [272_000, "4:32"],
    [65_000, "1:05"],
    [59_001, "1:00"],
    [1, "0:01"],
    [0, "0:00"],
    [-5_000, "0:00"],
  ])("%d ms shows %s", (ms, text) => {
    expect(formatCountdown(durationOf(ms))).toBe(text);
  });
});

describe("remainingMs", () => {
  it("counts down to the deadline and stops at zero", () => {
    expect(remainingMs(elapsedAt(10_000), elapsedAt(4_000))).toBe(6_000);
    expect(remainingMs(elapsedAt(10_000), elapsedAt(12_000))).toBe(0);
  });

  it("has nothing to count without a deadline", () => {
    expect(remainingMs(null, elapsedAt(4_000))).toBeNull();
  });
});

describe("formatDuration", () => {
  const t = createTranslator("en");
  it.each([
    [0, "1 s"],
    [45_000, "45 s"],
    [120_000, "2 min"],
    [3_600_000, "1 h"],
    [3_900_000, "1 h 5 min"],
  ])("%d ms reads %s", (ms, text) => {
    expect(formatDuration(t, durationOf(ms))).toBe(text);
  });
});

describe("formatClock", () => {
  it("shows hours and minutes", () => {
    expect(formatClock(Date.UTC(2026, 9, 23, 22, 41), "en")).toMatch(/\d{1,2}:\d{2}/);
  });
});

describe("levelWordKey", () => {
  it("names quiet, some sound and loud", () => {
    expect(levelWordKey(0)).toBe("native.ui.parent.level.quiet");
    expect(levelWordKey(0.2)).toBe("native.ui.parent.level.some");
    expect(levelWordKey(0.8)).toBe("native.ui.parent.level.loud");
  });

  it("switches at 0.15 and 0.5, as Android's missed-sound card does", () => {
    expect(levelWordKey(0.14)).toBe("native.ui.parent.level.quiet");
    expect(levelWordKey(0.15)).toBe("native.ui.parent.level.some");
    expect(levelWordKey(0.49)).toBe("native.ui.parent.level.some");
    expect(levelWordKey(0.5)).toBe("native.ui.parent.level.loud");
  });

  it("uses the numbers of LoudnessWords in UiContract.kt", () => {
    const num = (name: string): number =>
      Number(new RegExp(`const val ${name} = ([0-9.]+)f`).exec(contract)?.[1]);
    expect(num("SOME_FROM")).toBe(LEVEL_SOME_FROM);
    expect(num("LOUD_FROM")).toBe(LEVEL_LOUD_FROM);
  });
});

describe("durations in words", () => {
  const t = createTranslator("en");
  it.each([
    [48_000, "48 s"],
    [108_000, "1 min 48 s"],
    [120_000, "2 min"],
    // Whole seconds are truncated, never rounded up.
    [59_900, "59 s"],
    [108_900, "1 min 48 s"],
    [-5_000, "0 s"],
  ])("%d ms reads %s in running text", (ms, text) => {
    expect(formatDurationWords(t, durationOf(ms))).toBe(text);
  });

  it.each([
    [1_000, "1 second"],
    [12_000, "12 seconds"],
    [60_000, "1 minute"],
    [72_000, "1 minute 12 seconds"],
    [135_000, "2 minutes 15 seconds"],
    [72_900, "1 minute 12 seconds"],
  ])("the counter at %d ms is spoken as '%s'", (ms, text) => {
    expect(spokenDuration(t, durationOf(ms))).toBe(text);
  });

  it("speaks German with the right plural", () => {
    const de = createTranslator("de");
    expect(spokenDuration(de, durationOf(62_000))).toBe("1 Minute 2 Sekunden");
  });
});

describe("formatElapsed", () => {
  it.each([
    [0, "0:00"],
    [999, "0:00"],
    [72_900, "1:12"],
    [120_000, "2:00"],
    [3_725_000, "62:05"],
    [-5_000, "0:00"],
  ])("%d ms counts up as %s, truncating", (ms, text) => {
    expect(formatElapsed(durationOf(ms))).toBe(text);
  });
});
