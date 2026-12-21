import type { CoreApi, DeviceStatus, LinkEvent, LinkStatus } from "@guardedsleep/core-wasm";
import {
  defaultLinkUi,
  defaultParentMonitor,
  type LinkHint,
  type LinkPhase,
  type LinkQuality,
  type ListenMode,
  type MissedEventsUi,
  type AlertSettingUi,
  type ChildEndKind,
  type ChildEndUi,
  type OtherChildStateUi,
  type ConnectionPath,
  type ParentMonitorState,
  type PauseUi,
  type ReadinessIssue,
} from "../contract";
import type { AlertSink, LinkSnapshot } from "./alert-sink";
import type { Clock } from "./clock";
import { durationOf, elapsedAt, type DurationMs, type ElapsedMs } from "../time";
import type { InboundAudioStats } from "./media-engine";
import { GateView } from "./gate-view";
import { QuietSince } from "./quiet-since";
import { SilenceRequestTracker } from "./silence-request";
import { ListenState } from "./listen-state";
import {
  causeHintOf,
  linkUiOf,
  otherParentOf,
  peerStatusOf,
  phaseOf,
  ratingOf,
  NO_RATING,
  type LinkRating,
  withHint,
} from "./status-mapping";

/** Side effects of the parent model that are not alerts. */
export interface ParentEffects {
  /** Playout of the received baby audio: the one mute state, told once per change. */
  muteRemote(muted: boolean): void;
  /** A probe event arrived: the user's alert chain has just been exercised. */
  testAlertArrived(wallMs: number): void;
  /** The alert of the running event ended (event end, reaction, pause): every channel stops. */
  alertEnded(): void;
  /** A pause started, changed (wall end) or ended (null). */
  pauseChanged(untilWallMs: number | null): void;
}

const DECAY = 0.85;
const STALE_PAIRING_MS = 10 * 60_000;
const TEST_ALERT_MS = 30_000;
/** How long the re-report cue stays: a glance at the phone, not a second alarm (display only). */
const RE_REPORT_CUE_MS = 6_000;
const STALE_AUDIO_MS = 400;
const HEARTBEAT_VISIBLE_MS = 12_000;
/** How long the note after the end of Quiet shows. */
const PAUSE_END_NOTE_MS = 10_000;
/** How long the end line of the other parent's state shows (the core decides the end, not this). */
const CHILD_END_NOTE_MS = 15_000;

type EventOf<K extends LinkEvent["type"]> = Extract<LinkEvent, { type: K }>;
type EventHandlers = { [K in LinkEvent["type"]]: (event: EventOf<K>, now: ElapsedMs) => void };

/** The parts a `ParentModel` is built from. */
export interface ParentModelDeps {
  clock: Clock;
  sink: AlertSink;
  effects: ParentEffects;
  threshold: () => number;
  /** The core's silence mapping. */
  peerSilence: CoreApi["peerSilence"];
  silenceRequestWindowMs: CoreApi["silenceRequestWindowMs"];
  /** The core's warning for a gate (`parent-adjusts-sensitivity`). */
  gateWarning: CoreApi["gateWarning"];
  onChange: (state: ParentMonitorState) => void;
}

/** The fields of a `LinkSnapshot` that make a new snapshot worth sending. */
const SNAPSHOT_KEYS = [
  "phase",
  "level",
  "acknowledged",
  "causeHint",
  "wasConnected",
  "toneless",
] as const;

/** The end line of a relayed state: a plain end, no answer, or the holder's device lost. */
function endKindOf(reason: NonNullable<EventOf<"other_child_state">["reason"]>): ChildEndKind {
  if (reason === "lost") return "lost";
  return reason === "unanswered" || reason === "unconfirmed" ? "unconfirmed" : "ended";
}

function snapshotChanged(prev: LinkSnapshot | null, next: LinkSnapshot): boolean {
  return !prev || SNAPSHOT_KEYS.some((key) => prev[key] !== next[key]);
}

/**
 * Maps the core's status and events onto `ParentMonitorState` (ADR-017 section 7,
 * alpha-ux-flows section 3), and tells the alert sink what to sound. It decides nothing about the
 * link: the phase, the level, the cause and the alert events come from the core; this only turns
 * them into what the screen shows (quiet since, noise event, restored notice, missed summary).
 * Every change is pushed to `onChange`.
 */
export class ParentModel {
  private phase: LinkPhase = "idle";
  private last: LinkStatus | null = null;
  /** The core's rating; the platform keeps no loss rule of its own. */
  private rating: LinkRating = NO_RATING;
  private rttMs: number | null = null;

