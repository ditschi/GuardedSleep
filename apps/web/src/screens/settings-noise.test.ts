import { fireEvent, render, screen } from "@testing-library/svelte";
import { get } from "svelte/store";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import App from "../App.svelte";
import { createFakeController, type FakeController } from "../lib/contract/fake-controller";
import { locale } from "../lib/i18n/store";
import { openAdvancedPage, openSettingsPage } from "../test/screen-fixtures";

async function expectChoices(kind: "hold" | "tail", seconds: number[]): Promise<void> {
  for (const sec of seconds) {
    expect(await screen.findByTestId(`settings_${kind}_${sec}`)).toBeInTheDocument();
  }
}

// spec: audio-monitoring/web-baby-follows-the-tail-rules
describe("hold and audio tail in the web settings", () => {
  let c: FakeController;
  beforeEach(() => {
    c = createFakeController();
    localStorage.clear();
  });
  afterEach(() => {
    window.history.replaceState(null, "", "/");
    locale.set("en");
  });

  async function openDetection(role: "baby" | "parent"): Promise<void> {
    c.app.update((s) => ({ ...s, role }));
    window.history.replaceState(null, "", "/settings");
    render(App, { controller: c });
    await openSettingsPage(role === "baby" ? "detection" : "alerts");
  }

  it("offers the hold choices with the selected one marked", async () => {
    await openDetection("baby");
    await expectChoices("hold", [1, 2, 3, 5, 10, 15]);
    expect(screen.getByTestId("settings_hold_5")).toHaveAttribute("aria-pressed", "true");
    expect(screen.getByTestId("settings_hold_3")).toHaveAttribute("aria-pressed", "false");
  });

  it("changes the hold and shows the more-alerts hint at 1 s only", async () => {
    await openDetection("baby");
    expect(screen.queryByTestId("settings_hold_hint")).toBeNull();
    await fireEvent.click(await screen.findByTestId("settings_hold_1"));
    expect(get(c.settings).holdSeconds).toBe(1);
    expect(await screen.findByTestId("settings_hold_hint")).toHaveTextContent("More alerts");
    await fireEvent.click(screen.getByTestId("settings_hold_2"));
    expect(screen.queryByTestId("settings_hold_hint")).toBeNull();
  });

  it("offers the tail choices with 15 s selected and the 2 s choice named short", async () => {
    await openDetection("baby");
    await expectChoices("tail", [2, 5, 10, 15, 30, 60]);
    expect(screen.getByTestId("settings_tail_15")).toHaveAttribute("aria-pressed", "true");
    expect(screen.getByTestId("settings_tail_2")).toHaveTextContent("Short");
    await fireEvent.click(screen.getByTestId("settings_tail_30"));
    expect(get(c.settings).audioTailSeconds).toBe(30);
  });

  it("shows no tail on the parent device", async () => {
    await openDetection("parent");
    expect(screen.queryByTestId("settings_tail_15")).toBeNull();
  });
});

// spec: device-setup/choices-limited-by-the-hold-time
describe("window row in the web baby's Advanced settings", () => {
  afterEach(() => {
    window.history.replaceState(null, "", "/");
    locale.set("en");
  });

  async function openAdvancedAsBaby(holdSeconds: number): Promise<void> {
    const c = createFakeController();
    c.app.update((s) => ({ ...s, role: "baby" }));
    c.settings.update((s) => ({ ...s, holdSeconds }));
    window.history.replaceState(null, "", "/settings");
    render(App, { controller: c });
    await openAdvancedPage();
  }

  it("shows the default 20 s in plain words", async () => {
    await openAdvancedAsBaby(5);
    expect(await screen.findByTestId("gate_window_20")).toHaveAttribute("aria-pressed", "true");
    expect(screen.getByTestId("gate_window_row")).not.toHaveTextContent(/window|hold/i);
    expect(screen.getByTestId("gate_window_row")).toHaveTextContent("how many seconds");
  });

  it("offers only 30, 45 and 60 s at a hold of 15 s and shows 30 s", async () => {
    await openAdvancedAsBaby(15);
    expect(await screen.findByTestId("gate_window_30")).toHaveAttribute("aria-pressed", "true");
    expect(screen.queryByTestId("gate_window_10")).toBeNull();
    expect(screen.queryByTestId("gate_window_20")).toBeNull();
  });
});
