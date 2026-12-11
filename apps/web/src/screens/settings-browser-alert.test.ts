import { screen } from "@testing-library/svelte";
import { describe, expect, it } from "vitest";
import {
  open,
  openSettingsPage,
  parentController,
  resetScreenAfterEach,
} from "../test/screen-fixtures";

resetScreenAfterEach();

// spec: web-client/browser-parent-sound-alert
describe("alert style in the browser", () => {
  it("is not offered in Settings", async () => {
    open("/settings", parentController());
    await openSettingsPage("alerts");
    await screen.findByTestId("settings_alerts");
    expect(screen.queryByTestId("alert_setting_default_picker")).toBeNull();
    expect(screen.queryByTestId("alert_risky_warning")).toBeNull();
  });

  it("has no chip on the monitor", async () => {
    const c = parentController();
    c.parent.update((p) => ({ ...p, alertSetting: c.alertPreset("vibrate_only") }));
    open("/parent", c);
    await screen.findByTestId("settings_gear");
    expect(screen.queryByTestId("alert_setting_chip")).toBeNull();
    expect(screen.queryByTestId("alert_risky_chip")).toBeNull();
  });
});
