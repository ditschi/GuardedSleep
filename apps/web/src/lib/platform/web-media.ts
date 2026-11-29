import type { IceServer } from "@guardedsleep/core-wasm";
import type { Role } from "../contract";
import { createRtcAttempt, type PeerConnectionCtor } from "./attempt";
import {
  createRemotePlayback,
  openMicCapture,
  type MicCapture,
  type PlaybackDeps,
  type RemotePlayback,
  type SoundGate,
} from "./audio";
import type { Timers } from "./clock";
import { toRtcIceServer } from "./ice-servers";
import type { AttemptPort, MediaEngine, TalkMicResult } from "./media-engine";
import {
  createTalkPlayback,
  openTalkCapture,
  type TalkCapture,
  type TalkPlayback,
} from "./talk-audio";

export interface WebMediaDeps {
  PeerConnection: PeerConnectionCtor;
  /** The user-entered TURN entry (with its credentials, memory only); appended to every attempt. */
  userIceServers: RTCIceServer[];
  timers: Timers;
  gate: SoundGate;
  getUserMedia(constraints: MediaStreamConstraints): Promise<MediaStream>;
  createSink: PlaybackDeps["createSink"];
  createStream(track: MediaStreamTrack): MediaStream;
  /** Parent: false where this browser must not answer the talk line `sendonly` (iOS Safari). */
  talkSend?: boolean;
}

/** What a run holds open: the baby the microphone and the talk playout, the parent the playout. */
interface MediaParts {
  mic: MicCapture | null;
  playback: RemotePlayback | null;
  talkOut: TalkPlayback | null;
}

/** Opens the parts of `role`; the baby's microphone rejects when the permission is refused. */
async function openParts(role: Role, deps: WebMediaDeps): Promise<MediaParts> {
  const chain = { gate: deps.gate, timers: deps.timers, createSink: deps.createSink };
  if (role === "parent") return { mic: null, playback: createRemotePlayback(chain), talkOut: null };
  const mic = await openMicCapture({
    getUserMedia: deps.getUserMedia,
    gate: deps.gate,
    timers: deps.timers,
  });
  return { mic, playback: null, talkOut: createTalkPlayback(chain) };
}

/**
 * Parent: the microphone of the talk in progress. A counter makes a late result recognisable, so
 * a talk that ended while the browser was still asking never attaches its track.
 */
class TalkMicSession {
  private capture: TalkCapture | null = null;
  private calls = 0;

  constructor(private readonly getUserMedia: WebMediaDeps["getUserMedia"]) {}

  private opened(): TalkCapture {
    this.capture ??= openTalkCapture(this.getUserMedia);
    return this.capture;
  }

  warm(): Promise<boolean> {
    return this.opened().ready.then((track) => track !== null);
  }

  set(port: AttemptPort, enabled: boolean): Promise<TalkMicResult> {
    const call = ++this.calls;
    return enabled ? this.attach(port, call) : this.detach(port);
  }

  private async detach(port: AttemptPort): Promise<TalkMicResult> {
    // The track goes off the sender first, then the microphone closes, in the same turn.
    const detached = port.setTalkTrack(null);
    this.release();
    await detached;
    return "detached";
  }

  private async attach(port: AttemptPort, call: number): Promise<TalkMicResult> {
    const opened = this.opened();
    const track = await opened.ready;
    if (call !== this.calls) return "stale";
    if (track === null) {
      this.capture = null;
      return "failed";
    }
    const attached = await port.setTalkTrack(track);
    if (call !== this.calls) return "stale";
    if (attached) return "attached";
    opened.stop();
    this.capture = null;
    return "failed";
  }

  /** The talk is over for good: a result still on its way is stale. */
  discard(): void {
    this.calls++;
    this.release();
  }

  release(): void {
    this.capture?.stop();
    this.capture = null;
  }
}

/** The attempt factory of a run: the core's ICE servers first, then the user's TURN entry. */
function attemptFactory(deps: WebMediaDeps, parts: MediaParts): MediaEngine["createAttempt"] {
  const { mic, playback, talkOut } = parts;
  return (offerer, listener, coreIceServers) =>
    createRtcAttempt(
      {
        PeerConnection: deps.PeerConnection,
        iceServers: [...coreIceServers.map(toRtcIceServer), ...deps.userIceServers],
        timers: deps.timers,
        send: mic ? { track: mic.track, stream: mic.stream } : null,
        onRemoteAudio: (track, stream) => playback?.play(stream ?? deps.createStream(track)),
        onTalkAudio: (track, stream) => talkOut?.attach(track, stream ?? deps.createStream(track)),
        talkSend: deps.talkSend ?? true,
      },
      offerer,
      listener,
    );
}

/**
 * The browser media engine of one monitoring run. The baby opens the microphone (this rejects
 * when the permission is refused), the parent builds the playout chain; both create their peer
 * connections through `createRtcAttempt`.
 */
export async function createWebMediaEngine(role: Role, deps: WebMediaDeps): Promise<MediaEngine> {
  const parts = await openParts(role, deps);
  const { mic, playback, talkOut } = parts;
  const talkMic = new TalkMicSession(deps.getUserMedia);
  return {
    createAttempt: attemptFactory(deps, parts),
    setMicEnabled: (enabled) => mic?.setEnabled(enabled),
    startProbeTone: (durationMs) => mic?.playProbeTone(durationMs),
    setPlaybackMuted: (muted) => playback?.setMuted(muted),
    setPlaybackDucked: (ducked) => playback?.setDucked(ducked),
    warmTalkMic: () => talkMic.warm(),
    setTalkMic: (port, enabled) => talkMic.set(port, enabled),
    discardTalkMic: () => talkMic.discard(),
    setTalkPlayback(enabled, level, fadeInMs, remainingMs) {
      if (enabled) talkOut?.open(level, fadeInMs, remainingMs);
      else talkOut?.close();
    },
    playTalkChime: (level, done) => talkOut?.playChime(level, done),
    talkLeaseOpen: () => talkOut?.isOpen ?? false,
    drainTalkLevel: () => talkOut?.drainRms() ?? null,
    setPlaybackGainPct: (pct) => playback?.setGainPct(pct),
    drainMicRms: () => mic?.drainRms() ?? null,
    drainRemoteRms: () => playback?.drainRms() ?? null,
    release() {
      mic?.release();
      playback?.release();
      talkOut?.release();
      talkMic.release();
    },
  };
}
