import type { LinkEvent } from "@guardedsleep/core-wasm";
import { describe, expect, it } from "vitest";
import { Effects, Sink, parentModelHarness } from "../../test/parent-model-harness";
import { linkStatus } from "../../test/link-status";
import { elapsedAt } from "../time";
import { tonePlanForLink } from "./audio";

/** A connected web parent model that follows the other parent's child state (`one-quiet-rule`). */
function setup() {
  const sink = new Sink();
  const h = parentModelHarness(sink, new Effects(), 0.12);
  const now = () => elapsedAt(h.time.now);
  const event = (e: LinkEvent): void => h.model.onEvent(e, now());
  h.model.onStatus(linkStatus("connected"), now());
  return {
    sink,
    h,
    event,
    state: () => h.state,
    other: (mode: "visit" | "stay", name = "Anna", untilInMs: number | null = null): void =>
      event({ type: "other_child_state", mode, name, reason: null, until_in_ms: untilInMs }),
    none: (reason: "ended" | "unanswered" | "unconfirmed" | "stopped" | "lost"): void =>
      event({
        type: "other_child_state",
        mode: "none",
        name: "",
        reason,
        until_in_ms: null,
      }),
  };
}

describe("a web parent follows the child state", () => {
  // spec: parent-alerts/a-web-parent-follows-the-state
  it("turns the remaining time of a visit into a wall-clock end", () => {
    const t = setup();
    const wall = t.h.time.wallMs();
    t.other("visit", "Anna", 600_000);
    expect(t.state().otherChildState).toEqual({
      mode: "visit",
      name: "Anna",
      untilWallMs: wall + 600_000,
    });
  });

  // spec: parent-alerts/a-web-parent-follows-the-state
  it("moves the end when a later event carries a new time", () => {
    const t = setup();
    const wall = t.h.time.wallMs();
    t.other("visit", "Anna", 600_000);
    t.other("visit", "Anna", 1_500_000);
    expect(t.state().otherChildState?.untilWallMs).toBe(wall + 1_500_000);
  });

  // spec: parent-alerts/a-web-parent-follows-the-state
  it("shows the other parent's visit with its name", () => {
    const t = setup();
    t.other("visit");
    expect(t.state().otherChildState).toEqual({ mode: "visit", name: "Anna", untilWallMs: null });
  });

  // spec: parent-alerts/a-web-parent-follows-the-state
  it("shows the other parent's stay", () => {
    const t = setup();
    t.other("stay", "Ben");
    expect(t.state().otherChildState).toEqual({ mode: "stay", name: "Ben", untilWallMs: null });
  });

  // spec: parent-alerts/a-web-parent-follows-the-state
  it("an empty name stays empty for the screen to fill in", () => {
    const t = setup();
    t.other("visit", "");
    expect(t.state().otherChildState).toEqual({ mode: "visit", name: null, untilWallMs: null });
  });

  // spec: parent-alerts/a-web-parent-follows-the-state
  it.each([
    ["ended", "ended"],
    ["stopped", "ended"],
    ["unanswered", "unconfirmed"],
    ["unconfirmed", "unconfirmed"],
    ["lost", "lost"],
  ] as const)("the end %s shows the %s line with the remembered name", (reason, kind) => {
    const t = setup();
    t.other("visit", "Anna");
    t.none(reason);
    expect(t.state().otherChildState).toBeNull();
    expect(t.state().otherChildEnd).toEqual({ kind, name: "Anna" });
  });

  // spec: parent-alerts/a-web-parent-follows-the-state
  it("a new state clears the end line", () => {
    const t = setup();
    t.other("visit");
    t.none("ended");
    t.other("stay");
    expect(t.state().otherChildEnd).toBeNull();
  });

  // spec: parent-alerts/a-web-parent-follows-the-state
  it("the end line goes after a few seconds", () => {
    const t = setup();
    t.other("visit");
    t.none("ended");
    t.h.time.advance(60_000);
    t.h.model.onTick(elapsedAt(t.h.time.now));
    expect(t.state().otherChildEnd).toBeNull();
  });

  // spec: parent-alerts/alerts-on-ends-the-silence-on-one-device
  it("Alerts on hides the state here until the core ends it", () => {
    const t = setup();
    t.other("visit");
    t.h.model.alertsOn();
    expect(t.state().otherChildState).toBeNull();
    t.other("visit");
    expect(t.state().otherChildState).toBeNull();
    t.none("ended");
    t.other("visit");
    expect(t.state().otherChildState).toEqual({ mode: "visit", name: "Anna", untilWallMs: null });
  });

  // spec: parent-alerts/gentle-start-after-quiet-ended-at-its-time
  it("a screen_vibration link plays no chain tone but still vibrates for the urgent one", () => {
    const t = setup();
    t.h.model.onStatus(
      linkStatus("connected", { alert_mode: "screen_vibration" }),
      elapsedAt(t.h.time.now),
    );
    t.event({ type: "chain_tone", tone: "soft" });
    t.event({ type: "chain_tone", tone: "urgent" });
    expect(t.sink.log).not.toContain("chainTone:soft");
    expect(t.sink.log).not.toContain("chainTone:urgent");
    expect(t.sink.log).toContain("vibrate");
  });

  // spec: parent-alerts/gentle-start-after-quiet-ended-at-its-time
  it("a screen_vibration snapshot has no tone plan", () => {
    const plan = tonePlanForLink({
      phase: "reconnecting",
      level: 3,
      acknowledged: false,
      causeHint: null,
      wasConnected: true,
      toneless: true,
    });
    expect(plan).toEqual({ toneEveryMs: null, continuousAlarm: false });
  });
});
