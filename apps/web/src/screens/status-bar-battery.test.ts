import { screen, waitFor, within } from "@testing-library/svelte";
import { describe, expect, it } from "vitest";
import { open, parentController, resetScreenAfterEach } from "../test/screen-fixtures";

resetScreenAfterEach();

const before = (a: Element, b: Element): boolean =>
  Boolean(a.compareDocumentPosition(b) & Node.DOCUMENT_POSITION_FOLLOWING);

describe("baby battery in the parent bar (fix-field-test-audio group 7)", () => {
  // spec: connection-status/web-shows-the-same-battery
  it("shows a battery symbol before the percent, with the bolt first while charging", async () => {
    const c = parentController();
    c.parent.update((p) => ({ ...p, peer: { ...p.peer, batteryPct: 55, charging: false } }));
    open("/parent", c);
    const battery = await screen.findByTestId("status_bar_battery");
    const icon = within(battery).getByTestId("status_bar_battery_icon");
    expect(before(icon, within(battery).getByText("55%"))).toBe(true);
    expect(within(battery).queryByTestId("status_bar_battery_bolt")).toBeNull();
    expect(battery).toHaveTextContent("Baby device battery 55 percent");

    c.parent.update((p) => ({ ...p, peer: { ...p.peer, batteryPct: 80, charging: true } }));
    await waitFor(() =>
      expect(within(battery).getByTestId("status_bar_battery_bolt")).toBeInTheDocument(),
    );
    const bolt = within(battery).getByTestId("status_bar_battery_bolt");
    const chargingIcon = within(battery).getByTestId("status_bar_battery_icon");
    expect(before(bolt, chargingIcon)).toBe(true);
    expect(before(chargingIcon, within(battery).getByText("80%"))).toBe(true);
  });

  // spec: connection-status/battery-reading-unknown
  it("shows nothing without a reading", async () => {
    const c = parentController();
    c.parent.update((p) => ({ ...p, peer: { ...p.peer, batteryPct: null } }));
    open("/parent", c);
    await screen.findByTestId("status_bar");
    expect(screen.queryByTestId("status_bar_battery")).toBeNull();
    expect(screen.queryByTestId("status_bar_battery_icon")).toBeNull();
  });
});
