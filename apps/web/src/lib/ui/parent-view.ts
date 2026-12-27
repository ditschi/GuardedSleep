import type {
  LinkUi,
  MissedEventsUi,
  ParentMonitorState,
  PeerStatusUi,
  SilenceStatus,
} from "../contract";
import type { MessageKey } from "../i18n/keys";
import type { Translate } from "../i18n/translate";
import type { GlyphName, Tone } from "./glyphs";
import { formatMinutes } from "./format";
import { coreMessageKey } from "./messages";
import type { Instant } from "./ticker";
import { durationBetween, durationOf, type DurationMs, type ElapsedMs } from "../time";

/*
 * What the parent screens show, derived from the contract model: the ambient bar, the headline,
 * the chip row and which full-screen takes over (alpha-ux-flows.md sections 4.8 and 5). Pure
 * functions of the state and the two clocks, so every case is a table test. Nothing here decides
 * about the link: phase, level and alerts come from the core through the model.
 */

// ---- status bar ------------------------------------------------------------------------------

/**
 * The stage of the link as the bar words it (`connection-status` "Ambient bar per level"). Colour
 * and words follow the core's state and level only; there is no threshold or timer here
 * (AGENTS.md section 5.1). The Android client mirrors this table in `StatusModel.kt`.
 */
export type StatusKind =
  | "connected"
  | "connecting"
  | "reconnecting"
  | "not_connected_yet"
  | "cant_reach"
  | "couldnt_connect"
  | "no_connection"
  | "still_no_connection"
  | "baby_stopped"
  | "needs_pairing"
  | "idle";

export interface StatusLook {
  tone: Tone;
  icon: GlyphName;
  /** Stage changes from level 2 are announced assertively (`connection-status` announcements). */
  assertive: boolean;
  /** Red with the outage duration beside the words. */
  loud: boolean;
}

/** The stage by core level (0, 1, 2, 3 and up) while connecting for the first time, or again. */
const CONNECTING_KINDS: Readonly<Record<"first" | "again", readonly StatusKind[]>> = {
  first: ["connecting", "not_connected_yet", "couldnt_connect", "still_no_connection"],
  again: ["reconnecting", "cant_reach", "no_connection", "still_no_connection"],
};

/** The stage of the phases that have no levels. */
const SETTLED_KINDS: Readonly<
  Record<Exclude<LinkUi["phase"], "connecting" | "reconnecting">, StatusKind>
> = {
  connected: "connected",
  peer_stopped: "baby_stopped",
  failed_needs_user: "needs_pairing",
  idle: "idle",
  stopped: "idle",
};

/** Level 3 and up share the last stage; anything below 1 is the plain stage. */
function levelIndex(level: number): number {
  if (level >= 3) return 3;
  return level === 2 || level === 1 ? level : 0;
}

export function statusKindOf(link: LinkUi): StatusKind {
  if (link.phase !== "connecting" && link.phase !== "reconnecting")
    return SETTLED_KINDS[link.phase];
  const kinds = CONNECTING_KINDS[link.phase === "connecting" ? "first" : "again"];
  return kinds[levelIndex(link.level)] ?? "idle";
}

export const STATUS_LOOK: Readonly<Record<StatusKind, StatusLook>> = {
  connected: { tone: "ok", icon: "link", assertive: false, loud: false },
  connecting: { tone: "info", icon: "refresh", assertive: false, loud: false },
  reconnecting: { tone: "info", icon: "refresh", assertive: false, loud: false },
  not_connected_yet: { tone: "orange", icon: "linkOff", assertive: false, loud: false },
  cant_reach: { tone: "orange", icon: "linkOff", assertive: false, loud: false },
  couldnt_connect: { tone: "bad", icon: "linkOff", assertive: true, loud: true },
  no_connection: { tone: "bad", icon: "linkOff", assertive: true, loud: true },
  still_no_connection: { tone: "bad", icon: "linkOff", assertive: true, loud: true },
  baby_stopped: { tone: "neutral", icon: "pause", assertive: true, loud: false },
  needs_pairing: { tone: "bad", icon: "alert", assertive: true, loud: false },
  idle: { tone: "neutral", icon: "pause", assertive: false, loud: false },
};

