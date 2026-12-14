import type { DeviceStatus, LinkEvent } from "@guardedsleep/core-wasm";
import { describe, expect, it } from "vitest";
import { Effects, Sink, parentModelHarness } from "../../test/parent-model-harness";
import { linkStatus } from "../../test/link-status";
import { elapsedAt } from "../time";

/**
 * The web parent's "Sensitivity" control state (`parent-adjusts-sensitivity` slice 12). Every
 * decision is the core's (the 1 s limit, the 11 s window, the warning lines, the relation); the
 * model only keeps the last word it said, as the Android `SensitivityView` does.
 */

const peer = (over: Partial<DeviceStatus> = {}): DeviceStatus => ({
  battery_pct: 80,
  charging: true,
  ringer: "normal",
  dnd: "off",
  dnd_access: true,
  alarms_allowed: true,
  ...over,
});

function setup() {
  const h = parentModelHarness(new Sink(), new Effects(), 0.12);
  const now = () => elapsedAt(h.time.now);
  const event = (e: LinkEvent): void => h.model.onEvent(e, now());
  return {
    get state() {
      return h.state;
    },
    connect: (): void => h.model.onStatus(linkStatus("connected"), now()),
    lose: (): void =>
      h.model.onStatus(linkStatus("reconnecting", { level: 1, last_alive_ms: 1000 }), now()),
    event,
    status: (over: Partial<DeviceStatus> = {}): void =>
      event({ type: "peer_status", status: peer(over) }),
  };
}

describe("web parent Sensitivity control state", () => {
  // spec: device-setup/web-parent-has-the-same-control
  it("offers the button once the core allows it, and only while connected", () => {
    const t = setup();
    t.connect();
    expect(t.state.sensitivity.button).toBe("hidden");

    t.event({ type: "gate_control", allowed: true });
    expect(t.state.sensitivity.button).toBe("enabled");

    t.lose();
    expect(t.state.sensitivity.button).toBe("hidden");
  });

  // spec: audio-monitoring/legacy-unpinned-parent
  it("disables the button with the reconnect reason when the core says no", () => {
    const t = setup();
    t.connect();
    t.event({ type: "gate_control", allowed: false });
    expect(t.state.sensitivity.button).toBe("disabled_needs_reconnect");
  });

  // spec: device-setup/web-parent-has-the-same-control
  it("follows the request states pending, applied and failed", () => {
    const t = setup();
    t.connect();
    t.event({ type: "gate_control", allowed: true });
    expect(t.state.sensitivity.request).toBeNull();

    for (const state of ["pending", "applied", "failed"] as const) {
      t.event({ type: "noise_gate_request", state });
      expect(t.state.sensitivity.request).toBe(state);
    }
  });

  // No scenario names the too-soon notice on the web; the requirement "Rate limit" does.
  it("shows too soon until the next request state arrives", () => {
    const t = setup();
    t.connect();
    t.event({ type: "gate_control", allowed: true });

    t.event({ type: "noise_gate_request_too_soon" });
    expect(t.state.sensitivity.tooSoon).toBe(true);

    t.event({ type: "noise_gate_request", state: "pending" });
    expect(t.state.sensitivity.tooSoon).toBe(false);
  });

  // No scenario names it on the web; the requirement "One-step undo of a remote change" does.
  it("offers Undo only while the core says so", () => {
    const t = setup();
    t.connect();
    t.event({ type: "gate_control", allowed: true });
    t.event({ type: "noise_gate_undo", available: true });
    expect(t.state.sensitivity.undoAvailable).toBe(true);

    t.event({ type: "noise_gate_undo", available: false });
    expect(t.state.sensitivity.undoAvailable).toBe(false);
  });

  // spec: device-setup/web-parent-has-the-same-control
  it("starts with the baby's values from its status, none before", () => {
    const t = setup();
    t.connect();
    t.event({ type: "gate_control", allowed: true });
    expect(t.state.sensitivity.values).toBeNull();

    t.status({ noise_threshold: 0.05, noise_hold_ms: 3_000 });

    expect(t.state.sensitivity.values).toEqual({
      threshold: 0.05,
      holdSeconds: 3,
      windowSeconds: null,
    });
  });

  // spec: audio-monitoring/hold-warning
  it("takes the warning from the core for the values in use", () => {
    const t = setup();
    t.connect();
    t.event({ type: "gate_control", allowed: true });

    t.status({ noise_threshold: 0.02, noise_hold_ms: 20_000 });
    expect(t.state.sensitivity.warning).toBe("alerts_late");

    t.status({ noise_threshold: 0.2, noise_hold_ms: 3_000 });
    expect(t.state.sensitivity.warning).toBe("may_not_hear_quiet_crying");

    t.status({ noise_threshold: 0.02, noise_hold_ms: 3_000 });
    expect(t.state.sensitivity.warning).toBe("none");
  });

  // spec: audio-monitoring/the-chip-stays-while-the-value-is-risky
  it("keeps the warning without the control, on a risky status alone", () => {
    const t = setup();
    t.connect();
    t.status({ noise_threshold: 0.02, noise_hold_ms: 20_000 });
    expect(t.state.sensitivity.warning).toBe("alerts_late");
  });

  // spec: audio-monitoring/own-setting-statement
  it("makes the own-setting statement while the other parent is connected or absent", () => {
    const t = setup();
    t.connect();
    t.event({ type: "gate_control", allowed: true });
    expect(t.state.sensitivity.ownSettingStatement).toBe(false);

    t.status({ other_parent: "connected", other_parent_gate: "less_sensitive" });
    expect(t.state.sensitivity.ownSettingStatement).toBe(true);
    expect(t.state.sensitivity.relation).toBe("less_sensitive");

    t.status({ other_parent: "absent" });
    expect(t.state.sensitivity.ownSettingStatement).toBe(true);
    expect(t.state.sensitivity.relation).toBeNull();

    t.status({ other_parent: "none" });
    expect(t.state.sensitivity.ownSettingStatement).toBe(false);
  });

  // spec: device-setup/not-while-disconnected
  it("shows no too soon, relation or Undo while the own link is down", () => {
    const t = setup();
    t.connect();
    t.event({ type: "gate_control", allowed: true });
    t.status({ other_parent: "connected", other_parent_gate: "same" });
    t.event({ type: "noise_gate_request_too_soon" });
    t.event({ type: "noise_gate_undo", available: true });

    t.lose();

    expect(t.state.sensitivity).toMatchObject({
      button: "hidden",
      tooSoon: false,
      undoAvailable: false,
      relation: null,
      ownSettingStatement: false,
    });
  });

  // spec: device-setup/old-baby-shows-no-window-row
  it("reads the window from the baby's status, and shows none for an old baby", () => {
    const t = setup();
    t.connect();
    t.status({ noise_threshold: 0.12, noise_hold_ms: 5_000 });
    expect(t.state.sensitivity.values).toEqual({
      threshold: 0.12,
      holdSeconds: 5,
      windowSeconds: null,
    });

    t.status({ noise_threshold: 0.12, noise_hold_ms: 5_000, noise_window_ms: 20_000 });
    expect(t.state.sensitivity.values?.windowSeconds).toBe(20);
  });
});
