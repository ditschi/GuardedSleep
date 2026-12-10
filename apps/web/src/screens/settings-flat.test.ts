import { fireEvent, screen } from "@testing-library/svelte";
import { get } from "svelte/store";
import { describe, expect, it } from "vitest";
import { createFakeController } from "../lib/contract/fake-controller";
import {
  babyController,
  open,
  parentController,
  resetScreenAfterEach,
} from "../test/screen-fixtures";

resetScreenAfterEach();

const PROJECT_URL = "wss://gs.mydata.rocks/signaling";
const OWN_URL = "wss://own.example/signal";

// The browser has no start mode, set-up check or Quiet mode page, so those rows are Android only.
const PARENT_ROWS = ["alerts", "display", "language", "about", "advanced"];
const BABY_ROWS = ["detection", "talk", "language", "about", "advanced"];

/** Opens Advanced the way a user does: the row, then the one warning. */
async function openAdvanced(): Promise<void> {
  await fireEvent.click(await screen.findByTestId("settings_row_advanced"));
  await fireEvent.click(await screen.findByTestId("advanced_warning_continue"));
}

function withServers() {
  const c = parentController();
  c.settings.update((s) => ({
    ...s,
    signalingUrls: [PROJECT_URL, OWN_URL],
    projectHost: "gs.mydata.rocks",
  }));
  return c;
}

describe("flat Settings (simplify-navigation)", () => {
  // spec: device-setup/rows-depend-on-the-role
  it("lists the rows of a parent device", async () => {
    open("/settings", parentController());
    for (const row of PARENT_ROWS) {
      expect(await screen.findByTestId(`settings_row_${row}`)).toBeInTheDocument();
    }
    expect(screen.queryByTestId("settings_row_detection")).toBeNull();
    expect(screen.getByTestId("settings_device_name")).toBeInTheDocument();
  });

  // spec: device-setup/rows-depend-on-the-role
  it("lists the rows of a baby device and no Display row", async () => {
    open("/settings", babyController());
    for (const row of BABY_ROWS) {
      expect(await screen.findByTestId(`settings_row_${row}`)).toBeInTheDocument();
    }
    expect(screen.queryByTestId("settings_row_display")).toBeNull();
  });

  // spec: device-setup/rows-depend-on-the-role
  it("has no Developer row in the browser", async () => {
    open("/settings", parentController());
    await screen.findByTestId("settings_row_advanced");
    expect(screen.queryByTestId("settings_row_developer")).toBeNull();
  });

  // spec: device-setup/opening-advanced
  it("opens Advanced behind one warning and has no second switch", async () => {
    open("/settings", parentController());
    expect(screen.queryByTestId("settings_advanced_toggle")).toBeNull();
    await fireEvent.click(await screen.findByTestId("settings_row_advanced"));
    expect(await screen.findByTestId("advanced_warning_continue")).toBeInTheDocument();
    await fireEvent.click(screen.getByTestId("advanced_warning_continue"));
    expect(await screen.findByTestId("settings_only_local")).toBeInTheDocument();
    expect(screen.queryByTestId("settings_advanced_toggle")).toBeNull();
  });

  // spec: device-setup/opening-advanced
  it("cancelling the warning keeps the list and Advanced closed", async () => {
    open("/settings", parentController());
    await fireEvent.click(await screen.findByTestId("settings_row_advanced"));
    await fireEvent.click(await screen.findByTestId("advanced_warning_cancel"));
    expect(screen.queryByTestId("settings_only_local")).toBeNull();
    expect(screen.getByTestId("settings_row_advanced")).toBeInTheDocument();
  });

  // spec: device-setup/project-server-row-cannot-be-removed
  it("shows the project server with a Default chip, a hint and no trash", async () => {
    open("/settings", withServers());
    await openAdvanced();
    expect(await screen.findByTestId("signaling_row_0")).toBeInTheDocument();
    expect(screen.getByTestId("signaling_default_chip")).toBeInTheDocument();
    expect(screen.getByTestId("signaling_project_host")).toHaveTextContent("gs.mydata.rocks");
    expect(screen.getByTestId("signaling_row_0")).toHaveTextContent("Project server");
    expect(screen.getByTestId("signaling_project_hint")).toBeInTheDocument();
    expect(screen.queryByTestId("signaling_delete_0")).toBeNull();
    expect(screen.getByTestId("signaling_delete_1")).toBeInTheDocument();
  });

  // spec: device-setup/removing-a-server
  it("removes a server only after the confirmation", async () => {
    const c = withServers();
    open("/settings", c);
    await openAdvanced();
    await fireEvent.click(await screen.findByTestId("signaling_delete_1"));
    await fireEvent.click(await screen.findByTestId("dialog_signaling_remove_cancel"));
    expect(get(c.settings).signalingUrls).toEqual([PROJECT_URL, OWN_URL]);

    await fireEvent.click(screen.getByTestId("signaling_delete_1"));
    await fireEvent.click(await screen.findByTestId("dialog_signaling_remove_confirm"));
    expect(get(c.settings).signalingUrls).toEqual([PROJECT_URL]);
  });

  // spec: device-setup/removing-a-server
  it("still rejects an address that is not a WebSocket URL", async () => {
    const c = withServers();
    open("/settings", c);
    await openAdvanced();
    await fireEvent.input(await screen.findByTestId("settings_url_input"), {
      target: { value: "http://not-a-websocket" },
    });
    await fireEvent.click(screen.getByTestId("settings_url_add"));
    expect(get(c.settings).signalingUrls).toEqual([PROJECT_URL, OWN_URL]);
    expect(await screen.findByTestId("settings_url_error")).toBeInTheDocument();
  });

  // spec: device-setup/finding-the-alarm-tone
  it("keeps the alarm tone as an inline list on the Alerts section", async () => {
    open("/settings", createFakeController());
    await fireEvent.click(await screen.findByTestId("settings_row_alerts"));
    expect(await screen.findByTestId("alarm_tone_low")).toBeInTheDocument();
  });
});
