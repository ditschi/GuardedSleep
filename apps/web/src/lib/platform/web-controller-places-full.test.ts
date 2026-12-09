import { get } from "svelte/store";
import { describe, expect, it } from "vitest";
import {
  emit,
  emitStatus,
  flush,
  pairedParent,
  restartMonitoring,
  setup,
} from "../../test/controller-fixtures";

type Full = { placesFull?: boolean };

/** `baby-hub-five-parents` 4.6: the web parent's whole path when the baby device is full. */
async function fullParent() {
  const t = setup();
  await pairedParent(t);
  t.core.script = () => [
    emit({ type: "places_full" }),
    { type: "clear_resume" },
    emitStatus({ state: "stopped", cause: "places_full" }),
  ];
  t.time.advance(250);
  await flush();
  return t;
}

describe("WebController: places full", () => {
  // spec: link-supervision/grandma-stays-on-home
  it("shows the notice state and keeps the pairing", async () => {
    const t = await fullParent();
    expect((get(t.controller.parent) as Full).placesFull).toBe(true);
    expect(get(t.controller.app).paired).toBe(true);
  });

  // spec: connection-status/after-ok
  it("OK ends the run and goes back to Home", async () => {
    const t = await fullParent();
    t.controller.acknowledgePlacesFull();
    expect((get(t.controller.parent) as Full).placesFull).toBe(false);
    expect(get(t.controller.app).monitoring).toBe(false);
  });

  // spec: link-supervision/mum-after-a-restart-failure-guard
  it("a new start after the notice resumes from nothing", async () => {
    const t = await fullParent();
    t.controller.acknowledgePlacesFull();
    t.core.script = () => [];
    await restartMonitoring(t);
    expect(t.core.configs[t.core.configs.length - 1]?.connected_since_start).toBe(false);
  });

  // spec: link-supervision/remote-rejoin
  it("let another parent device join sends request_rejoin to the core", async () => {
    const t = setup();
    await pairedParent(t);
    t.controller.letAnotherParentJoin();
    await flush();
    expect(t.core.inputs).toContainEqual({ type: "request_rejoin" });
  });
});