/** The state in words; "State · Name" is composed by the bar, never spliced into a sentence. */
export const STATUS_KEY: Readonly<Record<StatusKind, MessageKey>> = {
  connected: "native.ui.status.connected",
  connecting: "native.ui.status.connecting",
  reconnecting: "native.ui.status.reconnecting",
  not_connected_yet: "native.ui.status.notConnectedYet",
  cant_reach: "native.ui.status.cantReach",
  couldnt_connect: "native.ui.status.couldntConnect",
  no_connection: "native.ui.status.noConnection",
  still_no_connection: "native.ui.status.stillNoConnection",
  baby_stopped: "native.ui.status.stopped",
  needs_pairing: "core.pairingKeyMismatch",
  idle: "native.ui.link.idle",
};

/** The connection's own name, or null when it has none (blank counts as none). */
export function connectionName(peerName: string | null): string | null {
  return peerName?.trim() || null;
}

/**
 * The stage in words, "State · Name" when the connection has a name; the name is never spliced into
 * a sentence. A link that needs the user says the core's own message, an idle bar carries no name.
 */
export function statusHeadline(
  t: Translate,
  kind: StatusKind,
  link: LinkUi,
  name: string | null,
): string {
  if (kind === "needs_pairing")
    return t(coreMessageKey(link.failureKey) ?? STATUS_KEY.needs_pairing);
  const state = t(STATUS_KEY[kind]);
  return name === null || kind === "idle" ? state : t("native.ui.status.withName", { state, name });
}

/** The one sub-line a stage has, if any. */
export const STATUS_SUB_KEY: Readonly<Partial<Record<StatusKind, MessageKey>>> = {
  connecting: "native.ui.status.subConnecting",
  reconnecting: "native.ui.status.subReconnecting",
  not_connected_yet: "native.ui.status.subNotAnswered",
  cant_reach: "native.ui.status.subStillTrying",
  baby_stopped: "native.ui.status.subStopped",
};

/** The outage start on the core clock; the last contact when the core sent no start. */
export function outageStartElapsedMs(link: LinkUi): ElapsedMs | null {
  return link.downSinceElapsedMs ?? link.lastAliveElapsedMs;
}

/** How long the link has been down; 0 when nothing is known. */
export function downForMs(link: LinkUi, nowElapsedMs: ElapsedMs): DurationMs {
  const start = outageStartElapsedMs(link);
  return start === null ? durationOf(0) : durationBetween(start, nowElapsedMs);
}

/**
 * How long the link has been gone while the monitor is tinted (`connection-status` "Level 1 tints
 * the monitor"), or null at every other stage. The stage is the bar's, so the two cannot differ.
 */
export function linkWarningOf(link: LinkUi, nowElapsedMs: ElapsedMs): DurationMs | null {
  const kind = statusKindOf(link);
  if (kind !== "not_connected_yet" && kind !== "cant_reach") return null;
  return downForMs(link, nowElapsedMs);
}

/** The three stages of the full-screen connection alert. */
export type AlertStage = "vibrating" | "loud" | "paused";

export function alertStageOf(link: LinkUi, nowElapsedMs: ElapsedMs): AlertStage {
  if (link.acknowledgedUntilElapsedMs !== null && link.acknowledgedUntilElapsedMs > nowElapsedMs) {
    return "paused";
  }
  return link.level >= 3 ? "loud" : "vibrating";
}

/**
 * A core-clock time as a wall-clock time, for "Loud alarm at 03:17". The offset between the two
 * clocks is constant, so the shown time does not move while the screen ticks. On the web the core
 * clock is the clamped `Date.now()`.
 */
export function elapsedToWall(atElapsedMs: ElapsedMs, now: Instant): number {
  return now.wallMs - (now.elapsedMs - atElapsedMs);
}

/** The three results of the missed-sound report; an incomplete or absent report never counts. */
export type MissedResult = "none" | "some" | "unknown";

