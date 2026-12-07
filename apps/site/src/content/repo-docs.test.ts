import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { REPO_DOCS, loadRepoDocs } from "./repo-docs";

function fixture(skip?: string): string {
  const root = mkdtempSync(join(tmpdir(), "gs-docs-"));
  mkdirSync(join(root, "docs/concept"), { recursive: true });
  for (const doc of REPO_DOCS) {
    if (doc.path === skip) continue;
    writeFileSync(
      join(root, doc.path),
      `# Title of ${doc.slug}\n\n> STATUS: DECIDED -- hidden\n\nBody of ${doc.slug}.\n`,
    );
  }
  return root;
}

describe("loadRepoDocs", () => {
  it("reads the four documents, takes the first heading as title and strips status tags", () => {
    const docs = loadRepoDocs(fixture(), "/GuardedSleep/");
    expect(docs.map((d) => d.slug)).toEqual(["readme", "why-guardedsleep", "vision", "personas"]);
    expect(docs[2]).toMatchObject({ title: "Title of vision" });
    expect(docs[2]?.body).toContain("Body of vision.");
    expect(docs[2]?.body).not.toContain("Title of vision");
    expect(docs[2]?.body).not.toContain("STATUS");
  });

  it("fails and names the path of a missing document", () => {
    // spec: project-website/rendered-document-missing
    expect(() => loadRepoDocs(fixture("docs/concept/vision.md"), "/GuardedSleep/")).toThrowError(
      /docs\/concept\/vision\.md/,
    );
  });
});
