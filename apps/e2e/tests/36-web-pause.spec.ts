import { expect, test } from "@playwright/test";
import { PULSES, withDual } from "./utils/dual-test";
import { expectNoAxeViolations, pairWeb, withBanner } from "./utils/web";

/** Pause from the alert, banner, end the pause (rework-noise-alerting 6.1, red). */

test("pause from the alert, banner, end pause", async () => {
  await withDual({ baby: PULSES }, async (dual) => {
    await pairWeb(dual);
    const parent = dual.parentPage;
    await expect(parent.getByTestId("alert_title")).toBeVisible({ timeout: 90_000 });

    // spec: parent-alerts/pause-from-a-running-alert
    await expect(parent.getByTestId("alert_pause_button")).toBeVisible();
    await expectNoAxeViolations(parent);
    await parent.getByTestId("alert_pause_button").click();
    await expect(parent.getByTestId("alert_title")).toHaveCount(0);

    // spec: parent-alerts/monitor-view-during-a-pause
    // spec: parent-alerts/banner-sentence-names-the-time
    const banner = parent.getByTestId("pause_banner");
    // The pause banner ranks last, so it may sit behind "+N more"; withBanner opens the list.
    await withBanner(parent, "paused", (card) => expect(card).toContainText("Paused until"));
    // The core offers no Undo for a pause started from a running alert.
    await expect(parent.getByTestId("pause_undo_button")).toHaveCount(0);
    await expectNoAxeViolations(parent);

    // Noise during the pause is shown, not alarmed.
    await withBanner(
      parent,
      "paused",
      (card) => expect(card.getByTestId("pause_noise_indicator")).toBeVisible(),
      90_000,
    );
    await expect(parent.getByTestId("alert_title")).toHaveCount(0);

    // spec: parent-alerts/banner-ends-the-pause
    await withBanner(parent, "paused", (card) => card.getByTestId("pause_end_button").click());
    await expect(banner).toHaveCount(0);
    await expect(parent.getByTestId("parent_headline")).toBeVisible();
  });
});
