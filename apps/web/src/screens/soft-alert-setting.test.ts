import { fireEvent, screen } from "@testing-library/svelte";
import { get } from "svelte/store";
import { describe, expect, it } from "vitest";
import {
  open,
  openSettingsPage,
  parentController,
  resetScreenAfterEach,
} from "../test/screen-fixtures";

resetScreenAfterEach();

describe("soft alert setting in Settings", () => {
  async function settingsOpen() {
    const c = parentController();
    open("/settings", c);
    await openSettingsPage("alerts");
    await screen.findByTestId("soft_alert_switch");
    return c;
  }

  // spec: parent-alerts/switched-off
  it("shows the explainer and turns the gentle alerts off with the switch", async () => {
    const c = await settingsOpen();
    expect(screen.getByTestId("soft_alert_explainer")).toBeInTheDocument();
    expect(get(c.settings).softAlertEnabled).toBe(true);
    await fireEvent.click(screen.getByTestId("soft_alert_switch"));
    expect(get(c.settings).softAlertEnabled).toBe(false);
  });

  // spec: parent-alerts/window-set-to-5-minutes
  it("offers 5, 10, 20 and 30 minutes and stores the choice", async () => {
    const c = await settingsOpen();
    const select = screen.getByTestId("soft_alert_window") as HTMLSelectElement;
    expect([...select.options].map((o) => o.value)).toEqual(["5", "10", "20", "30"]);
    await fireEvent.change(select, { target: { value: "5" } });
    expect(get(c.settings).softAlertWindowMin).toBe(5);
  });
});
