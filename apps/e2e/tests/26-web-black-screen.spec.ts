import { expect, test, type Page } from "@playwright/test";
import type { DualContexts } from "./utils/dual-context";
import { stopBaby, withDual, withPairedDual } from "./utils/dual-test";
import { expectNoAxeViolations, pairWeb } from "./utils/web";

/** Black screen on both devices (task 7.2). */

const dotAnimation = (page: Page): Promise<string> =>
  page
    .locator(".gs-black__dot")
    .evaluate((el) => getComputedStyle(el).animationName)
    .catch(() => "");

async function expectBlackFullScreen(page: Page): Promise<void> {
  const box = await page.getByTestId("black_screen").boundingBox();
  const size = page.viewportSize();
  expect(box?.width).toBe(size?.width);
  expect(box?.height).toBe(size?.height);
  const colors = await page
    .getByTestId("black_screen")
    .evaluate((el) => getComputedStyle(el).backgroundColor);
  expect(colors).toBe("rgb(0, 0, 0)");
}

/** Both devices with the button that opens their black screen. */
const monitors = (dual: DualContexts) =>
  [
    [dual.babyPage, "baby_black_open"],
    [dual.parentPage, "parent_black_open"],
  ] as const;

/** Opens the black screen with `openId` and waits until it shows. */
async function openBlackScreen(page: Page, openId: string): Promise<void> {
  await page.getByTestId(openId).click();
  await expect(page.getByTestId("black_screen")).toBeVisible();
}

test("black screen: dark and full screen, first tap shows status, second tap closes", async () => {
  await withPairedDual({}, async (dual) => {
    for (const [page, openId] of monitors(dual)) {
      await openBlackScreen(page, openId);
      await expectBlackFullScreen(page);
      await expect(page.getByTestId("black_screen_status")).toHaveCount(0);
      // The dot drifts (an animation is running) while motion is allowed.
      expect(await dotAnimation(page)).toBe("gs-black-drift");
      await expectNoAxeViolations(page);

      // First tap: the status, with the way out. Second tap: back to the monitor.
      await page.getByTestId("black_screen_tap").click();
      await expect(page.getByTestId("black_screen_status")).toContainText("Still monitoring");
      await expect(page.getByTestId("black_screen_status")).toContainText("Tap again to close");
      // axe measures contrast with the computed opacity, so wait for the fade-in to finish.
      await expect(page.getByTestId("black_screen")).toHaveCSS("opacity", "1");
      await expectNoAxeViolations(page);
      await page.getByTestId("black_screen_tap").click();
      await expect(page.getByTestId("black_screen")).toBeHidden();
      await expect(page.getByTestId(openId)).toBeFocused();
    }

    // The status goes away by itself and Escape leaves the black screen.
    await openBlackScreen(dual.parentPage, "parent_black_open");
    await dual.parentPage.getByTestId("black_screen_tap").click();
    await expect(dual.parentPage.getByTestId("black_screen_status")).toBeVisible();
    await expect(dual.parentPage.getByTestId("black_screen_status")).toHaveCount(0, {
      timeout: 15_000,
    });
    await dual.parentPage.keyboard.press("Escape");
    await expect(dual.parentPage.getByTestId("black_screen")).toBeHidden();
  });
});

test("black screen: the dot stands still when the user prefers reduced motion", async () => {
  await withDual({}, async (dual) => {
    await dual.babyPage.emulateMedia({ reducedMotion: "reduce" });
    await dual.parentPage.emulateMedia({ reducedMotion: "reduce" });
    await pairWeb(dual);
    for (const [page, openId] of monitors(dual)) {
      await openBlackScreen(page, openId);
      expect(await dotAnimation(page)).toBe("none");
      await page.keyboard.press("Escape");
    }
  });
});

test("black screen: a parent alert replaces it at once", async () => {
  await withPairedDual({}, async (dual) => {
    const parent = dual.parentPage;
    await openBlackScreen(parent, "parent_black_open");
    // The baby device stops: the link alarm takes over the whole screen.
    await stopBaby(dual.babyPage);
    await expect(parent.getByTestId("link_alarm_title")).toBeVisible({ timeout: 30_000 });
    await expect(parent.getByTestId("black_screen")).toHaveCount(0);
    await parent.getByTestId("link_alarm_ok").click();
    await expect(parent.getByTestId("parent_headline")).toBeVisible();
    await expect(parent.getByTestId("black_screen")).toBeHidden();
  });
});
