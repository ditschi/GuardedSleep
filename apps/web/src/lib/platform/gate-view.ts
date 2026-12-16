import type { CoreApi, DeviceStatus, LinkEvent } from "@guardedsleep/core-wasm";
import type { GateRequestUi, SensitivityUi } from "../contract";
import { otherParentOf } from "./status-mapping";

type Event<T extends LinkEvent["type"]> = Extract<LinkEvent, { type: T }>;

/**
 * What the parent's Sensitivity control shows: only the core's words about this device's own gate
 * request, kept as it said them (`parent-adjusts-sensitivity`). It holds no rule of its own.
 */
export class GateView {
  private request: GateRequestUi | null = null;
  private tooSoon = false;
  private undo = false;
  private allowed: boolean | null = null;

  constructor(private readonly warningOf: CoreApi["gateWarning"]) {}

  onRequest(e: Event<"noise_gate_request">): void {
    this.request = e.state;
    this.tooSoon = false;
  }

  onTooSoon(): void {
    this.tooSoon = true;
  }

  onUndo(e: Event<"noise_gate_undo">): void {
    this.undo = e.available;
  }

  onControl(e: Event<"gate_control">): void {
    this.allowed = e.allowed;
  }

  reset(): void {
    this.request = null;
    this.tooSoon = false;
    this.undo = false;
    this.allowed = null;
  }

  view(connected: boolean, status: DeviceStatus | null): SensitivityUi {
    const other = otherParentOf(status);
    return {
      button: connected ? this.button() : "hidden",
      // The core ends a pending request in 11 s even on a lost link; a model reset forgets it.
      request: this.request,
      tooSoon: this.tooSoon && connected,
      ...this.values(status),
      relation: connected ? (status?.other_parent_gate ?? null) : null,
      ownSettingStatement: connected && (other === "connected" || other === "absent"),
      undoAvailable: this.undo && connected,
    };
  }

  /** The baby's gate as last reported, with the core's warning for it. */
  private values(status: DeviceStatus | null): Pick<SensitivityUi, "values" | "warning"> {
    const threshold = status?.noise_threshold;
    const holdMs = status?.noise_hold_ms;
    const windowMs = status?.noise_window_ms;
    if (threshold == null || holdMs == null) return { values: null, warning: "none" };
    return {
      values: {
        threshold,
        holdSeconds: Math.round(holdMs / 1000),
        windowSeconds: windowMs == null ? null : Math.round(windowMs / 1000),
      },
      warning: this.warningOf(threshold, holdMs),
    };
  }

  private button(): SensitivityUi["button"] {
    if (this.allowed === null) return "hidden";
    return this.allowed ? "enabled" : "disabled_needs_reconnect";
  }
}
