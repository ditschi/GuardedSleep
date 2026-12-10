import { expect, test, type Page } from "@playwright/test";
import { withDual } from "./utils/dual-test";
import { expectNoAxeViolations, pairWeb } from "./utils/web";

/** Alert setting: default in Settings, switch for the session (rework-noise-alerting 6.1, red). */

const option = (page: Page, name: string) => page.getByTestId(`alert_setting_option_${name}`);

/** Opens Settings on the parent page, picks a default and confirms it when asked. */
async function chooseDefault(page: Page, name: string, confirm: boolean): Promise<void> {
  await page.getByTestId("settings_gear").click();
  await expect(page.getByTestId("settings_title")).toBeFocused();
  await page.getByTestId("settings_row_alerts").click();
  await page.getByTestId("alert_setting_default_picker").click();
  await option(page, name).click();
  if (confirm) await page.getByTestId("alert_setting_default_confirm").click();
}

/** Opens Settings and the default picker. */
async function openPicker(page: Page): Promise<void> {
  await page.getByTestId("settings_gear").click();
  await page.getByTestId("settings_row_alerts").click();
  await page.getByTestId("alert_setting_default_picker").click();
}

/** Opens the session sheet from the chip and picks a preset. */
async function switchSession(page: Page, name: string): Promise<void> {
  await page.getByTestId("alert_setting_chip").click();
  await option(page, name).click();
}

test("alert settings default and session switch", async () => {
  await withDual({}, async (dual) => {
    const parent = dual.parentPage;
    await parent.goto("/");

    // spec: parent-alerts/risky-default-needs-confirmation
    await openPicker(parent);
    await option(parent, "screen_only").click();
    await expect(parent.getByTestId("alert_risky_warning")).toBeVisible();
    await expectNoAxeViolations(parent);
    await parent.getByTestId("alert_setting_default_keep").click();
    await expect(parent.getByTestId("alert_risky_warning")).toHaveCount(0);

    // spec: parent-alerts/default-chosen-in-settings
    // A safe preset is kept at once: only the risky choices ask for a confirmation.
    await option(parent, "vibrate_first").click();
    await expect(parent.getByTestId("alert_setting_default_confirm")).toHaveCount(0);
    // A reload keeps the route; the start screen is where the Settings link is.
    await parent.reload();
    await parent.goto("/");
    await openPicker(parent);
    await expect(option(parent, "vibrate_first")).toBeChecked();
    await parent.keyboard.press("Escape");

    await pairWeb(dual);

    // The session starts with the default and says so in one line.
    await expect(parent.getByTestId("alert_setting_chip")).toBeVisible();
    await expect(parent.getByTestId("alert_risky_chip")).toHaveCount(0);

    // spec: parent-alerts/two-taps-to-vibrate-only
    await switchSession(parent, "vibrate_only");
    await expect(parent.getByTestId("alert_setting_chip")).toBeVisible();

    // spec: parent-alerts/switch-lasts-for-the-session-failure
    await switchSession(parent, "screen_only");
    await expect(parent.getByTestId("alert_risky_chip")).toBeVisible();
    await expectNoAxeViolations(parent);
    // A reload keeps the route; the start screen is where the Settings link is.
    await parent.reload();
    await parent.goto("/");
    await openPicker(parent);
    await expect(option(parent, "vibrate_first")).toBeChecked();
  });
});

test("default can be chosen without a risk dialog for a safe preset", async () => {
  await withDual({}, async (dual) => {
    await dual.parentPage.goto("/");
    await chooseDefault(dual.parentPage, "screen_and_sound", false);
    await expect(dual.parentPage.getByTestId("alert_risky_warning")).toHaveCount(0);
  });
});