export function missedResultOf(m: MissedEventsUi | null): MissedResult {
  if (m === null || !m.complete) return "unknown";
  if (m.count === null) return "unknown";
  return m.count === 0 ? "none" : "some";
}

// ---- headline --------------------------------------------------------------------------------

export type Headline =
  | { kind: "all_quiet"; sinceWallMs: number }
  | { kind: "room_active"; sinceWallMs: number }
  | { kind: "sound_since"; sinceWallMs: number }
  | { kind: "sound_at"; atWallMs: number; durationMs: DurationMs }
  | { kind: "last_heard"; atWallMs: number }
  | { kind: "cant_hear" }
  | { kind: "no_contact" }
  | { kind: "monitoring" };

/** A running noise event: "sound since", paused or not. */
function alertHeadline(p: ParentMonitorState, now: Instant): Headline {
  return { kind: "sound_since", sinceWallMs: p.noiseSinceWallMs ?? now.wallMs };
}

/** The sound strip's look, in the order of Android's `StripState` choice (`ParentMonitorParts.kt`). */
export type StripState = "offline" | "mic_silent" | "unknown" | "live";

export function stripStateOf(
  connected: boolean,
  micSilent: boolean,
  levelKnown: boolean,
): StripState {
  if (!connected) return "offline";
  if (micSilent) return "mic_silent";
  if (!levelKnown) return "unknown";
  return "live";
}

/**
 * Never "All quiet" while the link is not connected (alpha-ux-flows.md section 5, row 2), and never
 * while the baby device's microphone hears nothing: a silent room and a dead microphone look the
 * same on the strip, so the headline says which one it is.
 */
export function headlineOf(p: ParentMonitorState, now: Instant): Headline {
  if (p.link.phase !== "connected") {
    if (p.link.lastAliveElapsedMs === null) return { kind: "no_contact" };
    return {
      kind: "last_heard",
      atWallMs: now.wallMs - downForMs(p.link, now.elapsedMs),
    };
  }
  // The order of Android's `headlineOf` (StatusModel.kt): a dead microphone beats a running event,
  // because the parent must not read "sound" as proof that the room is heard.
  if (p.peer.micSilent === true) return { kind: "cant_hear" };
  if (p.noiseAlertActive) return alertHeadline(p, now);
  if (p.roomActiveSinceWallMs !== null) {
    return { kind: "room_active", sinceWallMs: p.roomActiveSinceWallMs };
  }
  if (p.quietSinceWallMs !== null && p.levelKnown) {
    return { kind: "all_quiet", sinceWallMs: p.quietSinceWallMs };
  }
  if (p.lastSound !== null) {
    return { kind: "sound_at", atWallMs: p.lastSound.atWallMs, durationMs: p.lastSound.durationMs };
  }
  return { kind: "monitoring" };
}

// ---- full screen -----------------------------------------------------------------------------

export type FullScreenKind =
  "link_lost" | "noise" | "test_alert" | "needs_pairing" | "baby_stopped" | "battery_critical";

/** Below this the baby device is about to switch off (alpha-ux-flows.md section 4.10). */
export const BATTERY_CRITICAL_PCT = 5;

/** One full screen: when it applies, and whether the user can close it for the situation. */
interface FullScreenRule {
  kind: FullScreenKind;
  applies(p: ParentMonitorState): boolean;
  dismissible: boolean;
}

/** Connection lost: still trying and already at the alarm levels. */
function isLinkLost(p: ParentMonitorState): boolean {
  const escalating = p.link.phase === "connecting" || p.link.phase === "reconnecting";
  return escalating && p.link.level >= 2;
}

/**
 * In priority order: connection lost, then noise alert, then the baby device stopped, then its
 * battery (section 5). "I'm checking" does not close the lost screen: it stays red as "Alarm
 * paused" until the link is back. A test is a confirmation, not a noise event: it never outranks
 * a real alert.
 */
