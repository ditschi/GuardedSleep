import { render, screen } from "@testing-library/svelte";
import { vi } from "vitest";
import { defaultParentTalkFields, defaultWebTalk } from "../lib/contract";
import { elapsedAt } from "../lib/time";
import type { TalkView } from "../lib/ui/talk-view";
import TalkHarness from "./TalkTestHarness.svelte";

/** Test only: mounts the talk tile with spy callbacks and returns them with the button. */
export function mountTalk(over: Partial<TalkView> = {}) {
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
    onstoplisten: vi.fn(),
  });
  return { onpress, onrelease, button: screen.getByTestId("parent_talk") };
}
