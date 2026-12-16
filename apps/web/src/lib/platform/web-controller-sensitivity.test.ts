import { get } from "svelte/store";
import { describe, expect, it, vi } from "vitest";
import {
  emit,
  emitStatus,
  flush,
  pairedParent,
  setup,
  startBabyPairing,
} from "../../test/controller-fixtures";
import { FakeRememberStore } from "../../test/fake-remember-store";

/**
 * The web parent and baby around a remote gate change (`parent-adjusts-sensitivity` slice 12).
 * The controller forwards the parent's request to the core and reads its words back; a remote
 * value is never stored.
 */

describe("WebController: parent Sensitivity", () => {
  // spec: audio-monitoring/web-parent-on-an-android-baby
  it("sends the request and the undo to the core's link", async () => {
    const t = setup();
    await pairedParent(t);

    t.controller.requestNoiseGate({ threshold: 0.05, holdMs: 3_000 });
    t.controller.requestNoiseGate({ threshold: null, holdMs: 8_000 });
    t.controller.undoNoiseGate();

    expect(t.core.inputs).toContainEqual({
      type: "request_noise_gate",
      threshold: 0.05,
      hold_ms: 3_000,
      window_ms: null,
    });
    expect(t.core.inputs).toContainEqual({
      type: "request_noise_gate",
      threshold: null,
      hold_ms: 8_000,
      window_ms: null,
    });
    expect(t.core.types()).toContain("undo_noise_gate");
  });

  // spec: device-setup/parent-changes-the-window
  it("sends the window with the request, in milliseconds", async () => {
    const t = setup();
    await pairedParent(t);

    t.controller.requestNoiseGate({ threshold: null, holdMs: null, windowMs: 10_000 });

    expect(t.core.inputs).toContainEqual({
      type: "request_noise_gate",
      threshold: null,
      hold_ms: null,
      window_ms: 10_000,
    });
  });

  // spec: audio-monitoring/web-parent-on-an-android-baby
  it("shows the core's words on the parent store", async () => {
    const t = setup();
    await pairedParent(t);
    t.core.script = () => [
      emitStatus({ state: "connected" }),
      emit({ type: "gate_control", allowed: true }),
      emit({ type: "noise_gate_request", state: "applied" }),
    ];
    t.time.advance(250);
    await flush();

    expect(get(t.controller.parent).sensitivity).toMatchObject({
      button: "enabled",
      request: "applied",
    });
  });

  // spec: audio-monitoring/hold-warning
  it("answers the warning for a chosen gate with the core's", () => {
    const t = setup();
    expect(t.controller.gateWarning({ threshold: 0.02, holdMs: 20_000 })).toBe("alerts_late");
    expect(t.controller.gateWarning({ threshold: 0.2, holdMs: 3_000 })).toBe(
      "may_not_hear_quiet_crying",
    );
    expect(t.controller.gateWarning({ threshold: 0.02, holdMs: 3_000 })).toBe("none");
  });
});

describe("WebController: web baby takes a remote gate change", () => {
  // spec: audio-monitoring/web-baby-keeps-nothing-after-closing
  it("stores nothing of it, also not in the remembered browser record", async () => {
    const setItem = vi.spyOn(Storage.prototype, "setItem");
    const store = new FakeRememberStore();
    const t = setup({ rememberStore: store });
    await flush();
    t.controller.setRememberBrowser(true);
    await startBabyPairing(t);
    await flush();
    const before = {
      calls: [...store.calls],
      record: JSON.stringify(store.record),
      writes: setItem.mock.calls.length,
    };

    t.core.script = () => [
      emit({
        type: "noise_gate_changed",
        threshold: 0.4,
        hold_ms: 9_000,
        window_ms: 20_000,
        source: "parent",
      }),
    ];
    t.time.advance(250);
    await flush();

    expect(JSON.stringify(store.record)).toBe(before.record);
    expect(store.calls).toEqual(before.calls);
    expect(setItem.mock.calls).toHaveLength(before.writes);
    expect(window.localStorage.length + window.sessionStorage.length).toBe(0);
    // The baby's own settings stay its own: a "parent" source never changes them.
    expect(get(t.controller.settings).threshold).not.toBe(0.4);
  });
});
