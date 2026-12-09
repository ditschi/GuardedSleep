import { expect, test } from "@playwright/test";
import { withPairedDual } from "./utils/dual-test";

/**
 * `baby-hub-five-parents` 4.6: the join item in the browser parent's More sheet, by id. A real
 * `places_full` run (a web parent as one of five) has no fixture: the web baby is single-parent and
 * the dev server caps a room at one baby and one parent. The notice and the cause line are covered
 * by the Vitest screen tests. The web baby ignores `request_rejoin`; only the item is checked.
 */
test("browser parent: More offers to let another parent device join", async () => {
  await withPairedDual({ timeoutMs: 150_000 }, async (dual) => {
    const page = dual.parentPage;
    await page.getByTestId("parent_overflow").click();
    // spec: link-supervision/mum-lets-grandma-join
    const item = page.getByTestId("parent_let_another_join");
    await expect(item).toBeVisible();
    await item.click();
    // The link stays up: asking changes nothing on a single-parent web baby.
    await expect(page.getByTestId("parent_headline")).toBeVisible();
  });
});
