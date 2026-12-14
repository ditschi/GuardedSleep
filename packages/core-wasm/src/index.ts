import type {
  AlarmTone,
  ToneSegment,
  AlertPreset,
  AlertSetting,
  AlertSettingError,
  ChannelPlan,
  AlarmToneDemo,
  AlarmToneDemoKind,
  BuildInviteResult,
  DeviceStatus,
  InviteMailbox,
  LinkAction,
  LinkConfig,
  LinkInput,
  ParseInviteResult,
  PeerSilence,
} from "./types.js";
import { isInviteErrorKey, isLinkAction } from "./types.js";

export * from "./types.js";

/** The subset of the wasm-bindgen module this wrapper needs (web and nodejs builds both fit). */
export interface RawCoreModule {
  WasmLink: new (configJson: string) => {
    handle(nowMs: number, inputJson: string): string;
    roomId(): string;
    free(): void;
  };
  messageKeys(): string;
  deriveRoomId(psk: Uint8Array): string;
  deriveAdmissionKey(pskB64Url: string): string;
  minNoiseThreshold(): number;
  silenceRequestWindowMs(): number;
  parseInvite(text: string, nowEpochS: number, allowDevLoopback: boolean): string;
  buildInvite(
    psk: Uint8Array,
    mailboxesJson: string,
    expiresAtEpochS: number,
    allowDevLoopback: boolean,
  ): string;
  filterOnlyLocal(mailboxesJson: string, projectHost: string): string;
  alarmTones(): string;
  resolveAlarmTone(id: string): string;
  alarmToneDemo(id: string, kind: string): string;
  peerSilence(statusJson: string): string;
  urgentTone(): string;
  connectedChime(): string;
  conformanceEval(caseJson: string): string;
  alertPresetSetting(preset: string): string;
  customAlertSetting(vibration: string, sound: string): string;
  alertSettingRisks(setting: string): boolean;
  alertDelaysMs(): string;
  gateWarning(threshold: number, holdMs: number): string;
}

/** Which warning a noise gate earns (`gate_warning` in the core). */
const GATE_WARNINGS = ["none", "alerts_late", "may_not_hear_quiet_crying"] as const;
export type GateWarningKind = (typeof GATE_WARNINGS)[number];

/** The core returns the warning's key as a plain string; an unknown key is a version mismatch. */
function toGateWarning(key: string): GateWarningKind {
  const known = GATE_WARNINGS.find((w) => w === key);
  if (known === undefined) throw new Error("core returned an unknown gate warning");
  return known;
}

/** A Custom alert setting the core accepted, or the reason it refused (`AlertSettingError`). */
export type CustomAlertResult =
  { ok: true; setting: AlertSetting } | { ok: false; error: AlertSettingError };

export interface CoreLink {
  /** `nowMs` must be monotonic (see `LinkDriver`). Throws a typed error on malformed core output. */
  handle(nowMs: number, input: LinkInput): LinkAction[];
  roomId(): string;
  free(): void;
}

