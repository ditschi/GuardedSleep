/*
 * The contract between the UI and the platform layer on the web. It mirrors `UiContract.kt`
 * (apps/android/ui-contract) model for model so both clients render the same state; the
 * `contract.test.ts` drift test reads the Kotlin file and fails when a field or enum member
 * appears on one side only. Enum members are lower_snake_case strings (`PEER_STOPPED` becomes
 * `peer_stopped`); fields keep their Kotlin names.
 *
 * Times: `*ElapsedMs` = `Date.now()` clamped never to go backwards (the core clock; durations,
 * countdowns); `*WallMs` = `Date.now()` (clock times shown to the user).
 */
import type { Locale } from "../i18n/bundles";
import {
  NIGHT_DEFAULT_FROM_MINUTE,
  NIGHT_DEFAULT_TO_MINUTE,
  type NightMode,
  type NightOverride,
} from "../night-mode";
import type { MinuteOfDay } from "../night-window";
import type { DurationMs, ElapsedMs } from "../time";

export type Role = "baby" | "parent";

/** Link state per ADR-017 section 7; `idle` = monitoring not started. */
export type LinkPhase =
  | "idle"
  | "connecting"
  | "connected"
  | "reconnecting"
  | "peer_stopped"
  | "failed_needs_user"
  | "stopped";

export type CauseHint =
  | "server_unreachable"
  | "lan_unreachable"
  | "peer_absent"
  | "media_blocked"
  /** Baby: no secret for the parent and the invite is over; show a new code. */
  | "pair_again"
  /** Parent: the baby device does not recognise this device; show a new code on it. */
  | "baby_unrecognised"
  /** A calm hint after a day without an answer; nothing is claimed about a removal. */
  | "baby_unreachable"
  /** The connection message outgrew its sealed envelope and was never sent. */
  | "signal_too_large";

/**
 * A calm hint of the core (never an alarm): the clocks of the two devices differ by more than 10
 * minutes, or no mailbox was reachable at the last reachability check while the link is verified.
 */
export type LinkHint = "clock_skew" | "recovery_path_unavailable";

/** The core's rating of the link (`quality_changed`); the platform derives none of its own. */
export type LinkQuality = "good" | "slow" | "poor" | "unknown";

/** What makes a slow link slow, when the core knows it (calm copy, never a warning). */
export type SlowCause = "mobile_data" | "relayed";

/*
 * "Manage places" (`parent-manager-role`, ManageUi.kt). The web client never shows the screen
 * (design: no web manage UI), so the mirror holds the contract defaults only.
 */
export type ManageEntry = "hidden" | "available" | "needs_update";
export type ManageAnswer = "removed" | "only_baby_device";
export interface ManagePlace {
  id: number;
  name: string;
  position: number;
  connected: boolean;
  manager: boolean;
  you: boolean;
  removable: boolean;
}
/*
 * "Invite a parent device" (`parent-invites-parent`, InviteUi.kt). The web client never offers it
 * (no OS lock state in a browser), so the mirror holds the contract defaults only.
 */
export type InviteEntry = "hidden" | "available" | "needs_screen_lock" | "needs_update";
export type InviteRefusal =
  "busy" | "full" | "unavailable" | "burned" | "expired" | "unnamed" | "unsupported";
export type InviteUi =
  | { type: "requesting" }
  | { type: "showing"; shownAtElapsedMs: number }
  | { type: "joined"; deviceName: string; check: string }
  | { type: "refused"; reason: InviteRefusal };
export interface ManagePlaces {
  places: ManagePlace[];
  connected: number;
  answer: ManageAnswer | null;
  capacity: number;
}

export interface LinkUi {
  phase: LinkPhase;
  /** Escalation level 0..3 while not connected (ADR-017 section 7); 0 when connected. */
  level: number;
  /** Last contact with the peer; drives "not reachable for m:ss". */
  lastAliveElapsedMs: ElapsedMs | null;
  /**
   * Start of the outage: the last contact, or the run start before any contact (core
   * `down_since_ms`). The alert counter counts from here.
   */
  downSinceElapsedMs: ElapsedMs | null;
  /**
   * When the next escalation level starts (core `next_level_at_ms`, the clock of
   * `lastAliveElapsedMs`); null at level 3, while acknowledged and outside an outage. The UI turns
   * it into a clock time and keeps no thresholds of its own.
   */
  nextLevelAtElapsedMs: ElapsedMs | null;
  /** "I'm checking" mute end (parent, level 2 and above). */
  acknowledgedUntilElapsedMs: ElapsedMs | null;
  causeHint: CauseHint | null;
  /** The core's cause is `places_full`: the baby device has no free place for this device. */
  placesTaken: boolean;
  /** Message key of a terminal failure, e.g. `pairing_key_mismatch`, `update_required`. */
  failureKey: string | null;
  /** The core's rating: a chip for `slow`, the weak-connection banner for `poor`. */
  quality: LinkQuality;
  slowCause: SlowCause | null;
  /** How long a sound may take to arrive while the link is slow, in whole seconds. */
  slowDelaySeconds: number | null;
  /** Diagnostics: round-trip time of the selected candidate pair, from the platform's stats. */
  rttMs: number | null;
  /** The baby device has been absent for over 10 minutes: a re-paired baby needs a new scan. */
  stalePairingHint: boolean;
  /** Calm hints currently raised by the core; the banner stack renders them. */
  hints: LinkHint[];
}

/** One value for the parent (ADR-018 section 3.3). */
export type SilenceStatus =
  "silent" | "screen_may_light" | "may_buzz" | "may_ring" | "unknown" | "no_access";

