import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { fireEvent, screen } from "@testing-library/svelte";
import { describe, expect, it } from "vitest";
import { defaultSensitivity, type SensitivityUi } from "../lib/contract";
import { type FakeController } from "../lib/contract/fake-controller";
import { open, parentController, resetScreenAfterEach } from "../test/screen-fixtures";

resetScreenAfterEach();

/**
 * The web parent's Sensitivity control on the monitoring screen (`parent-adjusts-sensitivity`
 * slice 12): the same test ids and states as the Android control, every text from the catalogue.
 */

function withSensitivity(over: Partial<SensitivityUi>): FakeController {
  const c = parentController();
  c.parent.update((p) => ({ ...p, sensitivity: { ...defaultSensitivity(), ...over } }));
  return c;
}

const enabled: Partial<SensitivityUi> = { button: "enabled" };

describe("parent monitoring screen: Sensitivity", () => {
  // spec: device-setup/web-parent-has-the-same-control
  it("offers the button, and the values and Apply behind it", async () => {
    const c = withSensitivity(enabled);
    open("/parent", c);

    await fireEvent.click(await screen.findByTestId("parent_sensitivity_button"));

    expect(await screen.findByTestId("parent_sensitivity_slider")).toBeInTheDocument();
    expect(screen.getByTestId("parent_sensitivity_values")).toBeInTheDocument();
    expect(screen.getByTestId("parent_sensitivity_apply")).toBeInTheDocument();
  });

  // spec: device-setup/web-parent-has-the-same-control
  it("Apply sends the chosen hold to the controller", async () => {
    const c = withSensitivity(enabled);
    open("/parent", c);
    await fireEvent.click(await screen.findByTestId("parent_sensitivity_button"));

    await fireEvent.click(await screen.findByTestId("parent_sensitivity_hold_10"));
    await fireEvent.click(screen.getByTestId("parent_sensitivity_apply"));

    const sent = c.calls.find(([name]) => name === "requestNoiseGate");
    expect(sent?.[1]).toMatchObject({ holdMs: 10_000 });
    expect(typeof (sent?.[1] as { threshold: unknown }).threshold).toBe("number");
  });

  // spec: audio-monitoring/legacy-unpinned-parent
  it("is disabled with the reason when the baby needs a reconnect", async () => {
    open("/parent", withSensitivity({ button: "disabled_needs_reconnect" }));

    expect(await screen.findByTestId("parent_sensitivity_button")).toBeDisabled();
    expect(screen.getByTestId("parent_sensitivity_needs_reconnect")).toHaveTextContent(
      "Reconnect once with this baby device to change its sensitivity.",
    );
  });

  // spec: device-setup/not-while-disconnected
  it("shows no button while the control is hidden", async () => {
    open("/parent", withSensitivity({ button: "hidden" }));

    await screen.findByTestId("parent_headline");
    expect(screen.queryByTestId("parent_sensitivity_button")).toBeNull();
  });

  // spec: device-setup/web-parent-has-the-same-control
  it.each([
    ["pending", "Sending the change to the baby device..."],
    ["applied", "The baby device now uses these values."],
    ["failed", "The change did not reach the baby device. Try again."],
  ] as const)("says %s in words", async (request, text) => {
    open("/parent", withSensitivity({ ...enabled, request }));

    expect(await screen.findByTestId("parent_sensitivity_request")).toHaveTextContent(text);
  });

  // No scenario names it on the web; the requirement "Rate limit" does.
  it("says too soon", async () => {
    open("/parent", withSensitivity({ ...enabled, tooSoon: true }));

    expect(await screen.findByTestId("parent_sensitivity_too_soon")).toHaveTextContent(
      "Wait a second before the next change.",
    );
  });

  // spec: audio-monitoring/own-setting-statement
  it("makes the own-setting statement and names the other parent's relation", async () => {
    open(
      "/parent",
      withSensitivity({ ...enabled, ownSettingStatement: true, relation: "less_sensitive" }),
    );

    expect(await screen.findByTestId("parent_sensitivity_own")).toHaveTextContent(
      "This device alerts at its own setting.",
    );
    expect(screen.getByTestId("parent_sensitivity_relation")).toHaveTextContent(
      "The other parent device is less sensitive.",
    );
  });

  // No scenario names it on the web; the requirement "One-step undo" does.
  it("Undo shows only while the core offers it and calls the controller", async () => {
    const c = withSensitivity({ ...enabled, undoAvailable: true });
    open("/parent", c);

    await fireEvent.click(await screen.findByTestId("parent_sensitivity_undo"));

    expect(c.calls.some(([name]) => name === "undoNoiseGate")).toBe(true);
  });

  // spec: audio-monitoring/hold-warning
  it("shows the warning chip with the core's line, also with the control closed", async () => {
    open("/parent", withSensitivity({ ...enabled, warning: "alerts_late" }));

    expect(await screen.findByTestId("parent_sensitivity_warning_chip")).toHaveTextContent(
      "Alerts may come late",
    );
    expect(screen.queryByTestId("parent_sensitivity_slider")).toBeNull();
  });

  // spec: audio-monitoring/no-warning-at-the-sensitive-end
  it("shows no chip for a sensitive value", async () => {
    open("/parent", withSensitivity({ ...enabled, warning: "none" }));

    await screen.findByTestId("parent_sensitivity_button");
    expect(screen.queryByTestId("parent_sensitivity_warning_chip")).toBeNull();
  });

  // spec: audio-monitoring/warning-colours-do-not-follow-night-mode
  it("takes the chip colours from the safety tokens only", () => {
    const css = readFileSync(resolve(process.cwd(), "src/lib/ui/components.css"), "utf8");
    const rule = [...css.matchAll(/\.gs-sensitivity-chip\s*\{([^}]*)\}/g)]
      .map((m) => m[1] ?? "")
      .join("\n");

    expect(rule).toMatch(/background:\s*var\(--safety-warn-container\)/);
    expect(rule).not.toContain("--gs-");
  });

  // spec: device-setup/parent-settings-list-has-no-sensitivity-row
  it("has no sensitivity row in the parent Settings list", async () => {
    open("/settings", parentController());

    await screen.findByTestId("settings_row_advanced");
    expect(screen.queryByTestId("parent_sensitivity_row")).toBeNull();
    expect(screen.queryByTestId("settings_threshold_row")).toBeNull();
  });

  // spec: audio-monitoring/web-parent-on-an-android-baby
  it.each([
    // Every peer_status builds a new values object; equal in content it changes nothing.
    ["keeps the parent's choice when the baby's unchanged status arrives again", 3, "hold_10"],
    ["follows the baby's status when its values really changed", 5, "hold_5"],
  ])("%s", async (_name, babyHold, pressed) => {
    const c = withSensitivity({ ...enabled, values: { threshold: 0.1, holdSeconds: 3 } });
    open("/parent", c);
    await fireEvent.click(await screen.findByTestId("parent_sensitivity_button"));
    await fireEvent.click(await screen.findByTestId("parent_sensitivity_hold_10"));

    c.parent.update((p) => ({
      ...p,
      sensitivity: { ...p.sensitivity, values: { threshold: 0.1, holdSeconds: babyHold } },
    }));

    await Promise.resolve();
    expect(screen.getByTestId(`parent_sensitivity_${pressed}`)).toHaveAttribute(
      "aria-pressed",
      "true",
    );
  });

  // spec: device-setup/parent-changes-the-window
  it("offers the window choices under More and Apply sends the chosen window", async () => {
    const c = withSensitivity({
      ...enabled,
      values: { threshold: 0.12, holdSeconds: 5, windowSeconds: 20 },
    });
    open("/parent", c);
    await fireEvent.click(await screen.findByTestId("parent_sensitivity_button"));

    for (const s of [10, 20, 30, 45, 60]) {
      expect(await screen.findByTestId(`gate_window_${s}`)).toBeInTheDocument();
    }
    expect(screen.getByTestId("gate_window_20")).toHaveAttribute("aria-pressed", "true");
    expect(screen.getByTestId("gate_window_hint")).not.toHaveTextContent(/window|hold/i);

    await fireEvent.click(screen.getByTestId("gate_window_10"));
    await fireEvent.click(screen.getByTestId("parent_sensitivity_apply"));
    const sent = c.calls.find(([name]) => name === "requestNoiseGate");
    expect(sent?.[1]).toMatchObject({ windowMs: 10_000 });
  });

  // spec: device-setup/old-baby-shows-no-window-row
  it("shows no window row for an old baby", async () => {
    const c = withSensitivity({
      ...enabled,
      values: { threshold: 0.12, holdSeconds: 5, windowSeconds: null },
    });
    open("/parent", c);
    await fireEvent.click(await screen.findByTestId("parent_sensitivity_button"));

    expect(await screen.findByTestId("parent_sensitivity_slider")).toBeInTheDocument();
    expect(screen.queryByTestId("gate_window_20")).toBeNull();
  });
});
