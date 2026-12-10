import { fireEvent, render, screen } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { defaultParentTalkFields, defaultWebTalk } from "../contract";
import TalkHarness from "../../test/TalkTestHarness.svelte";
import { elapsedAt } from "../time";
import type { TalkView } from "./talk-view";

// The listen runs from 5.0 s to 65.0 s on the page clock of these tests.
const LISTEN_END = elapsedAt(65_000);

describe("after-talk listening on the tile (fix-field-test-audio group 8)", () => {
  beforeEach(() => vi.useFakeTimers());
  afterEach(() => vi.useRealTimers());

  function mount(nowMs: number, over: Partial<TalkView> = {}) {
    const onpress = vi.fn();
    const onkeeplisten = vi.fn();
    const onstoplisten = vi.fn();
    render(TalkHarness, {
      talk: { ...defaultParentTalkFields(), afterTalkListenUntilElapsedMs: LISTEN_END, ...over },
      web: defaultWebTalk(),
      nowMs: elapsedAt(nowMs),
      nowWallMs: 0,
      onpress,
      onrelease: vi.fn(),
      onkeeplisten,
      onstoplisten,
    });
    return { onpress, onkeeplisten, onstoplisten, tile: screen.getByTestId("parent_talk") };
  }

  // spec: talk-back/web-shows-after-talk-listening
  it("reads 'Listening · {seconds} s' on the tile after the release", () => {
    expect(mount(5_000).tile).toHaveTextContent("Listening · 60 s");
  });

  // spec: talk-back/web-shows-after-talk-listening
  it("counts the listen down second by second", () => {
    expect(mount(8_000).tile).toHaveTextContent("Listening · 57 s");
  });

  // spec: talk-back/web-shows-after-talk-listening
  it("reads 'Hold to talk' when no listen window runs", () => {
    const { tile } = mount(65_000, { afterTalkListenUntilElapsedMs: null });
    expect(tile).toHaveTextContent("Hold to talk");
    expect(tile).not.toHaveTextContent("Listening");
  });

  // spec: talk-back/talk-again-while-listening
  it("a press during the listen still starts a talk request", async () => {
    const { onpress, tile } = mount(12_000);
    await fireEvent.pointerDown(tile, { pointerId: 1, button: 0, clientY: 100 });
    vi.advanceTimersByTime(500);
    expect(onpress).toHaveBeenCalledOnce();
  });

  // spec: talk-back/talk-again-while-listening
  it("the requesting look replaces the listening look", () => {
    const { tile } = mount(12_000, { talk: { kind: "requesting" } });
    expect(tile).toHaveTextContent("One moment");
    expect(tile).not.toHaveTextContent("Listening");
  });

  // spec: talk-back/keep-listening
  it("tapping the keep-listening line asks for permanent listening", async () => {
    const { onkeeplisten } = mount(8_000);
    await fireEvent.click(screen.getByText(/tap to keep listening/));
    expect(onkeeplisten).toHaveBeenCalledOnce();
  });

  // spec: talk-back/stop-the-after-talk-listen
  it("shows a Stop control that ends the listen", async () => {
    const { onstoplisten } = mount(8_000);
    await fireEvent.click(screen.getByTestId("talk_after_listen_stop"));
    expect(onstoplisten).toHaveBeenCalledOnce();
  });

  // spec: talk-back/stop-the-after-talk-listen
  it("shows no Stop control without a listen window", () => {
    mount(65_000, { afterTalkListenUntilElapsedMs: null });
    expect(screen.queryByTestId("talk_after_listen_stop")).toBeNull();
  });
});
