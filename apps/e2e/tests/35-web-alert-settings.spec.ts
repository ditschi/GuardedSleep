import { expect, test } from "@playwright/test";
import { withDual } from "./utils/dual-test";
import { expectNoAxeViolations, pairWeb } from "./utils/web";

/** The browser parent keeps the sound alert style: no picker in Settings, no chip on the monitor. */

// spec: web-client/settings-in-the-browser
test("the browser offers no alert style, in Settings or on the monitor", async () => {
  await withDual({}, async (dual) => {
    const parent = dual.parentPage;
    await parent.goto("/");
    await parent.getByTestId("settings_gear").click();
    await expect(parent.getByTestId("settings_title")).toBeFocused();
    await parent.getByTestId("settings_row_alerts").click();
    await expect(parent.getByTestId("settings_alerts")).toBeVisible();
    await expect(parent.getByTestId("alert_setting_default_picker")).toHaveCount(0);
    await expectNoAxeViolations(parent);

    await parent.goto("/");
    await pairWeb(dual);
    await expect(parent.getByTestId("settings_gear")).toBeVisible();
    await expect(parent.getByTestId("alert_setting_chip")).toHaveCount(0);
    await expect(parent.getByTestId("alert_risky_chip")).toHaveCount(0);
  });
});
