import { describe, expect, it } from "vitest";
import { defaultSettings, NoiseChoices, noiseSettingsView } from "./index";

/**
 * The window row of the baby's Advanced settings (`alarm-on-intermittent-crying` slice 6, spec
 * `device-setup` "Window setting in Advanced"). The web baby keeps it in memory only.
 */
const babyView = (holdSeconds: number) =>
  noiseSettingsView("baby", { ...defaultSettings(), holdSeconds });

// spec: device-setup/choices-limited-by-the-hold-time
describe("window choices of the web baby", () => {
  it("offers 10, 20, 30, 45 and 60 s, with 20 s as the default", () => {
    expect(NoiseChoices.windowSeconds).toEqual([10, 20, 30, 45, 60]);
    expect(defaultSettings().windowSeconds).toBe(20);
  });

  it("shows the default 20 s on a fresh baby", () => {
    expect(babyView(5).windowSelected).toBe(20);
    expect(babyView(5).windowChoices).toEqual([10, 20, 30, 45, 60]);
  });

  it("offers only values of at least twice the hold", () => {
    expect(babyView(15).windowChoices).toEqual([30, 45, 60]);
    expect(babyView(10).windowChoices).toEqual([20, 30, 45, 60]);
  });

  // spec: device-setup/hold-raised-moves-the-window
  it("shows the raised window when the hold is raised past half of it", () => {
    expect(babyView(15).windowSelected).toBe(30);
  });

  it("has no window row on the parent", () => {
    const parent = noiseSettingsView("parent", defaultSettings());
    expect(parent.windowChoices).toBeNull();
    expect(parent.windowSelected).toBeNull();
  });
});