  private readonly quiet = new QuietSince();
  private restoredAfterMs: DurationMs | null = null;
  private placesFull = false;
  private removed = false;
  /** The 5-minute question is open (`chain_prompt` until connect, Keep trying or reset). */
  private connectionPrompt = false;

  /** A noise event runs: set by every non-probe alert, cleared by the core's `noise_ended`. */
  private eventActive = false;
  /** The other parent's child state as the core relays it (`one-quiet-rule`); null when none. */
  private otherChildState: OtherChildStateUi | null = null;
  /** The name of the last state, kept for the end line (the core clears it with the state). */
  private otherChildName: string | null = null;
  /** "Alerts on" was tapped: the core stays released, so the state stays hidden until it ends. */
  private otherChildReleased = false;
  private otherChildEnd: ChildEndUi | null = null;
  private childEndUntil: number | null = null;
  /** The core's `alert_mode` is `screen_vibration`: no connection tone, vibration stays. */
  private toneless = false;
  /** The event the core started an alert for; only its reports raise the alert (none during a pause). */
  private raisedEventId: number | null = null;
  /** The start already raised the alert; the first report of that event must not raise it twice. */
  private startRaised = false;
  private noiseSinceWall: number | null = null;
  private noiseLastWall: number | null = null;
  /**
   * Elapsed time until which a test alert shows. A test is not a noise event: it never enters the
   * event flag, `lastSound` or the event times (`parent-alerts` "Test alert").
   */
  private testUntilElapsed: ElapsedMs | null = null;
  private remoteLevel = 0;
  private remoteAt = Number.NEGATIVE_INFINITY;
  /** The level of the last heartbeat; null when it carried none or none arrived this run. */
  private heartbeatRms: number | null = null;
  /** The parent's own talk is requested or running; the level stays known meanwhile. */
  private talking = false;
  /** Wall time the baby room's activity began; kept while heartbeats say active. */
  private roomActiveSinceWall: number | null = null;
  private heartbeatAt = Number.NEGATIVE_INFINITY;

  private readonly listen = new ListenState();

  /** The setting this session runs, as the controller handed it to the core. */
  private alertSetting: AlertSettingUi | null = null;
  private reReportCueUntil: ElapsedMs | null = null;
  /** The parent hid the risky chip; memory only, cleared at the next start and on any switch. */
  private riskyChipDismissed = false;
  /** The pause the core runs, rendered from its events; null when none. */
  private pause: PauseUi | null = null;
  /** The wall-clock end of the open gentle-alert window; the core decides when one opens. */
  private softUntilWall: number | null = null;
  /** Quiet ended and its note waits for the end of the core step (an alert wins). */
  private pauseEndNoteDue = false;
  /** The note belongs to a breakthrough: its alert does not replace it. */
  private pauseEndedByBreakthrough = false;
  /** The parent's own chip tap ended Quiet: the note reads "Alerts on.". */
  private pauseEndedByTap = false;
  /** The wall-clock end of the note after Quiet; null when none shows. */
  private pauseEndNoteUntil: number | null = null;
  /** Wall time the running real alert began; becomes the missed-alert notice when unreacted. */
  private missedStartWall: number | null = null;
  /** The core's compressed test event; a test is not a noise event. */
  private testEventId: number | null = null;
  /** Index of the last volume step of the running alert; null until its sound channel starts. */
  private soundStep: number | null = null;
  /** The mute the engine was last told; null so the first mute is told once. */
  private appliedMuted: boolean | null = null;

  private peerStatus: DeviceStatus | null = null;
  /** The Sensitivity control's state (`parent-adjusts-sensitivity`). */
  private readonly gate: GateView;
  /** How the last verified link runs (`diag_connection_path`); kept across reconnects of a run. */
  private connectionPath: ConnectionPath | null = null;
  private readonly silence: SilenceRequestTracker;

  private missed: MissedEventsUi | null = null;
  private security = false;
  private hints: LinkHint[] = [];
  private readiness: ReadinessIssue[] = [];
  private ownBatteryPct: number | null = null;
  private monitoringSince: ElapsedMs | null = null;
  private lastSnapshot: LinkSnapshot | null = null;
  private everConnected = false;
  private peerAbsentSince: number | null = null;

  private readonly clock: Clock;
  private readonly sink: AlertSink;
  private readonly effects: ParentEffects;
  private readonly threshold: () => number;
  private readonly peerSilence: CoreApi["peerSilence"];
  private readonly onChange: (state: ParentMonitorState) => void;

