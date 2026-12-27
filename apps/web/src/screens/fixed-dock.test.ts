import { screen, waitFor } from "@testing-library/svelte";
import { fireEvent } from "@testing-library/svelte";
import { beforeEach, describe, expect, it } from "vitest";
import { type FakeController } from "../lib/contract/fake-controller";
import { elapsedAt } from "../lib/time";
import { open, parentController, resetScreenAfterEach } from "../test/screen-fixtures";

resetScreenAfterEach();

// The monitor's fixed places (`ui-appearance` "Listen, Talk and Quiet keep their place"). jsdom
// applies no CSS, so these check the order and nesting; bounds are checked in the browser E2E.
const follows = (a: Element, b: Element) =>
  Boolean(a.compareDocumentPosition(b) & Node.DOCUMENT_POSITION_FOLLOWING);

describe("parent monitor dock", () => {
  let c: FakeController;
  beforeEach(() => {
    c = parentController();
  });

  // spec: ui-appearance/calm-monitor-dock
  it("has Listen and Talk in one row, Quiet as a bar below, then Stop, More in the status bar", async () => {
    open("/parent", c);
    const listen = await screen.findByTestId("parent_listen");
    const quiet = screen.getByTestId("alert_pause_button");
    const stop = screen.getByTestId("parent_stop");
    const row = listen.closest(".gs-dock__row")!;
    expect(row).toContainElement(screen.getByTestId("parent_talk"));
    expect(row.children).toHaveLength(2);
    expect(quiet.parentElement).not.toBe(row);
    expect(follows(row, quiet)).toBe(true);
    expect(follows(quiet, stop)).toBe(true);
    const more = screen.getByTestId("parent_overflow");
    expect(more.closest(".gs-status-bar")).not.toBeNull();
    expect(screen.getAllByTestId("parent_overflow")).toHaveLength(1);
  });

  // spec: ui-appearance/stop-and-more-keep-their-own-places
  it("keeps Listen in place while it runs and shows its line above the dock", async () => {
    open("/parent", c);
    await screen.findByTestId("parent_listen");
    c.parent.update((p) => ({
      ...p,
      listen: "on",
      listenUntilElapsedMs: elapsedAt(Date.now() + 30_000),
    }));
    const line = await screen.findByTestId("listen_line");
    const listen = screen.getByTestId("parent_listen");
    expect(listen.closest(".gs-dock__row")).not.toBeNull();
    expect(listen.closest(".gs-dock__row")!.contains(line)).toBe(false);
    expect(follows(line, listen)).toBe(true);
    await fireEvent.click(listen);
    expect(c.calls).toContainEqual(["setListen", "off"]);
  });

  // spec: ui-appearance/quiet-night
  it("shows the state words with the time below, and the strip's line says Alarm", async () => {
    c.parent.update((p) => ({ ...p, babyThreshold: 0.3 }));
    open("/parent", c);
    const headline = await screen.findByTestId("parent_headline");
    expect(headline).toHaveTextContent(/^All quiet$/);
    expect(screen.getByTestId("parent_headline_since")).toHaveTextContent(/^since \d/);
    expect(screen.getByTestId("parent_strip_alarm_label")).toHaveTextContent("Alarm");
  });

  // spec: ui-appearance/microphone-hears-nothing-under-the-new-headline-failure
  it("never says All quiet while the microphone hears nothing", async () => {
    open("/parent", c);
    await screen.findByTestId("parent_headline");
    c.parent.update((p) => ({ ...p, peer: { ...p.peer, micSilent: true } }));
    await waitFor(() => expect(screen.queryByText("All quiet")).toBeNull());
  });
});
