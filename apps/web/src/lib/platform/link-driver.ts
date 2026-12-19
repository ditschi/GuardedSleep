import type {
  CoreApi,
  CoreLink,
  DeviceStatus,
  IceServer,
  IceStats,
  LinkAction,
  LinkConfig,
  LinkEvent,
  LinkInput,
  LinkStatus,
} from "@guardedsleep/core-wasm";
import type { Cancel, Clock, Timers } from "./clock";
import type { ConnectionPath } from "../contract";
import type { ElapsedMs } from "../time";
import type { AttemptPort, InboundAudioStats, MediaEngine } from "./media-engine";
import {
  AUDIO_LEVEL_MS,
  DEVICE_STATUS_CHECK_MS,
  DEVICE_STATUS_RESEND_MS,
  FLUSH_MS,
  STATS_MS,
  TALK_MIC_POLL_MS,
  TALK_RTP_POLL_MS,
  TICK_MS,
} from "./policy";
import { SendGate } from "./send-gate";
import { rtpLossFraction } from "./ice-stats";
import { TalkRtpWatch } from "./talk-rtp-watch";
import type { SignalingFactory } from "./signaling";
import type { AmbientMeasurer } from "./ambient-measurer";
import { AttemptSet, type TalkMicRef } from "./attempt-set";
import { MailboxSockets } from "./mailbox-sockets";
import { durationOf } from "../time";
import type { LanAddress } from "./lan-address";

type ActionOf<K extends LinkAction["type"]> = Extract<LinkAction, { type: K }>;
type ActionHandlers = { [K in LinkAction["type"]]: (action: ActionOf<K>, now: ElapsedMs) => void };

/** What the controller wants to hear from one run. Called synchronously from the driver. */
export interface LinkListener {
  onStatus(status: LinkStatus, nowMs: ElapsedMs): void;
  onEvent(event: LinkEvent, nowMs: ElapsedMs): void;
  /** Every event of one core step was delivered; what waits for the whole step happens now. */
  onBatchEnd?(nowMs: ElapsedMs): void;
  onTick(nowMs: ElapsedMs): void;
  /** Baby: microphone level for the meter, about 10 Hz. */
  onMicLevel(rms: number, nowMs: ElapsedMs): void;
  /** Parent: level of the received audio, about 10 Hz while audio flows. */
  onRemoteLevel(rms: number, nowMs: ElapsedMs): void;
  /** Parent: level of its own microphone while a talk has it attached, about 2 Hz. */
  onTalkMicLevel(rms: number, nowMs: ElapsedMs): void;
  /** The selected pair's statistics every few seconds, for the diagnostics display only. */
  onIceStats?(stats: IceStats, nowMs: ElapsedMs): void;
  /** The run is fully torn down. */
  onTornDown(): void;
}

/** The wall clock is reported this often (the core needs minute resolution). */
const WALL_CLOCK_EVERY_MS = 60_000;
/** A wall clock this far off the monotonic time since the last report counts as a time change. */
const WALL_CLOCK_JUMP_MS = 2_000;

export interface LinkDriverOptions {
  /** The last verified link runs this way (`diag_connection_path`). */
  onConnectionPath?: (path: ConnectionPath | null) => void;
  config: LinkConfig;
  core: Pick<CoreApi, "createLink">;
  signaling: SignalingFactory;
  media: MediaEngine;
  clock: Clock;
  timers: Timers;
  listener: LinkListener;
  /** Random 53-bit seed for the core's jitter; the core has no entropy source of its own. */
  entropy: number;
  /**
   * Whether the page may open this mailbox address (the deployment CSP and the off switch,
   * `mailbox-policy.ts`). A refused address is reported to the core as closed, never opened.
   */
  mailboxAllowed?: (url: string) => boolean;
  /** Parent: the room measurement the core asks for at an alert start. */
  ambient?: AmbientMeasurer;
  /** Baby: current device state; absent on the parent. */
  deviceStatus?: () => DeviceStatus;
  /** Baby: apply the silence rule, return the fresh state. */
  applyQuiet?: () => DeviceStatus;
  /** The core saw the first verified connection of this start; the page keeps it in memory. */
  onConnectedOnce?: () => void;
  /** The core cleared the resume state (places full): the in-memory flag goes with it. */
  onResumeCleared?: () => void;
  /**
   * Baby in local mode: the PC's own private LAN address, fed to the core as `lan_listener` so it
   * goes into the invite and the mailbox update. The core never opens its own address.
   */
  lanAddress?: () => Promise<LanAddress | null>;
  /**
   * Parent in local mode: opens the local server's discovery stream and calls `onCandidate` for
   * each LAN listener it finds; returns the function that closes the stream. The core decides
   * what to try (`lan_candidate`), the driver only forwards.
   */
  lanCandidates?: (onCandidate: (address: LanAddress) => void) => () => void;
}