  private readonly handlers: EventHandlers = {
    link_lost: (e) => this.sink.linkLost(e.down_ms),
    link_restored: (e) => {
      this.restoredAfterMs = durationOf(e.down_ms);
      this.sink.notice({ type: "link_restored", downMs: e.down_ms });
    },
    security_warning: () => {
      this.security = true;
      this.sink.notice({ type: "security_warning" });
    },
    peer_stopped: () => this.sink.notice({ type: "peer_stopped" }),
    places_full: () => {
      if (this.placesFull) return;
      this.placesFull = true;
      this.sink.notice({ type: "places_full" });
    },
    // Baby-side only.
    refused_places_full: () => {},
    // The baby device proved it removed this device (`parent-manager-role`): a card, one soft tone.
    removed: () => {
      if (this.removed) return;
      this.removed = true;
      this.sink.notice({ type: "removed" });
    },
    refused_removed: () => {},
    // The manage screen (a later slice of `parent-manager-role`) will show these.
    manage_places: () => {},
    manage_result: () => {},
    // The pairing keeper shows the joiner's check code and the decline (`parent-invite`); the web
    // client never invites a parent device, so the inviter events do not arrive.
    check_code: () => {},
    invite_declined: () => {},
    invite_offered: () => {},
    invite_refused: () => {},
    invite_joined: () => {},
    // Measured on the web by the parent only; the baby page never shows the word.
    start_volume_tested: () => {},
    chain_tone: (e) => {
      if (!this.toneless) this.sink.chainTone(e.tone);
      // One short vibration with the urgent tone only; soft tones never vibrate.
      if (e.tone === "urgent") this.sink.vibrate();
    },
    chain_prompt: () => {
      this.connectionPrompt = true;
    },
    connected_chime: () => {
      this.connectionPrompt = false;
      this.sink.connectedChime();
    },
    alarm_acknowledged: (_e, now) => this.publishLink(now),
    noise_alert: (e, now) => this.onNoise(e, now),
    peer_heartbeat: (e, now) => {
      this.heartbeatRms = e.rms ?? null;
      this.heartbeatAt = now;
      this.roomActiveSinceWall = e.active
        ? (this.roomActiveSinceWall ?? this.clock.wallMs())
        : null;
    },
    quality_changed: (e) => {
      this.rating = ratingOf(e.quality, e.cause);
    },
    // The baby's own notice; the parent sees the leak in the diagnostics through peer_status.
    quiet_send_leak: () => undefined,
    peer_status: (e, now) => this.onPeerStatus(e.status, now),
    low_battery: (e) => this.sink.notice({ type: "low_battery", pct: e.pct, critical: e.critical }),
    charger_unplugged: () => this.sink.notice({ type: "charger_unplugged" }),
    missed_events: (e) => this.onMissed(e),
    talk_changed: (e) => this.onTalkChanged(e.state.state),
    listen_changed: (e, now) => {
      if (e.enabled) this.onListenStarted(now);
      else if (this.listen.turnOff()) this.applyMute();
    },
    // The core's end of the one Listen: a start, "+1 min" or a talk release moved it.
    listen_until: (e, now) => {
      this.onListenStarted(now);
      this.listen.until = elapsedAt(e.until_ms);
    },
    // The core already decided it is calm; the cue is a display timer, the pulse a platform
    // output that the parent's alert setting can switch off.
    short_vibration: (_, now) => {
      this.reReportCueUntil = elapsedAt(now + RE_REPORT_CUE_MS);
      if (this.alertSetting?.vibration.on !== false) this.sink.pulseOnce?.();
    },
    hint: (e) => {
      this.hints = withHint(this.hints, e.key, e.active);
    },
    // Baby-side gate echo; the parent learns the real threshold from peer_status.
    // The pin and the mailbox set are kept by the controller, not shown.
    // Only the core starts a channel: the haptics here, the sound by its volume steps. The
    // browser plays the baby's audio as the alert, so the warning tone has nothing to play.
    alert_channel_due: (e) => {
      if (e.channel === "vibration") this.sink.vibrate();
    },
    alert_tone_due: () => {},
    // The notification re-alert is for a watch paired to the phone; the browser has no such bridge.
    notification_realert_due: () => {},
    alert_volume_step: (e) => this.onVolumeStep(e.index),
    noise_ended: (e) => this.onNoiseEnded(e),
    pause_started: (e, now) => this.onPauseStarted(e, now),
    pause_changed: (e, now) => this.onPauseChanged(e.until_ms, now),
    pause_ended: (e) => this.onPauseEnded(e.reason),
    noise_alert_started: (e) => this.onEventStarted(e),
    soft_window_opened: (e, now) => {
      this.softUntilWall = this.wallOf(e.until_ms, now);
    },
    // The core closed the window because a pause started: one banner at a time.
    soft_window_closed: () => {
      this.softUntilWall = null;
    },
    noise_gate_changed: () => {},
    // The Sensitivity control shows the core's words (`parent-adjusts-sensitivity`).
    noise_gate_request: (e) => {
      this.gate.onRequest(e);
    },
    noise_gate_request_too_soon: () => {
      this.gate.onTooSoon();
    },
    noise_gate_undo: (e) => {
      this.gate.onUndo(e);
    },
    gate_control: (e) => {
      this.gate.onControl(e);
    },
    // Baby-side notice that the core sent a noise event; the parent has its own noise_alert.
    noise_alert_sent: () => {},
    status: () => {},
    failed: () => {},
    parent_pinned: () => {},
    parent_connected: () => {},
    // Not consumed yet: the browser parent shows the default peer name (open question, slice 8c).
    baby_connected: () => {},
    mailboxes_updated: () => {},
    talk_active: () => {},
    noise_paused: () => {},
    talk_playback: () => {},
    other_child_state: (e) => this.onOtherChildState(e),
    // A web parent follows the state only (design D8a): it never starts, stays or answers one.
    child_state_result: () => {},
    child_state_ask: () => {},
    child_state_ended: () => {},
    // The web parent starts no state, so it has no own time to show.
    own_child_state_time: () => {},
    ask_loud_child: () => {},
  };

