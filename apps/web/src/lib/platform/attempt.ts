import type { IceCandidate } from "@guardedsleep/core-wasm";
import type { ConnectionPath } from "../contract";
import type { Timers } from "./clock";
import {
  iceStatsOf,
  outboundAudioOf,
  type ConsentCounters,
  type IceStatsReading,
} from "./ice-stats";
import type {
  AttemptListener,
  AttemptPort,
  InboundAudioStats,
  OutboundAudioStats,
} from "./media-engine";
import { FINGERPRINT_RETRY_MS, FINGERPRINT_TRIES } from "./policy";

/** The part of `RTCPeerConnection` an attempt uses; `RTCPeerConnection` itself satisfies it. */
export type PeerConnectionCtor = new (config: RTCConfiguration) => RTCPeerConnection;

export interface AttemptDeps {
  PeerConnection: PeerConnectionCtor;
  /** The core's ICE servers of this attempt plus the user-entered TURN, in that order. */
  iceServers: RTCIceServer[];
  timers: Timers;
  /** Baby: the outgoing microphone stream; the m-line is `sendonly` (the core refuses others). */
  send: { track: MediaStreamTrack; stream: MediaStream } | null;
  /** Parent: the received baby audio. */
  onRemoteAudio(track: MediaStreamTrack, stream: MediaStream | undefined): void;
  /**
   * Baby: the receiver of the talk line. It arrives disabled (its `enabled` is false before this
   * call); only the playback lease turns it on.
   */
  onTalkAudio?(track: MediaStreamTrack, stream: MediaStream | undefined): void;
  /**
   * Parent: whether this browser may answer the talk line `sendonly`. False (iOS Safari) leaves it
   * `recvonly`, which the baby's core reads as "unsupported".
   */
  talkSend?: boolean;
}

const CHANNEL_LABEL = "guardedsleep";

type Stat = Record<string, unknown>;

/** The first stat of the report that the predicate accepts, or null. */
function findStat(report: RTCStatsReport, accepts: (stat: Stat) => boolean): Stat | null {
  let found: Stat | null = null;
  report.forEach((s: Stat) => {
    if (found === null && accepts(s)) found = s;
  });
  return found;
}

const isAudioStat = (s: Stat): boolean => (s.kind ?? s.mediaType) === "audio";
const hasAudioLevel = (s: Stat): boolean => isAudioStat(s) && typeof s.audioLevel === "number";

/**
 * One PeerConnection + DataChannel for one core attempt handle. It contains no decisions: the
 * core asks for an offer, an answer or a close, and hears back what the connection did.
 */
class RtcAttempt implements AttemptPort {
  private readonly pc: RTCPeerConnection;
  private closed = false;
  private remoteSet = false;
  private answerRequested = false;
  private dataOpenSent = false;
  private fingerprintSent = false;
  private hasAudioReceiver = false;
  private channel: RTCDataChannel | null = null;
  /** Parent: the second audio transceiver, the talk line. */
  private talkTransceiver: RTCRtpTransceiver | null = null;
  private talkTrackAttached = false;
  /** Baby: the monitoring transceiver, whose sender the quiet link detaches. */
  private sendTransceiver: RTCRtpTransceiver | null = null;
  private consent: ConsentCounters | null = null;
  private readonly pendingIce: RTCIceCandidateInit[] = [];
  private readonly cancels = new Set<() => void>();

  constructor(
    private readonly deps: AttemptDeps,
    offerer: boolean,
    private readonly listener: AttemptListener,
  ) {
    const pc = new deps.PeerConnection({ iceServers: deps.iceServers });
    this.pc = pc;
    pc.onicecandidate = (ev) => this.onLocalCandidate(ev.candidate);
    pc.ondatachannel = (ev) => this.attachChannel(ev.channel);
    pc.ontrack = (ev) => this.onTrack(ev.track, ev.streams[0]);
    pc.onconnectionstatechange = () => this.onConnectionState();
    if (deps.send) {
      this.sendTransceiver = pc.addTransceiver(deps.send.track, {
        direction: "sendonly",
        streams: [deps.send.stream],
      });
      // The talk line: the baby only receives on it, and nothing flows until a parent talks. It is
      // always the second audio line (the core requires exactly two, monitoring first).
      pc.addTransceiver("audio", { direction: "recvonly" });
    }
    if (offerer) this.attachChannel(pc.createDataChannel(CHANNEL_LABEL, { ordered: true }));
  }

  createOffer(): void {
    this.pc.createOffer().then(this.setLocal).catch(this.fail);
  }

  setRemoteDescription(type: string, sdp: string): void {
    this.pc
      .setRemoteDescription({ type: type as RTCSdpType, sdp })
      .then(() => this.onRemoteDescriptionSet(), this.fail);
  }

  createAnswer(): void {
    if (!this.remoteSet) {
      this.answerRequested = true;
      return;
    }
    this.answerNow();
  }

