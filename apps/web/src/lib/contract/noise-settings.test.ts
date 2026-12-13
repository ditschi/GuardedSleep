import { describe, expect, it } from "vitest";
import { defaultSettings, NoiseChoices, noiseSettingsView } from "./index";

// spec: audio-monitoring/web-baby-follows-the-tail-rules
describe("noise settings of the web client", () => {
  it("offers the hold choices 1, 2, 3, 5, 10 and 15 s and the same tail choices as Android", () => {
    expect(NoiseChoices.holdSeconds).toEqual([1, 2, 3, 5, 10, 15]);
    expect(NoiseChoices.tailSeconds).toEqual([2, 5, 10, 15, 30, 60]);
  });

  it("starts with a 15 s tail and a 5 s hold", () => {
    expect(defaultSettings().audioTailSeconds).toBe(15);
    expect(defaultSettings().holdSeconds).toBe(5);
  });

  it("shows the tail on the baby only", () => {
    const baby = noiseSettingsView("baby", defaultSettings());
    expect(baby.tailChoices).toEqual([2, 5, 10, 15, 30, 60]);
    expect(baby.tailSelected).toBe(15);
    const parent = noiseSettingsView("parent", defaultSettings());
    expect(parent.tailChoices).toBeNull();
    expect(parent.tailSelected).toBeNull();
  });

  it("hints at more alerts for a hold of 1 s and for no other", () => {
    const hint = (holdSeconds: number) =>
      noiseSettingsView("baby", { ...defaultSettings(), holdSeconds }).moreAlertsHint;
    expect(hint(0)).toBe(true);
    expect(hint(1)).toBe(true);
    expect([2, 3, 5, 10, 15].some(hint)).toBe(false);
  });
});
