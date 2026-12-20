import { screen } from "@testing-library/svelte";
import { get } from "svelte/store";
import { describe, expect, it } from "vitest";
import {
  open,
  openSettingsPage,
  parentController,
  resetScreenAfterEach,
} from "../test/screen-fixtures";

resetScreenAfterEach();

describe("the gentle start is fixed", () => {
  // spec: parent-alerts/quiet-ends-at-its-time-in-a-quiet-room
  it("offers no switch and no window length in Settings", async () => {
    const c = parentController();
    open("/settings", c);
    await openSettingsPage("alerts");
    expect(screen.queryByTestId("soft_alert_switch")).toBeNull();
    expect(screen.queryByTestId("soft_alert_window")).toBeNull();
    expect(screen.queryByTestId("soft_alert_explainer")).toBeNull();
    const settings = get(c.settings) as unknown as Record<string, unknown>;
    expect(settings).not.toHaveProperty("softAlertEnabled");
    expect(settings).not.toHaveProperty("softAlertWindowMin");
  });
});
