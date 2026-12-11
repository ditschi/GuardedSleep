import { describe, expect, it } from "vitest";
import { canVibrate } from "./vibration";

const media = (coarse: boolean) => (query: string) => ({
  matches: query === "(pointer: coarse)" && coarse,
});

// spec: web-client/browser-parent-sound-alert
describe("canVibrate", () => {
  it("is true for a touch device whose browser has the vibration function", () => {
    expect(canVibrate({ vibrate: () => true }, media(true))).toBe(true);
  });

  it("is false on a desktop: the function exists but there is no motor", () => {
    expect(canVibrate({ vibrate: () => true }, media(false))).toBe(false);
  });

  it("is false where the browser removed the function (Firefox, Safari)", () => {
    expect(canVibrate({}, media(true))).toBe(false);
  });

  it("is false when the pointer query is unavailable", () => {
    expect(canVibrate({ vibrate: () => true }, undefined)).toBe(false);
  });
});
