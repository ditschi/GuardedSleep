import type { DeviceStatus, LinkEvent } from "@guardedsleep/core-wasm";
import {
  defaultParentTalkFields,
  type BabyTalkFields,
  type NoisePause,
  type ParentTalkFields,
  type TalkDeny,
  type TalkEnd,
  type TalkPermission,
  type TalkUi,
  type TalkUnavailable,
} from "../contract";
import type { AlertSink } from "./alert-sink";
import { tonePlanForLink } from "./audio";
import type { Clock } from "./clock";
import { durationOf, elapsedAt, type ElapsedMs } from "../time";
import { TALK_MIC_SILENT_BELOW, TALK_MIC_SILENT_MS, TALK_RESULT_VISIBLE_MS } from "./policy";

/** The microphone step as the controller knows it; the contract shows `none` for the first two. */
export type MicStep = "unknown" | "granted" | "sheet" | "done" | "refused";

const PERMISSION_FOR_STEP: Record<MicStep, TalkPermission> = {
  unknown: "none",
  granted: "none",
  sheet: "needed",
  done: "just_granted",
  refused: "refused",
};

type TalkState = Extract<LinkEvent, { type: "talk_changed" }>["state"];
type TalkDenyReason = Extract<TalkState, { state: "denied" }>["reason"];

type TalkPhase = "idle" | "requesting" | "talking" | "denied";

/**
 * Maps the core's talk events and the baby's status onto what the parent's talk button shows (the
 * talk fields of `ParentMonitorState`). It decides nothing: whether a talk may start, how long it
 * runs and why it ended are the core's (`talk_changed`, `peer_status`); this only turns them into
 * one UI model. Every change that differs from the last one is pushed to `onChange`.
 */
export class ParentTalkModel {
  private phase: TalkPhase = "idle";
  private until: ElapsedMs | null = null;
  private ended: TalkEnd | null = null;
  private denied: TalkDeny | null = null;
  private step: MicStep = "unknown";
  private unconfirmed = false;
  private micQuietSince: number | null = null;
  private micSilent = false;
  private afterListenUntil: ElapsedMs | null = null;
  private connected = false;
  private browserSupported = true;
  private peer: DeviceStatus | null = null;
  private paused = false;
  private resultUntil: ElapsedMs | null = null;
  private retryAt: ElapsedMs | null = null;
  private lastJson = "";
  /**
   * The elapsed time of the input being handled: set at each entry point, read by the steps below
   * it, so no step has to pass the time on.
   */
  private now = elapsedAt(0);

  constructor(
    private readonly clock: Clock,
    private readonly onChange: (fields: ParentTalkFields) => void,
    /** The core's window ended by itself (not by Stop): the platform gives one short pulse. */
    private readonly onListenWindowEnded: () => void = () => undefined,
  ) {}

  get state(): ParentTalkFields {
    this.syncClock();
    return this.build();
  }

  /** The run ended: forget the talk, keep what belongs to the browser (support, permission). */
  reset(): void {
    this.phase = "idle";
    this.until = null;
    this.ended = null;
    this.denied = null;
    this.step = this.step === "sheet" ? "unknown" : this.step;
    this.unconfirmed = false;
    this.clearMicSilent();
    this.afterListenUntil = null;
    this.connected = false;
    this.peer = null;
    this.paused = false;
    this.resultUntil = null;
    this.retryAt = null;
    this.syncClock();
    this.publish();
  }

  setBrowserSupported(supported: boolean): void {
    this.browserSupported = supported;
    this.syncClock();
    this.publish();
  }

  setConnected(connected: boolean): void {
    this.connected = connected;
    this.syncClock();
    this.publish();
  }

  setPermission(step: MicStep): void {
    this.step = step;
    this.syncClock();
    this.publish();
  }

  get permission(): MicStep {
    return this.step;
  }

  /** The talk button can be pressed right now (the same rule the screen uses to enable it). */
  get available(): boolean {
    this.syncClock();
    return this.build().talk.kind !== "unavailable";
  }

  get busy(): boolean {
    return this.phase === "requesting" || this.phase === "talking";
  }

  /** The parent chose "keep listening": the after-talk line is no longer needed. */
  clearAfterListen(): void {
    this.afterListenUntil = null;
    this.syncClock();
    this.publish();
  }