  constructor(deps: ParentModelDeps) {
    this.clock = deps.clock;
    this.sink = deps.sink;
    this.effects = deps.effects;
    this.threshold = deps.threshold;
    this.peerSilence = deps.peerSilence;
    this.silence = new SilenceRequestTracker(deps.silenceRequestWindowMs());
    this.gate = new GateView(deps.gateWarning);
    this.onChange = deps.onChange;
  }

  /** OK on the places-full notice; the controller ends the run. */
  acknowledgePlacesFull(): void {
    this.placesFull = false;
    this.publish(this.clock.elapsedMs());
  }

  /** OK on the removed card; the controller ends the run. */
  acknowledgeRemoved(): void {
    this.removed = false;
    this.publish(this.clock.elapsedMs());
  }

  /** Forget the run (keeps readiness, which belongs to the device). */
  reset(): void {
    this.phase = "idle";
    this.last = null;
    this.rating = NO_RATING;
    this.rttMs = null;
    this.quiet.reset();
    this.everConnected = false;
    this.peerAbsentSince = null;
    this.restoredAfterMs = null;
    this.placesFull = false;
    this.removed = false;
    this.connectionPrompt = false;
    this.eventActive = false;
    this.clearChildState();
    this.toneless = false;
    this.raisedEventId = null;
    this.startRaised = false;
    this.noiseSinceWall = null;
    this.noiseLastWall = null;
    this.testUntilElapsed = null;
    this.testEventId = null;
    this.missedStartWall = null;
    this.soundStep = null;
    this.appliedMuted = null;
    this.pause = null;
    this.softUntilWall = null;
    this.alertSetting = null;
    this.riskyChipDismissed = false;
    this.remoteLevel = 0;
    this.heartbeatRms = null;
    this.talking = false;
    this.roomActiveSinceWall = null;
    this.heartbeatAt = Number.NEGATIVE_INFINITY;
    this.listen.turnOff();
    this.monitoringSince = null;
    this.peerStatus = null;
    this.gate.reset();
    this.connectionPath = null;
    this.silence.reset();
    this.missed = null;
    this.security = false;
    this.hints = [];
    this.lastSnapshot = null;
    this.publish(this.clock.elapsedMs());
  }

  /** A monitoring run starts: "Monitoring for {duration}" counts from here (core clock). */
  beginRun(now: ElapsedMs): void {
    this.monitoringSince = now;
    this.publish(now);
  }

  setConnectionPath(path: ConnectionPath | null): void {
    this.connectionPath = path;
    this.publish(this.clock.elapsedMs());
  }

  setReadiness(issues: ReadinessIssue[], ownBatteryPct: number | null = null): void {
    this.readiness = issues;
    this.ownBatteryPct = ownBatteryPct;
    this.publish(this.clock.elapsedMs());
  }

  get state(): ParentMonitorState {
    return this.build(this.clock.elapsedMs());
  }

  // ---- link --------------------------------------------------------------------------------

  onStatus(status: LinkStatus, now: ElapsedMs): void {
    const prev = this.phase;
    const next = phaseOf(status.state);
    this.last = status;
    this.toneless = status.alert_mode === "screen_vibration";
    this.phase = next;
    if (next === "connected") this.everConnected = true;
    this.peerAbsentSince = status.cause === "peer_absent" ? (this.peerAbsentSince ?? now) : null;
    if (next === "connected" && prev !== "connected") this.onConnected(prev, now);
    else if (next !== "connected" && prev === "connected") this.onDisconnected();
    if (next !== "connected") {
      this.quiet.clear();
      this.roomActiveSinceWall = null;
    }
    if (next === "stopped") this.remoteLevel = 0;
    this.publishLink(now);
    this.publish(now);
  }

