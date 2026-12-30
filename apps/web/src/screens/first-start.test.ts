import { screen } from "@testing-library/svelte";
import { describe, expect, it, vi } from "vitest";
import { flush, setup, startBabyPairing } from "../test/controller-fixtures";
import { open, resetScreenAfterEach } from "../test/screen-fixtures";
import type { TalkMicPort } from "../lib/platform/web-controller";

resetScreenAfterEach();

describe("first start of the web client", () => {
  // spec: device-setup/web-client
  it("shows no permission screen and asks for the microphone only at first use", async () => {
    const request = vi.fn(() => Promise.resolve("granted" as const));
    const talkMic: TalkMicPort = {
      supported: true,
      query: () => Promise.resolve("prompt"),
      request,
    };
    const t = setup({ talkMic });

    open("/", t.controller);
    await flush();
    expect(screen.getByTestId("role_title")).toBeInTheDocument();
    expect(screen.queryByTestId("permissions_screen")).not.toBeInTheDocument();
    expect(request).not.toHaveBeenCalled();

    // First use: the baby unit explains first, the browser is asked on the button.
    await startBabyPairing(t);
    expect(request).not.toHaveBeenCalled();
    t.controller.allowMicrophone();
    await flush();
    expect(request).toHaveBeenCalledTimes(1);
  });
});
