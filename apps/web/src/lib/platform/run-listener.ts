import type { InviteMailbox, LinkEvent, LinkStatus } from "@guardedsleep/core-wasm";
import type { BabyModel } from "./baby-model";
import type { Timers } from "./clock";
import type { ElapsedMs } from "../time";
import type { LinkListener } from "./link-driver";
import type { ParentModel } from "./parent-model";
import type { Run } from "./run-state";
import { phaseOf } from "./status-mapping";
import type { BabyTalkModel, ParentTalkModel } from "./talk-model";

/** What the listener of a run needs from the controller that owns it. */
export interface RunHost {
  readonly timers: Timers;
  readonly parentModel: ParentModel;
  readonly babyModel: BabyModel;
  readonly talkModel: ParentTalkModel;
  readonly babyTalkModel: BabyTalkModel;
  /** False once another run replaced this one: late callbacks are dropped. */
  isCurrent(run: Run): boolean;
  stopMonitoring(): void;
  /** A microphone that failed may have lost its permission: ask again before the next talk. */
  refreshTalkPermission(run: Run): void;
  onPairingStatus(run: Run, status: LinkStatus): void;
  keepParentSecret(run: Run, secret: string, untilS: number | null): void;
  keepMailboxes(run: Run, mailboxes: InviteMailbox[]): void;
  showCheckCode(run: Run, code: string): void;
  inviteDeclined(run: Run): void;
  checkPairingTimers(run: Run, now: ElapsedMs): void;
}

/** The core is (re)starting the link again: a tap on "OK, stop here too" found nothing to stop. */
const LIVE_STATES: readonly string[] = ["connecting", "reconnecting", "connected"];

/** Ends the run after "OK, stop here too" once the core says `stopped`; drops a stale tap. */
function settleAckStop(host: RunHost, r: Run, status: LinkStatus): void {
  if (!r.ackStopPending) return;
  if (status.state === "stopped") {
    r.ackStopPending = false;
    // Not inside the core's callback: the stop talks to the driver again.
    host.timers.after(() => {
      if (host.isCurrent(r)) host.stopMonitoring();
    }, 0);
  } else if (LIVE_STATES.includes(status.state)) {
    // The core ignored the tap (the baby device started again): nothing to stop.
    r.ackStopPending = false;
  }
}

function onStatus(host: RunHost, r: Run, status: LinkStatus, now: ElapsedMs): void {
  if (r.role === "parent") {
    host.parentModel.onStatus(status, now);
    host.talkModel.setConnected(phaseOf(status.state) === "connected");
  } else {
    host.babyModel.onStatus(status);
  }
  host.onPairingStatus(r, status);
  settleAckStop(host, r, status);
}

/** The events that carry pairing material: kept in memory next to the PSK, never logged. */
function keepPairingEvent(host: RunHost, r: Run, event: LinkEvent): void {
  if (event.type === "parent_pinned") {
    host.keepParentSecret(r, event.secret, event.window_until_s ?? null);
  } else if (event.type === "mailboxes_updated") {
    host.keepMailboxes(r, event.mailboxes);
  } else if (event.type === "check_code") {
    host.showCheckCode(r, event.code);
  } else if (event.type === "invite_declined") {
    host.inviteDeclined(r);
  }
}

function isMicFailure(event: LinkEvent): boolean {
  return (
    event.type === "talk_changed" &&
    event.state.state === "ended" &&
    event.state.reason === "mic_failed"
  );
}

function onParentEvent(host: RunHost, r: Run, event: LinkEvent, now: ElapsedMs): void {
  host.parentModel.onEvent(event, now);
  host.talkModel.onEvent(event, now);
  if (!isMicFailure(event)) return;
  host.talkModel.setPermission("unknown");
  host.refreshTalkPermission(r);
}

function onEvent(host: RunHost, r: Run, event: LinkEvent, now: ElapsedMs): void {
  keepPairingEvent(host, r, event);
  if (r.role === "parent") {
    onParentEvent(host, r, event, now);
  } else {
    host.babyModel.onEvent(event);
    host.babyTalkModel.onEvent(event);
  }
}

function onTick(host: RunHost, r: Run, now: ElapsedMs): void {
  if (r.role === "parent") {
    host.parentModel.onTick(now);
    host.talkModel.onTick(now);
  }
  host.checkPairingTimers(r, now);
}

function onBatchEnd(host: RunHost, r: Run, now: ElapsedMs): void {
  if (r.role === "parent") host.parentModel.onBatchEnd(now);
}

/** Routes what one link run reports to the models and the pairing; a replaced run is ignored. */
export function createRunListener(host: RunHost, r: Run): LinkListener {
  // One guard for every callback: a replaced run reports nothing.
  const whenCurrent =
    <A extends unknown[]>(handle: (...args: A) => void) =>
    (...args: A): void => {
      if (host.isCurrent(r)) handle(...args);
    };
  return {
    onStatus: whenCurrent((status, now) => onStatus(host, r, status, now)),
    onEvent: whenCurrent((event, now) => onEvent(host, r, event, now)),
    onBatchEnd: whenCurrent((now) => onBatchEnd(host, r, now)),
    onTick: whenCurrent((now) => onTick(host, r, now)),
    onMicLevel: whenCurrent((rms, now) => host.babyModel.onMicLevel(rms, now)),
    onRemoteLevel: whenCurrent((rms, now) => host.parentModel.onRemoteLevel(rms, now)),
    onTalkMicLevel: whenCurrent((rms, now) => host.talkModel.onMicLevel(rms, now)),
    onIceStats: whenCurrent((stats, now) =>
      host.parentModel.onIceStats({ rttMs: stats.rtt_ms }, now),
    ),
    onTornDown: () => undefined,
  };
}
