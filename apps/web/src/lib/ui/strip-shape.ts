/** A point of the strip: x left to right, y the height above the floor. */
export type StripPoint = { x: number; y: number };

/** The outline of the last minute and the pieces of it above the alert line. */
export type StripShape = { line: StripPoint[]; above: StripPoint[][] };

/** Where the segment from `a` to `b` meets the height `y`. */
function crossing(a: StripPoint, b: StripPoint, y: number): StripPoint {
  return { x: a.x + ((b.x - a.x) * (y - a.y)) / (b.y - a.y), y };
}

/** `values` (oldest first) and `threshold` are heights; x is the index of the value. */
export function stripShape(values: readonly number[], threshold: number): StripShape {
  const line = values.map((y, x) => ({ x, y }));
  const above: StripPoint[][] = [];
  let run: StripPoint[] = [];
  line.forEach((point, i) => {
    const before = line[i - 1];
    if (point.y > threshold) {
      if (run.length === 0) {
        run.push(before ? crossing(before, point, threshold) : { x: point.x, y: threshold });
      }
      run.push(point);
    } else if (run.length > 0 && before) {
      run.push(crossing(before, point, threshold));
      above.push(run);
      run = [];
    }
  });
  const last = run.at(-1);
  if (last) above.push([...run, { x: last.x, y: threshold }]);
  return { line, above };
}
