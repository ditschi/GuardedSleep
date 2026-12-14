import { describe, expect, it } from "vitest";
import { defaultSettings } from "../contract";
import { realCore } from "../../test/controller-fixtures";
import { buildLinkConfig, type LinkConfigSource } from "./link-config";
import { newPendingPairing } from "./run-state";

const PROJECT_HOST = "gs.project.test";
const PROJECT_URL = `wss://${PROJECT_HOST}/signaling`;

/** The source of a run whose only-local filter is the core's own rule. */
function source(onlyLocal: boolean): LinkConfigSource {
  return {
    randomBytes: (n) => new Uint8Array(n),
    noiseGate: () => ({ threshold: 0.1, hold_ms: 1000, window_ms: 20_000 }),
    withOnlyLocal: (m) => (onlyLocal ? realCore.filterOnlyLocal(m, PROJECT_HOST) : m),
    mailboxAllowed: () => true,
    deviceName: () => "Phone",
    allowDevLoopback: false,
    projectHost: PROJECT_HOST,
  };
}

function config(urls: string[], onlyLocal: boolean) {
  const pending = newPendingPairing({
    pskB64Url: "p".repeat(43), // only copied into the config; this test never runs the core on it
    urls,
    startedAt: 0,
    expiresAtElapsedMs: null,
    parentSecret: null,
    pinUntilS: null,
  });
  return buildLinkConfig(source(onlyLocal), {
    role: "baby",
    pending,
    pairedBefore: false,
    connectedSinceStart: false,
    settings: { ...defaultSettings(), onlyLocal },
  });
}

// The ICE servers come from the mailboxes of the pairing alone (the core takes the relay's own set
// or its built-in STUN); the client config holds no STUN or TURN host of its own.
describe("the mailbox set that decides where STUN and TURN requests may go", () => {
  it("is only the project server for a default install", () => {
    // spec: signaling-relay/default-install
    const c = config([PROJECT_URL], false);
    expect(c.mailboxes).toEqual([{ kind: "relay", url: PROJECT_URL }]);
    expect(JSON.stringify(c)).not.toMatch(/stun|turn|google/i);
  });

  it("is empty with only-local on and no own relay, so no STUN or TURN server is asked", () => {
    // spec: signaling-relay/public-stun-not-chosen
    const c = config([PROJECT_URL], true);
    expect(c.only_local).toBe(true);
    expect(c.project_host).toBe(PROJECT_HOST);
    expect(c.mailboxes).toEqual([]);
  });
});

// spec: audio-monitoring/web-baby-follows-the-tail-rules
describe("the audio tail of the link config", () => {
  function tailMs(audioTailSeconds?: number): number | undefined {
    const pending = newPendingPairing({
      pskB64Url: "p".repeat(43),
      urls: [],
      startedAt: 0,
      expiresAtElapsedMs: null,
      parentSecret: null,
      pinUntilS: null,
    });
    const settings = {
      ...defaultSettings(),
      ...(audioTailSeconds === undefined ? {} : { audioTailSeconds }),
    };
    return buildLinkConfig(source(false), {
      role: "baby",
      pending,
      pairedBefore: false,
      connectedSinceStart: false,
      settings,
    }).audio_tail_ms;
  }

  it("is 15 s by default", () => {
    expect(tailMs()).toBe(15_000);
  });

  it("follows the setting", () => {
    expect(tailMs(5)).toBe(5_000);
  });

  it("raises a smaller value to the 2 s the core accepts at least", () => {
    expect(tailMs(1)).toBe(2_000);
  });
});