/**
 * Executes one monitoring run of the Rust core (`CoreLink`): it feeds the monotonic clock, the
 * signaling socket, the peer connection and the audio levels in as inputs and executes the actions
 * that come out. It contains no decisions: back-off, escalation, attempt numbering and timeouts
 * are all the core's. Inputs are queued, so an action that causes a callback synchronously never
 * re-enters the core.
 */
export class LinkDriver {
  private readonly o: LinkDriverOptions;
  private link: CoreLink | null = null;
  private readonly mailboxes: MailboxSockets;
  private readonly attempts: AttemptSet;
  private readonly cancels = new Set<Cancel>();
  private readonly queue: LinkInput[] = [];
  private draining = false;
  private closing = false;
  private tornDown = false;
  private lastSentStatus: DeviceStatus | null = null;
  private lastSentStatusAt = 0;
  private lastWall: { wallMs: number; elapsedMs: number } | null = null;
  private readonly talkRtp = new TalkRtpWatch();
  private readonly isBaby: boolean;
  private readonly sendGate: SendGate;
  private lastInbound: InboundAudioStats | null = null;

  constructor(options: LinkDriverOptions) {
    this.o = options;
    this.isBaby = options.config.role === "baby";
    this.sendGate = new SendGate({
      setMicEnabled: (enabled) => options.media.setMicEnabled(enabled),
      livePort: () => this.attempts.livePort()?.port ?? null,
      timers: options.timers,
      dispatch: (input) => this.dispatch(input),
    });
    this.attempts = new AttemptSet({
      media: options.media,
      dispatch: (input) => this.dispatch(input),
      after: (fn, ms) => this.after(fn, ms),
      isClosing: () => this.closing,
      isTornDown: () => this.tornDown,
      onLive: () => {
        this.talkRtp.reset();
        this.lastInbound = null;
        this.sendGate.reapply();
      },
      onConnectionPath: (path) => this.o.onConnectionPath?.(path),
    });
    this.mailboxes = new MailboxSockets({
      signaling: options.signaling,
      allowed: options.mailboxAllowed,
      dispatch: (input) => this.dispatch(input),
      later: (fn) => this.after(fn, 0),
    });
  }

  /** Builds the core link, hands it the start input and starts the platform timers. */
  start(): void {
    if (this.link || this.tornDown) return;
    try {
      this.link = this.o.core.createLink(this.o.config);
      // The core took the seed; do not keep it around (best effort: a JS string cannot be wiped).
      const { pinned_parent: _kept, ...rest } = this.o.config;
      this.o.config = { ...rest, seed: "" };
    } catch {
      // A rejected config is a programming error, never a runtime state; nothing to run.
      this.teardown();
      return;
    }
    this.dispatch({ type: "start", entropy: this.o.entropy });
    this.reportWallClock();
    if (this.isBaby) void this.feedLanAddress();
    else this.feedLanCandidates();
    this.every(() => {
      this.dispatch({ type: "tick" });
      this.reportWallClock();
      this.o.listener.onTick(this.o.clock.elapsedMs());
    }, TICK_MS);
    this.every(() => this.sampleAudio(), AUDIO_LEVEL_MS);
    this.every(() => this.pollIceStats(), STATS_MS);
    if (this.isBaby) {
      this.every(() => this.sendDeviceStatus(false), DEVICE_STATUS_CHECK_MS);
      this.every(() => this.pollTalkRtp(), TALK_RTP_POLL_MS);
    } else {
      this.every(() => this.pollStats(), STATS_MS);
      this.every(() => this.pollTalkMic(), TALK_MIC_POLL_MS);
    }
  }

