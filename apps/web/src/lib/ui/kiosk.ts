import type { DeviceBattery, LinkUi, ParentChipUi } from "../contract";
import type { MessageKey } from "../i18n/keys";
import { BABY_BATTERY_LOW_PCT, BATTERY_CRITICAL_PCT } from "./parent-view";

/*
 * The baby device's link mark and status line, mirrored from the Android kiosk (`KioskMark.kt`,
 * `connection-status` "Baby unit edge indicator", "Baby status line", "Baby needs-attention
 * mark"): the state is told by shape and words, never by hue alone.
 */

/** A short bar when fine, nothing at level 0, a dashed top edge at level 1, a pulsing frame from 2. */
export type KioskMarkShape = "none" | "bar" | "split" | "dashed" | "frame";

const STEADY_MARKS: Record<
  Exclude<LinkUi["phase"], "connecting" | "reconnecting">,
  KioskMarkShape
> = {
  connected: "bar",
  // A deliberate stop shows the orange split bar; idle or stopped: the words say so, no mark.
  peer_stopped: "split",
  idle: "none",
  stopped: "none",
  failed_needs_user: "frame",
};

/** While the link escalates the mark follows its level: nothing, a dashed edge, a frame. */
function escalationMark(level: number): KioskMarkShape {
  if (level >= 2) return "frame";
  return level === 1 ? "dashed" : "none";
}

export function kioskMarkShape(link: LinkUi): KioskMarkShape {
  if (link.phase === "connecting" || link.phase === "reconnecting") {
    return escalationMark(link.level);
  }
  return STEADY_MARKS[link.phase];
}

/** The parent chip above the status line: its test id and its catalogue key. */
export const PARENT_CHIP: Record<ParentChipUi, { id: string; key: MessageKey }> = {
  monitoring: { id: "baby_chip_monitoring", key: "native.ui.kiosk.chipMonitoring" },
  waiting: { id: "baby_chip_waiting", key: "native.ui.kiosk.chipWaiting" },
  not_monitoring: { id: "baby_chip_not_monitoring", key: "native.ui.kiosk.chipNotMonitoring" },
};

/** Why the baby device needs a hand: its own battery or charger. */
export type KioskAttention = "not_charging" | "battery_low" | "battery_critical";

/**
 * `chargerSeen`: the charger was connected earlier in this run, so a reading that is not plugged
 * in now means it was pulled. A browser without the Battery API reports `null`: no mark.
 */
export function kioskAttention(
  battery: DeviceBattery | null,
  chargerSeen: boolean,
): KioskAttention | null {
  if (battery === null) return null;
  // Critical counts even while plugged in: a weak charger or a loose cable must not hide it.
  if (battery.pct < BATTERY_CRITICAL_PCT) return "battery_critical";
  if (battery.charging === true) return null;
  if (battery.pct < BABY_BATTERY_LOW_PCT) return "battery_low";
  return chargerSeen ? "not_charging" : null;
}

export const KIOSK_ATTENTION_KEY: Record<KioskAttention, MessageKey> = {
  not_charging: "native.ui.kiosk.attentionNotCharging",
  battery_low: "native.ui.kiosk.attentionBatteryLow",
  battery_critical: "native.ui.kiosk.attentionBatteryCritical",
};

/** The status line: "Listening" while connected, else the baby-side words for the state. */
export function kioskStateKey(link: LinkUi, statusKey: MessageKey): MessageKey {
  return link.phase === "connected" ? "native.ui.kiosk.listening" : statusKey;
}

/**
 * "State · Name" when the connection has a name (a label pattern, never a name inside a
 * sentence); the key-mismatch text is a whole sentence of its own and takes no name.
 */
export function kioskStatusLine(
  t: (key: MessageKey, args?: Record<string, string | number>) => string,
  link: LinkUi,
  statusKey: MessageKey,
  name: string | null,
): string {
  const state = t(kioskStateKey(link, statusKey));
  if (name === null || link.phase === "failed_needs_user") return state;
  return t("native.ui.kiosk.withName", { state, name });
}
