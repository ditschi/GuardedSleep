import { get } from "svelte/store";
import { describe, expect, it } from "vitest";
// The Kotlin contract is the other half of the mirror; read as text so the two cannot drift apart.
import kotlinContract from "../../../../android/ui-contract/src/main/kotlin/org/guardedsleep/app/ui/model/UiContract.kt?raw";
import kotlinConnection from "../../../../android/ui-contract/src/main/kotlin/org/guardedsleep/app/ui/model/ConnectionUi.kt?raw";
// ConnectionUi lives in its own file (UiContract.kt grew past its size limit); search both as one.
const kotlin = `${kotlinContract}\n${kotlinConnection}`;
import { createFakeController } from "./fake-controller";
import {
  defaultAppState,
  defaultBabyMonitor,
  defaultLinkUi,
  defaultParentMonitor,
  defaultPeerStatus,
  defaultSettings,
  makePairingState,
  type AlertOutput,
  type CauseHint,
  type DeviceCheck,
  type LinkHint,
  type LinkPhase,
  type LastTalkUi,
  type LinkQuality,
  type ListenMode,
  type MissedEventsUi,
  type PairingError,
  type PairingPhase,
  type ParentChipUi,
  type PairingState,
  type ReadinessIssue,
  type Role,
  type SilenceRequest,
  type SilenceStatus,
  type SoundEventUi,
  type NoisePause,
  type TalkDeny,
  type TalkEnd,
  type TalkPermission,
  type TalkUi,
  type TalkUnavailable,
  type Theme,
} from "./models";
import type { NightMode } from "../night-mode";
import { durationOf, elapsedAt } from "../time";

/** The text between the braces/parentheses that open at `start` (balanced). */
function block(text: string, start: number, open: string, close: string): string {
  let depth = 0;
  for (let i = start; i < text.length; i++) {
    const c = text.charAt(i);
    if (c === open) depth++;
    else if (c === close && --depth === 0) return text.slice(start + 1, i);
  }
  throw new Error("unbalanced block");
}

function kotlinEnum(name: string): string[] {
  const at = kotlin.indexOf(`enum class ${name} {`);
  if (at < 0) throw new Error(`enum ${name} not found`);
  const body = block(kotlin, kotlin.indexOf("{", at), "{", "}");
  return [...body.matchAll(/^\s*([A-Z][A-Z0-9_]*),?\s*$/gm)].map((m) => (m[1] ?? "").toLowerCase());
}

function kotlinFields(name: string): string[] {
  const at = kotlin.indexOf(`data class ${name}(`);
  if (at < 0) throw new Error(`data class ${name} not found`);
  const body = block(kotlin, kotlin.indexOf("(", at), "(", ")");
  // Top-level `val`s only: default values like `LinkUi()` contain no `val`.
  return [...body.matchAll(/\bval (\w+)\s*:/g)].map((m) => m[1] ?? "");
}