const FULL_SCREEN_RULES: readonly FullScreenRule[] = [
  { kind: "link_lost", applies: isLinkLost, dismissible: false },
  { kind: "noise", applies: (p) => p.noiseAlertActive, dismissible: true },
  { kind: "test_alert", applies: (p) => p.noiseIsTest, dismissible: true },
  {
    kind: "needs_pairing",
    applies: (p) => p.link.phase === "failed_needs_user",
    dismissible: false,
  },
  { kind: "baby_stopped", applies: (p) => p.link.phase === "peer_stopped", dismissible: true },
  { kind: "battery_critical", applies: batteryCritical, dismissible: true },
];

/**
 * Only one full screen at a time, the first rule that applies. `dismissed` holds the kinds the
 * user closed for the current situation ("Stop sound" closes the noise alert, OK the others).
 */
export function fullScreenOf(
  p: ParentMonitorState,
  dismissed: ReadonlySet<FullScreenKind>,
): FullScreenKind | null {
  const shown = FULL_SCREEN_RULES.find(
    (rule) => rule.applies(p) && !(rule.dismissible && dismissed.has(rule.kind)),
  );
  return shown?.kind ?? null;
}

/** The baby device is about to switch off and is not charging. */
export function batteryCritical(p: ParentMonitorState): boolean {
  const pct = p.peer.batteryPct;
  if (p.link.phase !== "connected" || pct === null) return false;
  return pct < BATTERY_CRITICAL_PCT && p.peer.charging !== true;
}

/**
 * Drops the dismissals whose situation is over, so the next noise event, stop or low battery
 * shows its full screen again. Returns the same set when nothing changed.
 */
export function pruneDismissed(
  p: ParentMonitorState,
  dismissed: ReadonlySet<FullScreenKind>,
): ReadonlySet<FullScreenKind> {
  const next = new Set(dismissed);
  for (const rule of FULL_SCREEN_RULES) {
    if (rule.dismissible && !rule.applies(p)) next.delete(rule.kind);
  }
  return next.size === dismissed.size ? dismissed : next;
}

// ---- silence ---------------------------------------------------------------------------------

/**
 * The battery level below which the baby device is low while not charging (`parent-alerts` "Baby
 * battery warnings"; `BabyBattery.LOW_PCT` on Android).
 */
export const BABY_BATTERY_LOW_PCT = 15;

const SILENCE_STATE_KEY: Readonly<Record<SilenceStatus, MessageKey>> = {
  silent: "native.ui.silence.silent",
  screen_may_light: "native.ui.silence.screenMayLight",
  may_buzz: "native.ui.silence.mayVibrate",
  may_ring: "native.ui.silence.mayRing",
  unknown: "native.ui.silence.unknown",
  no_access: "native.ui.silence.noAccess",
};

/**
 * The baby device's quiet state for the meta line under the strip. A browser baby device can
 * neither report nor change it, so it gets the plain "unknown, do it yourself" hint.
 */
export function silenceStateKey(peer: PeerStatusUi): MessageKey {
  return peer.isWebClient ? "webScreens.parent.quietUnknownWeb" : SILENCE_STATE_KEY[peer.silence];
}

/**
 * The lines under the silence state: the alarm caveat holds in every state (quiet mode never
 * covers alarm clocks or emergency alerts), the next alarm only when the baby device reports one.
 */
export function silenceNotes(
  peer: PeerStatusUi,
  t: Translate,
): { caveatKey: MessageKey; nextAlarm: string | null } {
  return {
    caveatKey: "native.ui.silence.alarmsStillRing",
    nextAlarm:
      peer.nextAlarmMinutes === null
        ? null
        : t("native.ui.silence.nextAlarm", { time: formatMinutes(t, peer.nextAlarmMinutes) }),
  };
}

/** Whether the baby device can be asked to silence itself (a browser baby device cannot). */
export function canRequestSilence(p: ParentMonitorState): boolean {
  if (p.peer.isWebClient || p.link.phase !== "connected") return false;
  return (
    p.peer.silence === "may_ring" ||
    p.peer.silence === "may_buzz" ||
    p.peer.silence === "screen_may_light"
  );
}
