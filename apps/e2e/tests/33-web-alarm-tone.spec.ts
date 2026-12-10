import { expect, test, type Page } from "@playwright/test";
import { withPairedDual } from "./utils/dual-test";
import { expectNoAxeViolations } from "./utils/web";

/**
 * Connection alarm tone (`add-connection-alarm-tone` 3.2): the parent picks a tone in
 * Settings > Alerts, the choice is stored next to the theme setting, and a preview plays after the
 * click that unlocks the sound (the sound gate). Select by test id, never by copy.
 */
/** Opens the picker from Settings: the row shows the default; the baby device has no such row. */
async function openPicker(page: Page): Promise<void> {
  await page.getByTestId("settings_gear").click();
  await expect(page.getByTestId("settings_alarm_tone_name")).toBeVisible();
  await page.getByTestId("settings_alarm_tone").click();
  await expect(page.getByTestId("alarm_tone_picker")).toBeVisible();
  await expect(page.getByTestId("alarm_tone_title")).toBeFocused();
  await expect(page.getByTestId("alarm_tone_classic")).toBeChecked();
  await expect(page.getByTestId("alarm_tone_tag_low")).toBeVisible();
  await expect(page.getByTestId("alarm_tone_hint")).toBeVisible();
  await expectNoAxeViolations(page);
}

/** Choosing: stored next to the theme. */
async function chooseBeacon(page: Page): Promise<void> {
  await page.getByTestId("alarm_tone_beacon").check();
  await expect(page.getByTestId("alarm_tone_beacon")).toBeChecked();
  expect(await page.evaluate(() => localStorage.getItem("guardedsleep.alarmTone"))).toBe("beacon");
}

/** Preview: the click is the gesture that unlocks the sound; the button turns into Stop. */
async function previewBeacon(page: Page): Promise<void> {
  const preview = page.getByTestId("alarm_tone_preview_beacon");
  await expect(preview).toHaveAttribute("aria-pressed", "false");
  await preview.click();
  await expect(preview).toHaveAttribute("aria-pressed", "true");
  await preview.click();
  await expect(preview).toHaveAttribute("aria-pressed", "false");
}

/** Test: full volume, with a Stop that ends it. */
async function testBeacon(page: Page): Promise<void> {
  await expect(page.getByTestId("alarm_tone_test_warning")).toBeVisible();
  await page.getByTestId("alarm_tone_test").click();
  await expect(page.getByTestId("alarm_tone_test_stop")).toBeVisible();
  await page.getByTestId("alarm_tone_test_stop").click();
  await expect(page.getByTestId("alarm_tone_test")).toBeVisible();
}

test("alarm tone: pick a tone, then preview and test it after the sound gate", async () => {
  await withPairedDual({}, async ({ parentPage: page }) => {
    await openPicker(page);
    await chooseBeacon(page);
    await previewBeacon(page);
    await testBeacon(page);

    await page.getByTestId("alarm_tone_back").click();
    await expect(page.getByTestId("settings_alarm_tone")).toBeVisible();
  });
});