  private onConnected(prev: LinkPhase, now: ElapsedMs): void {
    // After an outage "quiet" must be earned: only a complete summary restores it.
    this.quiet.connected(prev === "reconnecting", this.clock.wallMs(), now);
  }

  private onDisconnected(): void {
    this.quiet.lost();
    this.rating = NO_RATING;
    // A new outage replaces the "Connected again" card and its sound result.
    this.restoredAfterMs = null;
    this.missed = null;
  }

  /** "Keep trying" on the 5-minute prompt: the question closes, the core restarts the chain. */
  keepTrying(): void {
    this.connectionPrompt = false;
    this.publish(this.clock.elapsedMs());
  }

  onEvent(event: LinkEvent, now: ElapsedMs): void {
    // An event type this build has no handler for (a newer core) is ignored, never a crash.
    const handle = this.handlers[event.type] as
      ((e: LinkEvent, now: ElapsedMs) => void) | undefined;
    handle?.(event, now);
    this.publish(now);
  }

  /**
   * "All quiet since" restarts when a talk ends: the parent's own voice was no quiet period. Not
   * while a missed-sound summary is pending: quiet after an outage must be earned.
   */
  private onTalkChanged(talk: EventOf<"talk_changed">["state"]["state"]): void {
    this.talking = talk === "requesting" || talk === "talking";
    const quietRestarts =
      talk === "ended" &&
      this.phase === "connected" &&
      !this.eventActive &&
      !this.quiet.awaitingSummary;
    if (quietRestarts) this.quiet.restart(this.clock.wallMs());
  }

  onRemoteLevel(rms: number, now: ElapsedMs): void {
    this.remoteLevel = Math.max(rms, this.remoteLevel * DECAY);
    this.remoteAt = now;
    if (rms >= this.threshold()) {
      if (this.eventActive) this.noiseLastWall = this.clock.wallMs();
    }
    this.publish(now);
  }

  /** The selected pair's round-trip time, for the diagnostics only; the rating is the core's. */
  onIceStats(stats: { rttMs: number | null }, now: ElapsedMs): void {
    this.rttMs = stats.rttMs;
    this.publish(now);
  }

  onTick(now: ElapsedMs): void {
    if (now - this.remoteAt > STALE_AUDIO_MS) this.remoteLevel *= DECAY;
    this.tickTest(now);
    this.quiet.expireGrace(now);
    this.silence.tick(now);
    this.expireChildEnd();
    this.publish(now);
  }

  /** The core ended the event: quiet counts from its last loud report, on the core's clock. */
  private onNoiseEnded(e: EventOf<"noise_ended">): void {
    if (e.event_id === this.testEventId) {
      this.onTestEnded();
      return;
    }
    this.eventActive = false;
    this.raisedEventId = null;
    this.startRaised = false;
    this.soundStep = null;
    this.quiet.endedNoise(
      this.phase === "connected",
      this.clock.wallMs(),
      e.ended_ms - e.last_loud_ms,
    );
    this.effects.alertEnded();
    this.applyMute();
    this.sink.noiseEnded();
    // The core decides what a reaction is; no alert started means nothing to miss.
    if (this.missedStartWall !== null && !e.reacted) {
      this.sink.notice({ type: "missed_alert", startedWallMs: this.missedStartWall });
    }
    this.missedStartWall = null;
  }

  /** The test ended (by itself or by a reaction): no event, no quiet time, no missed alert. */
  private onTestEnded(): void {
    this.testEventId = null;
    this.soundStep = null;
    this.effects.alertEnded();
    this.applyMute();
    this.sink.noiseEnded();
  }

  private cancelPauseEndNote(): void {
    this.pauseEndNoteDue = false;
    this.pauseEndedByBreakthrough = false;
    this.pauseEndNoteUntil = null;
  }

  /**
   * The core step is over: the note of a pause that ended by itself starts now. The core emits
   * `pause_ended` before a `noise_alert_started` of the same step, which cancels the note of a time end
   * (not of a breakthrough, whose note stands beside its alert).
   */
  onBatchEnd(now: ElapsedMs): void {
    if (!this.pauseEndNoteDue) return;
    this.pauseEndNoteDue = false;
    this.pauseEndedByBreakthrough = false;
    this.pauseEndNoteUntil = this.clock.wallMs() + PAUSE_END_NOTE_MS;
    this.publish(now);
  }

