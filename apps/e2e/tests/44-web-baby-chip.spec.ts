import { expect, test } from "@playwright/test";
import { stopParent, withPairedDual } from "./utils/dual-test";

/**
 * The baby kiosk's parent chip and 160 x 22 bar (`simplify-navigation` slice 5, `connection-status`
 * "Baby status line" and "Baby unit edge indicator"). Selected by test id, never by copy.
 */
test("baby kiosk: green chip above the status line, 160 x 22 bar, orange split after a stop", async () => {
  await withPairedDual({}, async ({ babyPage: baby, parentPage: parent }) => {
    const chip = baby.getByTestId("baby_chip_monitoring");
    await expect(chip).toBeVisible({ timeout: 60_000 });
    const chipBox = await chip.boundingBox();
    const statusBox = await baby.getByTestId("baby_kiosk_status").boundingBox();
    expect((chipBox?.y ?? 0) + (chipBox?.height ?? 0)).toBeLessThanOrEqual(statusBox?.y ?? 0);

    const bar = await baby.getByTestId("baby_kiosk_mark_bar").boundingBox();
    expect(bar?.width).toBeCloseTo(160, 0);
    expect(bar?.height).toBeCloseTo(22, 0);

    // The parent stops on purpose: orange chip and the split bar of the same size.
    await stopParent(parent);
    await expect(baby.getByTestId("baby_chip_not_monitoring")).toBeVisible({ timeout: 60_000 });
    const split = await baby.getByTestId("baby_kiosk_mark_split").boundingBox();
    expect(split?.width).toBeCloseTo(160, 0);
    expect(split?.height).toBeCloseTo(22, 0);
    await expect(baby.getByTestId("baby_kiosk_edge")).toHaveAttribute("data-shape", "split");
  });
});
