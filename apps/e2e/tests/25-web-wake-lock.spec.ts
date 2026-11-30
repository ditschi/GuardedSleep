import { expect, test } from "@playwright/test";
import {
  noWakeLockStub,
  revokeWakeLocks,
  wakeLockCounts,
  wakeLockStub,
} from "./utils/browser-stubs";
import { stopParent, withPairedDual } from "./utils/dual-test";

/**
 * Screen Wake Lock while monitoring (task 7.1) with a stubbed `navigator.wakeLock`: taken on both
 * devices once they monitor, a warning with a retry when the system takes it away, released on stop.
 */
test("wake lock: held while monitoring, warns when revoked, retried, released on stop", async () => {
  await withPairedDual(
    { stubs: [wakeLockStub] },
    async ({ babyPage: baby, parentPage: parent }) => {
      // Both devices hold exactly one lock and show no warning.
      await expect.poll(() => wakeLockCounts(baby)).toMatchObject({ active: 1 });
      await expect.poll(() => wakeLockCounts(parent)).toMatchObject({ active: 1 });
      await expect(baby.getByTestId("baby_wake_lock")).toBeVisible();
      await expect(baby.getByTestId("wake_lock_warning")).toHaveCount(0);
      await expect(parent.getByTestId("parent_banner_browser_keep_open_lost")).toHaveCount(0);

      // The system takes the parent's lock away: a warning with a button, and the lock comes back.
      await revokeWakeLocks(parent);
      // On the parent it is the keep-open banner of the stack, turned into a warning.
      await expect(parent.getByTestId("parent_banner_browser_keep_open_lost")).toBeVisible();
      await expect.poll(() => wakeLockCounts(parent)).toMatchObject({ active: 0 });
      await parent.getByTestId("parent_banner_browser_keep_open_lost_action").click();
      await expect(parent.getByTestId("parent_banner_browser_keep_open_lost")).toHaveCount(0);
      await expect.poll(() => wakeLockCounts(parent)).toMatchObject({ active: 1 });

      // The baby device's loss reaches the parent as a unit warning notice.
      await revokeWakeLocks(baby);
      await expect(baby.getByTestId("wake_lock_warning")).toBeVisible();
      await expect(baby.getByTestId("baby_wake_lock")).toHaveCount(0);
      await expect(parent.getByTestId("parent_banner_unit_warning_wake_lock_off")).toBeVisible({
        timeout: 30_000,
      });

      // Stopping gives the lock back.
      await stopParent(parent);
      await expect.poll(() => wakeLockCounts(parent)).toMatchObject({ active: 0 });
    },
  );
});

test("wake lock: a browser without the API says so plainly", async () => {
  await withPairedDual({ stubs: [noWakeLockStub] }, async (dual) => {
    await expect(dual.babyPage.getByTestId("wake_lock_warning")).toHaveAttribute(
      "data-state",
      "unsupported",
    );
    await expect(dual.babyPage.getByTestId("wake_lock_retry")).toHaveCount(0);
    await expect(
      dual.parentPage.getByTestId("parent_banner_browser_keep_open_unsupported"),
    ).toBeVisible();
    await expect(
      dual.parentPage.getByTestId("parent_banner_browser_keep_open_unsupported_action"),
    ).toHaveCount(0);
  });
});
