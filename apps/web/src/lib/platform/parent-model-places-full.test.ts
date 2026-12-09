import { describe, expect, it } from "vitest";
import { Effects, Sink, parentModelHarness } from "../../test/parent-model-harness";
import { linkStatus } from "../../test/link-status";
import { elapsedAt } from "../time";

/** `baby-hub-five-parents` 4.6: the core says places full; the model publishes the notice state. */
function setup() {
  const sink = new Sink();
  const h = parentModelHarness(sink, new Effects(), 0.12);
  const now = () => elapsedAt(h.time.now);
  return {
    sink,
    get state() {
      return h.state;
    },
    model: h.model,
    status: (cause: string | null): void =>
      h.model.onStatus(linkStatus("reconnecting", { level: 1, cause, last_alive_ms: 1000 }), now()),
    full: (): void => h.model.onEvent({ type: "places_full" }, now()),
  };
}

describe("places full on the web parent", () => {
  // spec: link-supervision/grandma-stays-on-home
  it("the places_full event raises the notice state and one soft notice, once", () => {
    const t = setup();
    t.status(null);
    t.full();
    t.full();
    expect((t.state as { placesFull?: boolean }).placesFull).toBe(true);
    expect(t.sink.notices.filter((n) => (n.type as string) === "places_full")).toHaveLength(1);
  });

  // spec: connection-status/mum-learns-why
  it("the places_full cause is placesTaken on the link, other causes are not", () => {
    const t = setup();
    t.status("places_full");
    expect((t.state.link as { placesTaken?: boolean }).placesTaken).toBe(true);
    t.status("peer_absent");
    expect((t.state.link as { placesTaken?: boolean }).placesTaken).toBe(false);
  });

  // spec: connection-status/after-ok
  it("OK clears the notice state", () => {
    const t = setup();
    t.status(null);
    t.full();
    t.model.acknowledgePlacesFull();
    expect((t.state as { placesFull?: boolean }).placesFull).toBe(false);
  });
});
