import type {
  CoreApi,
  DeviceStatus,
  LinkQuality as CoreLinkQuality,
  LinkState,
  LinkStatus,
  QualityCause,
  SilenceStatus as CoreSilenceStatus,
} from "@guardedsleep/core-wasm";
import type {
  CauseHint,
  LinkHint,
  LinkPhase,
  LinkQuality,
  LinkUi,
  SlowCause,
  OtherParentUi,
  PeerStatusUi,
  SilenceStatus,
} from "../contract";
import { elapsedAtOrNull } from "../time";

/*
 * Pure mappings from the core's wire values to the contract models (the web counterpart of
 * LinkMapping.kt and SilenceMapping.kt). Copy is never resolved here: a cause or failure carries
 * the core's message key (`server_unreachable`, `pairing_key_mismatch`, ...), and the UI renders
 * it with `t("core.<camelCase>")`.
 */

const PHASES: Record<LinkState, LinkPhase> = {
  connecting: "connecting",
  connected: "connected",
  reconnecting: "reconnecting",
  peer_stopped: "peer_stopped",
  failed_needs_user: "failed_needs_user",
  stopped: "stopped",
};

export function phaseOf(state: LinkState): LinkPhase {
  return PHASES[state];
}

const CAUSES: Record<string, CauseHint> = {
  server_unreachable: "server_unreachable",
  lan_unreachable: "lan_unreachable",
  peer_absent: "peer_absent",
  media_blocked: "media_blocked",
  pair_again: "pair_again",
  baby_unrecognised: "baby_unrecognised",
  baby_unreachable: "baby_unreachable",
};

export function causeHintOf(key: string | null): CauseHint | null {
  return key !== null && Object.hasOwn(CAUSES, key) ? (CAUSES[key] ?? null) : null;
}

const HINTS: Record<string, LinkHint> = {
  clock_skew: "clock_skew",
  recovery_path_unavailable: "recovery_path_unavailable",
};

/** The contract hint for a core hint key; null for a key this client does not know. */
export function linkHintOf(key: string): LinkHint | null {
  return Object.hasOwn(HINTS, key) ? (HINTS[key] ?? null) : null;
}

/** `hints` plus or minus `key`, as the core's `hint` event says; unknown keys change nothing. */
export function withHint(hints: LinkHint[], key: string, active: boolean): LinkHint[] {
  const hint = linkHintOf(key);
  if (hint === null) return hints;
  const rest = hints.filter((h) => h !== hint);
  return active ? [...rest, hint] : rest;
}

export function linkUiOf(status: LinkStatus, rating: LinkRating, hints: LinkHint[] = []): LinkUi {
  const phase = phaseOf(status.state);
  const escalating = phase === "connecting" || phase === "reconnecting";
  return {
    phase,
    level: escalating ? status.level : 0,
    lastAliveElapsedMs: elapsedAtOrNull(status.last_alive_ms),
    downSinceElapsedMs: elapsedAtOrNull(status.down_since_ms),
    nextLevelAtElapsedMs: elapsedAtOrNull(status.next_level_at_ms),
    acknowledgedUntilElapsedMs: elapsedAtOrNull(status.acknowledged_until),
    causeHint: causeHintOf(status.cause),
    placesTaken: status.cause === "places_full",
    // update_required also arrives as a sticky cause while connected or reconnecting.
    failureKey:
      phase === "failed_needs_user"
        ? status.key
        : status.cause === "update_required"
          ? status.cause
          : null,
    ...(phase === "connected" ? rating : NO_RATING),
    rttMs: null,
    stalePairingHint: false,
    hints,
  };
}

/** The core's rating as the contract carries it. */
export interface LinkRating {
  quality: LinkQuality;
  slowCause: SlowCause | null;
  slowDelaySeconds: number | null;
}

export const NO_RATING: LinkRating = {
  quality: "unknown",
  slowCause: null,
  slowDelaySeconds: null,
};

/** `quality_changed` of the core as a rating; the cause only matters for a slow link. */
export function ratingOf(quality: CoreLinkQuality, cause: QualityCause | null): LinkRating {
  if (quality.kind === "slow")
    return { quality: "slow", slowCause: cause, slowDelaySeconds: quality.expected_delay_s };
  return { quality: quality.kind, slowCause: null, slowDelaySeconds: null };
}

/** The contract's silence values and the core's must stay the same set (compile-time check). */
type SilenceStatusesMatch = [SilenceStatus] extends [CoreSilenceStatus]
  ? [CoreSilenceStatus] extends [SilenceStatus]
    ? true
    : never
  : never;
// A mismatch makes this assignment fail to compile.
const silenceStatusesMatch: SilenceStatusesMatch = true;
void silenceStatusesMatch;

/** The other-parent line's value; null for a single pairing and for a baby that does not tell. */
export function otherParentOf(status: DeviceStatus | null): OtherParentUi | null {
  const other = status?.other_parent;
  return other === "connected" || other === "absent" ? other : null;
}

/** The silence value and the web flag come from the core (`peerSilence`), once for every client. */
export function peerStatusOf(
  s: DeviceStatus | null,
  peerSilence: CoreApi["peerSilence"],
): PeerStatusUi {
  const silence = peerSilence(s);
  return {
    batteryPct: s?.battery_pct ?? null,
    charging: s?.charging ?? null,
    silence: silence.status,
    alarmsAllowed: s?.alarms_allowed ?? null,
    nextAlarmMinutes: s?.next_alarm_min ?? null,
    micSilent: s?.mic_silent ?? null,
    noSound: s?.no_sound === true,
    sendLeakKbps: s?.send_leak_kbps ?? null,
    isWebClient: silence.web_client,
    unitWarnings: s?.unit_warnings ?? [],
  };
}
