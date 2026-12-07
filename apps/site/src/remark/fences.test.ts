import { describe, expect, it } from "vitest";
import { outsideFences } from "./fences";

const visible = (lines: string[]): string[] => {
  const seen: string[] = [];
  outsideFences(lines, (line) => seen.push(line));
  return seen;
};

describe("outsideFences", () => {
  it("skips a fenced block and passes the lines around it", () => {
    expect(visible(["a", "```ts", "b", "```", "c"])).toEqual(["a", "c"]);
  });

  it("keeps a four-backtick fence open across a three-backtick line", () => {
    const lines = ["a", "````md", "```", "inside", "```", "````", "c"];
    expect(visible(lines)).toEqual(["a", "c"]);
  });

  it("does not close a backtick fence with a tilde line", () => {
    expect(visible(["```", "~~~", "inside", "```", "after"])).toEqual(["after"]);
  });

  it("passes the index of each visible line", () => {
    const indices: number[] = [];
    outsideFences(["a", "```", "b", "```", "c"], (_line, index) => indices.push(index));
    expect(indices).toEqual([0, 4]);
  });
});
