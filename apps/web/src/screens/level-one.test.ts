import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { screen, waitFor } from "@testing-library/svelte";
import { beforeEach, describe, expect, it } from "vitest";
import { type FakeController } from "../lib/contract/fake-controller";
import { elapsedAt } from "../lib/time";
import { link, open, parentController, resetScreenAfterEach } from "../test/screen-fixtures";

resetScreenAfterEach();

// The level 1 tint of the parent monitor (`connection-status` "Level 1 tints the monitor"). jsdom
// applies no CSS, so the palette is read from the stylesheet as text, as the night-mode tests do.
const theme = readFileSync(resolve(process.cwd(), "src/lib/ui/theme.css"), "utf8");

const down = (phase: "connecting" | "reconnecting", level: number, agoMs: number) => {
  const since = elapsedAt(Date.now() - agoMs);
  return link({ phase, level, downSinceElapsedMs: since });
};

function setLink(c: FakeController, next: ReturnType<typeof link>): void {
  c.parent.update((p) => ({ ...p, link: next }));
}

const tinted = () => document.documentElement.hasAttribute("data-link-warning");

describe("parent monitor at level 1", () => {
  let c: FakeController;
  beforeEach(() => {
    c = parentController();
  });

  // spec: connection-status/outage-reaches-level-1
  it("takes the warning palette with a framed headline and the outage time", async () => {
    setLink(c, down("reconnecting", 1, 25_000));
    open("/parent", c);
    const box = await screen.findByTestId("parent_warning");
    expect(screen.getByTestId("parent_warning_headline")).toHaveTextContent("No connection");
    expect(screen.getByTestId("parent_warning_line")).toHaveTextContent(
      "You can't hear the child.",
    );
    expect(screen.getByTestId("parent_warning_duration")).toHaveTextContent("25 s");
    expect(box.querySelectorAll(".gs-glyph")).toHaveLength(2);
    expect(tinted()).toBe(true);
  });

  // spec: connection-status/never-connected-in-this-run
  it("takes it too when the link never connected", async () => {
    setLink(c, down("connecting", 1, 25_000));
    open("/parent", c);
    await screen.findByTestId("parent_warning");
    expect(screen.getByTestId("parent_bar")).toHaveTextContent("Not connected yet");
    expect(tinted()).toBe(true);
  });

  // spec: connection-status/link-back-during-level-1
  it("returns to the scheme at once when the link is back", async () => {
    setLink(c, down("reconnecting", 1, 25_000));
    open("/parent", c);
    await screen.findByTestId("parent_warning");
    setLink(c, link({ phase: "connected" }));
    await waitFor(() => expect(tinted()).toBe(false));
    expect(screen.queryByTestId("parent_warning")).toBeNull();
  });

  // spec: connection-status/outage-reaches-level-2
  it("leaves level 2 to the full-screen alert, untinted", async () => {
    setLink(c, down("reconnecting", 2, 70_000));
    open("/parent", c);
    await screen.findByTestId("alert_label");
    expect(tinted()).toBe(false);
    expect(screen.queryByTestId("parent_warning")).toBeNull();
  });

  // spec: connection-status/quiet-runs-when-level-1-starts
  it("keeps Quiet, More and Stop usable", async () => {
    setLink(c, down("reconnecting", 1, 25_000));
    open("/parent", c);
    await screen.findByTestId("parent_warning");
    for (const id of ["alert_pause_button", "parent_overflow", "parent_stop"]) {
      expect(screen.getByTestId(id)).toBeEnabled();
    }
    expect(screen.getByTestId("parent_listen")).toBeDisabled();
  });

  // spec: connection-status/level-1-at-night-failure
  it("defines the palette as safety tokens that no scheme overrides", () => {
    expect(theme).toContain("--safety-monitor-bg: #1c1008;");
    expect(theme).toContain("--safety-monitor-ground: #2b190c;");
    expect(theme).toContain("--safety-monitor-on: #fff3ea;");
    expect(theme).toContain("--safety-monitor-muted: #f0cdb2;");
    const rule = /html\[data-link-warning\]\[data-scheme\][^{]*\{([^}]*)\}/.exec(theme)?.[1] ?? "";
    expect(rule).toContain("--gs-bg: var(--safety-monitor-bg);");
    expect(rule).not.toMatch(/--safety-[a-z-]+:/);
  });
});