  /**
   * The wall clock in Unix seconds, for the `here` message and the clock comparison with the peer
   * only (never liveness): sent at start, every 60 s, and when a tick sees the clock jump (more
   * than 2 s off the elapsed monotonic time since the last report), which covers a changed device
   * time.
   */
  private reportWallClock(): void {
    const wallMs = Date.now();
    const elapsed = this.o.clock.elapsedMs();
    const last = this.lastWall;
    if (last) {
      const sinceMs = elapsed - last.elapsedMs;
      const jumpMs = Math.abs(wallMs - last.wallMs - sinceMs);
      if (sinceMs < WALL_CLOCK_EVERY_MS && jumpMs <= WALL_CLOCK_JUMP_MS) return;
    }
    this.lastWall = { wallMs, elapsedMs: elapsed };
    this.dispatch({ type: "wall_clock", unix_s: Math.floor(wallMs / 1000) });
  }

  /** Announces a deliberate stop to the peer, then tears down after a short flush. */
  stop(): void {
    if (this.closing || this.tornDown) return;
    // Set first: the close_attempt the stop produces must wait for the flush.
    this.closing = true;
    this.dispatch({ type: "stop" });
    this.after(() => this.teardown(), FLUSH_MS + 200);
  }

  /** Immediate teardown without telling the peer (page leave, replaced run). */
  abort(): void {
    this.teardown();
  }

  input(input: LinkInput): void {
    if (!this.closing) this.dispatch(input);
  }

  /** Asks once for the PC's own address; an answer after the run ended is dropped. */
  private async feedLanAddress(): Promise<void> {
    const address = await this.o.lanAddress?.();
    if (!address) return;
    if (this.closing || this.tornDown) return;
    this.dispatch({ type: "lan_listener", host: address.host, port: address.port });
  }

  /** Forwards discovered LAN listeners to the core until the run ends. */
  private feedLanCandidates(): void {
    const close = this.o.lanCandidates?.((address) => {
      if (this.closing || this.tornDown) return;
      this.dispatch({ type: "lan_candidate", host: address.host, port: address.port });
    });
    if (close) this.cancels.add(close);
  }

  /** The core's request: the measurer answers once, with ten values or none. */
  private async measureAmbient(): Promise<void> {
    const values = (await this.o.ambient?.measure()) ?? null;
    if (this.closing || this.tornDown) return;
    this.dispatch(values ? { type: "ambient_frames", values } : { type: "ambient_unavailable" });
  }

  /** Runs a media call (gain, mute) on the run's engine. */
  media(action: (media: MediaEngine) => void): void {
    if (!this.tornDown) action(this.o.media);
  }

  private dispatch(input: LinkInput): void {
    if (this.tornDown || !this.link) return;
    this.queue.push(input);
    if (this.draining) return;
    this.draining = true;
    try {
      for (let next = this.queue.shift(); next; next = this.queue.shift()) {
        if (this.tornDown || !this.link) break;
        const now = this.o.clock.elapsedMs();
        let actions: LinkAction[];
        try {
          actions = this.link.handle(now, next);
        } catch {
          // Malformed core output or input: drop this step, the next tick carries on.
          continue;
        }
        for (const action of actions) this.execute(action, now);
        this.o.listener.onBatchEnd?.(now);
      }
    } finally {
      this.queue.length = 0;
      this.draining = false;
    }
  }

