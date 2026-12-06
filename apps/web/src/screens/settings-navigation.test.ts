import { screen, waitFor } from "@testing-library/svelte";
import { describe, expect, it } from "vitest";
import { open, parentController, resetScreenAfterEach } from "../test/screen-fixtures";

resetScreenAfterEach();

describe("settings navigation (fix-field-test-audio group 5)", () => {
  // spec: device-setup/web-monitoring-ends-under-settings
  it("goes Home when monitoring ends while Settings is open", async () => {
    const c = parentController();
    open("/settings", c);
    expect(await screen.findByTestId("settings_title")).toBeInTheDocument();

    c.app.update((s) => ({ ...s, monitoring: false }));

    await waitFor(() => expect(window.location.pathname).toBe("/"));
    expect(screen.queryByTestId("settings_title")).toBeNull();
    expect(screen.getByRole("heading", { level: 1 })).toHaveTextContent("Use this device as");
  });
});
