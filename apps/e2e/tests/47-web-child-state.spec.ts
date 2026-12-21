import { expect, test } from "@playwright/test";
import { withDual } from "./utils/dual-test";
import { pairWeb, withBanner } from "./utils/web";

/**
 * A web parent follows the child state (`one-quiet-rule` slice 7): Quiet and Listen as before, the
 * other parent's state with "Alerts on" and the end lines are shown, and the page never offers to
 * start or stay. Selected by test id, never by copy. A second parent device cannot join a web
 * baby, so the other parent's lines are covered at the model seam
 * (`parent-model-child-state.test.ts`, `status-line.test.ts`).
 */
// spec: parent-alerts/a-web-parent-follows-the-state
test("the web parent offers Quiet and Listen but neither going nor staying", async () => {
  await withDual({}, async (dual) => {
    await pairWeb(dual);
    const parent = dual.parentPage;

    await expect(parent.getByTestId("alert_pause_button")).toBeVisible();
    await expect(parent.getByTestId("parent_listen")).toBeVisible();
    await expect(parent.getByTestId("child_go_action")).toHaveCount(0);
    await expect(parent.getByTestId("child_state_stay")).toHaveCount(0);
    await expect(parent.getByTestId("other_child_state")).toHaveCount(0);

    await parent.getByTestId("alert_pause_button").click();
    await expect(parent.getByTestId("status_line")).toContainText("Quiet until");
    await withBanner(parent, "paused", (card) => card.getByTestId("quiet_chip").click());
    await expect(parent.getByTestId("pause_ended_note")).toBeVisible();

    await parent.getByTestId("parent_listen").click();
    await expect(parent.getByTestId("listen_line")).toBeVisible();
    await parent.getByTestId("listen_stop_button").click();
    await expect(parent.getByTestId("listen_line")).toHaveCount(0);
  });
});
