import { screen } from "@testing-library/svelte";
import { describe, expect, it } from "vitest";
import type { FakeController } from "../lib/contract/fake-controller";
import {
  babyController,
  open,
  parentController,
  resetScreenAfterEach,
} from "../test/screen-fixtures";

resetScreenAfterEach();

type Remember = "off" | "on" | "unavailable" | "other_tab";

function withRemember(c: FakeController, rememberBrowser: Remember): FakeController {
  c.settings.update((s) => ({ ...s, rememberBrowser }));
  return c;
}

describe("Remember this browser in Settings", () => {
  // spec: web-client/off-by-default
  it.each([
    ["parent", parentController],
    ["baby", babyController],
  ])("is off by default with the disclosure under it (%s)", async (_role, make) => {
    open("/settings", make());
    const toggle = await screen.findByTestId("settings_remember_browser");
    expect(toggle).not.toBeChecked();
    expect(toggle).toBeEnabled();
    expect(screen.getByTestId("settings_remember_browser_disclosure")).toBeVisible();
    expect(screen.queryByTestId("settings_remember_browser_unavailable")).toBeNull();
  });

  // spec: web-client/storage-unavailable-failure
  // spec: web-client/loopback-origin
  it("is disabled with the hint when the browser cannot remember here", async () => {
    open("/settings", withRemember(parentController(), "unavailable"));
    const toggle = await screen.findByTestId("settings_remember_browser");
    expect(toggle).toBeDisabled();
    expect(toggle).not.toBeChecked();
    expect(screen.getByTestId("settings_remember_browser_unavailable")).toBeVisible();
    expect(screen.getByTestId("settings_remember_browser_disclosure")).toBeVisible();
  });

  it("shows the switch on when it is on", async () => {
    open("/settings", withRemember(babyController(), "on"));
    expect(await screen.findByTestId("settings_remember_browser")).toBeChecked();
    expect(screen.getByTestId("settings_remember_browser_disclosure")).toBeVisible();
  });
});
