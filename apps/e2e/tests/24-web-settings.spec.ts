import { expect, test, type Page } from "@playwright/test";
import { stopParent, withDual } from "./utils/dual-test";
import { expectNoAxeViolations, pairWeb } from "./utils/web";

/** Settings screen (task 6.3). */

/** Theme: applied now and again before the first paint after a reload. */
async function checkTheme(page: Page): Promise<void> {
  await page.getByTestId("settings_theme_light").click();
  await expect(page.locator("html")).toHaveAttribute("data-theme", "light");
  await expectNoAxeViolations(page);
  await page.reload();
  await expect(page.locator("html")).toHaveAttribute("data-theme", "light");
  await page.getByTestId("settings_theme_dark").click();
}

async function checkLanguage(page: Page): Promise<void> {
  await page.getByTestId("settings_language").selectOption("de");
  await expect(page.locator("html")).toHaveAttribute("lang", "de");
  await page.getByTestId("settings_language").selectOption("");
  await expect(page.locator("html")).toHaveAttribute("lang", "en");
}

/** Types a signaling address into the advanced field and presses Add. */
async function addAddress(page: Page, url: string): Promise<void> {
  await page.getByTestId("settings_url_input").fill(url);
  await page.getByTestId("settings_url_add").click();
}

/** Addresses sit behind the warning; a wrong address is refused. */
async function checkAddresses(page: Page): Promise<void> {
  await expect(page.getByTestId("settings_url_input")).toHaveCount(0);
  await page.getByTestId("settings_advanced_toggle").click();
  await page.getByTestId("dialog_advanced_cancel").click();
  await expect(page.getByTestId("settings_advanced_toggle")).not.toBeChecked();
  await page.getByTestId("settings_advanced_toggle").click();
  await page.getByTestId("dialog_advanced_confirm").click();
  await addAddress(page, "http://nope.test");
  await expect(page.getByTestId("settings_url_error")).toBeVisible();
  await addAddress(page, "wss://relay.example.test");
  await expect(page.getByTestId("settings_url_list")).toContainText("wss://relay.example.test");
  await expectNoAxeViolations(page);
  await page.getByTestId("settings_url_remove_0").click();
  await expect(page.getByTestId("settings_url_list")).not.toContainText("relay.example.test");
}

/** TURN server: both credentials or neither, the password is never shown again. */
async function checkTurn(page: Page): Promise<void> {
  await page.getByTestId("settings_turn").fill("turn:turn.example.test:3478");
  await page.getByTestId("settings_turn_user").fill("test-only");
  await page.getByTestId("settings_turn_save").click();
  await expect(page.getByTestId("settings_turn_error")).toBeVisible();
  await page.getByTestId("settings_turn_pass").fill("pw");
  await page.getByTestId("settings_turn_save").click();
  await expect(page.getByTestId("settings_turn_pass_saved")).toBeVisible();
  await expect(page.getByTestId("settings_turn_pass")).toHaveValue("");
  await expectNoAxeViolations(page);
  await page.getByTestId("settings_turn_remove").click();
  await expect(page.getByTestId("settings_turn")).toHaveValue("");
}

/** Baby device, paired: sensitivity lives in its settings. */
async function checkSensitivity(page: Page): Promise<void> {
  await page.getByTestId("baby_settings").click();
  await expect(page.getByTestId("settings_sensitivity")).toBeVisible();
  await page.getByTestId("settings_sensitivity").fill("100");
  await expectNoAxeViolations(page);
  await page.getByTestId("settings_back").click();
  await expect(page.getByTestId("baby_status")).toBeVisible();
}

/** Parent device, paired: the connection is read-only while monitoring; stop first to forget it. */
async function checkForget(page: Page): Promise<void> {
  await page.getByTestId("tool_settings").click();
  await expect(page.getByTestId("settings_sensitivity_note")).toBeVisible();
  await expect(page.getByTestId("settings_connections_read_only")).toBeVisible();
  await expect(page.getByTestId("settings_forget")).toHaveCount(0);
  await page.getByTestId("settings_back").click();
  await stopParent(page);
  await page.getByTestId("home_settings").click();
  await page.getByTestId("settings_forget").click();
  await page.getByTestId("dialog_forget_confirm").click();
  await expect(page.getByTestId("role_title")).toBeVisible();
}

test("settings: theme survives a reload, language, addresses, sensitivity, forget", async () => {
  await withDual({}, async (dual) => {
    const page = dual.babyPage;
    await page.goto("/");
    await page.getByTestId("home_settings").click();
    await expect(page.getByTestId("settings_title")).toBeFocused();
    await expectNoAxeViolations(page);

    await checkTheme(page);
    await checkLanguage(page);
    await checkAddresses(page);
    await checkTurn(page);

    await pairWeb(dual);
    await checkSensitivity(page);
    await checkForget(dual.parentPage);
  });
});