export interface PeerStatusUi {
  batteryPct: number | null;
  charging: boolean | null;
  silence: SilenceStatus;
  alarmsAllowed: boolean | null;
  nextAlarmMinutes: number | null;
  micSilent: boolean | null;
  /** The core's flag: the baby's audio did not resume after a retry (`DeviceStatus.no_sound`). */
  noSound: boolean;
  /** Diagnostics: the baby's sender kept sending while quiet, in kbit/s (`DeviceStatus`). */
  sendLeakKbps: number | null;
  /** The baby device is a browser: silence can never be read or set. */
  isWebClient: boolean;
  /** Wire names of the baby device's own warnings: "not_charging", "page_hidden", ... */
  unitWarnings: string[];
}

export type ReadinessIssue =
  | "notifications_blocked"
  | "alarm_volume_zero"
  | "full_screen_blocked"
  | "dnd_bypass_missing"
  | "battery_optimized"
  | "parent_battery_low"
  | "headphones_connected"
  | "never_tested"
  | "alarm_volume_low"
  | "silent_mode"
  | "dnd_on"
  | "bluetooth_output"
  /** Lowest priority; Android-only in practice (`alert-outputs`), the web never reports it. */
  | "output_delivery_failed";

/** The one Listen (`one-quiet-rule` D3): one tap starts it, the core ends it after its time. */
export type ListenMode = "off" | "on";

export type SilenceRequest = "idle" | "pending" | "applied" | "failed";

/**
 * One channel of an alert setting (`rework-noise-alerting`, mirrors `ChannelPlanUi` and the core's
 * `ChannelPlan`): whether it plays and after how long. The display is always on and has no plan.
 */
export interface ChannelPlanUi {
  on: boolean;
  delayMs: number;
}

/** The alert setting as the UI shows it and the platform hands it to the core. */
export interface AlertSettingUi {
  vibration: ChannelPlanUi;
  sound: ChannelPlanUi;
}

/** The presets the picker offers, in order; the core defines their values. */
export type AlertPresetUi =
  "sound_and_vibration" | "vibrate_first" | "screen_and_sound" | "vibrate_only" | "screen_only";

/** Quiet, a running pause of noise alerts on this device (mirrors `PauseUi`): it ends at `untilWallMs`. */
export interface PauseUi {
  untilWallMs: number;
}

export interface MissedEventsUi {
  downMs: number;
  count: number | null;
  complete: boolean;
  /** End of the gap (wall clock); null = now. The start is `end - downMs`. */
  endWallMs: number | null;
  /** Loudest level 0..1 during the gap, when known. */
  loudest: number | null;
}

/** The last finished noise event, for "Sound at {time}, lasted {duration}". */
export interface SoundEventUi {
  atWallMs: number;
  durationMs: DurationMs;
}

/** The other parent device of a baby unit with more than one parent pairing. */
export type OtherParentUi = "connected" | "absent";

/**
 * The other parent's child state this device follows (`one-quiet-rule`): "visit" or "stay".
 * `name` is null when the baby unit holds no pairing name. The core silences this device; the page
 * only shows the line and offers "Alerts on" (a web parent never starts a state).
 */
export interface OtherChildStateUi {
  mode: "visit" | "stay";
  name: string | null;
  /** Wall-clock end of the visit (receipt time + the core's remaining time); null when unknown. */
  untilWallMs: number | null;
}

/** How the other parent's state ended: normally, without an answer, or with its device lost. */
export type ChildEndKind = "ended" | "unconfirmed" | "lost";

/** The note after the other parent's state ended; shown for a few seconds. */
export interface ChildEndUi {
  kind: ChildEndKind;
  name: string | null;
}

