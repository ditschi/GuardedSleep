import { fireEvent, screen, waitFor, within } from "@testing-library/svelte";
import { beforeEach, describe, expect, it } from "vitest";
import { type LinkUi } from "../lib/contract";
import { type FakeController } from "../lib/contract/fake-controller";
import { elapsedAt } from "../lib/time";
import { link, open, parentController, resetScreenAfterEach } from "../test/screen-fixtures";

resetScreenAfterEach();

/** `baby-hub-five-parents` 4.6: notice, cause line, join hint and the join item in the browser. */
describe("places full screens", () => {
  let c: FakeController;
  beforeEach(() => {
    c = parentController();
  });

  const setParent = (over: Record<string, unknown>): void =>
    c.parent.update((p) => ({ ...p, ...over }) as typeof p);

  function lose(over: Partial<LinkUi> & { placesTaken?: boolean }): void {
    const now = Date.now();
    setParent({
      link: link({
        phase: "reconnecting",
        level: 2,
        lastAliveElapsedMs: elapsedAt(now - 120_500),
        downSinceElapsedMs: elapsedAt(now - 120_500),
        nextLevelAtElapsedMs: elapsedAt(now + 60_000),
        ...over,
      }),
    });
  }

  // spec: link-supervision/grandma-stays-on-home
  it("shows the notice instead of the monitoring screen; OK goes to Home", async () => {
    setParent({ placesFull: true });
    open("/parent", c);
    expect(await screen.findByTestId("parent_places_full_screen")).toBeTruthy();
    expect(screen.getByTestId("parent_places_full_text").textContent).toContain(
      "Two other parent devices are using the baby device.",
    );
    expect(screen.queryByTestId("parent_headline")).toBeNull();
    await fireEvent.click(screen.getByTestId("parent_places_full_ok"));
    expect(c.calls).toContainEqual(["acknowledgePlacesFull"]);
    await waitFor(() => expect(window.location.pathname).toBe("/"));
  });

  // spec: connection-status/mum-learns-why
  it("the connection alarm names the cause without a connection name", async () => {
    open("/parent", c);
    lose({ placesTaken: true });
    const dialog = await screen.findByRole("alertdialog");
    const line = within(dialog).getByTestId("link_alarm_places_taken_line");
    expect(line.textContent).toContain("Two other parent devices");
    expect(within(dialog).getByTestId("link_alarm_ask_to_join")).toBeTruthy();
  });

  // spec: connection-status/mum-learns-why
  it("the troubleshooter hints to ask another parent device to let you join", async () => {
    setParent({ link: link({ phase: "connecting", causeHint: "peer_absent" }) });
    open("/parent", c);
    await fireEvent.click(await screen.findByTestId("parent_help_reconnect"));
    expect(await screen.findByTestId("help_ask_to_join")).toBeTruthy();
  });

  // spec: link-supervision/mum-lets-grandma-join
  it("More offers to let another parent device join while connected", async () => {
    open("/parent", c);
    await fireEvent.click(await screen.findByTestId("parent_overflow"));
    const sheet = await screen.findByTestId("sheet_more");
    await fireEvent.click(within(sheet).getByTestId("parent_let_another_join"));
    expect(c.calls).toContainEqual(["letAnotherParentJoin"]);
  });

  it("More hides the join item when the link is not connected", async () => {
    open("/parent", c);
    setParent({ link: link({ phase: "connecting", causeHint: "peer_absent" }) });
    await fireEvent.click(await screen.findByTestId("parent_overflow"));
    const sheet = await screen.findByTestId("sheet_more");
    expect(within(sheet).queryByTestId("parent_let_another_join")).toBeNull();
  });
});