  private onEventStarted(e: EventOf<"noise_alert_started">): void {
    if (!e.test && !this.pauseEndedByBreakthrough) this.cancelPauseEndNote();
    if (e.test) this.testEventId = e.event_id;
    else {
      const wall = this.clock.wallMs();
      this.missedStartWall = wall;
      this.raisedEventId = e.event_id;
      this.startRaised = true;
      // A soft start after a pause end has no report yet (no rms): raise it as a new, real alert.
      this.eventActive = true;
      this.noiseSinceWall ??= wall;
      this.noiseLastWall = wall;
      this.quiet.clear();
      this.applyMute();
      this.sink.noiseAlert("new", false);
    }
  }

  /** Core clock instant to wall clock, from the instant `now` on the same clock. */
  private wallOf(coreMs: number, now: ElapsedMs): number {
    return this.clock.wallMs() + (coreMs - now);
  }

  /** A real event or the core's test event plays its alert. */
  private alertRuns(): boolean {
    return this.eventActive || this.testEventId !== null;
  }

  /** The child's audio starts at the first step, right after the tone, and steps up from there. */
  private onVolumeStep(index: number): void {
    if (!this.alertRuns()) return;
    this.soundStep = index;
    this.applyMute();
  }

  /**
   * The one mute state: audible while the sound channel of the running event has started or the
   * parent listens. A loud report never changes it.
   */
  private audible(): boolean {
    return this.soundStep !== null || this.listen.mode !== "off";
  }

  private applyMute(): void {
    const muted = !this.audible();
    if (muted === this.appliedMuted) return;
    this.appliedMuted = muted;
    this.effects.muteRemote(muted);
  }

  private onPauseStarted(e: EventOf<"pause_started">, now: ElapsedMs): void {
    this.cancelPauseEndNote();
    // The core stops every channel on a pause: sound, haptics, screen and wake lock end.
    this.soundStep = null;
    // A pause ends every alert; noise at its end comes back as a new `noise_alert_started`.
    this.raisedEventId = null;
    this.startRaised = false;
    this.effects.alertEnded();
    this.sink.noiseEnded();
    this.applyMute();
    const until = this.wallOf(e.until_ms, now);
    this.pause = { untilWallMs: until };
    this.effects.pauseChanged(until);
  }

  private onPauseChanged(untilMs: number, now: ElapsedMs): void {
    const until = this.wallOf(untilMs, now);
    this.pause = { untilWallMs: until };
    this.effects.pauseChanged(until);
  }

  private onPauseEnded(reason: EventOf<"pause_ended">["reason"]): void {
    // Every end says so for 10 s; a breakthrough's note is dropped when its alert starts.
    this.pauseEndNoteDue = true;
    this.pauseEndedByTap = reason === "manual";
    this.pauseEndedByBreakthrough = reason === "breakthrough";
    this.pause = null;
    this.effects.pauseChanged(null);
  }

  setAlertSetting(setting: AlertSettingUi): void {
    this.alertSetting = setting;
    // Every switch shows the chip again when the new setting is risky.
    this.riskyChipDismissed = false;
    this.publish(this.clock.elapsedMs());
  }

  dismissRiskyChip(): void {
    this.riskyChipDismissed = true;
    this.publish(this.clock.elapsedMs());
  }

  /** The pairing or the role is gone: no pause to show. */
  clearPause(): void {
    this.pause = null;
    this.publish(this.clock.elapsedMs());
  }

  private tickTest(now: ElapsedMs): void {
    if (this.testUntilElapsed === null || now < this.testUntilElapsed) return;
    this.testUntilElapsed = null;
    // A real event that started meanwhile owns the notification.
    if (!this.eventActive) this.sink.noiseEnded();
  }

  // ---- user intents ------------------------------------------------------------------------

  /** False when the request is ignored (not connected). */
  setListen(mode: ListenMode, now: ElapsedMs): boolean {
    if (this.phase !== "connected" && mode !== "off") return false;
    if (mode !== "off") {
      this.onListenStarted(now);
      return true;
    }
    this.listen.turnOff();
    this.applyMute();
    this.publish(now);
    return true;
  }

  /** The Listen is on (own tap, or the core started it after a talk release). */
  private onListenStarted(now: ElapsedMs): void {
    if (this.listen.mode === "on") return;
    this.listen.mode = "on";
    // Listen plays at the user's own gain, never at a step of the alert.
    this.effects.alertEnded();
    this.applyMute();
    this.publish(now);
  }

  requestSilence(now: ElapsedMs): void {
    this.silence.request(now);
    this.publish(now);
  }