  addRemoteIce(candidate: IceCandidate): void {
    const init: RTCIceCandidateInit = {
      candidate: candidate.candidate,
      sdpMid: candidate.sdp_mid ?? "0",
      sdpMLineIndex: candidate.sdp_m_line_index ?? 0,
    };
    if (!this.remoteSet) {
      this.pendingIce.push(init);
      return;
    }
    if (!this.closed) this.pc.addIceCandidate(init).catch(() => undefined);
  }

  sendData(text: string): boolean {
    if (this.closed || this.channel?.readyState !== "open") return false;
    this.channel.send(text);
    return true;
  }

  async setTalkTrack(track: MediaStreamTrack | null): Promise<boolean> {
    const sender = this.talkTransceiver?.sender;
    if (this.closed || !sender) return false;
    try {
      await sender.replaceTrack(track);
      this.talkTrackAttached = track !== null;
      return true;
    } catch {
      return false;
    }
  }

  async setSendAttached(attached: boolean): Promise<boolean> {
    const sender = this.sendTransceiver?.sender;
    const send = this.deps.send;
    if (this.closed) return false;
    if (!sender || !send) return false;
    try {
      await sender.replaceTrack(attached ? send.track : null);
      return true;
    } catch {
      return false;
    }
  }

  async outboundAudioStats(): Promise<OutboundAudioStats | null> {
    if (this.closed || !this.sendTransceiver) return null;
    return outboundAudioOf(await this.pc.getStats());
  }

  async iceStats(): Promise<IceStatsReading | null> {
    if (this.closed) return null;
    const reading = iceStatsOf(await this.pc.getStats(), this.consent, connectionTypeOf());
    if (reading) this.consent = reading.counters;
    return reading;
  }

  async talkMicLevel(): Promise<number | null> {
    if (this.closed || !this.talkTrackAttached) return null;
    const report = await this.pc.getStats();
    // The first audio media-source that reports a level, as other sources may not have one yet.
    const source = findStat(report, (s) => s.type === "media-source" && hasAudioLevel(s));
    return typeof source?.audioLevel === "number" ? source.audioLevel : null;
  }

  async inboundAudioStats(): Promise<InboundAudioStats | null> {
    if (this.closed || !this.hasAudioReceiver) return null;
    const report = await this.pc.getStats();
    const inbound = findStat(report, (s) => s.type === "inbound-rtp" && isAudioStat(s));
    if (inbound === null) return null;
    return {
      packetsReceived: typeof inbound.packetsReceived === "number" ? inbound.packetsReceived : 0,
      packetsLost: typeof inbound.packetsLost === "number" ? inbound.packetsLost : 0,
    };
  }

  close(): void {
    if (this.closed) return;
    this.closed = true;
    for (const cancel of this.cancels) cancel();
    this.cancels.clear();
    const pc = this.pc;
    pc.onicecandidate = pc.ondatachannel = pc.ontrack = pc.onconnectionstatechange = null;
    if (this.channel) {
      this.channel.onopen = this.channel.onclose = this.channel.onmessage = null;
      this.channel.close();
    }
    pc.close();
  }

  private readonly fail = (): void => {
    if (!this.closed) this.listener.onConnectionState("failed");
  };

  private readonly setLocal = async (description: RTCSessionDescriptionInit): Promise<void> => {
    await this.pc.setLocalDescription(description);
    if (this.closed) return;
    const local = this.pc.localDescription;
    if (local) this.listener.onLocalDescription(local.type, local.sdp);
  };

  private answerNow(): void {
    this.pc.createAnswer().then(this.setLocal).catch(this.fail);
  }

  private async onRemoteDescriptionSet(): Promise<void> {
    if (this.closed) return;
    this.remoteSet = true;
    this.armTalkLine();
    for (const c of this.pendingIce.splice(0))
      await this.pc.addIceCandidate(c).catch(() => undefined);
    if (this.answerRequested) {
      this.answerRequested = false;
      this.answerNow();
    }
  }

  /**
   * The parent answers the talk line `sendonly` with no track: nothing is sent until a talk
   * attaches the microphone. Must run after the remote offer is applied and before the answer.
   */
  private armTalkLine(): void {
    if (!this.canArmTalkLine()) return;
    const audio = this.pc.getTransceivers().filter((t) => t.receiver.track.kind === "audio");
    const line = audio[1];
    if (!line) return;
    line.direction = "sendonly";
    this.talkTransceiver = line;
  }

  /** Only the parent arms the talk line, once, and only when this browser may send on it. */
  private canArmTalkLine(): boolean {
    if (this.deps.send || this.talkTransceiver) return false;
    return this.deps.talkSend !== false;
  }

  private signalOpen(): void {
    if (this.dataOpenSent || this.closed) return;
    this.dataOpenSent = true;
    this.listener.onDataOpen();
  }

