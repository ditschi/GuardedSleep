import { describe, expect, it } from "vitest";
import { stripShape } from "./strip-shape";

// TS twin of the Android `stripShape`; points are column index and level, both unscaled.
describe("sound strip shape", () => {
  // spec: ui-appearance/quiet-night
  it("fills nothing while every value is below the alarm line", () => {
    const shape = stripShape([0.1, 0.2, 0.1], 0.5);
    expect(shape.above).toEqual([]);
    expect(shape.line).toEqual([
      { x: 0, y: 0.1 },
      { x: 1, y: 0.2 },
      { x: 2, y: 0.1 },
    ]);
  });

  // spec: ui-appearance/sound-above-the-alarm-line
  it("closes the part above the line on the line, at the crossings", () => {
    const [run, ...rest] = stripShape([0.25, 0.75, 0.25], 0.5).above;
    expect(rest).toEqual([]);
    expect(run).toEqual([
      { x: 0.5, y: 0.5 },
      { x: 1, y: 0.75 },
      { x: 1.5, y: 0.5 },
    ]);
  });

  it("closes a run that starts or ends above the line", () => {
    expect(stripShape([0.75, 0.75], 0.5).above).toEqual([
      [
        { x: 0, y: 0.5 },
        { x: 0, y: 0.75 },
        { x: 1, y: 0.75 },
        { x: 1, y: 0.5 },
      ],
    ]);
  });
});
