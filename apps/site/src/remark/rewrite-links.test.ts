import { describe, expect, it } from "vitest";
import { markExternal, rewriteLinks, type LinkContext } from "./rewrite-links";

const ctx = (docPath: string): LinkContext => ({
  docPath,
  base: "/GuardedSleep/",
  slugs: {
    "README.md": "readme",
    "docs/concept/why-guardedsleep.md": "why-guardedsleep",
    "docs/concept/vision.md": "vision",
    "docs/concept/personas.md": "personas",
  },
  repoUrl: "https://github.com/ditschi/GuardedSleep",
});

describe("rewriteLinks", () => {
  it("points links between rendered documents at their subpages", () => {
    // spec: project-website/link-between-rendered-documents
    const out = rewriteLinks(
      "See [personas](personas.md) and [the vision](vision.md#goals).",
      ctx("docs/concept/vision.md"),
    );
    expect(out).toContain("[personas](/GuardedSleep/idea/personas/)");
    expect(out).toContain("[the vision](/GuardedSleep/idea/vision/#goals)");
  });

  it("resolves a link from the README to a concept document", () => {
    const out = rewriteLinks("[Vision](docs/concept/vision.md)", ctx("README.md"));
    expect(out).toBe("[Vision](/GuardedSleep/idea/vision/)");
  });

  it("points other files at GitHub blob and directories at tree", () => {
    // spec: project-website/link-between-rendered-documents
    const out = rewriteLinks(
      "[a](../backlog.md) [b](../../openspec/specs/) [c](../../AGENTS.md#sec)",
      ctx("docs/concept/vision.md"),
    );
    expect(out).toContain("[a](https://github.com/ditschi/GuardedSleep/blob/main/docs/backlog.md)");
    expect(out).toContain("[b](https://github.com/ditschi/GuardedSleep/tree/main/openspec/specs/)");
    expect(out).toContain("[c](https://github.com/ditschi/GuardedSleep/blob/main/AGENTS.md#sec)");
  });

  it("leaves absolute and anchor links and code alone", () => {
    const input = "[x](https://example.org/a.md) [y](#top)\n\n```\n[z](vision.md)\n```";
    expect(rewriteLinks(input, ctx("docs/concept/vision.md"))).toBe(input);
  });
});

describe("markExternal", () => {
  it("adds the external icon and the screen-reader hint to outbound links only", () => {
    const html =
      '<p><a href="https://github.com/x">Code</a> and <a href="/GuardedSleep/faq/">FAQ</a></p>';
    const out = markExternal(html);
    expect(out).toContain('<a href="https://github.com/x">Code<svg class="ext"');
    expect(out).toContain("(external link)</span></a>");
    expect(out).toContain('<a href="/GuardedSleep/faq/">FAQ</a>');
  });
});
