import { describe, it } from "vitest";
import {
  expectNoticeThenOkGoesHome,
  parentController,
  resetScreenAfterEach,
} from "../test/screen-fixtures";

resetScreenAfterEach();

describe("removed card", () => {
  // spec: parent-manager/delivered
  it("shows the card instead of the monitor without a device name; OK goes to Home", async () => {
    const c = parentController();
    c.parent.update((p) => ({ ...p, removed: true }));
    await expectNoticeThenOkGoesHome(c, {
      id: "parent_removed",
      text: "This device was removed from the baby device.",
      call: "acknowledgeRemoved",
    });
  });
});
