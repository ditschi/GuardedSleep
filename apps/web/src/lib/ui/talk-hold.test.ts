import { fireEvent, render, screen } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { defaultParentTalkFields, defaultWebTalk } from "../contract";
import TalkHarness from "../../test/TalkTestHarness.svelte";
import { elapsedAt } from "../time";

// `talk-back-deliberate-hold` slice 2: the browser tile asks for a talk only after a 500 ms hold.
describe("Talk tile deliberate hold", () => {
  beforeEach(() => vi.useFakeTimers());
  afterEach(() => {
    vi.useRealTimers();
    vi.unstubAllGlobals();
  });

  function mount() {
    const onpress = vi.fn();
    const onrelease = vi.fn();
    render(TalkHarness, {
      talk: defaultParentTalkFields(),
      web: defaultWebTalk(),
      nowMs: elapsedAt(0),
      nowWallMs: 0,
      onpress,
      onrelease,
      onkeeplisten: vi.fn(),
    });
    return { onpress, onrelease, button: screen.getByTestId("parent_talk") };
  }

  const press = (button: HTMLElement) =>
    fireEvent.pointerDown(button, { pointerId: 1, button: 0, clientY: 100 });

  // spec: web-client/browser-press-shorter-than-the-hold
  it("a 400 ms press sends nothing and shows the hint", async () => {
    const { onpress, onrelease, button } = mount();
    await press(button);
    vi.advanceTimersByTime(400);
    await fireEvent.pointerUp(button, { pointerId: 1 });
    vi.advanceTimersByTime(100);
    expect(onpress).not.toHaveBeenCalled();
    expect(onrelease).not.toHaveBeenCalled();
    expect(screen.getByTestId("parent_talk_state")).toHaveTextContent("Hold the button to talk");
  });

  // spec: web-client/browser-press-shorter-than-the-hold
  it("Space held for 400 ms sends nothing", async () => {
    const { onpress, button } = mount();
    await fireEvent.keyDown(button, { key: " " });
    vi.advanceTimersByTime(400);
    await fireEvent.keyUp(button, { key: " " });
    expect(onpress).not.toHaveBeenCalled();
  });

  // spec: web-client/browser-hold-reaches-500-ms
  it("a pointer hold of 500 ms fires onpress", async () => {
    const { onpress, button } = mount();
    await press(button);
    vi.advanceTimersByTime(499);
    expect(onpress).not.toHaveBeenCalled();
    vi.advanceTimersByTime(1);
    expect(onpress).toHaveBeenCalledOnce();
  });

  // spec: web-client/browser-hold-reaches-500-ms
  it("Space held for 500 ms fires onpress", async () => {
    const { onpress, button } = mount();
    await fireEvent.keyDown(button, { key: " " });
    vi.advanceTimersByTime(499);
    expect(onpress).not.toHaveBeenCalled();
    vi.advanceTimersByTime(1);
    expect(onpress).toHaveBeenCalledOnce();
  });

  // spec: web-client/browser-hold-reaches-500-ms
  it("the ring attribute is set during the hold and cleared on release", async () => {
    const { button } = mount();
    expect(button).not.toHaveAttribute("data-ring");
    await press(button);
    vi.advanceTimersByTime(250);
    expect(button).toHaveAttribute("data-ring", "fill");
    await fireEvent.pointerUp(button, { pointerId: 1 });
    expect(button).not.toHaveAttribute("data-ring");
  });

  // spec: web-client/browser-hold-reaches-500-ms
  it("the ring is static under prefers-reduced-motion", async () => {
    vi.stubGlobal("matchMedia", (query: string) => ({
      matches: query.includes("prefers-reduced-motion"),
      media: query,
      addEventListener: () => {},
      removeEventListener: () => {},
    }));
    const { button } = mount();
    await press(button);
    vi.advanceTimersByTime(250);
    expect(button).toHaveAttribute("data-ring", "static");
  });
});
