import { describe, expect, it } from "vitest";
import {
  createCoreApi,
  LINK_MESSAGE_KEYS,
  type InviteMailbox,
  type LinkAction,
  type LinkConfig,
} from "./index.js";
import { loadCoreNode } from "./node.js";

const PSK = "AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8";

const config = (role: LinkConfig["role"]): LinkConfig => ({
  role,
  psk_b64url: PSK,
  seed: "07".repeat(32),
  heartbeat_interval_ms: 10_000,
  alarm_after_ms: 60_000,
  noise_threshold: 0.12,
  noise_hold_ms: 1_000,
  mailboxes: [{ kind: "relay", url: "wss://relay.test" }],
  // A resumed run, so level 2 applies (without it the parent runs the not-connected chain).
  connected_since_start: true,
});

/** Recorded from the real core (parent, entropy 42): start, open, close, 60 s without contact. */
const RECORDED: { at: number; input: object; actions: LinkAction[] }[] = [
  {
    at: 1000,
    input: { type: "start", entropy: 42 },
    actions: [
      // A parent shows its check code first, before any mailbox opens (parent invites).
      { type: "emit", event: { type: "check_code", code: "4266" } },
      { type: "open_mailbox", id: 0, kind: "relay", url: "wss://relay.test" },
      {
        type: "emit",
        event: {
          type: "status",
          status: {
            state: "connecting",
            level: 0,
            key: null,
            cause: null,
            acknowledged_until: null,
            last_alive_ms: null,
            down_since_ms: 1000,
            next_level_at_ms: 21_000,
          },
        },
      },
    ],
  },
  {
    at: 1001,
    input: { type: "mailbox_opened", id: 0 },
    actions: [
      {
        type: "mailbox_send",
        id: 0,
        frame:
          '{"type":"hello","role":"parent","roomId":"FrcBBWi_uGBOkaphqPhl_w","protocolVersion":3}',
      },
    ],
  },
  {
    at: 2000,
    input: { type: "mailbox_closed", id: 0, reason: "closed" },
    actions: [{ type: "open_mailbox", id: 0, kind: "relay", url: "wss://relay.test" }],
  },
  {
    at: 62_000,
    input: { type: "tick" },
    actions: [
      { type: "close_mailbox", id: 0 },
      { type: "emit", event: { type: "link_lost", down_ms: 61_000 } },
      {
        type: "emit",
        event: {
          type: "status",
          status: {
            state: "connecting",
            level: 2,
            key: null,
            cause: "server_unreachable",
            acknowledged_until: null,
            last_alive_ms: null,
            down_since_ms: 1000,
            next_level_at_ms: 181_000,
          },
        },
      },
      // The copy for the user's own outputs, after the alert effects (`add-local-alert-outputs`).
      { type: "output", event: { type: "connection_alarm", stage: 2 } },
    ],
  },
];

