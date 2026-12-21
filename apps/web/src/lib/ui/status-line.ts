import type { AlertSettingUi, ChildEndKind, ParentMonitorState } from "../contract";

/*
 * The one line at the top of the parent monitor: what the phone does now and when that changes.
 * A pure function of the contract model, mirroring `StatusLine.kt`; the screen only renders it.
 */

export type StatusLine =
  | { kind: "at_once" }
  | { kind: "screen_only" }
  | { kind: "custom"; setting: AlertSettingUi }
  | { kind: "paused"; untilWallMs: number }
  | { kind: "gentle"; untilWallMs: number }
  | { kind: "other_child"; mode: "visit" | "stay"; name: string | null; untilWallMs: number | null }
  | { kind: "child_end"; end: ChildEndKind; name: string | null }
  | { kind: "listening" }
  | { kind: "noise_now" };

function watching(setting: AlertSettingUi): StatusLine {
  if (!setting.vibration.on && !setting.sound.on) return { kind: "screen_only" };
  const atOnce =
    setting.vibration.on &&
    setting.sound.on &&
    setting.vibration.delayMs === 0 &&
    setting.sound.delayMs === 0;
  return atOnce ? { kind: "at_once" } : { kind: "custom", setting };
}

/**
 * The line for `p`, or null while there is nothing to promise (no link). `sessionDefault` is the
 * stored default setting, used until the platform has sent the session's own.
 */
/** True while the note after the end of Quiet stands in for the line (the clock ends it). */
export function pauseEndedNoteShows(p: ParentMonitorState, wallMs: number): boolean {
  const until = p.pauseEndedNoteUntilWallMs;
  return until !== null && until > wallMs && !(p.pause !== null && p.pause.untilWallMs > wallMs);
}

function otherParentLine(p: ParentMonitorState): StatusLine | null {
  if (p.link.phase !== "connected" || p.noiseAlertActive) return null;
  if (p.otherChildState !== null) {
    return {
      kind: "other_child",
      mode: p.otherChildState.mode,
      name: p.otherChildState.name,
      untilWallMs: p.otherChildState.untilWallMs,
    };
  }
  if (p.otherChildEnd !== null)
    return { kind: "child_end", end: p.otherChildEnd.kind, name: p.otherChildEnd.name };
  return null;
}

export function statusLineOf(
  p: ParentMonitorState,
  sessionDefault: AlertSettingUi,
  wallMs: number,
): StatusLine | null {
  // The other parent's state outranks Quiet, the gentle start and Listen, but not an alert
  // (design D8b); the core sends no alert while it holds the state.
  const other = otherParentLine(p);
  if (other !== null) return other;
  if (p.pause !== null && p.pause.untilWallMs > wallMs) {
    return { kind: "paused", untilWallMs: p.pause.untilWallMs };
  }
  if (p.link.phase !== "connected") return null;
  if (p.listen === "on") return { kind: "listening" };
  if (p.noiseAlertActive) return { kind: "noise_now" };
  if (p.softWindowUntilWallMs !== null && p.softWindowUntilWallMs > wallMs) {
    return { kind: "gentle", untilWallMs: p.softWindowUntilWallMs };
  }
  return watching(p.alertSetting ?? sessionDefault);
}