export interface ParentMonitorState {
  link: LinkUi;
  /**
   * Whether the other parent device is connected; null with one parent pairing, before the baby
   * says, and while this link is not connected.
   */
  otherParent: OtherParentUi | null;
  /** How the last verified link runs; null before verification and while not connected. */
  connectionPath: ConnectionPath | null;
  peer: PeerStatusUi;
  /** Live level 0..1 of the received baby audio (meter). */
  level: number;
  /**
   * False while the baby's level is unknown (a heartbeat without a level, or none for 12 s while
   * no audio streams): the strip shows the no-sound look and "All quiet since" is hidden.
   */
  levelKnown: boolean;
  /** Start of the current quiet period; null while disconnected or unknown (never "All quiet"). */
  quietSinceWallMs: number | null;
  /** Start of the baby room's current activity; null when not active or the link is down. */
  roomActiveSinceWallMs: number | null;
  noiseAlertActive: boolean;
  /** A re-report of the running event: a short cue on the screen, a few seconds (`parent-alerts`). */
  reReportCue: boolean;
  /** The other parent's child state, or null (then the core alerts this device as usual). */
  otherChildState: OtherChildStateUi | null;
  /** The end note of the other parent's state; null when none shows. */
  otherChildEnd: ChildEndUi | null;
  listen: ListenMode;
  /**
   * The end of the one Listen on the core's clock (`listen_until`); null when none runs. The page
   * only shows the seconds left, it counts no time of its own.
   */
  listenUntilElapsedMs: ElapsedMs | null;
  /** The alert setting of this run as last handed to the core; null before the run sends one. */
  alertSetting: AlertSettingUi | null;
  /** The parent dismissed the risky chip in this run (`risky-chip-warn-dismiss`); memory only. */
  riskyChipDismissed: boolean;
  /** The one mute state of the baby's audio, exactly what the engine is told. */
  audioMuted: boolean;
  /** Noise alerts are paused (rendered from the core's pause events); null when not. */
  pause: PauseUi | null;
  /** The fixed gentle start after Quiet ran out is open until then (wall clock); null when not. */
  softWindowUntilWallMs: number | null;
  /** Quiet just ended: the status note shows until then (wall clock); null when none. */
  pauseEndedNoteUntilWallMs: number | null;
  /** The note after a tap on the Quiet chip: "Alerts on." instead of the gentle or breakthrough text. */
  pauseEndedByTap: boolean;
  readiness: ReadinessIssue[];
  silenceRequest: SilenceRequest;
  missed: MissedEventsUi | null;
  /** Set for a few seconds after recovery: "Connected again after m:ss". */
  restoredAfterMs: DurationMs | null;
  /** The baby device was full when this device came: the notice shows instead of the monitor. */
  placesFull: boolean;
  /** A manager removed this device from the baby device: a card instead of the monitor. */
  removed: boolean;
  /** "Manage places" on the monitor; the web client never offers it. */
  manageEntry: ManageEntry;
  /** "Invite a parent device" on the monitor; the web client never offers it. */
  inviteEntry: InviteEntry;
  /** The "Sensitivity" control of this link (`parent-adjusts-sensitivity`). */
  sensitivity: SensitivityUi;
  /** The invite in progress; always null on the web. */
  invite: InviteUi | null;
  /** The list the baby unit sent a manager; null before. */
  places: ManagePlaces | null;
  /** Manage changes tonight not yet acknowledged; null when none. */
  removalNotice: number | null;
  securityWarning: boolean;
  noiseSinceWallMs: number | null;
  noiseIsTest: boolean;
  /** The baby device's real noise threshold (from peer_status), so the meter can draw it. */
  babyThreshold: number | null;
  lastSound: SoundEventUi | null;
  /** The parent device's own battery percent, for "Your device is at {percent}". */
  ownBatteryPct: number | null;
  /** Android only: where the alert audio goes now; the browser names no route (always null). */
  output: null;
  /** Talk-back (`add-talk-back`). */
  talk: TalkUi;
  talkEnd: TalkEnd | null;
  talkPermission: TalkPermission;
  noisePause: NoisePause | null;
  talkUnconfirmed: boolean;
  talkAudibleUncertain: boolean;
  talkMicSilent: boolean;
  /** The core-clock time at which this monitoring run started; null before the first run. */
  monitoringSinceElapsedMs: ElapsedMs | null;
  /** The start volume a test alert named; the browser sheet does not show it (always null). */
  testStartVolume: null;
  /** The 5-minute question "Keep trying or stop?" is open (`quiet-until-first-connection`). */
  connectionPrompt: boolean;
}

/** How many parent devices a baby unit with several parent pairings has connected. */
export interface ParentDevicesUi {
  connected: number;
  total: number;
}

/** Saved names of the connected parent devices in connection order; the web baby never fills it. */
export interface ConnectedNames {
  names: string[];
}

/** What the baby kiosk's parent chip says (`connection-status` "Baby parent-monitoring state table"). */
export type ParentChipUi = "monitoring" | "waiting" | "not_monitoring";

export interface GateValuesUi {
  threshold: number;
  holdSeconds: number;
  /** The loud-time window; null while the baby device reports none (an older baby). */
  windowSeconds: number | null;
}

export type SensitivityButtonUi = "hidden" | "enabled" | "disabled_needs_reconnect";
export type GateRequestUi = "pending" | "applied" | "failed";
export type GateRelationUi = "more_sensitive" | "same" | "less_sensitive";
/** A gate in core units: the linear threshold and the hold in ms; null keeps or lacks a value. */
export interface NoiseGate {
  threshold: number | null;
  holdMs: number | null;
  /** The window of the loud-time rule; absent keeps it (the core raises it to twice the hold). */
  windowMs?: number | null;
}
export type GateWarningUi = "none" | "alerts_late" | "may_not_hear_quiet_crying";

/** The parent's Sensitivity control (mirrors `SensitivityUi`). */
export interface SensitivityUi {
  button: SensitivityButtonUi;
  request: GateRequestUi | null;
  tooSoon: boolean;
  values: GateValuesUi | null;
  warning: GateWarningUi;
  relation: GateRelationUi | null;
  ownSettingStatement: boolean;
  undoAvailable: boolean;
}

export function defaultSensitivity(): SensitivityUi {
  return {
    button: "hidden",
    request: null,
    tooSoon: false,
    values: null,
    warning: "none",
    relation: null,
    ownSettingStatement: false,
    undoAvailable: false,
  };
}

/** One parent's own gate on the baby kiosk (Android only; the web baby never fills it). */
export interface ParentGateUi {
  id: string;
  name: string | null;
  values: GateValuesUi;
  changedFrom: [GateValuesUi, GateValuesUi] | null;
  ownSetting: boolean;
  risky: boolean;
}

