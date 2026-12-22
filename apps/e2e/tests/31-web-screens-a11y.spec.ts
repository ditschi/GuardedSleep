import { expect, test, type Page } from "@playwright/test";
import type { DualContexts } from "./utils/dual-context";
import { PULSES, stopBaby, withDual, withPairedDual } from "./utils/dual-test";
import { checkScreen, fitProblems, NARROW_VIEWPORT } from "./utils/layout";
import { rtcTrackerStub, closePeerConnections } from "./utils/rtc";
import {
  expectConnected,
  pairWeb,
  pasteCode,
  showCode,
  submitPastedCode,
  withBanner,
} from "./utils/web";

/**
 * Every screen of the web client is checked twice (task 8.2): axe for accessibility, and a
 * text-overflow check at 320 px width with text at 200 % (`utils/layout.ts`: no sideways page
 * scroll, nothing cut off, nothing pushed out of reach). Dialogs and sheets count as screens.
 * The role, pairing, monitoring, alert, link alarm, black screen and settings screens of both devices
 * are walked through in a few sessions, because most of them need a live pairing.
 */

async function openAndCheck(page: Page, openId: string, shownId: string, screen: string) {
  await page.getByTestId(openId).click();
  await expect(page.getByTestId(shownId)).toBeVisible();
  await checkScreen(page, screen);
}

test("the overflow check finds what it is meant to find", async () => {
  await withDual({ timeoutMs: 90_000 }, async ({ babyPage: page }) => {
    await page.goto("/");
    await page.setViewportSize(NARROW_VIEWPORT);
    // The elements below go into <main>; on a cold first load it may not be rendered yet, and an
    // empty page would pass the first check and leave nothing to find (CI run 48762542433).
    await expect(page.locator("main")).toBeVisible();
    expect(await fitProblems(page), "the role screen fits").toEqual([]);

    await page.evaluate(() => {
      const wide = document.createElement("p");
      wide.textContent = "far too wide for a phone";
      wide.style.cssText = "width:600px;white-space:nowrap";
      const clipped = document.createElement("p");
      clipped.textContent = "a long sentence that is cut off by its own box";
      clipped.style.cssText = "width:40px;overflow:hidden;white-space:nowrap";
      const fixed = document.createElement("p");
      fixed.textContent = "stuck below the screen";
      fixed.style.cssText = "position:fixed;top:900px;left:0";
      document.querySelector("main")?.append(wide, clipped, fixed);
    });
    const problems = (await fitProblems(page)).join("\n");
    expect(problems).toContain("page scrolls sideways");
    expect(problems).toContain("far too wide");
    expect(problems).toContain("clips its text sideways");
    expect(problems).toContain("lies outside the screen in a fixed layer");
  });
});

// Every screen again in German and Arabic (right-to-left): the browser language picks the locale,
// so the whole flow runs in it. Overflow and axe only, no screenshots (expand-locales task 5.2).
const LANGUAGES = [
  { tag: "en", dir: "ltr" },
  { tag: "de", dir: "ltr" },
  { tag: "ar", dir: "rtl" },
] as const;

type Language = (typeof LANGUAGES)[number];

/** The start screen and settings, before any pairing. */
async function walkStartAndSettings(baby: Page, lang: Language): Promise<void> {
  await baby.goto("/");
  await expect(baby.getByTestId("role_title")).toBeVisible();
  await expect(baby.locator("html")).toHaveAttribute("lang", lang.tag);
  await expect(baby.locator("html")).toHaveAttribute("dir", lang.dir);
  await checkScreen(baby, "role");

  await openAndCheck(baby, "settings_gear", "settings_title", "settings");
  await openAndCheck(
    baby,
    "settings_row_advanced",
    "dialog_advanced",
    "settings: advanced addresses warning",
  );
  await openAndCheck(
    baby,
    "advanced_warning_continue",
    "settings_url_input",
    "settings: advanced addresses",
  );
  await baby.getByTestId("settings_back").click();
  await baby.getByTestId("settings_back").click();
}

/** The pairing screens of both devices, ending with both connected. */
async function walkPairing(dual: DualContexts): Promise<void> {
  const { babyPage: baby, parentPage: parent } = dual;
  const code = await showCode(baby);
  await expect(baby.getByTestId("baby_pair_qr")).toBeVisible();
  await checkScreen(baby, "baby pairing");

  await parent.goto("/");
  await parent.getByTestId("role_parent").click();
  await expect(parent.getByTestId("parent_pair_title")).toBeVisible();
  await checkScreen(parent, "parent pairing");
  await submitPastedCode(parent, "hello world");
  await expect(parent.getByTestId("parent_pair_error")).toBeVisible();
  await checkScreen(parent, "parent pairing: not our code");

  await pasteCode(parent, code);
  await expectConnected(dual);
}

/** Opens a black screen, taps once for the status, checks both states and closes it. */
async function walkBlackScreen(page: Page, openId: string, name: string): Promise<void> {
  await openAndCheck(page, openId, "black_screen", `${name}: black screen`);
  await page.getByTestId("black_screen_tap").click();
  await expect(page.getByTestId("black_screen_status")).toBeVisible();
  await expect(page.getByTestId("black_screen")).toHaveCSS("opacity", "1");
  await checkScreen(page, `${name}: black screen with status`);
}

