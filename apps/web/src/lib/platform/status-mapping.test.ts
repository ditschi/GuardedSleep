import { describe, expect, it } from "vitest";
import type { CoreApi, DeviceStatus } from "@guardedsleep/core-wasm";
import { loadCoreNode } from "@guardedsleep/core-wasm/node";
import {
  causeHintOf,
  linkHintOf,
  linkUiOf,
  peerStatusOf,
  qualityOf,
  withHint,
} from "./status-mapping";

describe("calm hints", () => {
  it("map the core's hint keys and ignore unknown ones", () => {
    expect(linkHintOf("clock_skew")).toBe("clock_skew");
    expect(linkHintOf("recovery_path_unavailable")).toBe("recovery_path_unavailable");
    expect(linkHintOf("something_new")).toBeNull();
    expect(linkHintOf("toString")).toBeNull();
  });

  it("are switched on and off without duplicates", () => {
    const on = withHint([], "clock_skew", true);
    expect(on).toEqual(["clock_skew"]);
    expect(withHint(on, "clock_skew", true)).toEqual(["clock_skew"]);
    expect(withHint(on, "recovery_path_unavailable", true)).toEqual([
      "clock_skew",
      "recovery_path_unavailable",
    ]);
    expect(withHint(on, "clock_skew", false)).toEqual([]);
    expect(withHint(on, "unknown_key", true)).toBe(on);
  });
});

describe("qualityOf", () => {
  const cases: Array<[number, number, string | null]> = [
    [10, 5, null], // fewer than 20 packets: no judgement
    [1000, 0, "good"],
    [980, 20, "good"], // 2 %
    [970, 30, "medium"], // 3 %
    [910, 90, "medium"], // 9 %
    [900, 100, "poor"], // 10 %
    [100, -4, "good"], // a negative loss counter is clamped
  ];
  it.each(cases)("%i received, %i lost -> %s", (received, lost, expected) => {
    expect(
      qualityOf(
        { packetsReceived: 0, packetsLost: 0 },
        { packetsReceived: received, packetsLost: lost },
      ),
    ).toBe(expected);
  });
});

describe("causeHintOf", () => {
  it("maps the core's cause keys and nothing else", () => {
    expect(causeHintOf("server_unreachable")).toBe("server_unreachable");
    expect(causeHintOf("lan_unreachable")).toBe("lan_unreachable");
    expect(causeHintOf("peer_absent")).toBe("peer_absent");
    expect(causeHintOf("media_blocked")).toBe("media_blocked");
    expect(causeHintOf("update_required")).toBeNull();
    expect(causeHintOf("pair_again")).toBe("pair_again");
    expect(causeHintOf("baby_unrecognised")).toBe("baby_unrecognised");
    expect(causeHintOf("toString")).toBeNull();
    expect(causeHintOf(null)).toBeNull();
  });
});

describe("peerStatusOf", () => {
  const core = loadCoreNode();
  // The mapping lives in the core: the model asks it instead of keeping its own rules.
  // spec: audio-monitoring/baby-phone-rings
  it("takes the silence value and the web flag from the core", () => {
    const fake: CoreApi["peerSilence"] = () => ({ status: "silent", web_client: true });
    const peer = peerStatusOf({ ringer: "normal", dnd: "off", dnd_access: true }, fake);
    expect(peer.silence).toBe("silent");
    expect(peer.isWebClient).toBe(true);
  });

  const cases: Array<[string, DeviceStatus | null, string, boolean]> = [
    // spec: audio-monitoring/baby-phone-on-vibrate
    [
      "baby-phone-on-vibrate",
      { ringer: "vibrate", dnd: "off", dnd_access: true, quiet_active: false },
      "may_buzz",
      false,
    ],
    // spec: audio-monitoring/baby-phone-rings
    ["baby-phone-rings", { ringer: "normal", dnd: "off", dnd_access: true }, "may_ring", false],
    // spec: audio-monitoring/silent-ringer-without-the-rule
    [
      "silent-ringer-without-the-rule",
      { ringer: "silent", dnd: "off", quiet_active: false },
      "screen_may_light",
      false,
    ],
    // spec: audio-monitoring/own-rule-active
    [
      "own-rule-active",
      { ringer: "normal", dnd: "alarms_only", quiet_active: true },
      "silent",
      false,
    ],
    // spec: audio-monitoring/user-s-own-do-not-disturb
    [
      "user-s-own-do-not-disturb",
      { ringer: "normal", dnd: "total", dnd_access: true },
      "screen_may_light",
      false,
    ],
    // spec: audio-monitoring/no-do-not-disturb-access
    [
      "no-do-not-disturb-access",
      { ringer: "normal", dnd: "off", dnd_access: false },
      "no_access",
      false,
    ],
    // spec: audio-monitoring/web-baby
    ["web-baby", {}, "unknown", true],
    // spec: audio-monitoring/no-status-yet
    ["no-status-yet", null, "unknown", false],
  ];
  it.each(cases)("%s through the real core", (_name, status, silence, web) => {
    const peer = peerStatusOf(status, core.peerSilence);
    expect([peer.silence, peer.isWebClient]).toEqual([silence, web]);
  });
});

describe("places taken (baby-hub-five-parents 4.6)", () => {
  it("is set by the places_full cause only", () => {
    const status = (cause: string | null) => ({
      state: "reconnecting" as const,
      level: 1,
      key: null,
      cause,
      acknowledged_until: null,
      last_alive_ms: null,
      down_since_ms: null,
      next_level_at_ms: null,
    });
    expect((linkUiOf(status("places_full"), "good") as { placesTaken?: boolean }).placesTaken).toBe(
      true,
    );
    expect((linkUiOf(status("peer_absent"), "good") as { placesTaken?: boolean }).placesTaken).toBe(
      false,
    );
  });
});