export interface BabyMonitorState {
  link: LinkUi;
  parentChip: ParentChipUi;
  micLevel: number;
  threshold: number;
  holdSeconds: number;
  parentGates: ParentGateUi[];
  thresholdIsDefault: boolean;
  silenceApplied: boolean | null;
  dndAccess: boolean;
  /** Quiet mode was turned on by the parent device (the web baby never applies it). */
  silenceByParent: boolean;
  kioskLocked: boolean;
  /** A previous DND rule was restored after a crash; show the notice once. */
  silenceRestoredNotice: boolean;
  micSilent: boolean;
  /**
   * The sender kept sending while the baby was quiet (`quiet_send_leak`): the extra data per
   * night in megabytes, shown once until dismissed; null otherwise.
   */
  quietSendMegabytes: number | null;
  /** Manage changes tonight a manager made, until the kiosk acknowledges them; null when none. */
  removalNotice: number | null;
  /** The parent is listening (shown on touch-wake only). */
  parentListening: boolean;
  /**
   * The name the pinned parent device sent over the verified DataChannel ("Connected to {name}");
   * null unless connected, empty when it sent none.
   */
  parentName: string | null;
  /** A device that is not the paired parent tried to connect (the core refused it). */
  securityWarning: boolean;
  /**
   * Elapsed-realtime time of the first verified contact with a parent device in this run; the
   * Android kiosk's set-up confirmation runs from here. The browser baby never sets it.
   */
  firstContactElapsedMs: ElapsedMs | null;
  /** This device's own battery percent as the Android platform reads it; the browser leaves null. */
  ownBatteryPct: number | null;
  /** This device is plugged in (Android: `EXTRA_PLUGGED != 0`). */
  ownPlugged: boolean;
  /**
   * The charger was plugged in at some time in this run (the platform tracks it from the battery
   * readings: Android's battery receiver, the browser's Battery API). A later reading that is not
   * plugged in then means it was pulled.
   */
  chargerSeen: boolean;
  /** A parent's voice plays now (static indicator under the edge). */
  parentTalking: boolean;
  /** The last finished talk of this run, local only. */
  lastTalk: LastTalkUi | null;
  /** "1 of 2 connected" on the Android touch-wake panel; the web baby never fills it. */
  parentDevices: ParentDevicesUi | null;
  connectedNames: ConnectedNames;
}

export type PairingPhase =
  "needs_microphone" | "showing_code" | "expired" | "scanning" | "connecting" | "paired" | "failed";

export type PairingError =
  | "camera_denied"
  | "not_our_code"
  | "expired"
  | "key_mismatch"
  | "already_paired"
  | "unreachable"
  | "incomplete_paste"
  /** Joining device: the baby unit did not accept the invite (`LinkEvent.InviteDeclined`). */
  | "not_accepted";

export interface PairingState {
  phase: PairingPhase;
  /** Baby: QR / copyable payload. Never logged; see `makePairingState`. */
  codePayload: string | null;
  expiresAtElapsedMs: ElapsedMs | null;
  error: PairingError | null;
  /** Web only: the shown code carries this PC's own address on the local network (local PC mode). */
  lanInInvite: boolean;
  /** Joining device: the four-digit check code to read out to the inviter; not key material. */
  checkCode: string | null;
}

/**
 * Web only (no counterpart in UiContract.kt): the browser's own battery reading of this device,
 * from the Battery API where it exists. `pct` is 0..100; `charging` is null when unknown.
 */
export interface DeviceBattery {
  pct: number;
  charging: boolean | null;
}

/**
 * Web only: the state of the Screen Wake Lock. `off` = not monitoring (or not taken yet),
 * `lost` = the system or the browser released it or refused it, `unsupported` = no such API here.
 */
export type WakeLockState = "off" | "held" | "lost" | "unsupported";

/** Web only: this page was away while monitoring (hidden tab, or the device slept). */
export interface AwayReport {
  kind: "background" | "sleep";
  awayMs: DurationMs;
  /** When the page came back (wall clock). */
  endWallMs: number;
}

/**
 * Web only: what the browser did to this page while it monitors. Decisions about alarms stay in
 * the core; this only reports the page's own state so the screens can warn.
 */
export interface PageGuardState {
  wakeLock: WakeLockState;
  /** The page is not in front (another tab, a minimised window, a locked screen). */
  hidden: boolean;
  /** Set when the page returns from the background or from sleep; cleared by the user. */
  away: AwayReport | null;
}

/*
 * Talk-back (`add-talk-back`), mirroring the talk models of UiContract.kt: the same names and
 * shapes, lower-snake enum members and `kind`-tagged unions for the sealed `TalkUi`.
 */

/** Talk-back volume steps of the baby device in percent (a baby setting), as `TalkVolumeSteps`. */
export const TALK_VOLUME_MIN_PCT = 10;
export const TALK_VOLUME_MAX_PCT = 70;
export const TALK_VOLUME_STEP_PCT = 10;
export const TALK_VOLUME_DEFAULT_PCT = 50;

/** The step nearest `pct` on the 10..70 grid (the core snaps the same way). */
export function snapTalkVolume(pct: number): number {
  const step = TALK_VOLUME_STEP_PCT;
  const snapped = Math.floor((pct + step / 2) / step) * step;
  return Math.min(TALK_VOLUME_MAX_PCT, Math.max(TALK_VOLUME_MIN_PCT, snapped));
}

/**
 * The connection alarm tones the picker offers, in picker order. The recipes and the fallback live
 * in the core (`alarm_tones()`); `alarm-tone.test.ts` keeps this list equal to it.
 */
export const ALARM_TONE_IDS = ["classic", "low", "beacon", "rising", "chime"] as const;
export type AlarmToneId = (typeof ALARM_TONE_IDS)[number];
export const DEFAULT_ALARM_TONE: AlarmToneId = "classic";
/** The tone that carries best for people who hear high tones poorly (picker tag and hint). */
export const HARD_OF_HEARING_TONE: AlarmToneId = "low";

/** What the alarm tone picker plays right now (a preview or the full-volume test). */
export type AlarmTonePlayback =
  { kind: "idle" } | { kind: "preview"; id: string } | { kind: "test"; id: string };

/** Why a talk ended on the parent device (core `TalkEndReason`). */
export type TalkEnd =
  | "released"
  | "limit"
  | "no_answer"
  | "link_lost"
  | "mic_failed"
  | "alert"
  | "switched_off"
  | "stopped";

/** Why the baby device refused a talk (core `TalkDenyReason`; `unknown` for a newer reason). */
export type TalkDeny = "off" | "unsupported" | "muted" | "busy" | "budget" | "rate" | "unknown";

/** Why the talk button is disabled before a press. */
export type TalkUnavailable =
  "off" | "other_talking" | "unsupported" | "muted" | "not_connected" | "cooldown";