  /** OK on the "Connected again" card: the card and its sound result go together. */
  dismissRestored(): void {
    this.restoredAfterMs = null;
    this.missed = null;
    this.publish(this.clock.elapsedMs());
  }

  dismissMissed(): void {
    this.missed = null;
    this.publish(this.clock.elapsedMs());
  }

  // ---- internals ---------------------------------------------------------------------------

  /**
   * A test alert (the baby injected a digital probe): the same sink call, audio route and
   * full-screen path as a real alert, but no sound event, so the monitor never says "Sound
   * detected" for it and a real alert during the test still raises as usual.
   */
  private onTest(now: ElapsedMs): void {
    this.testUntilElapsed = elapsedAt(now + TEST_ALERT_MS);
    this.effects.testAlertArrived(this.clock.wallMs());
    this.applyMute();
    this.sink.noiseAlert(this.eventActive ? "continue" : "new", true);
  }

  private onNoise(e: EventOf<"noise_alert">, now: ElapsedMs): void {
    const { probe, continued } = e;
    if (probe) {
      this.onTest(now);
      return;
    }
    const wall = this.clock.wallMs();
    const kind = continued ? "continue" : "new";
    this.eventActive = true;
    if (kind === "new" || this.noiseSinceWall === null) {
      this.noiseSinceWall = wall;
    }
    this.noiseLastWall = wall;
    this.quiet.clear();
    this.applyMute();
    // Only an event the core started raises; a report without a start (a pause) is display only.
    if (e.event_id !== this.raisedEventId) return;
    if (this.startRaised) this.startRaised = false;
    else this.sink.noiseAlert(kind, probe);
  }

  /**
   * The relayed state of the other parent: the core emits it only when the mode or the name
   * changes, and `mode: none` with a reason when it ends. The end line needs the last name.
   */
  private onOtherChildState(e: EventOf<"other_child_state">): void {
    if (e.mode === "visit" || e.mode === "stay") {
      this.otherChildName = e.name === "" ? null : e.name;
      this.otherChildEnd = null;
      this.childEndUntil = null;
      this.otherChildState = this.otherChildReleased
        ? null
        : {
            mode: e.mode,
            name: this.otherChildName,
            untilWallMs: e.until_in_ms === null ? null : this.clock.wallMs() + e.until_in_ms,
          };
      return;
    }
    const released = this.otherChildReleased;
    const hadState = this.otherChildState !== null;
    this.otherChildState = null;
    this.otherChildReleased = false;
    const kind = e.reason === null ? null : endKindOf(e.reason);
    if (kind !== null) this.noteChildEnd(kind, hadState && !released);
    this.otherChildName = null;
  }

  /** The end line shows only for a state this device was silenced by and did not release. */
  private noteChildEnd(kind: ChildEndKind, show: boolean): void {
    if (!show) return;
    this.otherChildEnd = { kind, name: this.otherChildName };
    this.childEndUntil = this.clock.wallMs() + CHILD_END_NOTE_MS;
  }

  /** "Alerts on": this device alerts again; the core stays released until the state ends. */
  alertsOn(): void {
    this.otherChildState = null;
    this.otherChildReleased = true;
    this.publish(this.clock.elapsedMs());
  }

  private clearChildState(): void {
    this.otherChildState = null;
    this.otherChildName = null;
    this.otherChildReleased = false;
    this.otherChildEnd = null;
    this.childEndUntil = null;
  }

  private expireChildEnd(): void {
    if (this.childEndUntil !== null && this.clock.wallMs() >= this.childEndUntil) {
      this.otherChildEnd = null;
      this.childEndUntil = null;
    }
  }

  private onPeerStatus(s: DeviceStatus, now: ElapsedMs): void {
    this.peerStatus = s;
    this.silence.onPeerStatus(s.quiet_active === true, now);
  }

  private onMissed(event: EventOf<"missed_events">): void {
    const { count, max_rms: maxRms, complete, down_ms: downMs } = event;
    this.missed = {
      downMs,
      count: complete ? count : null,
      complete,
      endWallMs: null,
      loudest: complete ? maxRms : null,
    };
    this.quiet.summary(complete && count === 0);
    this.sink.notice({ type: "missed_events", count: complete ? count : null, downMs });
  }

  private publishLink(now: ElapsedMs): void {
    const s = this.last;
    if (!s) return;
    const ui = linkUiOf(s, this.rating);
    const snapshot: LinkSnapshot = {
      phase: this.phase,
      level: ui.level,
      acknowledged: s.acknowledged_until !== null && now < s.acknowledged_until,
      causeHint: causeHintOf(s.cause),
      wasConnected: this.everConnected,
      toneless: this.toneless,
    };
    if (!snapshotChanged(this.lastSnapshot, snapshot)) return;
    this.lastSnapshot = snapshot;
    this.sink.linkState(snapshot);
  }

