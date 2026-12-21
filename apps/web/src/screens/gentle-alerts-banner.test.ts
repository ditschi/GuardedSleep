import { screen } from "@testing-library/svelte";
import { describe, expect, it } from "vitest";
import { open, parentController, resetScreenAfterEach } from "../test/screen-fixtures";

resetScreenAfterEach();

describe("gentle alerts banner", () => {
  // spec: parent-alerts/gentle-start-after-quiet-ended-at-its-time
  it("shows while the soft window is open and not otherwise", async () => {
    const c = parentController();
    open("/parent", c);
    await screen.findByTestId("parent_headline");
    expect(screen.queryByTestId("gentle_alerts_banner")).toBeNull();
    c.parent.update((p) => ({ ...p, softWindowUntilWallMs: Date.now() + 10 * 60_000 }));
    const banner = await screen.findByTestId("gentle_alerts_banner");
    expect(banner.textContent).toContain("Gentle alerts until");
  });
});