async function walkBabyMonitoring(baby: Page): Promise<void> {
  await checkScreen(baby, "baby monitoring");
  await openAndCheck(baby, "baby_stop", "dialog_stop", "baby: stop dialog");
  await baby.getByTestId("dialog_stop_cancel").click();
  await openAndCheck(baby, "settings_gear", "settings_row_detection", "baby: settings");
  await openAndCheck(baby, "settings_row_detection", "settings_sensitivity", "baby: detection");
  await baby.getByTestId("settings_back").click();
  await baby.getByTestId("settings_back").click();
  await walkBlackScreen(baby, "baby_black_open", "baby");
  await baby.getByTestId("black_screen_tap").click();
}

/** The parent's pause: one tap on the tile, the banner with its controls, then the pause ends. */
async function walkPause(parent: Page): Promise<void> {
  await parent.getByTestId("alert_pause_button").click();
  // The banner may be folded behind "+N more" when other notices show; the tile always says it.
  await expect(parent.locator("[data-testid=alert_pause_button][data-paused]")).toBeVisible();
  await withBanner(parent, "paused", (card) =>
    expect(card.getByTestId("quiet_chip")).toBeVisible(),
  );
  await checkScreen(parent, "parent monitoring while paused");
  // Folded behind "+N more" the end button is only reachable inside the list, which closes after.
  await withBanner(parent, "paused", (card) => card.getByTestId("quiet_chip").click());
  await expect(parent.getByTestId("pause_banner")).toHaveCount(0);
}

/** The More and test alert sheets, and the settings screen while monitoring. */
async function walkParentSheets(parent: Page): Promise<void> {
  await openAndCheck(parent, "parent_overflow", "sheet_more", "parent: more sheet");
  await parent.keyboard.press("Escape");
  await expect(parent.getByTestId("sheet_more")).toBeHidden();
  await parent.getByTestId("settings_gear").click();
  await checkScreen(parent, "parent: settings");
  await parent.getByTestId("settings_row_alerts").click();
  await expect(parent.getByTestId("settings_sensitivity_note")).toBeVisible();
  await checkScreen(parent, "parent: alerts");
  // The test alert has one entry here; it returns to the monitor with the sheet open.
  await openAndCheck(parent, "settings_test_alert", "sheet_probe_run", "parent: test alert sheet");
  await parent.keyboard.press("Escape");
  await expect(parent.getByTestId("sheet_probe_run")).toBeHidden();
}

async function walkParentMonitoring(parent: Page): Promise<void> {
  await expect(parent.getByTestId("parent_headline")).toBeVisible();
  await checkScreen(parent, "parent monitoring");
  await walkPause(parent);
  await walkParentSheets(parent);
  await walkBlackScreen(parent, "parent_black_open", "parent");
  await parent.keyboard.press("Escape");
}

/** The stop dialog of the parent. */
async function walkParentStopDialog(parent: Page): Promise<void> {
  await parent.getByTestId("parent_stop").click();
  await expect(parent.getByTestId("dialog_stop")).toBeVisible();
  // The status bar stays visible at the top of the sheet while the page behind is inert.
  await expect(parent.getByTestId("dialog_stop").getByTestId("sheet_status_bar")).toBeVisible();
  await checkScreen(parent, "parent: stop dialog");
}

for (const lang of LANGUAGES) {
  const suffix = lang.tag === "en" ? "" : ` [${lang.tag}]`;

  test(`start, settings, pairing, monitoring and black screens of both devices${suffix}`, async () => {
    await withDual({ locale: lang.tag, timeoutMs: 240_000 }, async (dual) => {
      await walkStartAndSettings(dual.babyPage, lang);
      await walkPairing(dual);
      await walkBabyMonitoring(dual.babyPage);
      await walkParentMonitoring(dual.parentPage);
      await walkParentStopDialog(dual.parentPage);
    });
  });

  test(`noise alert screen${suffix}`, async () => {
    await withPairedDual({ locale: lang.tag, baby: PULSES }, async ({ parentPage: parent }) => {
      await expect(parent.getByTestId("alert_title")).toBeVisible({ timeout: 90_000 });
      await checkScreen(parent, "parent: noise alert");
    });
  });

  test(`link alarm screens: baby device stopped, and connection lost${suffix}`, async () => {
    const setup = { locale: lang.tag, timeoutMs: 300_000, stubs: [rtcTrackerStub] };
    await withPairedDual(setup, async (dual) => {
      const parent = dual.parentPage;

      // The baby device stops on purpose.
      await stopBaby(dual.babyPage);
      await expect(parent.getByTestId("link_alarm_title")).toBeVisible({ timeout: 30_000 });
      await checkScreen(parent, "parent: link alarm, baby device stopped");
      // "OK, stop here too" acknowledges the deliberate stop through the core and ends monitoring.
      await parent.getByTestId("link_alarm_stop_here").click();
      await expect(parent.getByTestId("role_title")).toBeVisible();

      // Pair again and lose the connection: the parent goes offline.
      await pairWeb(dual);
      await dual.parent.setOffline(true);
      await closePeerConnections(parent);
      await expect(parent.getByTestId("parent_link_alarm")).toBeVisible({ timeout: 120_000 });
      await checkScreen(parent, "parent: link alarm, connection lost");
      // The counter is read in words when focused and is never a live region.
      const counter = parent.getByTestId("link_alarm_since");
      await expect(counter).not.toHaveAttribute("aria-live", /.+/);
      await expect(counter.locator("[aria-live]")).toHaveCount(0);
      await dual.parent.setOffline(false);
    });
  });
}
