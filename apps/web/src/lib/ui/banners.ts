import type { PageGuardState, ParentMonitorState, ReadinessIssue } from "../contract";
import { BABY_BATTERY_LOW_PCT, BATTERY_CRITICAL_PCT } from "./parent-view";

/*
 * The notices on the parent monitor, ranked (`parent-alerts` "Banner priority on the monitor"):
 * at most two are shown besides Quiet, which never folds; the rest fold into one "+N more" row. Pure presentation: every fact comes
 * from the model and nothing here decides about an alert or the link. The Android client mirrors
 * this file in `Banners.kt` (without the three browser kinds, which only a browser has) and the
 * Vitest case `banners.test.ts` reads that file to keep both lists equal.
 */

/** Rank order, most urgent first. The browser kinds sit right below readiness (`web-client`). */
export type BannerKind =
  | "security"
  | "mic_silent"
  | "readiness"
  | "browser_sound_gate"
  | "browser_keep_open"
  | "browser_away"
  | "baby_battery_low"
  | "silence"
  | "unit_warning"
  | "weak_connection"
  | "paused"
  | "gentle_alerts";

export const BANNER_ORDER: readonly BannerKind[] = [
  "security",
  "mic_silent",
  "readiness",
  "browser_sound_gate",
  "browser_keep_open",
  "browser_away",
  "baby_battery_low",
  "silence",
  "unit_warning",
  "weak_connection",
  "paused",
  "gentle_alerts",
];

/** The most banners shown at once. */
export const BANNER_LIMIT = 2;

export interface Banner {
  kind: BannerKind;
  /** Test id and list key: the kind, or the kind with a detail (`unit_warning_page_hidden`). */
  id: string;
}

export interface RankedBanners {
  shown: Banner[];
  folded: Banner[];
}

/**
 * A stable sort by rank: banners of one kind keep their input order. The plain "keep this page
 * open" note ranks last of all, so it is the first to fold when the stack overflows and never
 * hides a safety notice of the baby device (battery, unplugged, microphone); its warning variants
 * (wake lock lost or missing, other ids) keep the rank of their kind.
 */
export function rankBanners(
  banners: readonly Banner[],
  limit: number = BANNER_LIMIT,
): RankedBanners {
  const rank = (b: Banner): number =>
    b.kind === "browser_keep_open" && b.id === "browser_keep_open"
      ? BANNER_ORDER.length
      : BANNER_ORDER.indexOf(b.kind);
  const sorted = banners
    .map((b, i) => ({ b, i }))
    .sort((a, c) => rank(a.b) - rank(c.b) || a.i - c.i)
    .map((x) => x.b);
  // Quiet says what this device does now, so it never folds and takes no place of a warning: it
  // comes on top of the limit, at its own rank (`parent-alerts` "Quiet stays visible").
  const quiet = sorted.filter((b) => b.kind === "paused");
  const rest = sorted.filter((b) => b.kind !== "paused");
  const shownRest = rest.slice(0, limit);
  const shown = [...shownRest, ...quiet].sort((a, c) => rank(a) - rank(c));
  return { shown, folded: rest.slice(limit) };
}

export type BannerLevel = "note" | "info" | "warn" | "alert";

const LEVELS: Readonly<Record<BannerKind, BannerLevel>> = {
  security: "alert",
  mic_silent: "warn",
  readiness: "warn",
  baby_battery_low: "warn",
  silence: "warn",
  unit_warning: "warn",
  weak_connection: "warn",
  browser_sound_gate: "warn",
  paused: "info",
  gentle_alerts: "info",
  browser_away: "info",
  browser_keep_open: "note",
};

/**
 * warn and alert banners are announced once when they appear (live region on the card). The
 * keep-open banner turns into a warning when the browser let go of the screen wake lock.
 */
export function bannerLevel(kind: BannerKind, id: string = kind): BannerLevel {
  if (kind === "browser_keep_open" && id !== kind) return "warn";
  return LEVELS[kind];
}

/** The warnings of the baby device that get a banner of their own besides "not charging". */
const UNIT_WARNINGS: readonly string[] = ["page_hidden", "wake_lock_off", "resumed_from_sleep"];

const SILENCE_WARNING: readonly string[] = [
  "screen_may_light",
  "may_buzz",
  "may_ring",
  "no_access",
];

function banner(kind: BannerKind, id: string = kind): Banner {
  return { kind, id };
}

function micBanners(p: ParentMonitorState): Banner[] {
  const out: Banner[] = [];
  if (p.peer.micSilent === true) out.push(banner("mic_silent"));
  if (p.peer.unitWarnings.includes("mic_permission_lost")) {
    out.push(banner("mic_silent", "mic_permission_lost"));
  }
  return out;
}

function isBabyBatteryLow(p: ParentMonitorState): boolean {
  const pct = p.peer.batteryPct;
  if (pct === null || p.peer.charging === true) return false;
  return pct >= BATTERY_CRITICAL_PCT && pct < BABY_BATTERY_LOW_PCT;
}

function isSilenceWarned(p: ParentMonitorState): boolean {
  return !p.peer.isWebClient && SILENCE_WARNING.includes(p.peer.silence);
}

function unitWarningBanners(p: ParentMonitorState): Banner[] {
  return p.peer.unitWarnings
    .filter((w) => UNIT_WARNINGS.includes(w))
    .map((w) => banner("unit_warning", `unit_warning_${w}`));
}

/** The notices that only make sense while the baby device is connected. */
function connectedBanners(p: ParentMonitorState): Banner[] {
  return [
    ...micBanners(p),
    ...(isBabyBatteryLow(p) ? [banner("baby_battery_low")] : []),
    ...(isSilenceWarned(p) ? [banner("silence")] : []),
    ...unitWarningBanners(p),
    ...(p.link.quality === "poor" ? [banner("weak_connection")] : []),
  ];
}

function readinessBanners(p: ParentMonitorState): Banner[] {
  const worst: ReadinessIssue | undefined = p.readiness[0];
  return worst === undefined ? [] : [banner("readiness", worst)];
}

function isPaused(p: ParentMonitorState, wallNowMs: number): boolean {
  return p.pause !== null && p.pause.untilWallMs > wallNowMs;
}

/** The notices the monitor has right now, unranked (the screen ranks them). */
export function parentBanners(p: ParentMonitorState, wallNowMs: number): Banner[] {
  return [
    ...(p.securityWarning ? [banner("security")] : []),
    ...(p.link.phase === "connected" ? connectedBanners(p) : []),
    ...readinessBanners(p),
    ...(isPaused(p, wallNowMs) ? [banner("paused")] : []),
    ...((p.softWindowUntilWallMs ?? 0) > wallNowMs ? [banner("gentle_alerts")] : []),
  ];
}

/**
 * The notices only a browser parent has (`web-client` "Same monitor in the browser"): "keep this
 * page open" (a warning with an id suffix when the screen wake lock is lost or missing) and "back
 * from the background". They rank below readiness with the rest and are fed from the page guard,
 * never from the core. The alert sound gate is a kind of its own in the order but has no card: its
 * panel covers the monitor while the sound is locked, so a banner would say it twice.
 */
export function browserBanners(guard: PageGuardState): Banner[] {
  const out: Banner[] = [];
  if (guard.wakeLock === "lost" || guard.wakeLock === "unsupported") {
    out.push({ kind: "browser_keep_open", id: `browser_keep_open_${guard.wakeLock}` });
  } else {
    out.push({ kind: "browser_keep_open", id: "browser_keep_open" });
  }
  if (guard.away !== null) out.push({ kind: "browser_away", id: "browser_away" });
  return out;
}
