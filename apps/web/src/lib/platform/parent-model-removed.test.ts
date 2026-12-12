import { describe, expect, it } from "vitest";
import { Effects, Sink, parentModelHarness } from "../../test/parent-model-harness";
import { elapsedAt } from "../time";

/** `parent-manager-role`: the baby device proved it removed this device. */
describe("removed on the web parent", () => {
  // spec: parent-manager/delivered
  it("the removed event raises the card state and one soft notice, once; OK clears it", () => {
    const sink = new Sink();
    const h = parentModelHarness(sink, new Effects(), 0.12);
    const now = () => elapsedAt(h.time.now);
    h.model.onEvent({ type: "removed" }, now());
    h.model.onEvent({ type: "removed" }, now());
    expect(h.state.removed).toBe(true);
    expect(sink.notices.filter((n) => n.type === "removed")).toHaveLength(1);
    h.model.acknowledgeRemoved();
    expect(h.state.removed).toBe(false);
  });
});
