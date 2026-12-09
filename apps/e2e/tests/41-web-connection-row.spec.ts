import { expect, test } from "@playwright/test";
import { withDual } from "./utils/dual-test";
import { pairWeb } from "./utils/web";

/**
 * `manage-saved-connections` 8c: the same connection row in the browser. The ids are the ones of
 * Android. Rename while monitoring from the More sheet, then rename and forget from the row.
 * The name carried at the first verification is covered in Vitest only: the pairing helpers
 * navigate with `goto`, which forgets the device name (page memory) before the code is pasted.
 */
const ID = "web";

test("browser parent: rename in More, rename and forget on the row", async () => {
  await withDual({ timeoutMs: 150_000 }, async (dual) => {
    await pairWeb(dual);
    const page = dual.parentPage;

    // While monitoring: More -> Rename this connection; the link keeps running.
    await page.getByTestId("parent_overflow").click();
    await page.getByTestId("monitor_more_rename").click();
    await page.getByTestId("rename_dialog_field").fill("Leo's room");
    await page.getByTestId("rename_dialog_save").click();
    await expect(page.getByTestId("rename_dialog")).not.toHaveAttribute("open");

    // Stop, back on the role screen: the row carries the new name.
    await page.getByTestId("parent_overflow").click();
    await page.getByTestId("parent_stop").click();
    await page.getByTestId("dialog_stop_confirm").click();
    const row = page.getByTestId(`connection_row_parent_${ID}`);
    await expect(row).toBeVisible({ timeout: 20_000 });
    await expect(row).toContainText("Leo's room");
    await expect(page.getByTestId(`connection_last_used_parent_${ID}`)).toBeVisible();

    // The pencil renames and gives the focus back.
    const pencil = page.getByTestId(`connection_rename_button_parent_${ID}`);
    await pencil.click();
    await page.getByTestId("rename_dialog_field").fill("Nursery");
    await page.getByTestId("rename_dialog_save").click();
    await expect(row).toContainText("Nursery");
    await expect(pencil).toBeFocused();

    // The trash asks first; Keep keeps, Forget forgets.
    await page.getByTestId(`connection_forget_button_parent_${ID}`).click();
    await page.getByTestId("dialog_forget_cancel").click();
    await expect(row).toBeVisible();
    await page.getByTestId(`connection_forget_button_parent_${ID}`).click();
    await page.getByTestId("dialog_forget_confirm").click();
    await expect(row).toHaveCount(0);
    await expect(page.getByTestId("role_parent")).toBeVisible();
  });
});

test("the device name is empty by default and stays out of storage", async () => {
  await withDual({ timeoutMs: 60_000 }, async (dual) => {
    const page = dual.parentPage;
    await page.goto("/");
    await page.getByTestId("home_settings").click();
    await expect(page.getByTestId("settings_device_name")).toHaveValue("");
    await page.getByTestId("settings_device_name").fill("Zebra-device-name");
    const dump = await page.evaluate(() =>
      JSON.stringify({ l: { ...localStorage }, s: { ...sessionStorage } }),
    );
    expect(dump).not.toContain("Zebra-device-name");
  });
});