  /**
   * The level of the parent's own microphone while a talk has it attached. Presentation only:
   * nothing here reaches the core, and the line stays visual (the screen never speaks it).
   */
  onMicLevel(rms: number, now: ElapsedMs): void {
    this.now = now;
    if (this.phase !== "talking") return;
    if (rms >= TALK_MIC_SILENT_BELOW) {
      this.clearMicSilent();
    } else {
      this.micQuietSince ??= now;
      this.micSilent = now - this.micQuietSince >= TALK_MIC_SILENT_MS;
    }
    this.publish();
  }

  private clearMicSilent(): void {
    this.micQuietSince = null;
    this.micSilent = false;
  }

  onEvent(event: LinkEvent, now: ElapsedMs): void {
    this.now = now;
    switch (event.type) {
      case "talk_changed":
        this.onTalkChanged(event.state);
        break;
      case "noise_paused":
        this.paused = event.paused;
        break;
      case "talk_playback":
        this.onPlayback(event.result);
        break;
      case "peer_status":
        this.onPeerStatus(event.status);
        break;
      case "listen_until":
        // The end is the core's own clock; the page adds nothing.
        this.afterListenUntil = elapsedAt(event.until_ms);
        break;
      case "listen_changed":
        // The one core Listen ended (Stop or its time ran out); stub for the Listen UI step.
        if (!event.enabled && this.afterListenUntil !== null) {
          this.afterListenUntil = null;
          this.onListenWindowEnded();
        }
        break;
      default:
        break;
    }
    this.publish();
  }

  onTick(now: ElapsedMs): void {
    this.now = now;
    if (this.resultUntil !== null && now >= this.resultUntil) {
      this.resultUntil = null;
      this.phase = "idle";
      this.ended = null;
      this.denied = null;
    }
    this.publish();
  }

  private onTalkChanged(state: TalkState): void {
    switch (state.state) {
      case "requesting":
        return this.onRequesting();
      case "talking":
        this.phase = "talking";
        this.until = elapsedAt(state.until_ms);
        this.afterListenUntil = null;
        return;
      case "ended":
        return this.onEnded(state.reason);
      case "denied":
        return this.onDenied(state.reason);
    }
  }

  private onRequesting(): void {
    this.resultUntil = null;
    this.phase = "requesting";
    this.until = null;
    this.ended = null;
    this.denied = null;
    this.unconfirmed = false;
    this.clearMicSilent();
    this.afterListenUntil = null;
  }

  private onEnded(reason: TalkEnd): void {
    this.phase = "idle";
    this.until = null;
    this.clearMicSilent();
    this.ended = reason;
    // A plain release needs no message; the result of the playback check may follow.
    this.resultUntil =
      reason === "released" || reason === "stopped"
        ? null
        : elapsedAt(this.now + TALK_RESULT_VISIBLE_MS);
  }

  private onDenied(reason: TalkDenyReason): void {
    if (reason !== null && "retry_in_ms" in reason)
      this.retryAt = elapsedAt(this.now + reason.retry_in_ms);
    this.resultUntil = elapsedAt(this.now + TALK_RESULT_VISIBLE_MS);
    this.phase = "denied";
    this.until = null;
    // An old baby's cooldown is shown like a budget wait (`talk-then-listen` D1).
    this.denied = reason?.kind === "cooldown" ? "budget" : (reason?.kind ?? "unknown");
  }

  /** "May not be audible" stays until the next press (`requesting` clears it), like Android. */
  private onPlayback(result: "heard" | "unconfirmed" | "unknown"): void {
    this.unconfirmed = result === "unconfirmed";
  }

  private onPeerStatus(status: DeviceStatus): void {
    this.peer = status;
    this.paused = status.noise_paused === true;
    // The status is the baby's current word on the cooldown and the budget.
    this.retryAt =
      status.talk_retry_in_ms !== undefined && status.talk_retry_in_ms > 0
        ? elapsedAt(this.now + status.talk_retry_in_ms)
        : null;
  }

  private unavailable(): TalkUnavailable | null {
    // A browser that cannot capture reads as "this device can't talk"; the screen words it.
    if (!this.browserSupported) return "unsupported";
    if (!this.connected) return "not_connected";
    const peer = this.peer;
    if (peer?.talk === "off") return "off";
    if (peer?.talk === "unsupported") return "unsupported";
    if (peer?.talk === "muted") return "muted";
    if (peer?.talker === "other") return "other_talking";
    if (this.retryAt !== null && this.now < this.retryAt) return "cooldown";
    return null;
  }

