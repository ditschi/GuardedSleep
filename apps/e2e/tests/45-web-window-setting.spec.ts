import { expect, test, type Page } from "@playwright/test";

/** The role is not stored on the web, so every visit chooses the baby role first. */
async function openAdvancedAsBaby(page: Page): Promise<void> {
  await page.goto("/");
  await page.getByTestId("role_baby").click();
  // The baby screen has no gear: the in-page router follows a popstate to the settings path.
  await page.evaluate(() => {
    window.history.pushState(null, "", "/settings");
    window.dispatchEvent(new PopStateEvent("popstate"));
  });
  await page.getByTestId("settings_row_advanced").click();
  await page.getByTestId("advanced_warning_continue").click();
}

/**
 * The window row in the web baby's Advanced settings (`alarm-on-intermittent-crying` slice 6).
 * Selected by the `gate_window_*` ids shared with Android, never by copy. The web baby stores no
 * window, so a reload shows the default again.
 */
// spec: device-setup/web-baby-stores-nothing
test("web baby: window row follows the hold, and a reload returns the default", async ({
  page,
}) => {
  await openAdvancedAsBaby(page);

  await expect(page.getByTestId("gate_window_20")).toHaveAttribute("aria-pressed", "true");
  await page.getByTestId("gate_window_45").click();
  await expect(page.getByTestId("gate_window_45")).toHaveAttribute("aria-pressed", "true");

  await page.reload();
  await openAdvancedAsBaby(page);
  await expect(page.getByTestId("gate_window_20")).toHaveAttribute("aria-pressed", "true");
});