/** The talk button's state; times are on the elapsed clock. */
export type TalkUi =
  | { kind: "idle" }
  /** "One moment...": the request is on its way. */
  | { kind: "requesting" }
  /** "Speak now": the microphone is attached; the baby device ends the talk at `untilElapsedMs`. */
  | { kind: "talking"; untilElapsedMs: ElapsedMs }
  | { kind: "denied"; reason: TalkDeny; retryAtElapsedMs: ElapsedMs | null }
  | { kind: "unavailable"; reason: TalkUnavailable; retryAtElapsedMs: ElapsedMs | null };

/** Microphone permission step of the talk button (a press without permission sends nothing). */
export type TalkPermission = "none" | "needed" | "just_granted" | "refused";

/** Who pauses noise detection: this device's own talk, or the other parent device's. */
export type NoisePause = "you" | "other";

/**
 * Baby: the last talk, local only ("Last talk: {name}, {time}, {duration}"). `atWallMs` is the wall
 * time at which the talk started (its end minus `durationMs`), the same on every client.
 */
export interface LastTalkUi {
  /** The parent's name on the baby unit; empty when it sent none. */
  name: string;
  atWallMs: number;
  durationMs: DurationMs;
}

/** The talk fields of `ParentMonitorState`, kept apart so the talk model can own them. */
export interface ParentTalkFields {
  talk: TalkUi;
  /** How the last talk ended; null before the first and after the next press. */
  talkEnd: TalkEnd | null;
  talkPermission: TalkPermission;
  noisePause: NoisePause | null;
  /** The baby device's playback check could not hear the last voice ("may not be audible"). */
  talkUnconfirmed: boolean;
  /** Three unconfirmed talks in a row: shown before the next press, never a denial. */
  talkAudibleUncertain: boolean;
  /**
   * Your own microphone has picked up (almost) no sound for a while during the talk: shown
   * as a line, never spoken while the microphone is open.
   */
  talkMicSilent: boolean;
}

export function defaultParentTalkFields(): ParentTalkFields {
  return {
    talk: { kind: "idle" },
    talkEnd: null,
    talkPermission: "none",
    noisePause: null,
    talkUnconfirmed: false,
    talkAudibleUncertain: false,
    talkMicSilent: false,
  };
}

/** The talk fields of `BabyMonitorState`. */
export interface BabyTalkFields {
  /** A parent's voice plays now (static indicator under the edge). */
  parentTalking: boolean;
  /** The last finished talk of this run, local only. */
  lastTalk: LastTalkUi | null;
}

/**
 * Web only (no counterpart in UiContract.kt): what the browser adds to the talk-back models.
 * `micUnsupported` = this browser cannot capture for a talk (parent); `soundSuspended` = the
 * browser suspended this device's audio, so talk-back is muted until a tap (baby). Android has
 * neither: its parent always has a microphone and its baby plays through the alarm stream.
 */
export interface WebTalkState {
  micUnsupported: boolean;
  soundSuspended: boolean;
  /** The browser refused the microphone for this page; the adapt setting shows how to allow it. */
  adaptMicDenied: boolean;
}

export function defaultWebTalk(): WebTalkState {
  return { micUnsupported: false, soundSuspended: false, adaptMicDenied: false };
}

export type Theme = "dark" | "light" | "system";

export type AlertOutput = "default" | "speaker_only";

/** The operator facts the project-server disclosure shows (`device-setup`). */
export interface ProjectServerInfo {
  operator: string;
  country: string;
  privacyPolicy: string;
  imprint: string;
}

/** The path the last verified link took (`diag_connection_path`). */
export type ConnectionPath = "lan" | "internet" | "relayed";

/**
 * "Remember this browser" (web only, `remember-this-browser`): on exactly when the remembered
 * store exists; "unavailable" where the browser cannot keep one safely; "other_tab" when another
 * tab of this browser holds it. Always "off" on Android.
 */
export type RememberBrowser = "off" | "on" | "unavailable" | "other_tab";

export interface SettingsState {
  rememberBrowser: RememberBrowser;
  /**
   * The name of this device the other device shows at the first verification. Empty by default
   * (no name is invented); memory only on the web, like all pairing data.
   */
  deviceName: string;
  theme: Theme;
  /** null = follow the browser language. */
  language: Locale | null;
  threshold: number;
  holdSeconds: number;
  /** The window of the loud-time rule (`alarm-on-intermittent-crying`); memory only. */
  windowSeconds: number;
  /** How long the baby's audio keeps running after the last loud sample (`audio-monitoring`). */
  audioTailSeconds: number;
  alertOutput: AlertOutput;
  /** The default alert setting every start of monitoring uses; stays on this device. */
  defaultAlertSetting: AlertSettingUi;
  /** The risky settings whose warning was seen (once per setting). */
  acknowledgedRiskyWarnings: AlertSettingUi[];
  alertGainPct: number;
  /**
   * Parent: "Adapt start volume to surroundings" (`web-client`). Memory only on the web: the browser
   * keeps the permission, the page never stores the switch or a level.
   */
  adaptStartVolume: boolean;
  /** The offer on the test sheet was dismissed; the browser sheet has no offer (always false). */
  adaptOfferDismissed: boolean;
  /** Android only: the screen flash option; the browser has none (always false). */
  flashEnabled: boolean;
  /** Android only: also alert on a paired watch; the browser has no watch bridge (default true). */
  alertWearables: boolean;
  silenceWhileMonitoring: boolean;
  advancedEnabled: boolean;
  signalingUrls: string[];
  /** "Only same Wi-Fi or my own server": no project server contacted from this device. */
  onlyLocal: boolean;
  /** The project server host from the generated public list; null when the build names none. */
  projectHost: string | null;
  /**
   * Who runs the project server, for the disclosure in Settings and on the pair screens; null when
   * this build does not use the project server.
   */
  projectServer: ProjectServerInfo | null;
  turnUrl: string | null;
  turnUsername: string | null;
  /** Only the fact: the password itself is never part of any state. */
  turnPasswordSaved: boolean;
  heartbeatSeconds: number;
  /** Last successful test alert (settings line "Last test"). */
  lastTestWallMs: number | null;
  /** Baby: parents may talk through this device (switch of the single pairing; default on). */
  talkBackEnabled: boolean;
  /** Percent of the alarm volume, a step from 10 to 70. */
  talkVolumePct: number;
  /** Baby: a soft chime announces a talk. */
  talkChime: boolean;
  /** Parent: the one-time "hold to talk" coach mark was shown. */
  talkCoachSeen: boolean;
  /** Parent: the connection alarm tone, always one of `ALARM_TONE_IDS` (the core resolves it). */
  connectionAlarmTone: string;
  /** Night mode choice and its daily window (`night-mode.ts`); a presentation preference. */
  nightMode: NightMode;
  nightFromMinute: MinuteOfDay;
  nightToMinute: MinuteOfDay;
  /** A manual change while `nightMode` is "auto", until the next window boundary. */
  nightOverride: NightOverride | null;
  /** Parent: Settings > Smart home status. Android-only (`alert-outputs`): never available here. */
  smartHome: SmartHomeUi;
}

