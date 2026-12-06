import { expect, test } from "@playwright/test";
import { PULSES, withDual } from "./utils/dual-test";
import { expectNoAxeViolations, pairWeb } from "./utils/web";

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
    await expect(banner).toBeVisible();
    await expect(banner).toContainText("Paused until");
    await expect(parent.getByTestId("pause_undo_button")).toBeVisible();
    await expectNoAxeViolations(parent);

    // Noise during the pause is shown, not alarmed.
    await expect(parent.getByTestId("pause_noise_indicator")).toBeVisible({ timeout: 60_000 });
    await expect(parent.getByTestId("alert_title")).toHaveCount(0);

    await parent.getByTestId("pause_end_button").click();
    await expect(banner).toHaveCount(0);
    await expect(parent.getByTestId("parent_headline")).toBeVisible();
  });
});
