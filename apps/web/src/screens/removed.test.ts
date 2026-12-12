import { fireEvent, screen, waitFor } from "@testing-library/svelte";
import { describe, expect, it } from "vitest";
import { open, parentController, resetScreenAfterEach } from "../test/screen-fixtures";

resetScreenAfterEach();

describe("removed card", () => {
  // spec: parent-manager/delivered
  it("shows the card instead of the monitor without a device name; OK goes to Home", async () => {
    const c = parentController();
    c.parent.update((p) => ({ ...p, removed: true }));
    open("/parent", c);
    expect(await screen.findByTestId("parent_removed_screen")).toBeTruthy();
    expect(screen.getByTestId("parent_removed_text").textContent).toContain(
      "This device was removed from the baby device.",
    );
    expect(screen.queryByTestId("parent_headline")).toBeNull();
    await fireEvent.click(screen.getByTestId("parent_removed_ok"));
    expect(c.calls).toContainEqual(["acknowledgeRemoved"]);
    await waitFor(() => expect(window.location.pathname).toBe("/"));
  });
});