/** Mirrors `SmartHomeUi`: what is saved (the broker password never shows) and the status. */
export interface SmartHomeUi {
  webhookUrl: string | null;
  mqtt: MqttEntry | null;
  mqttPasswordSaved: boolean;
  lastFailureWallMs: number | null;
  /** This device holds a parent pairing; the Smart home screen shows only then. */
  available: boolean;
}

/** Mirrors `MqttEntry`: the MQTT broker fields. */
export interface MqttEntry {
  host: string;
  port: number;
  tls: boolean;
  user: string;
  password: string;
  prefix: string;
  discovery: boolean;
}

/** Baby self-test result (ADR-010) shown on the setup checklist. */
export type DeviceCheck = "unknown" | "ok" | "limited" | "not_recommended";

/** Why a device check is not OK (one plain line each; worst first in `AppState`). */
export type DeviceCheckReason =
  | "mic_permission_missing"
  | "mic_silent"
  | "battery_unhealthy"
  | "battery_low_not_charging"
  | "no_mailbox_reachable"
  | "not_charging"
  | "battery_optimized"
  | "dnd_access_missing"
  | "some_mailboxes_unreachable";

/** Whether one mailbox answered the device check's connect probe (host only). */
export interface MailboxReach {
  host: string;
  reachable: boolean;
}

/**
 * One saved connection (pairing) of the session role (`multi-parent-pairings`). The web client
 * keeps one in-memory pairing, so its list has at most one entry (id "web").
 */
/** The longest connection name, in code points (the Android limit); also the device name's. */
export const MAX_NAME_LENGTH = 30;

export interface ConnectionUi {
  /** The stable local id of the pairing. */
  id: string;
  /** The local connection name; null while there is none (a numbered default is shown). */
  name: string | null;
  isDefault: boolean;
  /** The connection monitoring uses (or will use) in this session. */
  selected: boolean;
  /** Local epoch day of the last use; null when never used. */
  lastUsedDay: number | null;
  /**
   * The baby hub has a verified link to this parent device right now (`baby-hub-five-parents` §5).
   * Always false on the web, whose baby holds one pairing and has no forget while monitoring.
   */
  connected: boolean;
  /** The web baby has no manager permission (`parent-manager-role`); always false. */
  manager: boolean;
  /** The Android baby's status line per parent device (`baby-parent-devices-list`); unused on the web. */
  status?: ParentDeviceStatus | null;
}

/** Mirrors `ParentDeviceStatus` in `UiContract.kt`. */
export type ParentDeviceStatus =
  | "connected"
  | "places_full"
  | "allowed"
  | "not_connected"
  | "reconnecting"
  | "waiting"
  | "stopped_on_parent"
  | "needs_pair_again"
  | "failed";

export interface AppState {
  /** The session role; null on Home until a connection starts, and on the first start. */
  role: Role | null;
  /** The role this device used last; Settings shows its rows while `role` is null. */
  lastRole: Role | null;
  /** "Start mode": the role a start without monitoring opens in; null asks every time. */
  defaultRole: Role | null;
  onboardingDone: boolean;
  /**
   * Android's first-start permission screen was left. The web client has no such screen (browsers
   * grant per use), so it starts true and nothing reads it (`device-setup` "Permissions on first
   * start", web scenario).
   */
  permissionsIntroDone: boolean;
  /**
   * Set when a baby pairing or start finds the browser microphone permission at prompt or denied,
   * cleared once it is granted.
   */
  microphoneNeeded: boolean;
  /** A saved pairing exists (home screen shows one-tap start). */
  paired: boolean;
  /** The other device still uses the project server while this one is set to only local. */
  onlyLocalPeerHint: boolean;
  peerName: string | null;
  /** The saved connections of the session role; at most the one in-memory pairing on the web. */
  connections: ConnectionUi[];
  /** Home: the saved parent connections; at most one on the web. */
  parentConnections: ConnectionUi[];
  /** Home: the saved baby connections; at most one on the web. */
  babyConnections: ConnectionUi[];
  /** The cap of saved connections by device role (the web keeps one in-memory pairing). */
  connectionCaps: { parent: number; baby: number };
  /** Home: fewer than the cap of parent pairings are saved. */
  /** Today as a local epoch day, from the platform clock (the core stays clockless). */
  todayEpochDay: number;
  monitoring: boolean;
  /** Parent: the running session was started by the automatic start (never on the web). */
  autoStarted: boolean;
  /** False while monitoring is on but nothing keeps the page alive: show red, never green. */
  backgroundProtection: boolean;
  deviceCheck: DeviceCheck;
  /** Why the device check is not OK, worst first; empty while unknown or OK. */
  deviceCheckReasons: DeviceCheckReason[];
  /** The device check's mailbox probes (host only). */
  deviceCheckMailboxes: MailboxReach[];
}

