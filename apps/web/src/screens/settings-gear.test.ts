import { fireEvent, screen, within } from "@testing-library/svelte";
import { describe, expect, it } from "vitest";
import { createFakeController } from "../lib/contract/fake-controller";
import {
  babyController,
  open,
  parentController,
  resetScreenAfterEach,
} from "../test/screen-fixtures";

resetScreenAfterEach();

/** Every id or link that could open Settings in the old or the new design. */
const SETTINGS_OPENERS =
  '[data-testid$="settings"], [data-testid="settings_gear"], a[href="/settings"]';

describe("the gear is the only route into Settings (simplify-navigation)", () => {
  // spec: web-client/gear-is-the-only-route
  it("is one control on the role screen", async () => {
    const { container } = open("/", createFakeController());
    const gear = await screen.findByTestId("settings_gear");
    expect(gear).toHaveAttribute("href", "/settings");
    expect(container.querySelectorAll(SETTINGS_OPENERS)).toHaveLength(1);
  });

  // spec: web-client/gear-is-the-only-route
  it("is one control on the parent monitor and none in the More sheet", async () => {
    const { container } = open("/parent", parentController());
    await screen.findByTestId("settings_gear");
    expect(container.querySelectorAll(SETTINGS_OPENERS)).toHaveLength(1);
    expect(screen.queryByTestId("tool_settings")).toBeNull();

    await fireEvent.click(screen.getByTestId("parent_overflow"));
    const sheet = await screen.findByTestId("sheet_more");
    expect(within(sheet).queryByTestId("settings_gear")).toBeNull();
    expect(sheet.querySelectorAll(SETTINGS_OPENERS)).toHaveLength(0);
  });

  // spec: web-client/gear-is-the-only-route
  it("is one control on the baby monitor", async () => {
    const { container } = open("/baby", babyController());
    await screen.findByTestId("settings_gear");
    expect(container.querySelectorAll(SETTINGS_OPENERS)).toHaveLength(1);
    expect(screen.queryByTestId("baby_settings")).toBeNull();
  });

  // spec: ui-appearance/monitor-without-the-choice
  it("keeps session actions in the More sheet, no Stop and no night-mode choice", async () => {
    open("/parent", parentController());
    await fireEvent.click(await screen.findByTestId("parent_overflow"));
    const sheet = await screen.findByTestId("sheet_more");
    // The test alert has one entry, Settings › Alerts.
    expect(within(sheet).queryByTestId("parent_probe")).toBeNull();
    // Stop is one visible button on the monitor itself, not in the sheet.
    expect(within(sheet).queryByTestId("parent_stop")).toBeNull();
    expect(within(sheet).queryByTestId("more_night")).toBeNull();
    expect(within(sheet).queryByTestId("more_night_on")).toBeNull();
    // Night mode is in Settings only.
    expect(screen.queryByTestId("tool_night")).toBeNull();
  });
});
