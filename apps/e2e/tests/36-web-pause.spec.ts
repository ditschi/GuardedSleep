import { expect, test } from "@playwright/test";
import { PULSES, withDual } from "./utils/dual-test";
import { expectNoAxeViolations, pairWeb, withBanner } from "./utils/web";

/** Quiet from the alert, and from the monitor with +10 min and the chip (one-quiet-rule slice 1). */

test("Quiet from a running alert shows its line and offers no choice", async () => {
  await withDual({ baby: PULSES }, async (dual) => {
    await pairWeb(dual);
    const parent = dual.parentPage;
    await expect(parent.getByTestId("alert_title")).toBeVisible({ timeout: 90_000 });

    // spec: parent-alerts/quiet-during-a-running-alert
    await expect(parent.getByTestId("alert_pause_button")).toBeVisible();
    await expectNoAxeViolations(parent);
    await parent.getByTestId("alert_pause_button").click();
    await expect(parent.getByTestId("alert_title")).toHaveCount(0);

    // spec: parent-alerts/tap-starts-quiet-for-10-minutes
    await expect(parent.getByTestId("status_line")).toContainText("Quiet until");
    await expect(parent.getByTestId("pause_undo_button")).toHaveCount(0);
    await expect(parent.getByTestId("pause_duration_30")).toHaveCount(0);
    await expectNoAxeViolations(parent);
  });
});

// A quiet baby: no noise event runs, so ending Quiet leaves nothing to alert about.
test("Quiet from the monitor, extend, end with the chip", async () => {
  await withDual({}, async (dual) => {
    await pairWeb(dual);
    const parent = dual.parentPage;

    // spec: parent-alerts/quiet-with-no-alert-running
    await parent.getByTestId("alert_pause_button").click();
    const banner = parent.getByTestId("pause_banner");
    // The banner ranks below the keep-awake warning (`banners.ts`), so it may sit in "+N more".
    await withBanner(parent, "paused", (card) => expect(card).toBeVisible());
    await expect(parent.getByTestId("status_line")).toContainText("Quiet until");

    // spec: parent-alerts/extending-quiet-is-capped-at-30-minutes-remaining
    await withBanner(parent, "paused", (card) => card.getByTestId("quiet_extend_button").click());
    await expect(parent.getByTestId("status_line")).toContainText("Quiet until");

    // spec: parent-alerts/a-tap-on-the-quiet-chip-ends-quiet
    await withBanner(parent, "paused", (card) => card.getByTestId("quiet_chip").click());
    await expect(banner).toHaveCount(0);
    await expect(parent.getByTestId("pause_ended_note")).toBeVisible();
  });
});