// Defaults equal the Kotlin constructor defaults.

export function defaultLinkUi(): LinkUi {
  return {
    phase: "idle",
    level: 0,
    lastAliveElapsedMs: null,
    downSinceElapsedMs: null,
    nextLevelAtElapsedMs: null,
    acknowledgedUntilElapsedMs: null,
    causeHint: null,
    placesTaken: false,
    failureKey: null,
    quality: "unknown",
    slowCause: null,
    slowDelaySeconds: null,
    rttMs: null,
    stalePairingHint: false,
    hints: [],
  };
}

export function defaultPeerStatus(): PeerStatusUi {
  return {
    batteryPct: null,
    charging: null,
    silence: "unknown",
    alarmsAllowed: null,
    nextAlarmMinutes: null,
    micSilent: null,
    noSound: false,
    sendLeakKbps: null,
    isWebClient: false,
    unitWarnings: [],
  };
}

/** The built-in default, "Sound and vibration" (both channels at once). */
export const SOUND_AND_VIBRATION: AlertSettingUi = {
  vibration: { on: true, delayMs: 0 },
  sound: { on: true, delayMs: 0 },
};

export function defaultParentMonitor(): ParentMonitorState {
  return {
    link: defaultLinkUi(),
    otherParent: null,
    connectionPath: null,
    peer: defaultPeerStatus(),
    level: 0,
    levelKnown: true,
    quietSinceWallMs: null,
    roomActiveSinceWallMs: null,
    noiseAlertActive: false,
    reReportCue: false,
    otherChildState: null,
    otherChildEnd: null,
    listen: "off",
    listenUntilElapsedMs: null,
    alertSetting: null,
    riskyChipDismissed: false,
    audioMuted: true,
    pause: null,
    softWindowUntilWallMs: null,
    pauseEndedNoteUntilWallMs: null,
    pauseEndedByTap: false,
    readiness: [],
    silenceRequest: "idle",
    missed: null,
    restoredAfterMs: null,
    placesFull: false,
    removed: false,
    manageEntry: "hidden",
    inviteEntry: "hidden",
    sensitivity: defaultSensitivity(),
    invite: null,
    places: null,
    removalNotice: null,
    securityWarning: false,
    noiseSinceWallMs: null,
    noiseIsTest: false,
    babyThreshold: null,
    lastSound: null,
    ownBatteryPct: null,
    output: null,
    monitoringSinceElapsedMs: null,
    testStartVolume: null,
    connectionPrompt: false,
    ...defaultParentTalkFields(),
  };
}

/** Provisional default sensitivity, -36 dBFS (design section 3); tuned on a device in task 7.1. */
export const DEFAULT_THRESHOLD = 0.016;

export function defaultBabyMonitor(): BabyMonitorState {
  return {
    link: defaultLinkUi(),
    parentChip: "waiting",
    micLevel: 0,
    threshold: DEFAULT_THRESHOLD,
    holdSeconds: 5,
    parentGates: [],
    thresholdIsDefault: false,
    silenceApplied: null,
    dndAccess: false,
    silenceByParent: false,
    kioskLocked: false,
    silenceRestoredNotice: false,
    micSilent: false,
    quietSendMegabytes: null,
    removalNotice: null,
    parentListening: false,
    parentName: null,
    securityWarning: false,
    firstContactElapsedMs: null,
    ownBatteryPct: null,
    ownPlugged: false,
    chargerSeen: false,
    parentTalking: false,
    lastTalk: null,
    parentDevices: null,
    connectedNames: { names: [] },
  };
}

/** The hold and tail choices of the noise settings; the same lists as the Android client. */
export const NoiseChoices = {
  holdSeconds: [1, 2, 3, 5, 10, 15],
  windowSeconds: [10, 20, 30, 45, 60],
  defaultWindowSeconds: 20,
  tailSeconds: [2, 5, 10, 15, 30, 60],
  defaultTailSeconds: 15,
  /** The core accepts no tail below this (the gate's release). */
  minTailSeconds: 2,
  /** The core accepts no tail above this. */
  maxTailSeconds: 60,
  /** The hold at or below which the "more alerts" hint shows. */
  hintHoldSeconds: 1,
} as const;

/** The window choices a hold allows: at least twice the hold (the core's rule, shown as a limit). */
export function windowChoicesFor(s: Pick<SettingsState, "holdSeconds">): readonly number[] {
  return NoiseChoices.windowSeconds.filter((w) => w >= s.holdSeconds * 2);
}

/** The window that holds for a hold: a hold alone raises a too-small window, never lowers it. */
export function effectiveWindowSeconds(
  s: Pick<SettingsState, "windowSeconds" | "holdSeconds">,
): number {
  return Math.max(s.windowSeconds, s.holdSeconds * 2);
}

export interface NoiseSettingsView {
  holdChoices: readonly number[];
  holdSelected: number;
  /** Null on the parent: the baby's own window row is on its Advanced page. */
  windowChoices: readonly number[] | null;
  windowSelected: number | null;
  moreAlertsHint: boolean;
  /** Null on the parent: the tail belongs to the baby's microphone path. */
  tailChoices: readonly number[] | null;
  tailSelected: number | null;
}

