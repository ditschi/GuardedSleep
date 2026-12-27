import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { screen } from "@testing-library/svelte";
import { beforeEach, describe, expect, it } from "vitest";
import { type FakeController } from "../lib/contract/fake-controller";
import { open, parentController, resetScreenAfterEach } from "../test/screen-fixtures";

resetScreenAfterEach();

// The parent bar (`connection-status` "Parent ambient bar"): connected a line on the surface with the
// fixed green on its one symbol, otherwise filled; the state readable without colour. jsdom applies no CSS, so
// the stylesheets are read as text, as the night-mode tests do.
const root = process.cwd();
const components = readFileSync(resolve(root, "src/lib/ui/components.css"), "utf8");

function toneRule(tone: string, child = ""): string {
  const selector = `\\.gs-status-bar\\[data-tone="${tone}"\\]${child}\\s*\\{([^}]*)\\}`;
  const rules = [...components.matchAll(new RegExp(selector, "g"))];
  return rules.map((m) => m[1] ?? "").join("\n");
}

const okRule = () => toneRule("ok");
const okGlyphRule = () => toneRule("ok", "\\s*>\\s*\\.gs-glyph");

describe("parent bar, connected", () => {
  let c: FakeController;
  beforeEach(() => {
    c = parentController();
    c.app.update((s) => ({ ...s, peerName: "Nursery" }));
  });

  // spec: connection-status/normal-night
  it("is parent_bar, says Connected with the name and exposes the state", async () => {
    open("/parent", c);
    const bar = await screen.findByTestId("parent_bar");
    expect(bar).toHaveAttribute("data-state", "connected");
    expect(bar).toHaveTextContent("Connected · Nursery");
  });

  // spec: connection-status/normal-night
  it("shows one status symbol, no second dot beside it", async () => {
    open("/parent", c);
    const bar = await screen.findByTestId("parent_bar");
    // The "More" button at the end carries its own glyph.
    expect(bar.querySelectorAll(":scope > .gs-glyph")).toHaveLength(1);
    expect(bar.querySelector(".gs-status-bar__dot")).toBeNull();
  });

  // spec: connection-status/normal-night
  it("is a line on the surface, without frame and fill", () => {
    const rule = okRule();
    expect(rule).toMatch(/background:\s*(transparent|none)/);
    expect(rule).not.toMatch(/box-shadow:\s*inset/);
    expect(rule).not.toContain("--safety-ok-container");
  });

  // spec: connection-status/green-in-every-scheme
  // spec: ui-appearance/green-bar-at-night
  it("takes the green of its symbol from the fixed safety colour only", () => {
    expect(okGlyphRule()).toMatch(/(^|[\s;])color:\s*var\(--safety-ok\)/);
    expect(okGlyphRule()).not.toContain("--gs-");
  });

  // spec: connection-status/colour-blind-parent-at-the-bedside
  it("writes the words in the scheme's text colour", () => {
    expect(okRule()).toMatch(/(^|[\s;])color:\s*var\(--gs-on-bg\)/);
  });

  // spec: connection-status/not-connected-keeps-the-filled-bar-failure
  it("keeps the filled orange bar with its frame below the connected state", () => {
    const rule = toneRule("orange");
    expect(rule).toMatch(/background:\s*var\(--safety-warn-container\)/);
    expect(rule).toMatch(/box-shadow:\s*inset 0 0 0 2px var\(--safety-warn\)/);
  });
});
