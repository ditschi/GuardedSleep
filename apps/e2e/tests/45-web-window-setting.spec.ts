import { expect, test } from "@playwright/test";

/**
 * The window row in the web baby's Advanced settings (`alarm-on-intermittent-crying` slice 6).
 * Selected by the `gate_window_*` ids shared with Android, never by copy. The web baby stores no
 * window, so a reload shows the default again.
 */
// spec: device-setup/web-baby-stores-nothing
test("web baby: window row follows the hold, and a reload returns the default", async ({
  page,
}) => {
  await page.goto("/settings");
  await page.getByTestId("settings_row_advanced").click();
  await page.getByTestId("advanced_warning_continue").click();

  await expect(page.getByTestId("gate_window_20")).toHaveAttribute("aria-pressed", "true");
  await page.getByTestId("gate_window_45").click();
  await expect(page.getByTestId("gate_window_45")).toHaveAttribute("aria-pressed", "true");

  await page.reload();
  await page.getByTestId("settings_row_advanced").click();
  await page.getByTestId("advanced_warning_continue").click();
  await expect(page.getByTestId("gate_window_20")).toHaveAttribute("aria-pressed", "true");
});
