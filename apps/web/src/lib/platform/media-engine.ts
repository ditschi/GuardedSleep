import type { IceCandidate, IceServer, TalkLevel } from "@guardedsleep/core-wasm";
import type { IceStatsReading } from "./ice-stats";
import type { ConnectionPath } from "../contract";
import type { DurationMs } from "../time";

export type { TalkLevel };

/**
 * Callbacks of one peer connection (one "attempt" of the core). They may fire at any time after
 * `close()` was requested elsewhere; the driver drops events of attempts it no longer knows.
 */
export interface AttemptListener {
  onLocalDescription(type: string, sdp: string): void;
  onLocalIce(candidate: IceCandidate): void;
  onDataOpen(): void;
  onDataMessage(text: string): void;
  onDataClosed(): void;
  /** Lowercase `RTCPeerConnectionState`: new, connecting, connected, disconnected, failed, closed. */
  onConnectionState(state: string): void;
  /** SHA-256 fingerprint of the remote DTLS certificate (colon-separated hex), once connected. */
  onDtlsFingerprint(fingerprint: string): void;
  /** How the selected candidate pair runs, once connected (`connectionPathOf`); null if unknown. */
  onConnectionPath?(path: ConnectionPath | null): void;
}

export interface InboundAudioStats {
  packetsReceived: number;
  packetsLost: number;
}

/** Baby: the audio sender's own counters (`outbound-rtp`). */
export interface OutboundAudioStats {
  packetsSent: number;
  bytesSent: number;
}

/** One RTCPeerConnection + DataChannel lifetime. */
export interface AttemptPort {
  createOffer(): void;
  setRemoteDescription(type: string, sdp: string): void;
  /** Runs after the remote description is applied, even if requested earlier. */
  createAnswer(): void;
  addRemoteIce(candidate: IceCandidate): void;
  sendData(text: string): boolean;
  /** Parent: the baby's inbound audio counters; baby: the talk line's. Null when no receiver exists yet. */
  inboundAudioStats(): Promise<InboundAudioStats | null>;
  /**
   * Baby: attach the monitoring track to the sender, or detach it (`replaceTrack(null)`: no RTP
   * packet leaves at all). Resolves false when the browser refused or there is no sender.
   */
  setSendAttached(attached: boolean): Promise<boolean>;
  /** Baby: the monitoring sender's counters; null when the browser reports none. */
  outboundAudioStats(): Promise<OutboundAudioStats | null>;
  /** The selected pair's statistics for the core's link rating; null when there is none. */
  iceStats(): Promise<IceStatsReading | null>;
  /**
   * Parent: put a track on the talk sender (`replaceTrack`), or take it off with null. Resolves
   * false when the browser refused or this attempt has no talk sender.
   */
  setTalkTrack(track: MediaStreamTrack | null): Promise<boolean>;
  /**
   * Parent: level 0..1 of the microphone feeding the talk sender, from the connection's stats (no
   * node, no sink on the track). Null while no track is attached.
   */
  talkMicLevel(): Promise<number | null>;
  close(): void;
}

/** What became of `setTalkMic`: the core hears `talk_mic_attached` or `talk_mic_failed` for the first two. */
export type TalkMicResult = "attached" | "failed" | "detached" | "stale";

/** Microphone/playout side of a link: one engine per monitoring run. */
export interface MediaEngine {
  /**
   * `iceServers` is the core's list for this attempt (`create_attempt.ice_servers`), passed on
   * unchanged. Credentials in it live only as long as the attempt: never logged, never stored.
   */
  createAttempt(offerer: boolean, listener: AttemptListener, iceServers: IceServer[]): AttemptPort;
  /** Baby: gate the outgoing track (the core opens it for noise and listen). */
  setMicEnabled(enabled: boolean): void;
  /**
   * Baby: add a sine of `hz` for `ms` at `rms` to the outgoing audio, after the level was measured
   * (a test alert's probe tone; the numbers are the core's `probe_tone` action).
   */
  startProbeTone(hz: number, ms: number, rms: number): void;
  /** Parent: playout muted ("Stop sound") without stopping decode or the meter. */
  setPlaybackMuted(muted: boolean): void;
  /** Parent: playback gain in percent (25..150). */
  setPlaybackGainPct(pct: number): void;
  /** Parent: mute only the baby's audio while the talk button is held (alerts are not affected). */
  setPlaybackDucked(ducked: boolean): void;
  /**
   * Parent: open the microphone for a talk with voice processing on (warm start at the press). It
   * is not sent until `setTalkMic(port, true)`. Resolves false when it could not be opened.
   */
  warmTalkMic(): Promise<boolean>;
  /**
   * Parent: attach the warm capture to `port`'s talk sender (`enabled`), or detach it, stop its
   * track and close the capture. A call that a later call overtook resolves `stale`.
   */
  setTalkMic(port: AttemptPort, enabled: boolean): Promise<TalkMicResult>;
  /** Parent: stop a warm capture that was never attached (released before the grant). Idempotent. */
  discardTalkMic(): void;
  /**
   * Baby: open or close the talk playback (a lease). `remainingMs` is the time to the deadline on
   * the core's clock; the end is scheduled on the audio clock and by a platform timer.
   */
  setTalkPlayback(
    enabled: boolean,
    level: TalkLevel,
    fadeInMs: DurationMs,
    remainingMs: DurationMs,
  ): void;
  /** Baby: play the chime at `level` through the talk output; `done` runs when it ended. */
  playTalkChime(level: TalkLevel, done: () => void): void;
  /** Baby: whether a talk lease is open right now. */
  talkLeaseOpen(): boolean;
  /** Baby: RMS 0..1 of the incoming talk audio since the previous call; null outside a lease. */
  drainTalkLevel(): number | null;
  /** RMS 0..1 of the microphone since the previous call; null when none (parent, or no audio). */
  drainMicRms(): number | null;
  /** RMS 0..1 of the received baby audio since the previous call; null when none (baby). */
  drainRemoteRms(): number | null;
  release(): void;
}
