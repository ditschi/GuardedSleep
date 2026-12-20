import { expect, test } from "@playwright/test";
import { PULSES, withDual } from "./utils/dual-test";
import { expectNoAxeViolations, pairWeb, withBanner } from "./utils/web";

/** Quiet from the alert, the chip, +10 min and the chip tap (one-quiet-rule slice 1, red). */

test("Quiet from the alert, extend, end with the chip", async () => {
  await withDual({ baby: PULSES }, async (dual) => {
    await pairWeb(dual);
    const parent = dual.parentPage;
    await expect(parent.getByTestId("alert_title")).toBeVisible({ timeout: 90_000 });

    // spec: parent-alerts/quiet-during-a-running-alert
    await expect(parent.getByTestId("alert_pause_button")).toBeVisible();
    await expectNoAxeViolations(parent);
    await parent.getByTestId("alert_pause_button").click();
    await expect(parent.getByTestId("alert_title")).toHaveCount(0);

    // spec: parent-alerts/quiet-with-no-alert-running
    const banner = parent.getByTestId("pause_banner");
    await expect(parent.getByTestId("status_line")).toContainText("Quiet until");
    // spec: parent-alerts/tap-starts-quiet-for-10-minutes
    await expect(parent.getByTestId("pause_undo_button")).toHaveCount(0);
    await expect(parent.getByTestId("pause_duration_30")).toHaveCount(0);
    await expectNoAxeViolations(parent);

    // spec: parent-alerts/extending-quiet-is-capped-at-30-minutes-remaining
    await withBanner(parent, "paused", (card) => card.getByTestId("quiet_extend_button").click());
    await expect(parent.getByTestId("status_line")).toContainText("Quiet until");

    // spec: parent-alerts/a-tap-on-the-quiet-chip-ends-quiet
    await withBanner(parent, "paused", (card) => card.getByTestId("quiet_chip").click());
    await expect(banner).toHaveCount(0);
    // The pulsing baby keeps crying: a new alert may be running at once, and then the status line replaces the note.
    const note = parent.getByTestId("pause_ended_note");
    await expect(note.or(parent.getByTestId("status_line"))).toBeVisible();
    if (await note.isVisible()) await expect(note).toHaveText("Watching.");
  });
});