function kotlinFunctions(iface: string): string[] {
  const at = kotlin.indexOf(`interface ${iface} {`);
  const body = block(kotlin, kotlin.indexOf("{", at), "{", "}");
  return [...body.matchAll(/^\s{4}(?:suspend )?fun (\w+)\(/gm)].map((m) => m[1] ?? "");
}

function kotlinStateFlows(iface: string): string[] {
  const at = kotlin.indexOf(`interface ${iface} {`);
  const body = block(kotlin, kotlin.indexOf("{", at), "{", "}");
  return [...body.matchAll(/^\s{4}val (\w+): StateFlow/gm)].map((m) => m[1] ?? "");
}

const sorted = (xs: readonly string[]): string[] => [...xs].sort();

/** Every contract enum with its members; `satisfies` makes a missing or extra one a compile error. */
const ENUMS = {
  Role: ["baby", "parent"] satisfies Role[],
  LinkPhase: [
    "idle",
    "connecting",
    "connected",
    "reconnecting",
    "peer_stopped",
    "failed_needs_user",
    "stopped",
  ] satisfies LinkPhase[],
  CauseHint: [
    "server_unreachable",
    "lan_unreachable",
    "peer_absent",
    "media_blocked",
    "pair_again",
    "baby_unrecognised",
    "baby_unreachable",
    "signal_too_large",
  ] satisfies CauseHint[],
  LinkHint: ["clock_skew", "recovery_path_unavailable"] satisfies LinkHint[],
  LinkQuality: ["good", "slow", "poor", "unknown"] satisfies LinkQuality[],
  SilenceStatus: [
    "silent",
    "screen_may_light",
    "may_buzz",
    "may_ring",
    "unknown",
    "no_access",
  ] satisfies SilenceStatus[],
  ReadinessIssue: [
    "notifications_blocked",
    "alarm_volume_zero",
    "full_screen_blocked",
    "dnd_bypass_missing",
    "battery_optimized",
    "parent_battery_low",
    "headphones_connected",
    "never_tested",
    "alarm_volume_low",
    "silent_mode",
    "dnd_on",
    "bluetooth_output",
    "output_delivery_failed",
  ] satisfies ReadinessIssue[],
  ListenMode: ["off", "on"] satisfies ListenMode[],
  SilenceRequest: ["idle", "pending", "applied", "failed"] satisfies SilenceRequest[],
  ParentChipUi: ["monitoring", "waiting", "not_monitoring"] satisfies ParentChipUi[],
  PairingPhase: [
    "needs_microphone",
    "showing_code",
    "expired",
    "scanning",
    "connecting",
    "paired",
    "failed",
  ] satisfies PairingPhase[],
  PairingError: [
    "camera_denied",
    "not_our_code",
    "expired",
    "key_mismatch",
    "already_paired",
    "unreachable",
    "incomplete_paste",
    "not_accepted",
  ] satisfies PairingError[],
  Theme: ["dark", "light", "system"] satisfies Theme[],
  NightMode: ["off", "on", "auto"] satisfies NightMode[],
  AlertOutput: ["default", "speaker_only"] satisfies AlertOutput[],
  DeviceCheck: ["unknown", "ok", "limited", "not_recommended"] satisfies DeviceCheck[],
  TalkEnd: [
    "released",
    "limit",
    "no_answer",
    "link_lost",
    "mic_failed",
    "alert",
    "switched_off",
    "stopped",
  ] satisfies TalkEnd[],
  TalkDeny: [
    "off",
    "unsupported",
    "muted",
    "busy",
    "budget",
    "rate",
    "unknown",
  ] satisfies TalkDeny[],
  TalkUnavailable: [
    "off",
    "other_talking",
    "unsupported",
    "muted",
    "not_connected",
    "cooldown",
  ] satisfies TalkUnavailable[],
  TalkPermission: ["none", "needed", "just_granted", "refused"] satisfies TalkPermission[],
  NoisePause: ["you", "other"] satisfies NoisePause[],
};

describe("enums mirror UiContract.kt", () => {
  for (const [name, members] of Object.entries(ENUMS)) {
    it(name, () => {
      expect(sorted(members)).toEqual(sorted(kotlinEnum(name)));
    });
  }
});

describe("TalkUi mirrors the sealed interface of UiContract.kt", () => {
  it("has the same variants with the same fields", () => {
    const at = kotlin.indexOf("sealed interface TalkUi {");
    const body = block(kotlin, kotlin.indexOf("{", at), "{", "}");
    const variants = [...body.matchAll(/data (?:object (\w+)|class (\w+)\(([^)]*)\))/g)].map(
      (m) => ({
        name: (m[1] ?? m[2] ?? "").replace(/^./, (c) => c.toLowerCase()),
        fields: [...(m[3] ?? "").matchAll(/\bval (\w+)\s*:/g)].map((f) => f[1] ?? ""),
      }),
    );
    const web = {
      idle: [],
      requesting: [],
      talking: ["untilElapsedMs"],
      denied: ["reason", "retryAtElapsedMs"],
      unavailable: ["reason", "retryAtElapsedMs"],
    } satisfies Record<TalkUi["kind"], string[]>;
    expect(sorted(variants.map((v) => v.name))).toEqual(sorted(Object.keys(web)));
    for (const v of variants) {
      expect(v.fields, v.name).toEqual(web[v.name as TalkUi["kind"]]);
    }
  });
});

const WEB_ONLY_FIELDS: Record<string, string[]> = {
  PairingState: ["lanInInvite"],
  // reReportCue: the web shows a visible cue for a re-report; Android only vibrates.
  ParentMonitorState: ["reReportCue"],
  // rememberBrowser: "Remember this browser" is web only (`remember-this-browser`).
  SettingsState: ["projectServer", "rememberBrowser"],
};

