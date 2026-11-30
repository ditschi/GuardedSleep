import { expect, test } from "@playwright/test";
import {
  pageGuardStub,
  setHidden,
  shownNotifications,
  skewClock,
  wakeLockStub,
} from "./utils/browser-stubs";
import { stopParent, withPairedDual, type DualSetup } from "./utils/dual-test";
import { expectNoAxeViolations, waitForBarKind, withBanner } from "./utils/web";

/**
 * Background-loss reporting (task 7.3): a notification when the monitoring page is hidden, the
 * leave-page confirmation, the away report on return, the baby device's warnings reaching the
 * parent, and the resume-from-sleep warning (a clock skew stands in for the sleeping laptop).
 */

// A held wake lock keeps its own warnings out of these tests.
const GUARDED: DualSetup = { stubs: [wakeLockStub, pageGuardStub] };

test("hidden parent page: notification, away report on return, no alarm for a short stay", async () => {
  await withPairedDual(GUARDED, async ({ parentPage: parent }) => {
    await expect(parent.getByTestId("parent_banner_browser_away")).toHaveCount(0);

    // Another tab comes to the front: the page says so in a system notification.
    await setHidden(parent, true);
    await expect
      .poll(async () => (await shownNotifications(parent)).map((n) => n.tag))
      .toContain("guardedsleep-hidden");
    const note = (await shownNotifications(parent)).find((n) => n.tag === "guardedsleep-hidden");
    expect(note?.title).toBe("GuardedSleep may stop monitoring");
    expect(note?.closed).toBe(false);

    // Half a minute later the page returns: the notification closes and the report names the time.
    await skewClock(parent, 30_000);
    await setHidden(parent, false);
    await expect
      .poll(
        async () =>
          (await shownNotifications(parent)).find((n) => n.tag === "guardedsleep-hidden")?.closed,
      )
      .toBe(true);
    // On the parent it is the "back from the background" banner of the stack.
    await withBanner(parent, "browser_away", async (card) => {
      await expect(card).toHaveAttribute("data-away", "background");
      await expect(card).toContainText("in the background for");
    });
    await expectNoAxeViolations(parent);
    await withBanner(parent, "browser_away", async () => {
      await parent.getByTestId("parent_banner_browser_away_action").click();
    });
    await expect(parent.getByTestId("parent_banner_browser_away")).toHaveCount(0);

    // A glance of a few seconds is not reported.
    await setHidden(parent, true);
    await setHidden(parent, false);
    await expect(parent.getByTestId("parent_banner_browser_away")).toHaveCount(0);
    await waitForBarKind(parent, "connected");
  });
});

test("hidden baby page: the parent sees the warning, the baby sees the report on return", async () => {
  await withPairedDual(GUARDED, async ({ babyPage: baby, parentPage: parent }) => {
    await setHidden(baby, true);
    await withBanner(parent, "unit_warning_page_hidden", (card) => expect(card).toBeVisible());
    await expect
      .poll(async () => (await shownNotifications(baby)).map((n) => n.tag))
      .toContain("guardedsleep-hidden");

    await skewClock(baby, 30_000);
    await setHidden(baby, false);
    await expect(baby.getByTestId("away_notice")).toHaveAttribute("data-kind", "background");
    await expect(parent.getByTestId("parent_banner_unit_warning_page_hidden")).toHaveCount(0, {
      timeout: 30_000,
    });
  });
});

test("resume from sleep: both pages warn, the parent is told about the baby device", async () => {
  await withPairedDual(GUARDED, async ({ babyPage: baby, parentPage: parent }) => {
    // The baby laptop sleeps for 20 minutes; its next timer finds the clock far ahead.
    await skewClock(baby, 20 * 60_000);
    const away = baby.getByTestId("away_notice");
    await expect(away).toHaveAttribute("data-kind", "sleep", { timeout: 15_000 });
    await expect(away).toContainText("device was asleep for 20 min");
    await withBanner(parent, "unit_warning_resumed_from_sleep", (card) =>
      expect(card).toBeVisible(),
    );

    // The parent laptop sleeps too: the core gets the time and the link recovers or escalates by
    // itself; the page only says it was asleep.
    await skewClock(parent, 20 * 60_000);
    await withBanner(
      parent,
      "browser_away",
      (card) => expect(card).toHaveAttribute("data-away", "sleep"),
      15_000,
    );
  });
});

test("leaving the page while monitoring asks for a confirmation", async () => {
  await withPairedDual({ ...GUARDED, timeoutMs: 120_000 }, async ({ parentPage: parent }) => {
    const dialogs: string[] = [];
    parent.on("dialog", (dialog) => {
      dialogs.push(dialog.type());
      void dialog.dismiss();
    });
    // The event itself is cancelable only while monitoring.
    const prevented = await parent.evaluate(() => {
      const event = new Event("beforeunload", { cancelable: true });
      window.dispatchEvent(event);
      return event.defaultPrevented;
    });
    expect(prevented).toBe(true);
    // A real navigation away raises the browser's own confirmation; dismissing it stays.
    await parent.goto("about:blank").catch(() => undefined);
    expect(dialogs).toContain("beforeunload");
    await expect(parent.getByTestId("parent_headline")).toBeVisible();

    // After stopping, nothing holds the page back.
    await stopParent(parent);
    await expect(parent.getByTestId("role_title")).toBeVisible();
    const preventedAfterStop = await parent.evaluate(() => {
      const event = new Event("beforeunload", { cancelable: true });
      window.dispatchEvent(event);
      return event.defaultPrevented;
    });
    expect(preventedAfterStop).toBe(false);
  });
});
