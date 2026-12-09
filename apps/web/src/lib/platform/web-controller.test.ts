import { get } from "svelte/store";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { FakeWebSocket } from "../../test/fake-websocket";
import { WebController, type TalkMicPort } from "./web-controller";
import {
  RELAY,
  RELAY_MAILBOX,
  ScriptedCore,
  emitStatus,
  everythingVisible,
  flush,
  pairedParent,
  realCore,
  setup,
  startBabyPairing,
  submitInvite,
  type Setup,
} from "../../test/controller-fixtures";

describe("WebController: pairing", () => {
  describe("baby microphone gate", () => {
    const gate = (
      state: "granted" | "denied" | "prompt" | "unknown",
      request: "granted" | "refused" = "granted",
    ) => {
      let answer = state;
      return {
        port: {
          supported: true,
          query: () => Promise.resolve(answer),
          request: () => {
            if (request === "granted") answer = "granted";
            return Promise.resolve(request);
          },
        } satisfies TalkMicPort,
      };
    };

    it("shows no code and connects to nothing while the microphone is not allowed", async () => {
      const t = setup({ talkMic: gate("prompt").port });
      await startBabyPairing(t);
      expect(get(t.controller.pairing)?.phase).toBe("needs_microphone");
      expect(get(t.controller.pairing)?.codePayload).toBeNull();
      expect(t.media.requests).toEqual([]);
      expect(t.core.configs).toHaveLength(0);
      expect(FakeWebSocket.instances).toHaveLength(0);
    });

    it("shows the code in place once the microphone is granted", async () => {
      const t = setup({ talkMic: gate("denied").port });
      await startBabyPairing(t);
      t.controller.allowMicrophone();
      await flush();
      expect(get(t.controller.pairing)?.phase).toBe("showing_code");
    });

    it("stays blocked when the browser refuses the prompt", async () => {
      const t = setup({ talkMic: gate("prompt", "refused").port });
      await startBabyPairing(t);
      t.controller.allowMicrophone();
      await flush();
      expect(get(t.controller.pairing)?.phase).toBe("needs_microphone");
    });

    it("an allowed microphone shows the code at once", async () => {
      const t = setup({ talkMic: gate("granted").port });
      await startBabyPairing(t);
      expect(get(t.controller.pairing)?.phase).toBe("showing_code");
    });
  });

  it("baby: shows a fresh invite for 5 minutes and waits in the room", async () => {
    const t = setup();
    t.controller.chooseRole("baby");
    t.controller.startPairing();
    const state = get(t.controller.pairing);
    expect(state?.phase).toBe("showing_code");
    expect(state?.expiresAtElapsedMs).toBe(300_000);
    const parsed = realCore.parseInvite(state?.codePayload ?? "", t.time.wallMs() / 1000);
    expect(parsed.ok && parsed.invite.mailboxes).toEqual([RELAY_MAILBOX]);
    expect(parsed.ok && parsed.invite.expiresAtEpochS).toBe(
      Math.floor(t.time.wallMs() / 1000) + 300,
    );
    await flush();
    // One microphone request with no user TURN (the ICE list comes per attempt from the core), one core link.
    expect(t.media.requests).toEqual([{ role: "baby", ice: [] }]);
    expect(t.core.configs).toHaveLength(1);
    expect(t.core.configs[0]).toMatchObject({ role: "baby", paired_before: false });
    expect(FakeWebSocket.instances).toHaveLength(0); // the scripted core did not ask yet
    // The web baby captures raw and says so; its talk-back settings and audio state follow.
    expect(t.core.types()).toEqual(["start", "set_raw_capture", "set_talk_back", "set_talk_muted"]);
  });

  it("baby: the invite is single use: a new one gets a new key", async () => {
    const t = setup();
    await startBabyPairing(t);
    const first = t.core.configs[0]?.psk_b64url;
    t.controller.refreshPairingCode();
    await flush();
    expect(t.core.configs[1]?.psk_b64url).not.toBe(first);
    // Every run gets its own 32-byte seed, as 64 hex characters.
    expect(t.core.configs[0]?.seed).toMatch(/^[0-9a-f]{64}$/);
    expect(t.core.configs[1]?.seed).not.toBe(t.core.configs[0]?.seed);
    t.time.advance(500);
    expect(t.core.freed).toBe(1); // the first run said stop, flushed and was torn down
  });

  it("baby: the code expires after 5 minutes and the room closes", async () => {
    const t = setup();
    await startBabyPairing(t);
    t.time.advance(299_000);
    expect(get(t.controller.pairing)?.phase).toBe("showing_code");
    t.time.advance(2_000);
    expect(get(t.controller.pairing)?.phase).toBe("expired");
    expect(t.core.types()).toContain("stop");
  });

  it("only a baby starts pairing, only a parent submits a code", () => {
    const t = setup();
    t.controller.chooseRole("parent");
    t.controller.startPairing();
    expect(get(t.controller.pairing)).toBeNull();
    t.controller.chooseRole("baby");
    t.controller.submitPairingCode("{}");
    expect(get(t.controller.pairing)).toBeNull();
  });

  it("baby without any relay cannot show a code", () => {
    const t = setup({ defaultUrls: [] });
    t.controller.chooseRole("baby");
    t.controller.startPairing();
    expect(get(t.controller.pairing)).toMatchObject({ phase: "failed", error: "unreachable" });
  });

  it("baby: a refused microphone fails the run with a web-only key", async () => {
    const t = setup({ micDenied: true });
    await startBabyPairing(t);
    expect(get(t.controller.baby).link).toMatchObject({
      phase: "failed_needs_user",
      failureKey: "mic_denied",
    });
    expect(get(t.controller.pairing)?.phase).toBe("failed");
    expect(t.core.configs).toHaveLength(0);
  });

  const rejected: Array<[string, string]> = [
    ["not json at all", "not_our_code"],
    ['{"v":3,"k":"AAAA', "incomplete_paste"],
    ["   ", "incomplete_paste"],
  ];
  // spec: pairing/cut-off-paste
  // spec: pairing/empty-paste
  // spec: pairing/foreign-qr-code
  it.each(rejected)("parent: %s is rejected as %s", (text, error) => {
    const t = setup();
    t.controller.chooseRole("parent");
    t.controller.submitPairingCode(text);
    expect(get(t.controller.pairing)).toMatchObject({ phase: "failed", error });
    expect(t.core.configs).toHaveLength(0);
  });

  it("parent: an expired invite is rejected", () => {
    const t = setup();
    t.controller.chooseRole("parent");
    const psk = new Uint8Array(32).fill(7);
    const invite = realCore.buildInvite(psk, [RELAY_MAILBOX], t.time.wallMs() / 1000 - 10);
    if (!invite.ok) throw new Error("invite");
    t.controller.submitPairingCode(invite.text);
    expect(get(t.controller.pairing)).toMatchObject({ phase: "failed", error: "expired" });
  });

  // spec: pairing/baby-unreachable-during-pairing
  it("parent: connects with the invite's relay and shows 'unreachable' after 20 s", async () => {
    const t = setup();
    t.controller.chooseRole("parent");
    const invite = realCore.buildInvite(
      new Uint8Array(32).fill(9),
      [{ kind: "relay", url: "wss://other.example" }],
      1e10,
    );
    if (!invite.ok) throw new Error("invite");
    t.controller.submitPairingCode(invite.text);
    expect(get(t.controller.pairing)?.phase).toBe("connecting");
    await flush();
    expect(t.media.requests[0]).toEqual({ role: "parent", ice: [] });
    expect(t.core.configs[0]?.mailboxes).toEqual([{ kind: "relay", url: "wss://other.example" }]);
    t.time.advance(19_999);
    expect(get(t.controller.pairing)?.error).toBeNull();
    t.time.advance(1);
    expect(get(t.controller.pairing)).toMatchObject({ phase: "connecting", error: "unreachable" });
  });

  it("a verified link completes pairing and keeps running as the monitoring run", async () => {
    const t = setup();
    await pairedParent(t);
    expect(get(t.controller.app)).toMatchObject({ paired: true, monitoring: true });
    expect(t.core.types()).not.toContain("stop");
    expect(t.core.configs).toHaveLength(1);
  });

  it("a key mismatch fails pairing and ends the run", async () => {
    const t = setup();
    t.controller.chooseRole("parent");
    const invite = realCore.buildInvite(new Uint8Array(32).fill(3), [RELAY_MAILBOX], 1e10);
    if (!invite.ok) throw new Error("invite");
    t.core.script = () => [];
    t.controller.submitPairingCode(invite.text);
    await flush();
    t.core.script = () => [emitStatus({ state: "failed_needs_user", key: "pairing_key_mismatch" })];
    t.time.advance(250);
    expect(get(t.controller.pairing)).toMatchObject({ phase: "failed", error: "key_mismatch" });
    expect(get(t.controller.app).paired).toBe(false);
    expect(t.core.types()).toContain("stop");
  });

  it("another terminal failure while pairing reads as unreachable", async () => {
    const t = setup();
    await submitInvite(t, { fill: 3, mailboxes: [RELAY_MAILBOX] });
    t.core.script = () => [emitStatus({ state: "failed_needs_user", key: "update_required" })];
    t.time.advance(250);
    expect(get(t.controller.pairing)).toMatchObject({ phase: "failed", error: "unreachable" });
  });

  it("cancel closes the room and clears the pairing state", async () => {
    const t = setup();
    await startBabyPairing(t);
    t.controller.cancelPairing();
    expect(get(t.controller.pairing)).toBeNull();
    expect(t.core.types()).toContain("stop");
  });

  it("cancel while the browser still asks for the microphone releases the late engine", async () => {
    const t = setup();
    t.controller.chooseRole("baby");
    t.controller.startPairing();
    t.controller.cancelPairing();
    await flush();
    expect(t.core.configs).toHaveLength(0);
    expect(t.medias[0]?.released).toBe(true);
  });
});