// Android keeps the project server disclosure on AppState; the web keeps it on SettingsState.
const KOTLIN_ONLY_FIELDS: Record<string, string[]> = {
  AppState: ["projectServer"],
  // The add time is the Android baby's "Added today at" line; the web baby is single-parent and
  // memory-only, so it has no row for it.
  ConnectionUi: ["addedAtMs"],
  // The web parent never starts a child state (`one-quiet-rule` (owner, 2026-12-20: the web parent only follows)):
  // the offer, its own state, the question and the note are Android only.
  ParentMonitorState: ["childGoOffered", "childState", "childQuestion", "childNote"],
};

// The intents of the same Android-only own state; the web parent has no button for them.
const KOTLIN_ONLY_ACTIONS = [
  "goToTheChild",
  "stayWithTheChild",
  "confirmStillWithTheChild",
  "leaveTheChild",
];

describe("data classes mirror UiContract.kt", () => {
  const missed: MissedEventsUi = {
    downMs: 0,
    count: null,
    complete: true,
    endWallMs: null,
    loudest: null,
  };
  const sound: SoundEventUi = { atWallMs: 0, durationMs: durationOf(0) };
  const lastTalk: LastTalkUi = { name: "", atWallMs: 0, durationMs: durationOf(0) };
  const pairing: PairingState = makePairingState("paired");

  const classes: Record<string, object> = {
    LinkUi: defaultLinkUi(),
    PeerStatusUi: defaultPeerStatus(),
    MissedEventsUi: missed,
    SoundEventUi: sound,
    LastTalkUi: lastTalk,
    ParentMonitorState: defaultParentMonitor(),
    BabyMonitorState: defaultBabyMonitor(),
    PairingState: pairing,
    SettingsState: defaultSettings(),
    AppState: defaultAppState(),
    ConnectionUi: {
      id: "1",
      name: null,
      isDefault: true,
      selected: true,
      lastUsedDay: null,
      connected: false,
      manager: false,
      status: null,
    },
  };

  for (const [name, sample] of Object.entries(classes)) {
    it(name, () => {
      // Web-only fields (no Kotlin counterpart): the local PC mode invite hint (offline-lan) and
      // the project server disclosure, which Android holds on AppState instead.
      const webOnlyFields = WEB_ONLY_FIELDS[name] ?? [];
      const own = Object.keys(sample).filter((k) => !webOnlyFields.includes(k));
      const kotlinOnly = KOTLIN_ONLY_FIELDS[name] ?? [];
      expect(sorted(own)).toEqual(
        sorted(kotlinFields(name).filter((k) => !kotlinOnly.includes(k))),
      );
    });
  }
});

describe("defaults equal the Kotlin constructor defaults", () => {
  it("monitoring thresholds", () => {
    expect(defaultBabyMonitor().threshold).toBe(0.016);
    expect(defaultBabyMonitor().holdSeconds).toBe(5);
    expect(defaultSettings().threshold).toBe(0.016);
    expect(defaultSettings().talkVolumePct).toBe(50);
    expect(defaultSettings().holdSeconds).toBe(5);
    expect(defaultSettings().heartbeatSeconds).toBe(10);
    expect(defaultSettings().alertGainPct).toBe(100);
  });

  it("nothing is monitoring, paired or alerting at start", () => {
    expect(defaultAppState()).toMatchObject({ role: null, monitoring: false, paired: false });
    expect(defaultAppState().backgroundProtection).toBe(true);
    expect(defaultLinkUi()).toMatchObject({ phase: "idle", level: 0, quality: "unknown" });
    expect(defaultParentMonitor()).toMatchObject({ listen: "off", noiseAlertActive: false });
    expect(defaultPeerStatus().silence).toBe("unknown");
  });
});