  private execute(action: LinkAction, now: ElapsedMs): void {
    const run = this.actions[action.type] as (a: LinkAction, now: ElapsedMs) => void;
    run(action, now);
  }

  /** One handler per core action; the core decides, these only carry the action out. */
  private readonly actions: ActionHandlers = {
    open_mailbox: (a) => this.mailboxes.open(a.id, a.url),
    close_mailbox: (a) => this.mailboxes.close(a.id),
    mailbox_send: (a) => this.mailboxes.send(a.id, a.frame),
    create_attempt: (a) => this.attempts.create(a),
    close_attempt: (a) => this.attempts.close(a),
    create_offer: (a) => this.attempts.get(a.attempt)?.createOffer(),
    set_remote_description: (a) =>
      this.attempts.get(a.attempt)?.setRemoteDescription(a.sdp_type, a.sdp),
    create_answer: (a) => this.attempts.get(a.attempt)?.createAnswer(),
    add_ice_candidate: (a) => this.attempts.get(a.attempt)?.addRemoteIce(a.candidate),
    send_data: (a) => {
      this.attempts.get(a.attempt)?.sendData(a.text);
    },
    set_mic_enabled: (a) => this.sendGate.set(a.enabled),
    probe_tone: (a) => this.o.media.startProbeTone(a.hz, a.ms, a.rms),
    apply_quiet: () => this.applyQuietNow(),
    measure_ambient: () => void this.measureAmbient(),
    set_talk_mic: (a) => this.attempts.setTalkMic(a),
    set_playback_ducked: (a) => this.o.media.setPlaybackDucked(a.ducked),
    play_talk_chime: (a) =>
      this.o.media.playTalkChime(a.level, () =>
        this.dispatch({ type: "talk_chime_done", attempt: a.attempt }),
      ),
    // Memory only (the controller): a reload is a new page and starts quietly, nothing is stored.
    persist_connected: () => this.o.onConnectedOnce?.(),
    clear_resume: () => this.o.onResumeCleared?.(),
    set_talk_playback: (a, now) =>
      this.o.media.setTalkPlayback(
        a.enabled,
        a.level,
        durationOf(a.fade_in_ms),
        durationOf(Math.max(0, a.until_ms - now)),
      ),
    emit: (a, now) => {
      if (a.event.type === "status") this.o.listener.onStatus(a.event.status, now);
      else this.o.listener.onEvent(a.event, now);
    },
    // Local alert outputs (`add-local-alert-outputs`) are a phone feature; the web client shows
    // none, so the copy is dropped here.
    output: () => {},
  };

  private applyQuietNow(): void {
    const apply = this.o.applyQuiet;
    if (!apply) return;
    const state = apply();
    this.lastSentStatus = state;
    this.lastSentStatusAt = this.o.clock.elapsedMs();
    this.dispatch({ type: "quiet_applied", state });
  }

  private sampleAudio(): void {
    const now = this.o.clock.elapsedMs();
    if (this.isBaby) {
      const rms = this.o.media.drainMicRms();
      if (rms !== null) {
        this.o.listener.onMicLevel(rms, now);
        this.dispatch({ type: "audio_level", rms });
      }
      // The incoming voice while it plays (null outside a lease): the playback check's evidence.
      const voice = this.o.media.drainTalkLevel();
      if (voice !== null) this.dispatch({ type: "talk_level", rms: voice });
    } else {
      const rms = this.o.media.drainRemoteRms();
      if (rms !== null) this.o.listener.onRemoteLevel(rms, now);
    }
  }

  /** The status changed, or the last one is old enough to send again. */
  private statusDue(status: DeviceStatus): boolean {
    if (!sameStatus(status, this.lastSentStatus)) return true;
    return this.o.clock.elapsedMs() - this.lastSentStatusAt >= DEVICE_STATUS_RESEND_MS;
  }

