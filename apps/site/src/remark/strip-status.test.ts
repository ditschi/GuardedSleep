import { describe, expect, it } from "vitest";
import { stripStatus } from "./strip-status";

describe("stripStatus", () => {
  it("drops the STATUS blockquote and turns the inline tag into its word", () => {
    // spec: project-website/status-blockquote-and-inline-tag
    const input = [
      "## Core Goals",
      "",
      "> STATUS: DECIDED -- These are the foundational principles.",
      "> A second line of the same quote.",
      "",
      "The F-Droid main repository is `STATUS: **IDEA**` for now.",
      "",
      "Also `STATUS: DEFERRED` and",
      "",
      "> A neighbouring quote stays.",
    ].join("\n");
    const out = stripStatus(input);
    expect(out).not.toContain("STATUS");
    expect(out).not.toContain("foundational");
    expect(out).not.toContain("second line");
    expect(out).toContain("is idea for now.");
    expect(out).toContain("Also deferred and");
    expect(out).toContain("> A neighbouring quote stays.");
  });

  it("leaves code fences alone", () => {
    const input = ["```", "> STATUS: DECIDED -- sample", "```"].join("\n");
    expect(stripStatus(input)).toBe(input);
  });

  it("does not eat a quote that merely follows a STATUS quote after a blank line", () => {
    const out = stripStatus("> STATUS: **DECIDED**\n\n> Keep me.\n");
    expect(out).toContain("> Keep me.");
    expect(out).not.toContain("DECIDED");
  });
});
