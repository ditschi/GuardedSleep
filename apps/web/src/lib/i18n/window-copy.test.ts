import { describe, expect, it } from "vitest";
import en from "./generated/en.json";

const ui = en.native.ui;

describe("the window row copy", () => {
  // spec: device-setup/plain-copy
  it("asks within how many seconds and uses neither 'window' nor 'hold'", () => {
    const copy = [
      ui.sensitivity.windowLabel,
      ui.settings.gateWindowLabel,
      ui.settings.gateWindowHint,
    ];
    for (const text of copy) {
      expect(text.toLowerCase()).not.toMatch(/window|hold/);
    }
    expect(ui.sensitivity.windowLabel).toContain("within how many seconds");
    expect(ui.settings.gateWindowLabel).toContain("within how many seconds");
  });
});