export interface CoreApi {
  /** Throws if the core rejects the config (invalid PSK or timing). */
  createLink(config: LinkConfig): CoreLink;
  messageKeys(): string[];
  deriveRoomId(psk: Uint8Array): string;
  /** The relay admission key (base64url) of a PSK given in base64url; throws `not_our_code` for a bad PSK. */
  deriveAdmissionKey(pskB64Url: string): string;
  /** The lowest noise-gate threshold any message or setting may carry (linear RMS, -56 dBFS). */
  minNoiseThreshold(): number;
  /** How long a parent waits for a silence request to be answered before it shows a failure. */
  silenceRequestWindowMs(): number;
  /** Parses a scanned or pasted v4 invite. `nowEpochS` is the wall clock in epoch seconds. */
  parseInvite(text: string, nowEpochS: number): ParseInviteResult;
  /**
   * Builds the v4 invite text; `{ ok: false }` when the inputs are not a valid invite or the
   * protected entries alone exceed the size budget. Over-budget lists are trimmed by the core.
   */
  buildInvite(
    psk: Uint8Array,
    mailboxes: InviteMailbox[],
    expiresAtEpochS: number,
  ): BuildInviteResult;
  /**
   * "Only same Wi-Fi or my own server" for a new invite: the mailboxes without the relay entries
   * whose host is `projectHost` (lower-case host). The core applies the same rule to its own set
   * and to received updates when `LinkConfig.only_local` is on.
   */
  filterOnlyLocal(mailboxes: InviteMailbox[], projectHost: string): InviteMailbox[];
  /** The built-in connection alarm tones in picker order (Classic, Low, Beacon, Rising, Chime). */
  alarmTones(): AlarmTone[];
  /** The tone for a stored id; an unknown, empty or overlong value gives `classic` (never silent). */
  resolveAlarmTone(id: string): AlarmTone;
  /** What the picker plays for tone `id`: segments in order and the gain (preview 0.5, test 1). */
  alarmToneDemo(id: string, kind: AlarmToneDemoKind): AlarmToneDemo;
  /**
   * The silence value the parent shows for a baby's status (`null`: no status yet) and whether
   * the baby is a browser. The mapping lives once in the core.
   */
  peerSilence(status: DeviceStatus | null): PeerSilence;
  /** The fixed urgent tone of the not-connected chain: one recipe whatever tone pair is chosen. */
  urgentTone(): ToneSegment[];
  /** The short positive tone on a connection (three rising notes, under 1 s, soft level). */
  connectedChime(): ToneSegment[];
  /** Evaluates one `vectors/conformance.json` case; the result is JSON, `{error}` for a bad case. */
  conformanceEval(caseJson: string): unknown;
  /** The setting of one of the five presets; the delays are the core's (`vibrate_first`: 1 min). */
  alertPresetSetting(preset: AlertPreset): AlertSetting;
  /** Validates a Custom setting; refused when no channel starts at Now or a delay is not offered. */
  customAlertSetting(vibration: ChannelPlan, sound: ChannelPlan): CustomAlertResult;
  /** True for a setting without sound: the parent can miss it, so the UI warns. */
  alertSettingRisks(setting: AlertSetting): boolean;
  /** The delays (ms) a custom channel offers besides Off, from Now to one minute. */
  alertDelaysMs(): number[];
  /** The warning a noise gate earns (`parent-adjusts-sensitivity`); the lines live once in the core. */
  gateWarning(threshold: number, holdMs: number): GateWarningKind;
}

export interface CoreOptions {
  /**
   * Development builds only (`import.meta.env.DEV`): also accept loopback `l:` mailboxes, because
   * `just dev` and the browser E2E run the signaling server on 127.0.0.1. Release builds leave it off.
   */
  allowDevLoopback?: boolean;
}

export function createCoreApi(mod: RawCoreModule, options: CoreOptions = {}): CoreApi {
  const allowDevLoopback = options.allowDevLoopback ?? false;
  return {
    createLink: (config) => wrapLink(new mod.WasmLink(JSON.stringify(config))),
    messageKeys: () => JSON.parse(mod.messageKeys()) as string[],
    deriveRoomId: (psk) => mod.deriveRoomId(psk),
    deriveAdmissionKey: (pskB64Url) => mod.deriveAdmissionKey(pskB64Url),
    minNoiseThreshold: () => mod.minNoiseThreshold(),
    silenceRequestWindowMs: () => mod.silenceRequestWindowMs(),
    parseInvite(text, nowEpochS) {
      const out: unknown = JSON.parse(mod.parseInvite(text, nowEpochS, allowDevLoopback));
      return toParseInviteResult(out);
    },
    buildInvite(psk, mailboxes, expiresAtEpochS) {
      try {
        const json = JSON.stringify(mailboxes);
        return { ok: true, text: mod.buildInvite(psk, json, expiresAtEpochS, allowDevLoopback) };
      } catch (e) {
        // The core throws its snake_case error key; anything else is a genuine failure.
        const key = e instanceof Error ? e.message : e;
        if (isInviteErrorKey(key)) return { ok: false, error: key };
        throw e;
      }
    },
    filterOnlyLocal(mailboxes, projectHost) {
      const out: unknown = JSON.parse(mod.filterOnlyLocal(JSON.stringify(mailboxes), projectHost));
      return out as InviteMailbox[];
    },
    alarmTones: () => JSON.parse(mod.alarmTones()) as AlarmTone[],
    resolveAlarmTone: (id) => JSON.parse(mod.resolveAlarmTone(id)) as AlarmTone,
    alarmToneDemo: (id, kind) => JSON.parse(mod.alarmToneDemo(id, kind)) as AlarmToneDemo,
    peerSilence: (status) => JSON.parse(mod.peerSilence(JSON.stringify(status))) as PeerSilence,
    urgentTone: () => JSON.parse(mod.urgentTone()) as ToneSegment[],
    connectedChime: () => JSON.parse(mod.connectedChime()) as ToneSegment[],
    conformanceEval: (caseJson) => JSON.parse(mod.conformanceEval(caseJson)) as unknown,
    alertPresetSetting: (preset) => JSON.parse(mod.alertPresetSetting(preset)) as AlertSetting,
    customAlertSetting: (vibration, sound) =>
      toCustomResult(() =>
        mod.customAlertSetting(JSON.stringify(vibration), JSON.stringify(sound)),
      ),
    alertSettingRisks: (setting) => mod.alertSettingRisks(JSON.stringify(setting)),
    alertDelaysMs: () => JSON.parse(mod.alertDelaysMs()) as number[],
    gateWarning: (threshold, holdMs) => toGateWarning(mod.gateWarning(threshold, holdMs)),
  };
}

