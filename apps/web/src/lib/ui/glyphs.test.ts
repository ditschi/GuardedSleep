import { describe, expect, it } from "vitest";
import { GLYPHS } from "./glyphs";

describe("gear and sun glyphs (fix-field-test-audio group 6)", () => {
  // spec: ui-appearance/web-gear-stays-a-gear
  it("the settings gear does not draw the sun's outline", () => {
    expect(GLYPHS.settings).not.toBe(GLYPHS.sun);
    // The sun is a disc with 8 straight rays; the gear is a closed outline with curves.
    expect(GLYPHS.settings).toContain("a2 2");
    expect(GLYPHS.sun.match(/M/g)?.length).toBeGreaterThanOrEqual(9);
  });
});