  /** The end of the cooldown the parent still waits for, or null. */
  private pendingRetry(): ElapsedMs | null {
    return this.retryAt !== null && this.now < this.retryAt ? this.retryAt : null;
  }

  private deniedUi(): TalkUi {
    const reason = this.denied ?? "unknown";
    return {
      kind: "denied",
      reason,
      retryAtElapsedMs: reason === "budget" ? this.pendingRetry() : null,
    };
  }

  private idleUi(): TalkUi {
    const reason = this.unavailable();
    if (reason === null) return { kind: "idle" };
    const retryAtElapsedMs = reason === "cooldown" ? this.pendingRetry() : null;
    return { kind: "unavailable", reason, retryAtElapsedMs };
  }

  private talkUi(): TalkUi {
    switch (this.phase) {
      case "requesting":
        return { kind: "requesting" };
      case "talking":
        return { kind: "talking", untilElapsedMs: this.until ?? this.now };
      case "denied":
        return this.deniedUi();
      case "idle":
        return this.idleUi();
    }
  }

  private build(): ParentTalkFields {
    const self = this.busy || this.peer?.talker === "you";
    const noisePause: NoisePause | null = this.paused ? (self ? "you" : "other") : null;
    return {
      ...defaultParentTalkFields(),
      talk: this.talkUi(),
      talkEnd: this.ended,
      talkPermission: PERMISSION_FOR_STEP[this.step],
      noisePause,
      talkUnconfirmed: this.unconfirmed,
      talkAudibleUncertain: this.peer?.talk_audible === "uncertain",
      talkMicSilent: this.micSilent,
      afterTalkListenUntilElapsedMs: this.afterListenUntil,
    };
  }

  /** An input without a time of its own (a setter, a read): the step time is the clock's. */
  private syncClock(): void {
    this.now = this.clock.elapsedMs();
  }

  private publish(): void {
    const next = this.build();
    const json = JSON.stringify(next);
    if (json === this.lastJson) return;
    this.lastJson = json;
    this.onChange(next);
  }
}

/**
 * The baby device's talk-back view: the indicator while a parent's voice plays and the "last talk"
 * line (local only), merged into `BabyMonitorState` by the controller.
 */
export class BabyTalkModel {
  private fields: BabyTalkFields = { parentTalking: false, lastTalk: null };

  constructor(
    private readonly clock: Clock,
    private readonly parentName: () => string,
    private readonly onChange: (fields: BabyTalkFields) => void,
  ) {}

  get state(): BabyTalkFields {
    return this.fields;
  }

  /** A new run: no talk plays, the last talk of the page stays. */
  reset(): void {
    this.update({ parentTalking: false });
  }

  onEvent(event: LinkEvent): void {
    if (event.type !== "talk_active") return;
    if (event.active) {
      this.update({ parentTalking: true });
      return;
    }
    const endWall = this.clock.wallMs();
    this.update({
      parentTalking: false,
      lastTalk: {
        name: this.parentName(),
        atWallMs: endWall - event.duration_ms,
        durationMs: durationOf(event.duration_ms),
      },
    });
  }

  private update(patch: Partial<BabyTalkFields>): void {
    this.fields = { ...this.fields, ...patch };
    this.onChange(this.fields);
  }
}

/**
 * Wraps the alert sink: whenever an alert is about to make a sound on the parent device, a talk in
 * progress ends first (`alert_preempts_talk`, spec `talk-back` "Alerts take precedence over talk").
 * The wrapper adds no sound and removes none.
 */
export function preemptingAlerts(inner: AlertSink, onSound: () => void): AlertSink {
  return {
    linkState(snapshot) {
      const plan = tonePlanForLink(snapshot);
      if (plan.toneEveryMs !== null || plan.continuousAlarm) onSound();
      inner.linkState(snapshot);
    },
    linkLost: (downMs) => inner.linkLost(downMs),
    noiseAlert(kind, probe) {
      onSound();
      inner.noiseAlert(kind, probe);
    },
    noiseEnded: () => inner.noiseEnded(),
    vibrate: () => inner.vibrate(),
    pulseOnce: () => inner.pulseOnce?.(),
    stopNoiseSound: () => inner.stopNoiseSound(),
    chainTone: (kind) => inner.chainTone(kind),
    connectedChime: () => inner.connectedChime(),
    notice(notice) {
      if (notice.type === "peer_stopped") onSound();
      inner.notice(notice);
    },
    clear: () => inner.clear(),
  };
}
