import { expect, test } from "@playwright/test";
import { withDual } from "./utils/dual-test";
import { pairWeb } from "./utils/web";

/**
 * `simplify-navigation` slice 2: the gear is the only control that opens Settings, on the role
 * screen and on the monitor, and the More sheet has no Settings row. Ids only, never copy.
 */
// Anything that could open Settings: the gear or a link to the settings route.
const OPENERS = '[data-testid="settings_gear"], a[href="/settings"]';

// spec: web-client/gear-is-the-only-route
test("the role screen and the browser parent monitor have exactly one way into Settings", async ({
  page,
}) => {
  await page.goto("/");
  await expect(page.getByTestId("settings_gear")).toBeVisible();
  await expect(page.locator(OPENERS)).toHaveCount(1);
  await expect(page.getByTestId("home_settings")).toHaveCount(0);

  await withDual({ timeoutMs: 150_000 }, async (dual) => {
    await pairWeb(dual);
    const parent = dual.parentPage;
    await expect(parent.locator(OPENERS)).toHaveCount(1);
    await expect(parent.getByTestId("tool_settings")).toHaveCount(0);

    await parent.getByTestId("parent_overflow").click();
    const sheet = parent.getByTestId("sheet_more");
    await expect(sheet).toBeVisible();
    await expect(sheet.locator(OPENERS)).toHaveCount(0);
    await expect(sheet.getByTestId("more_night")).toHaveCount(0);
  });
});