  private sendDeviceStatus(force: boolean): void {
    const read = this.o.deviceStatus;
    if (!read) return;
    const now = this.o.clock.elapsedMs();
    const status = read();
    if (force || this.statusDue(status)) {
      this.lastSentStatus = status;
      this.lastSentStatusAt = now;
      this.dispatch({ type: "device_status", status });
    }
  }

  private pollStats(): void {
    const port = this.attempts.livePort()?.port;
    if (!port) return;
    port.inboundAudioStats().then(
      (stats) => {
        if (!stats || this.tornDown) return;
        const previous = this.lastInbound;
        this.lastInbound = stats;
        const fraction = previous ? rtpLossFraction(previous, stats) : null;
        if (fraction !== null) this.dispatch({ type: "rtp_loss", fraction });
      },
      () => undefined,
    );
  }

  /** A late answer must not reach the core after teardown or for an attempt that is gone. */
  private isLive(handle: number): boolean {
    return !this.tornDown && this.attempts.live === handle;
  }

  /**
   * Both roles: the selected pair's statistics go to the core, which rates the link and watches the
   * consent checks. A browser without them gives nothing, and the core then works without them.
   */
  private pollIceStats(): void {
    const live = this.attempts.livePort();
    if (!live) return;
    const { handle, port } = live;
    port.iceStats().then(
      (reading) => {
        if (!reading || !this.isLive(handle)) return;
        this.dispatch({ type: "ice_stats", attempt: handle, stats: reading.stats });
        this.o.listener.onIceStats?.(reading.stats, this.o.clock.elapsedMs());
      },
      () => undefined,
    );
  }

  /** The driver is still running and the talk microphone did not move to another attempt. */
  private talkMicLive(mic: TalkMicRef): boolean {
    return !this.tornDown && mic.isCurrent();
  }

  /** Parent: the level of the open talk microphone, for the "isn't picking up sound" hint. */
  private pollTalkMic(): void {
    const mic = this.attempts.talkMic();
    if (!mic) return;
    mic.port.talkMicLevel().then(
      (level) => {
        if (level === null || !this.talkMicLive(mic)) return;
        this.o.listener.onTalkMicLevel(level, this.o.clock.elapsedMs());
      },
      () => undefined,
    );
  }

  /** Baby: talk RTP on the live attempt outside a lease is reported to the core (a warning). */
  private pollTalkRtp(): void {
    const live = this.attempts.livePort();
    if (!live) return;
    const { handle, port } = live;
    port.inboundAudioStats().then(
      (stats) => {
        if (this.tornDown || this.attempts.live !== handle) return;
        const now = this.o.clock.elapsedMs();
        if (this.talkRtp.observe(stats?.packetsReceived ?? 0, this.o.media.talkLeaseOpen(), now)) {
          this.dispatch({ type: "talk_rtp_outside_grant", attempt: handle });
        }
      },
      () => undefined,
    );
  }

  private teardown(): void {
    if (this.tornDown) return;
    this.tornDown = true;
    this.sendGate.cancel();
    for (const cancel of this.cancels) cancel();
    this.cancels.clear();
    this.mailboxes.closeAll();
    this.attempts.closeAll();
    this.o.ambient?.cancel();
    this.o.media.release();
    this.link?.free();
    this.link = null;
    this.o.listener.onTornDown();
  }

  private every(fn: () => void, ms: number): void {
    this.cancels.add(this.o.timers.every(fn, ms));
  }

  private after(fn: () => void, ms: number): void {
    const cancel = this.o.timers.after(() => {
      this.cancels.delete(cancel);
      fn();
    }, ms);
    this.cancels.add(cancel);
  }
}

/** Battery is rounded to 5 % on the wire; a smaller change is not a change worth sending. */
function sameStatus(a: DeviceStatus, b: DeviceStatus | null): boolean {
  if (b === null) return false;
  const round = (s: DeviceStatus): string =>
    JSON.stringify({
      ...s,
      battery_pct: s.battery_pct === undefined ? undefined : Math.floor(s.battery_pct / 5) * 5,
    });
  return round(a) === round(b);
}