describe("WebController: sound gate", () => {
  it("stays locked until unlockSound ran, then reports it", async () => {
    const t = setup();
    expect(get(t.controller.soundUnlocked)).toBe(false);
    t.controller.unlockSound();
    await flush();
    expect(get(t.controller.soundUnlocked)).toBe(true);
    expect(t.ctx.resumeCalls).toBe(1);
  });

  it("starting a run from a click also unlocks the sound", async () => {
    const t = setup();
    await startBabyPairing(t);
    expect(get(t.controller.soundUnlocked)).toBe(true);
  });
});

describe("WebController: TURN server", () => {
  const TURN = "turns:turn.example.org:5349?transport=tcp";

  async function babyRun(t: Setup): Promise<RTCIceServer[]> {
    await startBabyPairing(t);
    return t.media.requests[0]?.ice ?? [];
  }

  it("hands the media engine the TURN server with its credentials", async () => {
    const t = setup();
    expect(t.controller.setTurnServer(TURN, "test-only", "pw")).toBe("saved");
    expect(await babyRun(t)).toEqual([{ urls: [TURN], username: "test-only", credential: "pw" }]);
  });

  it("leaves out the credential keys when the entry has none", async () => {
    const t = setup();
    expect(t.controller.setTurnServer("turn:203.0.113.10:3478", "", "")).toBe("saved");
    const ice = await babyRun(t);
    expect(ice[0]).toEqual({ urls: ["turn:203.0.113.10:3478"] });
    expect(Object.keys(ice[0] ?? {})).toEqual(["urls"]);
  });

  it("takes effect for the next attempt and stops after clearing", async () => {
    const t = setup();
    t.controller.setTurnServer(TURN, "test-only", "pw");
    t.controller.clearTurnServer();
    expect(get(t.controller.settings)).toMatchObject({
      turnUrl: null,
      turnUsername: null,
      turnPasswordSaved: false,
    });
    expect(await babyRun(t)).toEqual([]);
  });

  it("reports the entry without the password and keeps it on an empty field", async () => {
    const t = setup();
    t.controller.setTurnServer(TURN, "test-only", "turn-pw-test-only");
    expect(get(t.controller.settings)).toMatchObject({
      turnUrl: TURN,
      turnUsername: "test-only",
      turnPasswordSaved: true,
    });
    expect(JSON.stringify(get(t.controller.settings))).not.toContain("turn-pw-test-only");
    expect(t.controller.setTurnServer(TURN, "test-only", "")).toBe("saved");
    const ice = await babyRun(t);
    expect(ice[0]).toMatchObject({ credential: "turn-pw-test-only" });
  });

  it("rejects bad input and keeps the previous entry", () => {
    const t = setup();
    t.controller.setTurnServer(TURN, "test-only", "pw");
    expect(t.controller.setTurnServer("stun:x", "test-only", "pw")).toBe("invalid_address");
    expect(t.controller.setTurnServer(TURN, "other", "")).toBe("invalid_credentials");
    expect(get(t.controller.settings).turnUrl).toBe(TURN);
    expect(t.controller.setTurnServer("", "", "")).toBe("cleared");
    expect(get(t.controller.settings).turnUrl).toBeNull();
  });

  it("cannot be set or wiped through updateSettings", () => {
    const t = setup();
    t.controller.setTurnServer(TURN, "test-only", "pw");
    t.controller.updateSettings((s) => ({
      ...s,
      turnUrl: "turn:evil",
      turnUsername: "x",
      turnPasswordSaved: false,
    }));
    expect(get(t.controller.settings)).toMatchObject({
      turnUrl: TURN,
      turnUsername: "test-only",
      turnPasswordSaved: true,
    });
  });
});

