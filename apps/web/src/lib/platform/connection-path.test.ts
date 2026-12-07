import { describe, expect, it } from "vitest";
import * as attempt from "./attempt";

// Task 6.2 of `alpha-connection-model` (device-setup "Local connection diagnostics"): the type of
// the last attempt from the selected candidate pair of `getStats()`. `connectionPathOf` is a pure
// function of the stats report and lives in `attempt.ts`.

type Stats = Record<string, unknown>;
const report = (entries: Record<string, Stats>): RTCStatsReport =>
  new Map(Object.entries(entries)) as unknown as RTCStatsReport;

function pair(
  local: Stats,
  remote: Stats,
  nominated: { selected: boolean } = { selected: true },
): RTCStatsReport {
  return report({
    t: { type: "transport", selectedCandidatePairId: nominated.selected ? "p" : undefined },
    p: {
      type: "candidate-pair",
      localCandidateId: "l",
      remoteCandidateId: "r",
      state: "succeeded",
    },
    l: { type: "local-candidate", ...local },
    r: { type: "remote-candidate", ...remote },
  });
}

const connectionPathOf = (r: RTCStatsReport): unknown =>
  (attempt as unknown as { connectionPathOf: (r: RTCStatsReport) => unknown }).connectionPathOf(r);

describe("connectionPathOf", () => {
  it("a relayed candidate on either side is 'relayed'", () => {
    expect(
      connectionPathOf(
        pair(
          { candidateType: "relay", address: "203.0.113.5" },
          { candidateType: "host", address: "192.168.1.9" },
        ),
      ),
    ).toBe("relayed");
    expect(
      connectionPathOf(
        pair(
          { candidateType: "host", address: "192.168.1.9" },
          { candidateType: "relay", address: "203.0.113.5" },
        ),
      ),
    ).toBe("relayed");
  });

  it.each([
    ["192.168.1.20"],
    ["10.0.0.7"],
    ["172.16.4.2"],
    ["fd12:3456::1"],
    ["fe80::1"],
    ["169.254.3.4"],
  ])("a host pair with the private remote address %s is 'lan'", (address) => {
    expect(
      connectionPathOf(pair({ candidateType: "host" }, { candidateType: "host", address })),
    ).toBe("lan");
  });

  it("a host pair with a public remote address is 'internet'", () => {
    expect(
      connectionPathOf(
        pair({ candidateType: "host" }, { candidateType: "host", address: "198.51.100.4" }),
      ),
    ).toBe("internet");
  });

  it("server-reflexive pairs are 'internet', even with a private-looking local address", () => {
    expect(
      connectionPathOf(
        pair(
          { candidateType: "srflx", address: "198.51.100.1" },
          { candidateType: "srflx", address: "198.51.100.2" },
        ),
      ),
    ).toBe("internet");
  });

  it("is null while no candidate pair is selected", () => {
    expect(connectionPathOf(report({ t: { type: "transport" } }))).toBeNull();
  });
});