describe("AppController mirrors UiContract.kt", () => {
  it("has the same state streams and actions", () => {
    const fake = createFakeController();
    const stores = kotlinStateFlows("AppController");
    const actions = kotlinFunctions("AppController");
    for (const name of stores) {
      expect(
        typeof (fake as unknown as Record<string, { subscribe?: unknown }>)[name]?.subscribe,
        name,
      ).toBe("function");
    }
    for (const name of actions.filter((a) => !KOTLIN_ONLY_ACTIONS.includes(a))) {
      expect(typeof (fake as unknown as Record<string, unknown>)[name], name).toBe("function");
    }
    // Nothing extra on the web side besides the stores, the recorded calls and the web-only
    // sound gate (browsers lock audio until a user gesture; Android has no counterpart) and the
    // Battery API reading of the device.
    const webOnly = [
      "soundUnlocked",
      "unlockSound",
      "deviceBattery",
      "pageGuard",
      "retryKeepAwake",
      "dismissAwayReport",
      // Talk-back: the browser's microphone support and suspended audio, and the permission
      // prompt that the Android screen hosts itself (`talkPermissionResult` is the shared answer).
      "webTalk",
      "requestTalkPermission",
      // The baby's microphone gate: the browser asks per use, Android asks on its screens.
      "allowMicrophone",
      // The browser asks for the microphone at the setting and re-reads the grant on the screen.
      "refreshAdaptStartVolume",
      // "Remember this browser" (`remember-this-browser`): the web keeps no stored pairings.
      "setRememberBrowser",
      // Local PC mode: a laptop parent runs the alarm-safety checks (offline-lan).
      "localMode",
      "localOrigin",
      "lanAddress",
      // The web holds one pairing in memory; "Pair again" on the parent's link alarm drops it.
      // Android forgets a saved connection by id instead (`forgetConnection`).
      "forgetPairing",
    ];
    const own = Object.keys(fake).filter(
      (k) => !stores.includes(k) && k !== "calls" && !webOnly.includes(k),
    );
    expect(sorted(own)).toEqual(sorted(actions.filter((a) => !KOTLIN_ONLY_ACTIONS.includes(a))));
    expect(typeof fake.unlockSound).toBe("function");
    expect(typeof fake.soundUnlocked.subscribe).toBe("function");
  });
});

describe("makePairingState", () => {
  const payload = '{"v":3,"k":"AAAA-secret-psk","s":["wss://x"],"x":1}';

  it("keeps the payload out of strings and JSON", () => {
    const state = makePairingState("showing_code", {
      codePayload: payload,
      expiresAtElapsedMs: elapsedAt(5),
    });
    expect(state.codePayload).toBe(payload);
    for (const text of [String(state), `${state}`, JSON.stringify(state)]) {
      expect(text).not.toContain("secret-psk");
      expect(text).toContain("redacted");
    }
  });

  it("shows null for an absent payload", () => {
    expect(JSON.stringify(makePairingState("scanning"))).toContain('"codePayload":null');
  });

  it("keeps the redaction hooks off the enumerable keys", () => {
    expect(Object.keys(makePairingState("paired"))).toEqual([
      "phase",
      "codePayload",
      "expiresAtElapsedMs",
      "error",
      "lanInInvite",
      "checkCode",
    ]);
  });
});

describe("fake controller", () => {
  it("applies role, pairing, monitoring and settings transitions", () => {
    const c = createFakeController();
    c.chooseRole("parent");
    expect(get(c.app).role).toBe("parent");
    c.startPairing();
    expect(get(c.pairing)?.phase).toBe("showing_code");
    c.cancelPairing();
    expect(get(c.pairing)).toBeNull();
    c.startMonitoring();
    expect(get(c.app).monitoring).toBe(true);
    c.stopMonitoring();
    expect(get(c.app).monitoring).toBe(false);
    c.updateSettings((s) => ({ ...s, theme: "light", signalingUrls: ["wss://example.test"] }));
    expect(get(c.settings)).toMatchObject({
      theme: "light",
      signalingUrls: ["wss://example.test"],
    });
    c.setListen("on");
    expect(get(c.parent).listen).toBe("on");
    c.startPause();
    expect(get(c.parent).pause).not.toBeNull();
    c.endPause();
    expect(get(c.parent).pause).toBeNull();
  });

  it("records calls in order, including the ones without a state change", () => {
    const c = createFakeController();
    c.submitPairingCode("pasted");
    c.requestTestAlert();
    c.reportTestResult(true);
    expect(c.calls).toEqual([
      ["submitPairingCode", "pasted"],
      ["requestTestAlert"],
      ["reportTestResult", true],
    ]);
  });
});