describe("WebController: pairing material stays in memory", () => {
  let setItem: ReturnType<typeof vi.spyOn>;
  beforeEach(() => {
    window.localStorage.clear();
    window.sessionStorage.clear();
    setItem = vi.spyOn(Storage.prototype, "setItem");
  });
  afterEach(() => {
    setItem.mockRestore();
  });

  it("never writes the key to storage, stores, strings or sockets' URLs", async () => {
    const t = setup();
    t.controller.setTurnServer("turn:turn.example.org", "turn-user-test-only", "turn-pw-test-only");
    await startBabyPairing(t);
    const psk = t.core.configs[0]?.psk_b64url ?? "";
    expect(psk.length).toBeGreaterThan(20);

    const everything = [
      ...everythingVisible(t),
      String(get(t.controller.pairing)),
      ...Object.values(window.sessionStorage),
    ].join("\n");
    expect(everything).not.toContain(psk);
    // The TURN password follows the same rule. The user name is shown in the settings by design,
    // so it may be in the stores but never in browser storage (the empty-storage check below).
    expect(everything).not.toContain("turn-pw-test-only");
    expect(setItem).not.toHaveBeenCalled();
    expect(window.localStorage.length + window.sessionStorage.length).toBe(0);
  });
});

describe("WebController: the in-memory connection row", () => {
  beforeEach(() => {
    window.localStorage.clear();
    window.sessionStorage.clear();
  });

  // spec: web-client/row-tap-starts-in-the-browser
  it("a tap on the row starts monitoring with the in-memory pairing", async () => {
    const t = setup();
    await pairedParent(t);
    t.controller.stopMonitoring();
    expect(get(t.controller.app).monitoring).toBe(false);
    expect(get(t.controller.app).parentConnections.map((c) => c.id)).toEqual(["web"]);

    t.controller.startConnection("parent", "web");

    expect(get(t.controller.app).monitoring).toBe(true);
  });

  // spec: web-client/no-pairing-storage-added
  it("a paired run leaves no role, default or pairing in browser storage", async () => {
    const t = setup();
    await pairedParent(t);
    t.controller.setDefaultRole("parent");
    t.controller.stopMonitoring();

    expect(window.localStorage.length + window.sessionStorage.length).toBe(0);
    expect(Object.keys(window.localStorage)).toEqual([]);
    expect(Object.keys(window.sessionStorage)).toEqual([]);
  });
});

describe("WebController: with the real core", () => {
  it("a baby run opens the relay socket and says hello", async () => {
    FakeWebSocket.instances = [];
    const t = setup({ core: realCore as unknown as ScriptedCore });
    await startBabyPairing(t);
    expect(FakeWebSocket.instances.map((w) => w.url)).toEqual([RELAY]);
    FakeWebSocket.instances[0]?.open();
    const hello = JSON.parse(FakeWebSocket.instances[0]?.sent[0] ?? "{}") as Record<
      string,
      unknown
    >;
    expect(hello).toMatchObject({ type: "hello", role: "baby", protocolVersion: 3 });
    expect(get(t.controller.baby).link.phase).toBe("connecting");
  });
});