  private attachChannel(dc: RTCDataChannel): void {
    this.channel = dc;
    dc.onopen = () => this.signalOpen();
    dc.onclose = () => {
      if (!this.closed) this.listener.onDataClosed();
    };
    dc.onmessage = (ev: MessageEvent) => {
      if (!this.closed && typeof ev.data === "string") this.listener.onDataMessage(ev.data);
    };
    if (dc.readyState === "open") this.signalOpen();
  }

  private onLocalCandidate(c: RTCIceCandidate | null): void {
    if (this.closed || !c) return;
    this.listener.onLocalIce({
      candidate: c.candidate,
      sdp_mid: c.sdpMid,
      sdp_m_line_index: c.sdpMLineIndex,
    });
  }

  private onTrack(track: MediaStreamTrack, stream: MediaStream | undefined): void {
    if (track.kind !== "audio") return;
    this.hasAudioReceiver = true;
    if (this.deps.send) {
      // The baby only receives on the talk line. Silent until a lease opens it (design section 3).
      track.enabled = false;
      this.deps.onTalkAudio?.(track, stream);
      return;
    }
    this.deps.onRemoteAudio(track, stream);
  }

  private onConnectionState(): void {
    if (this.closed) return;
    this.listener.onConnectionState(this.pc.connectionState);
    if (this.pc.connectionState !== "connected") return;
    this.reportFingerprint(FINGERPRINT_TRIES);
  }

  /** One retry chain per "connected", each with its own budget of `tries`. */
  private reportFingerprint(tries: number): void {
    if (this.closed || this.fingerprintSent) return;
    this.pc.getStats().then(
      (report) => this.onFingerprintStats(report, tries),
      () => undefined,
    );
  }

  private onFingerprintStats(report: RTCStatsReport, tries: number): void {
    if (this.closed || this.fingerprintSent) return;
    const fp = remoteFingerprint(report);
    if (fp !== null) {
      this.fingerprintSent = true;
      this.listener.onDtlsFingerprint(fp);
      this.listener.onConnectionPath?.(connectionPathOf(report));
    } else if (tries > 1) {
      const cancel = this.deps.timers.after(() => {
        this.cancels.delete(cancel);
        this.reportFingerprint(tries - 1);
      }, FINGERPRINT_RETRY_MS);
      this.cancels.add(cancel);
    }
  }
}

/** `navigator.connection.type` where the browser has it (Chromium on Android); null elsewhere. */
function connectionTypeOf(): string | null {
  const connection = (navigator as { connection?: { type?: unknown } }).connection;
  return typeof connection?.type === "string" ? connection.type : null;
}

export function createRtcAttempt(
  deps: AttemptDeps,
  offerer: boolean,
  listener: AttemptListener,
): AttemptPort {
  return new RtcAttempt(deps, offerer, listener);
}

/** The remote certificate's SHA-256 fingerprint from `getStats()`; null until it is available. */
export function remoteFingerprint(report: RTCStatsReport): string | null {
  const transport = findStat(
    report,
    (s) => s.type === "transport" && typeof s.remoteCertificateId === "string",
  );
  const certificateId = transport?.remoteCertificateId;
  if (typeof certificateId !== "string") return null;
  const cert = report.get(certificateId) as Stat | undefined;
  const fingerprint = cert?.fingerprint;
  const algorithm = cert?.fingerprintAlgorithm;
  if (typeof fingerprint !== "string" || typeof algorithm !== "string") return null;
  return algorithm.toLowerCase() === "sha-256" ? fingerprint : null;
}

/** Addresses a private network uses: RFC 1918, link-local and the IPv6 unique-local range. */
const PRIVATE_ADDRESS =
  /^(10\.|192\.168\.|172\.(1[6-9]|2\d|3[01])\.|169\.254\.|f[cd][0-9a-f]{2}:|fe80:)/i;

/**
 * How the selected candidate pair runs: "relayed" through a TURN server, "lan" between private
 * addresses, otherwise "internet"; null while no pair is selected (`diag_connection_path`).
 */
export function connectionPathOf(report: RTCStatsReport): ConnectionPath | null {
  const transport = findStat(
    report,
    (s) => s.type === "transport" && typeof s.selectedCandidatePairId === "string",
  );
  const pair = report.get(String(transport?.selectedCandidatePairId)) as Stat | undefined;
  if (!pair) return null;
  const local = report.get(String(pair.localCandidateId)) as Stat | undefined;
  const remote = report.get(String(pair.remoteCandidateId)) as Stat | undefined;
  if (!local || !remote) return null;
  if (local.candidateType === "relay" || remote.candidateType === "relay") return "relayed";
  const address = String(remote.address ?? remote.ip ?? "");
  return remote.candidateType === "host" && PRIVATE_ADDRESS.test(address) ? "lan" : "internet";
}
