/*
 * A recording media engine and the attempts it creates, for the platform tests. Test-only;
 * production code never imports it.
 */
import type { IceCandidate, IceServer } from "@guardedsleep/core-wasm";
import type {
  AttemptListener,
  AttemptPort,
  InboundAudioStats,
  MediaEngine,
  OutboundAudioStats,
  TalkLevel,
  TalkMicResult,
} from "../lib/platform/media-engine";
import type { IceStatsReading } from "../lib/platform/ice-stats";
import type { DurationMs } from "../lib/time";

/** Records what the platform asked of one attempt and lets a test play the browser's part. */
export class FakeAttempt implements AttemptPort {
  readonly calls: string[] = [];
  readonly sent: string[] = [];
  closed = false;
  stats: InboundAudioStats | null = null;

  constructor(
    readonly offerer: boolean,
    readonly listener: AttemptListener,
  ) {}

  /** Every call the platform made, oldest first, so a test can also check their order. */
  private record(call: string): void {
    this.calls.push(call);
  }

  createOffer(): void {
    this.record("createOffer");
  }
  setRemoteDescription(type: string, sdp: string): void {
    this.record(`setRemoteDescription:${type}:${sdp}`);
  }
  createAnswer(): void {
    this.record("createAnswer");
  }
  addRemoteIce(candidate: IceCandidate): void {
    this.record(`addRemoteIce:${candidate.candidate}`);
  }
  sendData(text: string): boolean {
    this.record(`sendData:${text}`);
    this.sent.push(text);
    return true;
  }
  inboundAudioStats(): Promise<InboundAudioStats | null> {
    this.record("inboundAudioStats");
    return Promise.resolve(this.stats);
  }
  /**
   * What the browser reports about the link (`ice`: null is a browser without ICE statistics) and
   * the sender changes the platform made. Not in `calls`, which tests compare whole.
   */
  readonly feed = {
    ice: null as IceStatsReading | null,
    outbound: { packetsSent: 0, bytesSent: 0 } as OutboundAudioStats | null,
    sendAttached: [] as boolean[],
  };
  iceStats(): Promise<IceStatsReading | null> {
    return Promise.resolve(this.feed.ice);
  }
  setSendAttached(attached: boolean): Promise<boolean> {
    this.feed.sendAttached.push(attached);
    return Promise.resolve(true);
  }
  outboundAudioStats(): Promise<OutboundAudioStats | null> {
    return Promise.resolve(this.feed.outbound);
  }
  /** What the next `talkMicLevel` reports (a test sets it; null = nothing attached). */
  micLevel: number | null = null;
  talkMicLevel(): Promise<number | null> {
    this.record("talkMicLevel");
    return Promise.resolve(this.micLevel);
  }
  talkTracks: Array<MediaStreamTrack | null> = [];
  setTalkTrack(track: MediaStreamTrack | null): Promise<boolean> {
    this.record(track === null ? "setTalkTrack:off" : "setTalkTrack:on");
    this.talkTracks.push(track);
    return Promise.resolve(true);
  }
  close(): void {
    this.record("close");
    this.closed = true;
  }
}

export class FakeMedia implements MediaEngine {
  readonly attempts: FakeAttempt[] = [];
  readonly calls: string[] = [];
  micRms: number | null = null;
  remoteRms: number | null = null;
  throwOnCreate = false;
  released = false;

  /** The ICE list each attempt was created with, as the core named it. */
  readonly iceServers: IceServer[][] = [];

  createAttempt(offerer: boolean, listener: AttemptListener, iceServers: IceServer[]): AttemptPort {
    this.calls.push("createAttempt");
    this.iceServers.push(iceServers);
    if (this.throwOnCreate) throw new Error("no peer connection");
    const attempt = new FakeAttempt(offerer, listener);
    this.attempts.push(attempt);
    return attempt;
  }
  setMicEnabled(enabled: boolean): void {
    this.calls.push(`mic:${enabled}`);
  }
  startProbeTone(hz: number, ms: number, rms: number): void {
    this.calls.push(`tone:${hz}:${ms}:${rms}`);
  }
  setPlaybackMuted(muted: boolean): void {
    this.calls.push(`muted:${muted}`);
  }
  setPlaybackGainPct(pct: number): void {
    this.calls.push(`gain:${pct}`);
  }
  setPlaybackDucked(ducked: boolean): void {
    this.calls.push(`ducked:${ducked}`);
  }
  /** What `setTalkMic` resolves with; a test sets it to play a failing browser. */
  talkMicResult: TalkMicResult = "attached";
  warmTalkMic(): Promise<boolean> {
    this.calls.push("warm");
    return Promise.resolve(true);
  }
  setTalkMic(_port: AttemptPort, enabled: boolean): Promise<TalkMicResult> {
    this.calls.push(`talkmic:${enabled}`);
    return Promise.resolve(enabled ? this.talkMicResult : "detached");
  }
  discardTalkMic(): void {
    this.calls.push("discard");
  }
  /** Baby: the end of the chime a test plays by hand. */
  chimeDone: (() => void) | null = null;
  leaseOpen = false;
  talkRms: number | null = null;
  setTalkPlayback(
    enabled: boolean,
    level: TalkLevel,
    fadeInMs: DurationMs,
    remainingMs: DurationMs,
  ): void {
    this.calls.push(`talkplay:${enabled}:${level}:${fadeInMs}:${remainingMs}`);
    this.leaseOpen = enabled;
  }
  playTalkChime(level: TalkLevel, done: () => void): void {
    this.calls.push(`chime:${level}`);
    this.chimeDone = done;
  }
  talkLeaseOpen(): boolean {
    return this.leaseOpen;
  }
  /** The level a test queued, once: it reads as null again until the test queues another. */
  private drain(key: "micRms" | "remoteRms" | "talkRms"): number | null {
    const value = this[key];
    this[key] = null;
    return value;
  }
  drainTalkLevel(): number | null {
    return this.drain("talkRms");
  }
  drainMicRms(): number | null {
    return this.drain("micRms");
  }
  drainRemoteRms(): number | null {
    return this.drain("remoteRms");
  }
  release(): void {
    this.calls.push("release");
    this.released = true;
  }
}