  private staleHint(now: ElapsedMs): boolean {
    return this.peerAbsentSince !== null && now - this.peerAbsentSince > STALE_PAIRING_MS;
  }

  private heartbeatFresh(now: ElapsedMs): boolean {
    return now - this.heartbeatAt < HEARTBEAT_VISIBLE_MS;
  }

  private meter(now: ElapsedMs): number {
    const hb = this.heartbeatFresh(now) ? (this.heartbeatRms ?? 0) : 0;
    return Math.min(1, Math.max(0, Math.max(this.remoteLevel, hb)));
  }

  /**
   * False when nothing says what the room sounds like: no heartbeat with a level in the last 12 s
   * and no audio streaming. The parent's own talk keeps it known (the baby sends no level during
   * the noise pause). Same rule as Android (`audio-monitoring` "The parent shows an unknown
   * level apart from silence").
   */
  private levelKnown(now: ElapsedMs): boolean {
    const streaming = now - this.remoteAt <= STALE_AUDIO_MS;
    const beat = this.heartbeatRms !== null && this.heartbeatFresh(now);
    return this.talking || streaming || beat;
  }

  private publish(now: ElapsedMs): void {
    this.onChange(this.build(now));
  }

  private lastSound(): ParentMonitorState["lastSound"] {
    const since = this.noiseSinceWall;
    if (since === null) return null;
    return {
      atWallMs: since,
      durationMs: durationOf(Math.max(0, (this.noiseLastWall ?? since) - since)),
    };
  }

  private linkUi(now: ElapsedMs): ParentMonitorState["link"] {
    const s = this.last;
    if (!s) return { ...defaultLinkUi(), hints: this.hints };
    const ui = linkUiOf(s, this.rating, this.hints);
    // The core's last_alive is null while connected: the heartbeat is the contact that counts.
    const heard = Number.isFinite(this.heartbeatAt) ? elapsedAt(this.heartbeatAt) : null;
    return {
      ...ui,
      lastAliveElapsedMs: ui.phase === "connected" ? heard : ui.lastAliveElapsedMs,
      rttMs: this.rttMs,
      stalePairingHint: this.staleHint(now),
    };
  }

  private build(now: ElapsedMs): ParentMonitorState {
    return {
      ...defaultParentMonitor(),
      link: this.linkUi(now),
      peer: peerStatusOf(this.peerStatus, this.peerSilence),
      // Hidden while this parent's own link is not connected; "none" and a silent baby show none.
      otherParent: this.phase === "connected" ? otherParentOf(this.peerStatus) : null,
      connectionPath: this.connectionPath,
      babyThreshold: this.peerStatus?.noise_threshold ?? null,
      sensitivity: this.gate.view(this.phase === "connected", this.peerStatus),
      level: this.phase === "connected" ? this.meter(now) : 0,
      levelKnown: this.levelKnown(now),
      quietSinceWallMs: this.quiet.wall,
      roomActiveSinceWallMs: this.roomActiveSinceWall,
      noiseAlertActive: this.eventActive,
      reReportCue: this.reReportCueUntil !== null && now < this.reReportCueUntil,
      otherChildState: this.otherChildState,
      otherChildEnd: this.otherChildEnd,
      listen: this.listen.mode,
      listenUntilElapsedMs: this.listen.until,
      alertSetting: this.alertSetting,
      riskyChipDismissed: this.riskyChipDismissed,
      audioMuted: !this.audible(),
      pause: this.pause,
      softWindowUntilWallMs:
        this.softUntilWall !== null && this.softUntilWall > this.clock.wallMs()
          ? this.softUntilWall
          : null,
      pauseEndedNoteUntilWallMs: this.pauseEndNoteUntil,
      pauseEndedByTap: this.pauseEndedByTap,
      readiness: this.readiness,
      silenceRequest: this.silence.state,
      missed: this.missed,
      restoredAfterMs: this.restoredAfterMs,
      placesFull: this.placesFull,
      removed: this.removed,
      securityWarning: this.security,
      noiseSinceWallMs: this.eventActive ? this.noiseSinceWall : null,
      lastSound: this.lastSound(),
      ownBatteryPct: this.ownBatteryPct,
      noiseIsTest:
        (this.testUntilElapsed !== null || this.testEventId !== null) && !this.eventActive,
      monitoringSinceElapsedMs: this.monitoringSince,
      connectionPrompt: this.connectionPrompt,
    };
  }
}