export function noiseSettingsView(role: Role | null, s: SettingsState): NoiseSettingsView {
  const baby = role === "baby";
  return {
    holdChoices: NoiseChoices.holdSeconds,
    holdSelected: s.holdSeconds,
    windowChoices: baby ? windowChoicesFor(s) : null,
    windowSelected: baby ? effectiveWindowSeconds(s) : null,
    moreAlertsHint: s.holdSeconds <= NoiseChoices.hintHoldSeconds,
    tailChoices: baby ? NoiseChoices.tailSeconds : null,
    tailSelected: baby ? s.audioTailSeconds : null,
  };
}

export function defaultSettings(): SettingsState {
  return {
    rememberBrowser: "off",
    deviceName: "",
    theme: "dark",
    language: null,
    threshold: DEFAULT_THRESHOLD,
    holdSeconds: 5,
    windowSeconds: NoiseChoices.defaultWindowSeconds,
    audioTailSeconds: NoiseChoices.defaultTailSeconds,
    alertOutput: "default",
    defaultAlertSetting: SOUND_AND_VIBRATION,
    acknowledgedRiskyWarnings: [],
    alertGainPct: 100,
    adaptStartVolume: false,
    adaptOfferDismissed: false,
    flashEnabled: false,
    alertWearables: true,
    silenceWhileMonitoring: true,
    advancedEnabled: false,
    signalingUrls: [],
    onlyLocal: false,
    projectHost: null,
    projectServer: null,
    turnUrl: null,
    turnUsername: null,
    turnPasswordSaved: false,
    heartbeatSeconds: 10,
    lastTestWallMs: null,
    talkBackEnabled: true,
    talkVolumePct: TALK_VOLUME_DEFAULT_PCT,
    talkChime: true,
    talkCoachSeen: false,
    connectionAlarmTone: DEFAULT_ALARM_TONE,
    nightMode: "off",
    nightFromMinute: NIGHT_DEFAULT_FROM_MINUTE,
    nightToMinute: NIGHT_DEFAULT_TO_MINUTE,
    nightOverride: null,
    smartHome: {
      webhookUrl: null,
      mqtt: null,
      mqttPasswordSaved: false,
      lastFailureWallMs: null,
      available: false,
    },
  };
}

export function defaultAppState(): AppState {
  return {
    role: null,
    lastRole: null,
    defaultRole: null,
    onboardingDone: false,
    permissionsIntroDone: true,
    microphoneNeeded: false,
    paired: false,
    onlyLocalPeerHint: false,
    peerName: null,
    connections: [],
    parentConnections: [],
    babyConnections: [],
    connectionCaps: { parent: 5, baby: 2 },
    todayEpochDay: 0,
    monitoring: false,
    autoStarted: false,
    backgroundProtection: true,
    deviceCheck: "unknown",
    deviceCheckReasons: [],
    deviceCheckMailboxes: [],
  };
}

/**
 * A pairing state whose string and JSON forms never contain the payload (it holds the PSK).
 * Spreading or copying the object drops the guard, so build every new state through this.
 */
export function makePairingState(
  phase: PairingPhase,
  fields: Partial<Omit<PairingState, "phase">> = {},
): PairingState {
  const state: PairingState = {
    phase,
    codePayload: fields.codePayload ?? null,
    expiresAtElapsedMs: fields.expiresAtElapsedMs ?? null,
    error: fields.error ?? null,
    lanInInvite: fields.lanInInvite ?? false,
    checkCode: fields.checkCode ?? null,
  };
  const redacted = (): Omit<PairingState, "codePayload"> & { codePayload: string | null } => ({
    phase: state.phase,
    codePayload: state.codePayload === null ? null : "<redacted>",
    expiresAtElapsedMs: state.expiresAtElapsedMs,
    error: state.error,
    lanInInvite: state.lanInInvite,
    checkCode: state.checkCode,
  });
  Object.defineProperties(state, {
    toJSON: { value: redacted, enumerable: false },
    toString: {
      value: () => `PairingState(${JSON.stringify(redacted())})`,
      enumerable: false,
    },
  });
  return state;
}

/** One signaling server of the Advanced list; the project one has the Default chip, no remove. */
export interface SignalingRowUi {
  url: string;
  host: string;
  isProjectServer: boolean;
}

/** Whether a new invite would carry the project server (known to this build and not local-only). */
function projectServerInUse(s: Pick<SettingsState, "projectServer" | "onlyLocal">): boolean {
  return s.projectServer !== null && !s.onlyLocal;
}

/**
 * The signaling list as rows; the UI never compares host names itself. An empty list shows the
 * project server the next invite would use (build enables it, "Only same Wi-Fi" is off): display
 * only, it disappears once an own server is added, like the mailbox choice of a new invite.
 */
export function signalingRows(
  s: Pick<SettingsState, "signalingUrls" | "projectHost" | "projectServer" | "onlyLocal">,
): SignalingRowUi[] {
  if (s.signalingUrls.length === 0) {
    if (!projectServerInUse(s) || s.projectHost === null) return [];
    // Never a real URL and never removable: the key only keeps the row apart from own servers
    // (SettingsScreen offers removal only for rows that are not isProjectServer).
    return [{ url: `project:${s.projectHost}`, host: s.projectHost, isProjectServer: true }];
  }
  return s.signalingUrls.map((url): SignalingRowUi => {
    let host = url;
    try {
      host = new URL(url).host;
    } catch {
      // A stored value that is no URL is shown as it is.
    }
    return {
      url,
      host,
      isProjectServer: s.projectHost !== null && host.toLowerCase() === s.projectHost.toLowerCase(),
    };
  });
}
