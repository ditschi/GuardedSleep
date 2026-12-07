import type { DeviceStatus } from "@guardedsleep/core-wasm";
import { describe, expect, it } from "vitest";
import { Effects, Sink, parentModelHarness } from "../../test/parent-model-harness";
import { linkStatus } from "../../test/link-status";
import { elapsedAt } from "../time";

type OtherParent = NonNullable<DeviceStatus["other_parent"]>;

/** The baby hub tells each parent about the other one in `device_status.other_parent`. */
const peer = (otherParent?: OtherParent): DeviceStatus => ({
  battery_pct: 80,
  charging: true,
  ringer: "normal",
  dnd: "off",
  dnd_access: true,
  alarms_allowed: true,
  other_parent: otherParent,
});

function setup() {
  const h = parentModelHarness(new Sink(), new Effects(), 0.12);
  const now = () => elapsedAt(h.time.now);
  return {
    get state() {
      return h.state;
    },
    connect: (): void => h.model.onStatus(linkStatus("connected"), now()),
    lose: (): void =>
      h.model.onStatus(linkStatus("reconnecting", { level: 1, last_alive_ms: 1000 }), now()),
    otherParent: (s?: OtherParent): void =>
      h.model.onEvent({ type: "peer_status", status: peer(s) }, now()),
  };
}

describe("other parent status (multi-parent-pairings slice e)", () => {
  // spec: connection-status/other-parent-leaves
  it("says the other parent is connected, then not connected, and the bar stays green", () => {
    const t = setup();
    t.connect();
    t.otherParent("connected");
    expect(t.state.otherParent).toBe("connected");

    t.otherParent("absent");

    expect(t.state.otherParent).toBe("absent");
    expect(t.state.link).toMatchObject({ phase: "connected", level: 0 });
    expect(t.state.link.quality).not.toBe("poor");
  });

  // spec: connection-status/own-link-down
  it("hides the line while its own link is not connected and shows it again afterwards", () => {
    const t = setup();
    t.connect();
    t.otherParent("connected");
    expect(t.state.otherParent).toBe("connected");

    t.lose();
    expect(t.state.otherParent).toBeNull();

    t.connect();
    expect(t.state.otherParent).toBe("connected");
  });

  // No scenario names this; the requirement "Other parent status" does.
  it.each<[string, OtherParent | undefined]>([
    ["one parent pairing", "none"],
    ["a baby that does not tell", undefined],
  ])("shows no line for %s", (_name, status) => {
    const t = setup();
    t.connect();
    t.otherParent("connected");
    expect(t.state.otherParent).toBe("connected");

    t.otherParent(status);

    expect(t.state.otherParent).toBeNull();
  });
});
