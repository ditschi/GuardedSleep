import { fireEvent, screen } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { mountTalk } from "../../test/talk-mount";

// `talk-back-deliberate-hold` slice 2: the browser tile asks for a talk only after a 500 ms hold.
describe("Talk tile deliberate hold", () => {
  beforeEach(() => vi.useFakeTimers());
  afterEach(() => {
    vi.useRealTimers();
    vi.unstubAllGlobals();
  });

  const press = (button: HTMLElement) =>
    fireEvent.pointerDown(button, { pointerId: 1, button: 0, clientY: 100 });

  // spec: web-client/browser-press-shorter-than-the-hold
  it("a 400 ms press sends nothing and shows the hint", async () => {
    const { onpress, onrelease, button } = mountTalk();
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
    const { onpress, button } = mountTalk();
    await fireEvent.keyDown(button, { key: " " });
    vi.advanceTimersByTime(400);
    await fireEvent.keyUp(button, { key: " " });
    expect(onpress).not.toHaveBeenCalled();
  });

  // spec: web-client/browser-hold-reaches-500-ms
  it("a pointer hold of 500 ms fires onpress", async () => {
    const { onpress, button } = mountTalk();
    await press(button);
    vi.advanceTimersByTime(499);
    expect(onpress).not.toHaveBeenCalled();
    vi.advanceTimersByTime(1);
    expect(onpress).toHaveBeenCalledOnce();
  });

  // spec: web-client/browser-hold-reaches-500-ms
  it("Space held for 500 ms fires onpress", async () => {
    const { onpress, button } = mountTalk();
    await fireEvent.keyDown(button, { key: " " });
    vi.advanceTimersByTime(499);
    expect(onpress).not.toHaveBeenCalled();
    vi.advanceTimersByTime(1);
    expect(onpress).toHaveBeenCalledOnce();
  });

  // spec: web-client/browser-hold-reaches-500-ms
  it("the ring attribute is set during the hold and cleared on release", async () => {
    const { button } = mountTalk();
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
    const { button } = mountTalk();
    await press(button);
    vi.advanceTimersByTime(250);
    expect(button).toHaveAttribute("data-ring", "static");
  });
});