type RawLink = InstanceType<RawCoreModule["WasmLink"]>;

function wrapLink(raw: RawLink): CoreLink {
  return {
    handle(nowMs, input) {
      const out: unknown = JSON.parse(raw.handle(nowMs, JSON.stringify(input)));
      if (!Array.isArray(out) || !out.every(isLinkAction)) {
        throw new Error("core returned an unknown action shape");
      }
      return out;
    },
    roomId: () => raw.roomId(),
    free: () => raw.free(),
  };
}

/** The core throws its snake_case error key; anything else is a genuine failure. */
function toCustomResult(build: () => string): CustomAlertResult {
  try {
    return { ok: true, setting: JSON.parse(build()) as AlertSetting };
  } catch (e) {
    const key = e instanceof Error ? e.message : e;
    if (key === "no_channel_now" || key === "delay_not_offered") return { ok: false, error: key };
    throw e;
  }
}

interface RawInviteResult {
  type?: unknown;
  error?: unknown;
  psk_b64url?: unknown;
  mailboxes?: unknown;
  expires_at_epoch_s?: unknown;
}

function toParseInviteResult(out: unknown): ParseInviteResult {
  const o = out as RawInviteResult | null;
  if (o?.type === "error" && isInviteErrorKey(o.error)) return { ok: false, error: o.error };
  if (isOkInvite(o)) {
    return {
      ok: true,
      invite: {
        psk: decodeBase64Url(o.psk_b64url),
        mailboxes: o.mailboxes,
        expiresAtEpochS: o.expires_at_epoch_s,
      },
    };
  }
  throw new Error("core returned an unknown invite result shape");
}

interface OkInvite {
  type: "ok";
  psk_b64url: string;
  mailboxes: InviteMailbox[];
  expires_at_epoch_s: number;
}

/** The core's success shape, checked field by field before the result is trusted. */
function isOkInvite(o: RawInviteResult | null): o is OkInvite {
  if (o?.type !== "ok") return false;
  if (typeof o.psk_b64url !== "string") return false;
  if (typeof o.expires_at_epoch_s !== "number") return false;
  return Array.isArray(o.mailboxes) && o.mailboxes.every(isInviteMailbox);
}

function isInviteMailbox(v: unknown): v is InviteMailbox {
  const m = v as Partial<Record<keyof InviteMailbox, unknown>> | null;
  return (m?.kind === "relay" || m?.kind === "lan") && typeof m.url === "string";
}

function decodeBase64Url(s: string): Uint8Array {
  const bin = atob(s.replaceAll("-", "+").replaceAll("_", "/"));
  return Uint8Array.from(bin, (c) => c.charCodeAt(0));
}
