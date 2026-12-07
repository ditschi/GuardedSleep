import { fireEvent, screen } from "@testing-library/svelte";
import { describe, expect, it } from "vitest";
import type { FakeController } from "../lib/contract/fake-controller";
import { elapsedAt } from "../lib/time";
import { connectedController, link, open, resetScreenAfterEach } from "../test/screen-fixtures";

resetScreenAfterEach();

function laptop(local: boolean, connected: boolean): FakeController {
  const c = connectedController("parent");
  Object.assign(c, { localMode: local });
  c.parent.update((p) => ({
    ...p,
    link: link(
      connected
        ? { phase: "connected", lastAliveElapsedMs: elapsedAt(Date.now()) }
        : { phase: "connecting" },
    ),
  }));
  return c;
}

describe("laptop parent in local mode", () => {
  // spec: offline-lan/laptop-as-parent-unit
  it("plays the tone, needs the confirmation and the working path before it says started", async () => {
    const c = laptop(true, false);
    open("/parent", c);
    expect(await screen.findByTestId("laptop_gate")).toHaveTextContent("plugged in");
    expect(screen.queryByTestId("laptop_started")).toBeNull();
    expect(screen.queryByTestId("parent_headline")).toBeNull();
    // Confirming is only possible after the tone played.
    expect(screen.queryByTestId("laptop_tone_heard")).toBeNull();

    await fireEvent.click(screen.getByTestId("laptop_tone_play"));
    expect(c.calls).toContainEqual(["testAlarmTone", "classic"]);

    await fireEvent.click(screen.getByTestId("laptop_tone_heard"));
    expect(c.calls).toContainEqual(["stopAlarmTone"]);
    expect(await screen.findByTestId("laptop_reach")).toBeInTheDocument();
    expect(screen.queryByTestId("laptop_started")).toBeNull();

    c.parent.update((p) => ({
      ...p,
      link: link({ phase: "connected", lastAliveElapsedMs: elapsedAt(Date.now()) }),
    }));
    expect(await screen.findByTestId("laptop_started")).toBeInTheDocument();
    expect(screen.queryByTestId("laptop_gate")).toBeNull();
    expect(screen.getByTestId("laptop_power_note")).toBeInTheDocument();
  });

  it("keeps the gate when the tone was not heard and lets the user play it again", async () => {
    const c = laptop(true, true);
    open("/parent", c);
    await fireEvent.click(await screen.findByTestId("laptop_tone_play"));
    await fireEvent.click(screen.getByTestId("laptop_tone_not_heard"));
    expect(screen.getByTestId("laptop_tone_fix")).toBeInTheDocument();
    expect(screen.getByTestId("laptop_tone_play")).toBeInTheDocument();
    expect(screen.queryByTestId("laptop_tone_heard")).toBeNull();
    expect(screen.queryByTestId("laptop_started")).toBeNull();
  });

  it("shows the existing wake lock warning when the browser cannot keep the screen on", async () => {
    const c = laptop(true, true);
    c.pageGuard.update((g) => ({ ...g, wakeLock: "unsupported" }));
    open("/parent", c);
    await fireEvent.click(await screen.findByTestId("laptop_tone_play"));
    await fireEvent.click(screen.getByTestId("laptop_tone_heard"));
    expect(
      await screen.findByTestId("parent_banner_browser_keep_open_unsupported"),
    ).toHaveTextContent("can't keep the screen on");
  });

  it("leaves the internet-mode parent exactly as it is", async () => {
    open("/parent", laptop(false, true));
    expect(await screen.findByTestId("parent_headline")).toBeInTheDocument();
    expect(screen.queryByTestId("laptop_gate")).toBeNull();
    expect(screen.queryByTestId("laptop_started")).toBeNull();
    expect(screen.queryByTestId("laptop_power_note")).toBeNull();
  });
});
