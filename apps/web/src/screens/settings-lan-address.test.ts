import { fireEvent, render, screen, within } from "@testing-library/svelte";
import { afterEach, describe, expect, it } from "vitest";
import App from "../App.svelte";
import { createFakeController, type FakeController } from "../lib/contract/fake-controller";

function open(c: FakeController): void {
  window.history.replaceState(null, "", "/settings");
  render(App, { controller: c });
}

function controller(localMode: boolean, address: string | null): FakeController {
  const c = createFakeController();
  Object.assign(c, { localMode });
  c.lanAddress.set(address);
  return c;
}

async function confirmAdvanced(): Promise<void> {
  await fireEvent.click(await screen.findByTestId("settings_advanced_toggle"));
  const dialog = screen.getByTestId("dialog_advanced");
  await fireEvent.click(within(dialog).getByTestId("dialog_advanced_confirm"));
}

describe("Advanced: the PC's own LAN address", () => {
  afterEach(() => window.history.replaceState(null, "", "/"));

  it("is hidden until the advanced settings are confirmed", async () => {
    open(controller(true, "192.168.1.20:8788"));
    await screen.findByTestId("settings_title");
    expect(screen.queryByTestId("advanced_lan_address")).toBeNull();
    await confirmAdvanced();
    expect(await screen.findByTestId("advanced_lan_address")).toHaveTextContent(
      "192.168.1.20:8788",
    );
  });

  it("is not shown outside local mode", async () => {
    open(controller(false, "192.168.1.20:8788"));
    await confirmAdvanced();
    await screen.findByTestId("settings_url_input");
    expect(screen.queryByTestId("advanced_lan_address")).toBeNull();
  });

  it("is not shown without an address", async () => {
    open(controller(true, null));
    await confirmAdvanced();
    await screen.findByTestId("settings_url_input");
    expect(screen.queryByTestId("advanced_lan_address")).toBeNull();
  });
});