describe("core-wasm wrapper", () => {
  const core = loadCoreNode();

  it("lists exactly the message keys the typed table knows", () => {
    expect([...core.messageKeys()].sort()).toEqual([...LINK_MESSAGE_KEYS].sort());
  });

  it("derives the relay admission key from a base64url PSK, and refuses a bad one", () => {
    const psk = Uint8Array.from({ length: 32 }, (_, i) => i);
    const key = core.deriveAdmissionKey(Buffer.from(psk).toString("base64url"));
    expect(key).toMatch(/^[A-Za-z0-9_-]{43}$/);
    // A different purpose than the room id and never the PSK itself.
    expect(key).not.toBe(Buffer.from(psk).toString("base64url"));
    expect(() => core.deriveAdmissionKey("not base64url!")).toThrow();
  });

  it("derives the room id from the PSK bytes", () => {
    const psk = Uint8Array.from({ length: 32 }, (_, i) => i);
    expect(core.deriveRoomId(psk)).toBe("FrcBBWi_uGBOkaphqPhl_w");
    // The one limit the clients clamp the sensitivity slider and the stored threshold with.
    expect(core.minNoiseThreshold()).toBe(0.0015);
    expect(core.createLink(config("parent")).roomId()).toBe("FrcBBWi_uGBOkaphqPhl_w");
  });

  it("replays the recorded sample action for action", () => {
    const link = core.createLink(config("parent"));
    for (const step of RECORDED) {
      expect(link.handle(step.at, step.input as never)).toEqual(step.actions);
    }
  });

  it("rejects an invalid PSK and invalid timing", () => {
    expect(() => core.createLink({ ...config("baby"), psk_b64url: "" })).toThrow();
    expect(() => core.createLink({ ...config("baby"), alarm_after_ms: 1000 })).toThrow();
  });

  it("refuses a link without a 32-byte seed", () => {
    expect(() => core.createLink({ ...config("baby"), seed: "" })).toThrow();
    expect(() => core.createLink({ ...config("baby"), seed: "07".repeat(31) })).toThrow();
    expect(() => core.createLink({ ...config("baby"), seed: "zz".repeat(32) })).toThrow();
  });

  describe("invite codec", () => {
    const psk = Uint8Array.from({ length: 32 }, (_, i) => i);
    const mailboxes: InviteMailbox[] = [
      { kind: "relay", url: "wss://gs.example.com:8443/sig" },
      { kind: "relay", url: "wss://relay.example.org" },
      { kind: "lan", url: "ws://10.0.2.2:8787" },
    ];
    const now = 1_700_000_000;

    it("builds and parses an invite as typed values", () => {
      const built = core.buildInvite(psk, mailboxes, now + 300);
      if (!built.ok) throw new Error("build failed");
      expect(JSON.parse(built.text)).toEqual({
        v: 4,
        k: PSK,
        m: ["r:gs.example.com:8443/sig", "r:relay.example.org", "l:10.0.2.2:8787"],
        x: now + 300,
      });
      const parsed = core.parseInvite(` ${built.text}\n`, now);
      expect(parsed).toEqual({ ok: true, invite: { psk, mailboxes, expiresAtEpochS: now + 300 } });
    });

    it("classifies rejected texts", () => {
      const built = core.buildInvite(psk, mailboxes, now + 300);
      if (!built.ok) throw new Error("build failed");
      expect(core.parseInvite(built.text.slice(0, -10), now)).toEqual({
        ok: false,
        error: "incomplete_paste",
      });
      expect(core.parseInvite("https://example.com", now)).toEqual({
        ok: false,
        error: "not_our_code",
      });
      expect(core.parseInvite(built.text, now + 300)).toEqual({ ok: false, error: "expired" });
    });

    it("rejects a v3 invite", () => {
      const v3 = JSON.stringify({ v: 3, k: PSK, s: ["wss://gs.example.com"], x: now + 300 });
      expect(core.parseInvite(v3, now)).toEqual({ ok: false, error: "not_our_code" });
    });

    it("filterOnlyLocal drops exactly the project host's relay entries", () => {
      const project: InviteMailbox = { kind: "relay", url: "wss://GS.example.com/signaling" };
      const own: InviteMailbox = { kind: "relay", url: "wss://own.example.org" };
      expect(core.filterOnlyLocal([project, own], "gs.example.com")).toEqual([own]);
    });

    it("lists the five alarm tones in picker order and resolves a stored id", () => {
      expect(core.alarmTones().map((t) => t.id)).toEqual([
        "classic",
        "low",
        "beacon",
        "rising",
        "chime",
      ]);
      for (const tone of core.alarmTones()) expect(core.resolveAlarmTone(tone.id)).toEqual(tone);
    });

    it("gives the alert presets, delays, risks and Custom validation of the core", () => {
      const first = core.alertPresetSetting("vibrate_first");
      expect(first.sound).toEqual({ on: true, delay_ms: 60_000 });
      expect(core.alertDelaysMs()[0]).toBe(0);
      expect(core.alertSettingRisks(core.alertPresetSetting("screen_only"))).toBe(true);
      expect(core.alertSettingRisks(core.alertPresetSetting("sound_and_vibration"))).toBe(false);
      const later = { on: true, delay_ms: 30_000 };
      expect(core.customAlertSetting(later, later)).toEqual({ ok: false, error: "no_channel_now" });
      const now = { on: true, delay_ms: 0 };
      expect(core.customAlertSetting(now, later)).toEqual({
        ok: true,
        setting: { vibration: now, sound: later },
      });
    });

    it("builds the preview and test sequences of a tone", () => {
      const tone = core.resolveAlarmTone("chime");
      const ms = (segments: { ms: number }[]): number => segments.reduce((n, s) => n + s.ms, 0);
      const cycle = ms(tone.alarm);
      const preview = core.alarmToneDemo("chime", "preview");
      expect(preview.gain).toBe(0.5);
      expect(ms(preview.segments)).toBe(ms(tone.soft) + 300 + 2 * cycle);
      const test = core.alarmToneDemo("chime", "test");
      expect(test.gain).toBe(1);
      expect(ms(test.segments)).toBeGreaterThanOrEqual(8_000);
      expect(core.alarmToneDemo("silent", "preview").id).toBe("classic");
    });

    it("resolves an unknown, empty or overlong alarm tone id to classic (never silent)", () => {
      for (const bad of ["", "none", "Classic", "x".repeat(1024)]) {
        const tone = core.resolveAlarmTone(bad);
        expect(tone.id).toBe("classic");
        expect(tone.soft.length).toBeGreaterThan(0);
        expect(tone.alarm.length).toBeGreaterThan(0);
      }
    });

    it("refuses to build an invalid invite", () => {
      const relay: InviteMailbox = { kind: "relay", url: "wss://gs.example.com" };
      expect(core.buildInvite(psk.slice(0, 16), [relay], now)).toEqual({
        ok: false,
        error: "not_our_code",
      });
      expect(core.buildInvite(psk, [], now)).toEqual({ ok: false, error: "not_our_code" });
      expect(core.buildInvite(psk, [{ kind: "relay", url: "ws://h" }], now)).toEqual({
        ok: false,
        error: "not_our_code",
      });
      expect(core.buildInvite(psk, [{ kind: "lan", url: "ws://8.8.8.8:80" }], now)).toEqual({
        ok: false,
        error: "not_our_code",
      });
    });

    it("accepts loopback only when development builds ask for it", () => {
      const loopback: InviteMailbox = { kind: "lan", url: "ws://127.0.0.1:8787" };
      expect(core.buildInvite(psk, [loopback], now + 300)).toEqual({
        ok: false,
        error: "not_our_code",
      });
      const dev = loadCoreNode({ allowDevLoopback: true });
      const built = dev.buildInvite(psk, [loopback], now + 300);
      if (!built.ok) throw new Error("dev build failed");
      expect(dev.parseInvite(built.text, now).ok).toBe(true);
      expect(core.parseInvite(built.text, now)).toEqual({ ok: false, error: "not_our_code" });
    });
  });

  it("refuses an n: invite entry of the removed Nostr kind", () => {
    const text = JSON.stringify({ v: 4, k: PSK, m: ["n:relay.example.org"], x: 1_700_000_300 });
    expect(core.parseInvite(text, 1_700_000_000)).toEqual({ ok: false, error: "not_our_code" });
  });

  it("fails loudly when the core returns an unknown gate warning", () => {
    expect(() =>
      fakeCore({ gateWarning: () => "from_the_future" }).gateWarning(0.1, 1_000),
    ).toThrow(/unknown gate warning/);
    expect(fakeCore({}).gateWarning(0.1, 1_000)).toBe("none");
  });

  it("fails loudly when the core returns an unknown action", () => {
    const fake = fakeCore({
      WasmLink: class {
        handle(): string {
          return '[{"type":"from_the_future"}]';
        }
        roomId(): string {
          return "r";
        }
        free(): void {}
      },
    });
    expect(() => fake.createLink(config("baby")).handle(0, { type: "tick" })).toThrow(
      /unknown action/,
    );
  });
});

type RawCore = Parameters<typeof createCoreApi>[0];

/** A raw core module that answers with empty data; `over` replaces single members. */
function fakeCore(over: Partial<RawCore>): ReturnType<typeof createCoreApi> {
  return createCoreApi({
    ...{
      WasmLink: class {
        handle(): string {
          return "[]";
        }
        roomId(): string {
          return "r";
        }
        free(): void {}
      },
      messageKeys: () => "[]",
      deriveRoomId: () => "",
      deriveAdmissionKey: () => "",
      minNoiseThreshold: () => 0.0015,
      parseInvite: () => "{}",
      buildInvite: () => "",
      filterOnlyLocal: () => "[]",
      alarmTones: () => "[]",
      resolveAlarmTone: () => "{}",
      alarmToneDemo: () => "{}",
      urgentTone: () => "{}",
      connectedChime: () => "{}",
      conformanceEval: () => "{}",
      alertPresetSetting: () => "{}",
      customAlertSetting: () => "{}",
      alertSettingRisks: () => false,
      alertDelaysMs: () => "[]",
      gateWarning: () => "none",
      silenceRequestWindowMs: () => 11_000,
      peerSilence: () => "{}",
    },
    ...over,
  });
}
