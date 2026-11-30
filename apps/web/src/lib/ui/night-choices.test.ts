import { describe, expect, it } from "vitest";
import { timeOfDay } from "../night-window";
import { minuteToTimeValue, timeValueToMinute } from "./night-choices";

describe("the time field", () => {
  it("converts values to and from minutes of the day", () => {
    expect(minuteToTimeValue(timeOfDay(7, 5))).toBe("07:05");
    expect(timeValueToMinute("21:30")).toBe(timeOfDay(21, 30));
    expect(timeValueToMinute("")).toBeNull();
    expect(timeValueToMinute("24:00")).toBeNull();
  });
});
