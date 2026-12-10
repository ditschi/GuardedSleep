import { fireEvent, screen, waitFor, within } from "@testing-library/svelte";
import { beforeEach, describe, expect, it } from "vitest";
import { type LinkUi } from "../lib/contract";
import { type FakeController } from "../lib/contract/fake-controller";
import {
  link,
  open,
  parentController,
  parentLinkDown,
  resetScreenAfterEach,
} from "../test/screen-fixtures";
import { elapsedAt } from "../lib/time";

resetScreenAfterEach();

describe("status bar per stage", () => {
  let c: FakeController;
  beforeEach(() => {
    c = parentController();
    c.app.update((s) => ({ ...s, peerName: "Nursery" }));
  });

  const table: Array<[Partial<LinkUi>, string, string, string]> = [
    [{ phase: "connecting", level: 0 }, "info", "connecting", "Connecting · Nursery"],
    [{ phase: "reconnecting", level: 0 }, "info", "reconnecting", "Reconnecting · Nursery"],
    // First connection not answered: orange at 25 s while connecting, not blue.
    [{ phase: "connecting", level: 1 }, "orange", "not_connected_yet", "Not connected yet"],
    [{ phase: "reconnecting", level: 1 }, "orange", "cant_reach", "Can't reach · Nursery"],
    [{ phase: "reconnecting", level: 2 }, "bad", "no_connection", "No connection · Nursery"],
    [{ phase: "peer_stopped" }, "neutral", "baby_stopped", "Stopped · Nursery"],
  ];
  it.each(table)("%j is %s (%s)", async (over, tone, kind, text) => {
    open("/settings", c);
    c.parent.update((p) => ({
      ...p,
      link: link({ ...over, downSinceElapsedMs: elapsedAt(Date.now() - 25_000) }),
    }));
    const bar = await screen.findByTestId("parent_bar");
    expect(bar).toHaveAttribute("data-tone", tone);
    expect(bar).toHaveAttribute("data-state", kind);
    expect(bar).toHaveTextContent(text);
  });

  it("is shown on Settings while monitoring, and only the stage words are a live region", async () => {
    open("/settings", c);
    const bar = await screen.findByTestId("parent_bar");
    expect(bar).toHaveTextContent("Connected · Nursery");
    expect(screen.getByTestId("parent_bar_text")).toHaveAttribute("role", "status");
    parentLinkDown(c, 2, 70_000);
    await waitFor(() =>
      expect(screen.getByTestId("parent_bar_text")).toHaveAttribute("role", "alert"),
    );
    // The ticking duration sits outside the live region.
    expect(screen.getByTestId("parent_bar_duration").closest("[role=alert]")).toBeNull();
    expect(screen.getByTestId("parent_bar_duration")).toHaveTextContent("1 min 10 s");
  });

  it("stays visible and announced at the top of an open sheet", async () => {
    open("/parent", c);
    await fireEvent.click(await screen.findByTestId("parent_overflow"));
    const sheet = await screen.findByTestId("sheet_more");
    const bar = within(sheet).getByTestId("sheet_status_bar");
    expect(bar).toHaveTextContent("Connected · Nursery");
    expect(within(sheet).getByTestId("sheet_status_bar_text")).toHaveAttribute("role", "status");
    // It follows the link while the sheet is open.
    parentLinkDown(c, 1, 25_000);
    await waitFor(() => expect(bar).toHaveAttribute("data-state", "cant_reach"));
  });

  it("has no bar before monitoring", async () => {
    c.app.update((s) => ({ ...s, monitoring: false }));
    open("/settings", c);
    await screen.findByRole("heading", { level: 1 });
    expect(screen.queryByTestId("parent_bar")).toBeNull();
  });
});
