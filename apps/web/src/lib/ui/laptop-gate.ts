import type { LinkUi } from "../contract";

/**
 * The laptop parent's start checks (`offline-lan`, "Alarm safety on a laptop parent"): first the
 * test tone must be confirmed, then the link must have reached the baby device. Only after both
 * does the screen say monitoring started. The UI decides no alarm: link supervision stays in the
 * core, and "reached" reads the core's own link state (connected now, or alive once this run).
 */
export type LaptopGateStage = "tone" | "reach" | "ready";

export interface LaptopGateInput {
  localMode: boolean;
  toneConfirmed: boolean;
  link: LinkUi;
}

export function laptopGateStage(input: LaptopGateInput): LaptopGateStage {
  if (!input.localMode) return "ready";
  if (!input.toneConfirmed) return "tone";
  const reached = input.link.phase === "connected" || input.link.lastAliveElapsedMs !== null;
  return reached ? "ready" : "reach";
}

/**
 * How long the reach stage may wait before the screen adds a plain hint. Text only: the core still
 * decides link loss and alarms, so this timer never raises or hides anything safety-relevant.
 */
export const REACH_HINT_AFTER_MS = 20_000;
