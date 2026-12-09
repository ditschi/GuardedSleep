import { fireEvent, render, screen } from "@testing-library/svelte";
import { describe, expect, it } from "vitest";
import CauseCard from "./CauseCard.svelte";

describe("CauseCard", () => {
  // spec: offline-lan/laptop-without-internet
  it("tells the hosted web app without internet that offline use needs the local app", () => {
    render(CauseCard, { hint: "server_unreachable", ontrynow: () => {} });
    expect(screen.getByTestId("link_alarm_laptop_offline")).toHaveTextContent(
      "needs the local GuardedSleep app",
    );
  });

  it("never says it in local mode nor for another cause", () => {
    render(CauseCard, { hint: "server_unreachable", ontrynow: () => {}, localMode: true });
    expect(screen.queryByTestId("link_alarm_laptop_offline")).toBeNull();
  });

  it("keeps the LAN cause free of internet advice", () => {
    render(CauseCard, { hint: "lan_unreachable", ontrynow: () => {} });
    expect(screen.queryByTestId("link_alarm_laptop_offline")).toBeNull();
    expect(screen.getByTestId("link_alarm_cause")).toHaveTextContent("can't reach each other");
  });
});

describe("CauseCard forgotten connection step", () => {
  // spec: connection-status/baby-device-forgot-this-parent
  it("lists the forgotten-connection step for peer_absent", async () => {
    render(CauseCard, { hint: "peer_absent", ontrynow: () => {} });
    await fireEvent.click(screen.getByTestId("link_alarm_more_steps"));
    expect(screen.getByText(/forgot this connection, forget it here too/)).toBeInTheDocument();
  });

  it("does not list it for another cause", async () => {
    render(CauseCard, { hint: "media_blocked", ontrynow: () => {} });
    await fireEvent.click(screen.getByTestId("link_alarm_more_steps"));
    expect(screen.queryByText(/forgot this connection/)).toBeNull();
  });
});
