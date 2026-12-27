import { expect, test, type Page } from "@playwright/test";
import { PULSES, stopBaby, stopParent, withDual, withPairedDual } from "./utils/dual-test";
import { pairWeb, expectNoAxeViolations, waitForBarKind } from "./utils/web";

/** Noise alert (S10) and link alarm (S11) in the page (task 6.2). */

const awayStub = (): void => {
  // The user is in another window: the page has no focus, so a notification is due.
  document.hasFocus = () => false;
  const shown: Array<{ title: string }> = [];
  (window as unknown as { __shown: typeof shown }).__shown = shown;
  class FakeNotification {
    static permission = "granted";
    static requestPermission = () => Promise.resolve("granted");
    constructor(title: string) {
      shown.push({ title });
    }
    close(): void {}
  }
  (window as unknown as { Notification: unknown }).Notification = FakeNotification;
};

// A desktop window: the alert fills it (no page left or right of it), and the monitor's status bar
// sits in the same column as the content below.
test("wide window: the alert fills the screen, the monitor bar lines up with its content", async () => {
  await withDual({ baby: PULSES }, async (dual) => {
    const parent = dual.parentPage;
    await parent.setViewportSize({ width: 1400, height: 900 });
    await pairWeb(dual);
    await expect(parent.getByTestId("alert_title")).toBeVisible({ timeout: 90_000 });
    const strip = await parent.getByTestId("alert_strip").boundingBox();
    expect(strip?.x).toBe(0);
    expect(strip?.width).toBe(1400);

    await parent.getByTestId("alert_pause_button").click();
    await expect(parent.getByTestId("parent_headline")).toBeVisible();
    const bar = await parent.getByTestId("parent_bar").boundingBox();
    const headline = await parent.getByTestId("parent_headline").boundingBox();
    // The headline carries a small inner padding of its own.
    expect(Math.abs((headline?.x ?? 0) - (bar?.x ?? 99))).toBeLessThanOrEqual(8);
    // From 960 px the monitor has two columns in a content area of at most 60rem (`web-client`
    // "Two-column monitor in a wide window"); the bar spans that area, not the window.
    expect(bar?.width).toBeLessThanOrEqual(960);
  });
});

test("noise alert: full screen, flashing title, notification, pause", async () => {
  await withDual({ baby: PULSES }, async (dual) => {
    await dual.parentPage.addInitScript(awayStub);
    await pairWeb(dual);
    const parent = dual.parentPage;
    await expect(parent.getByTestId("alert_title")).toBeVisible({ timeout: 90_000 });
    await expect(parent.getByTestId("alert_pause_button")).toBeVisible();
    await expect(parent.getByTestId("alert_listen")).toBeVisible();
    await expect(parent.getByTestId("parent_headline")).toHaveCount(0);
    await expect.poll(() => parent.title()).toBe("Sound detected");
    await expect
      .poll(() =>
        parent.evaluate(() => (window as unknown as { __shown: unknown[] }).__shown.length),
      )
      .toBeGreaterThan(0);
    await expectNoAxeViolations(parent);

    await parent.getByTestId("alert_pause_button").click();
    await expect(parent.getByTestId("parent_headline")).toBeVisible();
    await expect.poll(() => parent.title()).not.toBe("Sound detected");
  });
});

// Digital silence, and a 50 ms blip that is shorter than the hold time: neither is an alert.
for (const [fixture, what] of [
  ["silence-30s.wav", "silence"],
  ["blip-50ms.wav", "a short blip"],
] as const) {
  test(`${what} never raises the noise alert`, async () => {
    await withPairedDual({ baby: fixture, timeoutMs: 120_000 }, async ({ parentPage: parent }) => {
      await parent.waitForTimeout(12_000);
      await expect(parent.getByTestId("alert_title")).toHaveCount(0);
      await expect(parent.getByTestId("parent_headline")).toBeVisible();
    });
  });
}

/** The link alarm is up with its button: check it for accessibility, then press the button. */
async function answerLinkAlarm(parent: Page, buttonId: string, timeout?: number): Promise<void> {
  await expect(parent.getByTestId("link_alarm_title")).toBeVisible({ timeout });
  await expect(parent.getByTestId(buttonId)).toBeVisible();
  await expectNoAxeViolations(parent);
  await parent.getByTestId(buttonId).click();
}

test("link alarm: baby device stopped, then connection lost", async () => {
  await withPairedDual({ timeoutMs: 240_000 }, async (dual) => {
    const parent = dual.parentPage;

    await stopBaby(dual.babyPage);
    await answerLinkAlarm(parent, "link_alarm_ok", 30_000);
    await waitForBarKind(parent, "baby_stopped", 10_000);

    // Pair again, then drop the baby page without a goodbye: the core escalates by itself.
    await stopParent(parent);
    await dual.babyPage.close();
    const baby2 = await dual.baby.newPage();
    dual.babyPage = baby2;
    await pairWeb(dual);
    await baby2.close();

    await answerLinkAlarm(parent, "link_alarm_ack", 150_000);
    // "I'm checking" does not close the alert: it stays red as "Alarm paused" until the link is back.
    await expect(parent.getByTestId("link_alarm_ack")).toHaveCount(0);
    await expect(parent.getByTestId("alert_label")).toBeVisible();
  });
});
