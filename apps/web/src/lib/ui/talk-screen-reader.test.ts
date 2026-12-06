import { fireEvent, render, screen } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { defaultParentTalkFields, defaultWebTalk } from "../contract";
import TalkHarness from "../../test/TalkTestHarness.svelte";
import { elapsedAt } from "../time";
import type { TalkView } from "./talk-view";

// `talk-back-deliberate-hold` slice 3: a screen reader sends a click without any hold.
describe("Talk tile with a screen reader", () => {
  beforeEach(() => vi.useFakeTimers());
  afterEach(() => vi.useRealTimers());

  function mount(over: Partial<TalkView> = {}) {
    const onpress = vi.fn();
    const onrelease = vi.fn();
    render(TalkHarness, {
      talk: { ...defaultParentTalkFields(), ...over },
      web: defaultWebTalk(),
      nowMs: elapsedAt(0),
      nowWallMs: 0,
      onpress,
      onrelease,
      onkeeplisten: vi.fn(),
    });
    return { onpress, onrelease, button: screen.getByTestId("parent_talk") };
  }

  // spec: web-client/screen-reader-in-the-browser
  it("a click without a hold starts the talk", async () => {
    const { onpress, button } = mount();
    await fireEvent.click(button);
    expect(onpress).toHaveBeenCalledOnce();
  });

  // spec: web-client/screen-reader-in-the-browser
  it("the Stop button ends a running talk", async () => {
    const { onrelease } = mount({ talk: { kind: "talking", untilElapsedMs: elapsedAt(30_000) } });
    await fireEvent.click(screen.getByTestId("parent_talk_stop"));
    expect(onrelease).toHaveBeenCalledOnce();
  });

  // spec: web-client/screen-reader-in-the-browser
  it("Escape ends a running talk", async () => {
    const { onrelease, button } = mount({
      talk: { kind: "talking", untilElapsedMs: elapsedAt(30_000) },
    });
    await fireEvent.keyDown(button, { key: "Escape" });
    expect(onrelease).toHaveBeenCalledOnce();
  });
});
