import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { screen } from "@testing-library/svelte";
import { beforeEach, describe, expect, it } from "vitest";
import { type FakeController } from "../lib/contract/fake-controller";
import { open, parentController, resetScreenAfterEach } from "../test/screen-fixtures";

resetScreenAfterEach();

// The green parent bar (`connection-status` "Parent ambient bar"): green frame and background from
// the fixed safety colours, one symbol, the state readable without colour. jsdom applies no CSS, so
// the stylesheets are read as text, as the night-mode tests do.
const root = process.cwd();
const components = readFileSync(resolve(root, "src/lib/ui/components.css"), "utf8");
const theme = readFileSync(resolve(root, "src/lib/ui/theme.css"), "utf8");

function okRule(): string {
  const rules = [...components.matchAll(/\.gs-status-bar\[data-tone="ok"\]\s*\{([^}]*)\}/g)];
  return rules.map((m) => m[1] ?? "").join("\n");
}

function hex(token: string): [number, number, number] {
  const m = new RegExp(`${token}:\\s*#([0-9a-f]{6})`).exec(theme);
  expect(m, token).not.toBeNull();
  const v = m?.[1] ?? "000000";
  return [0, 2, 4].map((i) => parseInt(v.slice(i, i + 2), 16)) as [number, number, number];
}

function luminance([r, g, b]: [number, number, number]): number {
  const lin = (v: number) => {
    const s = v / 255;
    return s <= 0.03928 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
  };
  return 0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b);
}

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
    expect(bar.querySelectorAll(".gs-glyph")).toHaveLength(1);
    expect(bar.querySelector(".gs-status-bar__dot")).toBeNull();
  });

  // spec: connection-status/green-in-every-scheme
  it("takes frame and background from the fixed safety colours only", () => {
    const rule = okRule();
    expect(rule).toMatch(/background:\s*var\(--safety-ok-container\)/);
    expect(rule).toMatch(/box-shadow:\s*inset 0 0 0 2px var\(--safety-ok\)/);
    expect(rule).not.toContain("--gs-");
  });

  // spec: connection-status/colour-blind-parent-at-the-bedside
  it("reads at least 7:1 between the words and the green background", () => {
    const [fg, bg] = [luminance(hex("--safety-ok")), luminance(hex("--safety-ok-container"))];
    const ratio = (Math.max(fg, bg) + 0.05) / (Math.min(fg, bg) + 0.05);
    expect(ratio).toBeGreaterThanOrEqual(7);
    expect(okRule()).toMatch(/(^|[\s;])color:\s*var\(--safety-ok\)/);
  });
});
