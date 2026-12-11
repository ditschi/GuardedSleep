import { expect, test } from "@playwright/test";

/**
 * `remember-this-browser` (web-client): the switch in Settings. The other scenarios of the change
 * extend this file slice by slice.
 */

test("the switch is off by default, with the disclosure, and leaves no database", async ({
  page,
}) => {
  // spec: web-client/off-by-default
  await page.goto("/");
  await page.getByTestId("settings_gear").click();
  const toggle = page.getByTestId("settings_remember_browser");
  await expect(toggle).not.toBeChecked();
  await expect(page.getByTestId("settings_remember_browser_disclosure")).toBeVisible();
  // Neither the start-up check nor the probe may create the database.
  expect(await page.evaluate(() => indexedDB.databases?.() ?? [])).toEqual([]);
});

test("an IndexedDB that refuses to open gives a disabled switch with a hint", async ({ page }) => {
  // spec: web-client/storage-unavailable
  await page.addInitScript(() => {
    IDBFactory.prototype.open = () => {
      throw new DOMException("blocked", "SecurityError");
    };
  });
  await page.goto("/");
  await page.getByTestId("settings_gear").click();
  await expect(page.getByTestId("settings_remember_browser")).toBeDisabled();
  await expect(page.getByTestId("settings_remember_browser_unavailable")).toBeVisible();
});
