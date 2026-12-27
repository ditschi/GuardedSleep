import { describe, expect, it } from "vitest";
import { iceStatsOf, outboundAudioOf, rtpLossFraction } from "./ice-stats";

// Task 3.2 of `quiet-link-no-rtp`: the platform's 5 s stats feed. These are pure functions of a
// `getStats()` report; the core rates the link from what they return.

type Stats = Record<string, unknown>;
const report = (entries: Record<string, Stats>): RTCStatsReport =>
  new Map(Object.entries(entries)) as unknown as RTCStatsReport;

const ADDRESS = "203.0.113.9";

function selectedPair(pair: Stats, localType = "srflx"): RTCStatsReport {
  return report({
    t: { type: "transport", selectedCandidatePairId: "p" },
    p: { type: "candidate-pair", localCandidateId: "l", state: "succeeded", ...pair },
    l: { type: "local-candidate", candidateType: localType, address: ADDRESS },
  });
}

describe("iceStatsOf", () => {
  it("reads the round-trip time and the candidate type, never an address", () => {
    const r = iceStatsOf(selectedPair({ currentRoundTripTime: 0.08 }), null, "cellular");
    expect(r?.stats).toEqual({
      rtt_ms: 80,
      consent_sent: 0,
      consent_received: 0,
      local_candidate_type: "srflx",
      network: "cellular",
    });
    expect(JSON.stringify(r)).not.toContain(ADDRESS);
  });

  it.each(["host", "srflx", "relay"] as const)("reports a %s candidate", (type) => {
    const r = iceStatsOf(selectedPair({}, type), null, null);
    expect(r?.stats.local_candidate_type).toBe(type);
  });

  it("reports a peer-reflexive candidate as server-reflexive and an unknown one as null", () => {
    expect(iceStatsOf(selectedPair({}, "prflx"), null, null)?.stats.local_candidate_type).toBe(
      "srflx",
    );
    expect(
      iceStatsOf(selectedPair({}, "weird"), null, null)?.stats.local_candidate_type,
    ).toBeNull();
  });

  it("counts the consent checks of the interval since the previous report", () => {
    const first = iceStatsOf(selectedPair({ requestsSent: 10, responsesReceived: 9 }), null, null);
    const second = iceStatsOf(
      selectedPair({ requestsSent: 12, responsesReceived: 11 }),
      first?.counters ?? null,
      null,
    );
    expect(second?.stats).toMatchObject({ consent_sent: 2, consent_received: 2 });
  });

  it("takes the first reading as a baseline that counts nothing", () => {
    const first = iceStatsOf(selectedPair({ requestsSent: 10, responsesReceived: 4 }), null, null);
    expect(first?.stats).toMatchObject({ consent_sent: 0, consent_received: 0 });
  });

  it("takes the first reading of another selected pair as a baseline", () => {
    const first = iceStatsOf(selectedPair({ requestsSent: 10, responsesReceived: 9 }), null, null);
    const other = report({
      t: { type: "transport", selectedCandidatePairId: "q" },
      q: { type: "candidate-pair", requestsSent: 50, responsesReceived: 30 },
    });
    const switched = iceStatsOf(other, first?.counters ?? null, null);
    expect(switched?.stats).toMatchObject({ consent_sent: 0, consent_received: 0 });
    expect(switched?.counters).toMatchObject({ sent: 50, received: 30 });
  });

  it("prefers Chrome's consent counter over the generic request counter", () => {
    const r = iceStatsOf(selectedPair({ consentRequestsSent: 5, requestsSent: 50 }), null, null);
    const next = iceStatsOf(
      selectedPair({ consentRequestsSent: 6, requestsSent: 90, responsesReceived: 1 }),
      r?.counters ?? null,
      null,
    );
    expect(next?.stats.consent_sent).toBe(1);
  });

  // spec: link-supervision/browser-without-ice-statistics
  it("returns null for a browser with no selected pair, so nothing is fed", () => {
    expect(iceStatsOf(report({}), null, "wifi")).toBeNull();
    expect(iceStatsOf(report({ t: { type: "transport" } }), null, "wifi")).toBeNull();
  });

  // spec: link-supervision/browser-without-ice-statistics
  it("sends nulls where the browser exposes only part of the pair", () => {
    const r = iceStatsOf(
      report({
        t: { type: "transport", selectedCandidatePairId: "p" },
        p: { type: "candidate-pair" },
      }),
      null,
      null,
    );
    expect(r?.stats).toEqual({
      rtt_ms: null,
      consent_sent: 0,
      consent_received: 0,
      local_candidate_type: null,
      network: null,
    });
  });
});

describe("outboundAudioOf", () => {
  it("reads the packet and byte counters of the audio sender", () => {
    const r = report({
      o: { type: "outbound-rtp", kind: "audio", packetsSent: 7, bytesSent: 900 },
    });
    expect(outboundAudioOf(r)).toEqual({ packetsSent: 7, bytesSent: 900 });
  });
  it("is null without an audio sender, and ignores video", () => {
    expect(outboundAudioOf(report({}))).toBeNull();
    expect(
      outboundAudioOf(report({ v: { type: "outbound-rtp", kind: "video", packetsSent: 1 } })),
    ).toBeNull();
  });
});

describe("rtpLossFraction", () => {
  it("is the lost share of the interval", () => {
    expect(
      rtpLossFraction(
        { packetsReceived: 100, packetsLost: 0 },
        { packetsReceived: 280, packetsLost: 20 },
      ),
    ).toBeCloseTo(0.1, 6);
  });
  it("is null when too few packets flowed to judge (a quiet baby sends none)", () => {
    expect(
      rtpLossFraction(
        { packetsReceived: 100, packetsLost: 0 },
        { packetsReceived: 105, packetsLost: 1 },
      ),
    ).toBeNull();
  });
  it("treats a counter that went back as no change, like Android", () => {
    expect(
      rtpLossFraction(
        { packetsReceived: 100, packetsLost: 50 },
        { packetsReceived: 180, packetsLost: 40 },
      ),
    ).toBe(0);
    expect(
      rtpLossFraction(
        { packetsReceived: 100, packetsLost: 0 },
        { packetsReceived: 90, packetsLost: 5 },
      ),
    ).toBeNull();
  });
});
