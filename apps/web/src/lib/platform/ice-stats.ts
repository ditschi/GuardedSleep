import type { CandidateType, IceStats, NetworkType } from "@guardedsleep/core-wasm";
import type { InboundAudioStats, OutboundAudioStats } from "./media-engine";

type Stat = Record<string, unknown>;

/** Consent counters of the selected pair, kept to turn totals into per-interval counts. */
export interface ConsentCounters {
  /** The selected pair's stats id; it never leaves the platform layer. */
  pair: string;
  sent: number;
  received: number;
}

/** What one report gave: the core's stats plus the totals the next report subtracts. */
export interface IceStatsReading {
  stats: IceStats;
  counters: ConsentCounters;
}

/** Fewer packets than this in an interval are too few to judge a loss fraction. */
const MIN_PACKETS_FOR_LOSS = 20;

const num = (v: unknown): number | null => (typeof v === "number" && Number.isFinite(v) ? v : null);

const CANDIDATE_TYPES = new Map<unknown, CandidateType>([
  ["host", "host"],
  ["srflx", "srflx"],
  ["prflx", "srflx"],
  ["relay", "relay"],
]);

/** The local candidate's type in the core's words; peer-reflexive counts as server-reflexive. */
function candidateTypeOf(candidate: Stat | undefined): CandidateType | null {
  return CANDIDATE_TYPES.get(candidate?.candidateType) ?? null;
}

/** The browser's `connection.type` in the core's words; wired and unknown types are "other". */
function networkOf(type: string | null): NetworkType | null {
  if (type === null) return null;
  return type === "wifi" || type === "cellular" ? type : "other";
}

/**
 * The statistics of the selected candidate pair for the core, every 5 s. Candidate addresses are
 * never read, only the candidate type. Null when the browser has no selected pair; a pair with
 * missing fields gives nulls and zero counts instead. `previous` are the totals of the last report.
 * The first reading of a pair is only a baseline: it counts nothing.
 */
export function iceStatsOf(
  report: RTCStatsReport,
  previous: ConsentCounters | null,
  network: string | null,
): IceStatsReading | null {
  let pairId: unknown = null;
  report.forEach((s: Stat) => {
    if (pairId === null && isSelectedTransport(s)) pairId = s.selectedCandidatePairId;
  });
  const pair = pairId === null ? undefined : (report.get(String(pairId)) as Stat | undefined);
  if (!pair) return null;
  const local = report.get(String(pair.localCandidateId)) as Stat | undefined;
  const sent = num(pair.consentRequestsSent) ?? num(pair.requestsSent);
  const received = num(pair.responsesReceived);
  const counters = { pair: String(pairId), sent: sent ?? 0, received: received ?? 0 };
  const since = previous?.pair === counters.pair ? previous : counters;
  const rtt = num(pair.currentRoundTripTime);
  return {
    counters,
    stats: {
      rtt_ms: rtt === null ? null : Math.round(rtt * 1000),
      consent_sent: Math.max(0, counters.sent - since.sent),
      consent_received: Math.max(0, counters.received - since.received),
      local_candidate_type: candidateTypeOf(local),
      network: networkOf(network),
    },
  };
}

function isSelectedTransport(s: Stat): boolean {
  return s.type === "transport" && typeof s.selectedCandidatePairId === "string";
}

function isAudioOutbound(s: Stat): boolean {
  return s.type === "outbound-rtp" && (s.kind ?? s.mediaType) === "audio";
}

/** The audio sender's counters; null without an audio `outbound-rtp`. */
export function outboundAudioOf(report: RTCStatsReport): OutboundAudioStats | null {
  let found: OutboundAudioStats | null = null;
  report.forEach((s: Stat) => {
    if (found === null && isAudioOutbound(s)) {
      found = { packetsSent: num(s.packetsSent) ?? 0, bytesSent: num(s.bytesSent) ?? 0 };
    }
  });
  return found;
}

/**
 * The lost share of the packets of the interval between two reports; null if too few flowed. A
 * counter that went back counts as no change. Twin of `RtpLossSampler` (Android `IceStatsSampler.kt`):
 * keep the two in step.
 */
export function rtpLossFraction(prev: InboundAudioStats, next: InboundAudioStats): number | null {
  const received = Math.max(0, next.packetsReceived - prev.packetsReceived);
  const lost = Math.max(0, next.packetsLost - prev.packetsLost);
  const total = received + lost;
  if (total < MIN_PACKETS_FOR_LOSS) return null;
  return lost / total;
}
