import { fireEvent, screen } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { mountTalk } from "../../test/talk-mount";
import { elapsedAt } from "../time";

// `talk-back-deliberate-hold` slice 3: a screen reader sends a click without any hold.
describe("Talk tile with a screen reader", () => {
  beforeEach(() => vi.useFakeTimers());
  afterEach(() => vi.useRealTimers());

  // spec: web-client/screen-reader-in-the-browser
  it("a click without a hold starts the talk", async () => {
    const { onpress, button } = mountTalk();
    await fireEvent.click(button);
    expect(onpress).toHaveBeenCalledOnce();
  });

  // spec: web-client/screen-reader-in-the-browser
  it("the Stop button ends a running talk", async () => {
    const { onrelease } = mountTalk({
      talk: { kind: "talking", untilElapsedMs: elapsedAt(30_000) },
    });
    await fireEvent.click(screen.getByTestId("parent_talk_stop"));
    expect(onrelease).toHaveBeenCalledOnce();
  });

  // spec: web-client/screen-reader-in-the-browser
  it("Escape ends a running talk", async () => {
    const { onrelease, button } = mountTalk({
      talk: { kind: "talking", untilElapsedMs: elapsedAt(30_000) },
    });
    await fireEvent.keyDown(button, { key: "Escape" });
    expect(onrelease).toHaveBeenCalledOnce();
  });
});
