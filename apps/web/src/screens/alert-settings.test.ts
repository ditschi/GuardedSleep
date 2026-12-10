import { fireEvent, screen, waitFor, within } from "@testing-library/svelte";
import { get } from "svelte/store";
import { describe, expect, it } from "vitest";
import {
  open,
  openSettingsPage,
  parentController,
  resetScreenAfterEach,
} from "../test/screen-fixtures";

resetScreenAfterEach();

const option = (name: string) => screen.getByTestId(`alert_setting_option_${name}`);

describe("default alert setting in Settings", () => {
  async function pickerOpen() {
    const c = parentController();
    open("/settings", c);
    await openSettingsPage("alerts");
    await fireEvent.click(await screen.findByTestId("alert_setting_default_picker"));
    return c;
  }

  // spec: parent-alerts/default-chosen-in-settings
  it("stores a safe preset at once, without a warning", async () => {
    const c = await pickerOpen();
    await fireEvent.click(option("screen_and_sound"));
    expect(screen.queryByTestId("alert_risky_warning")).toBeNull();
    expect(get(c.settings).defaultAlertSetting).toEqual(c.alertPreset("screen_and_sound"));
    expect(option("screen_and_sound")).toBeChecked();
  });

  // spec: parent-alerts/risky-default-needs-confirmation
  it("keeps the old default until a risky choice is confirmed", async () => {
    const c = await pickerOpen();
    const before = get(c.settings).defaultAlertSetting;
    await fireEvent.click(option("screen_only"));
    expect(screen.getByTestId("alert_risky_warning")).toBeInTheDocument();
    expect(get(c.settings).defaultAlertSetting).toEqual(before);

    await fireEvent.click(screen.getByTestId("alert_setting_default_keep"));
    expect(screen.queryByTestId("alert_risky_warning")).toBeNull();
    expect(get(c.settings).defaultAlertSetting).toEqual(before);

    await fireEvent.click(option("screen_only"));
    await fireEvent.click(screen.getByTestId("alert_setting_default_confirm"));
    expect(get(c.settings).defaultAlertSetting).toEqual(c.alertPreset("screen_only"));
    expect(get(c.settings).acknowledgedRiskyWarnings).toContainEqual(c.alertPreset("screen_only"));
  });

  // spec: parent-alerts/custom-sound-after-30-s
  it("applies a Custom pair only when the core accepts it", async () => {
    const c = await pickerOpen();
    await fireEvent.click(option("custom"));
    await fireEvent.click(screen.getByTestId("alert_custom_vibration_after_30"));
    await fireEvent.click(screen.getByTestId("alert_custom_sound_after_30"));
    expect(screen.getByTestId("alert_custom_needs_now")).toBeInTheDocument();
    expect(screen.getByTestId("alert_custom_save")).toBeDisabled();

    await fireEvent.click(screen.getByTestId("alert_custom_vibration_now"));
    expect(screen.queryByTestId("alert_custom_needs_now")).toBeNull();
    await fireEvent.click(screen.getByTestId("alert_custom_save"));
    expect(get(c.settings).defaultAlertSetting).toEqual({
      vibration: { on: true, delayMs: 0 },
      sound: { on: true, delayMs: 30_000 },
    });
  });
});

describe("session switch on the monitor", () => {
  async function monitorOpen() {
    const c = parentController();
    c.parent.update((p) => ({ ...p, alertSetting: c.alertPreset("sound_and_vibration") }));
    open("/parent", c);
    await screen.findByTestId("alert_setting_chip");
    return c;
  }

  // spec: parent-alerts/state-line-names-the-effect
  it("names the effect in one line", async () => {
    await monitorOpen();
    expect(screen.getByTestId("alert_state_line")).toHaveTextContent(
      "Alerts: screen, vibration, sound",
    );
  });

  // spec: parent-alerts/two-taps-to-vibrate-only
  it("shows the warning inside the open panel for a risky setting that was not seen", async () => {
    const c = await monitorOpen();
    await fireEvent.click(screen.getByTestId("alert_setting_chip"));
    await fireEvent.click(option("vibrate_only"));
    expect(c.calls).toContainEqual(["switchSessionAlertSetting", c.alertPreset("vibrate_only")]);
    const sheet = screen.getByTestId("alert_setting_sheet");
    expect(within(sheet).getByTestId("alert_risky_warning")).toBeInTheDocument();
    expect(get(c.settings).defaultAlertSetting).toEqual(c.alertPreset("sound_and_vibration"));
  });

  it("closes the panel after a safe or already seen choice", async () => {
    await monitorOpen();
    await fireEvent.click(screen.getByTestId("alert_setting_chip"));
    await fireEvent.click(option("screen_and_sound"));
    await waitFor(() => expect(screen.queryByTestId("alert_setting_sheet")).toBeNull());
  });

  // spec: parent-alerts/switch-lasts-for-the-session-failure
  it("offers a one-tap switch back to sound while the running setting has none", async () => {
    const c = await monitorOpen();
    expect(screen.queryByTestId("alert_risky_chip")).toBeNull();
    c.parent.update((p) => ({ ...p, alertSetting: c.alertPreset("screen_only") }));
    await fireEvent.click(await screen.findByTestId("alert_risky_switch_button"));
    expect(c.calls).toContainEqual([
      "switchSessionAlertSetting",
      c.alertPreset("sound_and_vibration"),
    ]);
  });

  // spec: parent-alerts/hint-on-the-monitor-one-tap-to-switch
  it("offers the safe default instead of a fixed preset, in warning colours", async () => {
    const c = await monitorOpen();
    c.settings.update((s) => ({ ...s, defaultAlertSetting: c.alertPreset("screen_and_sound") }));
    c.parent.update((p) => ({ ...p, alertSetting: c.alertPreset("vibrate_only") }));
    const chip = await screen.findByTestId("alert_risky_chip");
    expect(chip).toHaveAttribute("data-level", "warn");
    const button = within(chip).getByTestId("alert_risky_switch_button");
    expect(button).toHaveTextContent("Screen and sound");
    await fireEvent.click(button);
    expect(c.calls).toContainEqual([
      "switchSessionAlertSetting",
      c.alertPreset("screen_and_sound"),
    ]);
  });

  // spec: parent-alerts/chip-in-warning-colours
  it("shows the chip in warning colours with a dismiss button that hides it", async () => {
    const c = await monitorOpen();
    c.parent.update((p) => ({ ...p, alertSetting: c.alertPreset("vibrate_only") }));
    const chip = await screen.findByTestId("alert_risky_chip");
    expect(chip).toHaveAttribute("data-level", "warn");
    await fireEvent.click(within(chip).getByTestId("alert_risky_dismiss_button"));
    expect(c.calls).toContainEqual(["dismissRiskyChip"]);
    await waitFor(() => expect(screen.queryByTestId("alert_risky_chip")).toBeNull());
  });
});
