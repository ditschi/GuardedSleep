import type {
  ChainToneKind,
  CoreApi,
  CoreLink,
  InviteMailbox,
  LinkAction,
  LinkConfig,
  LinkInput,
  LinkStatus,
} from "@guardedsleep/core-wasm";
import { loadCoreNode } from "@guardedsleep/core-wasm/node";
import { get, type Readable } from "svelte/store";
import { expect } from "vitest";
import type { DeviceBattery } from "../lib/contract";
import type {
  AlarmToneControl,
  AlertSink,
  LinkSnapshot,
  NoiseKind,
  Notice,
} from "../lib/platform/alert-sink";
import { createSoundGate } from "../lib/platform/audio";
import type { PageWatch } from "../lib/platform/page-watch";
import type { LanAddress } from "../lib/platform/lan-address";
import type { AdmissionRegistry } from "../lib/platform/admission-registry";
import type { RememberStore } from "../lib/platform/remember-store";
import { createWebSocketSignaling } from "../lib/platform/signaling";
import { asContext, FakeAudioContext } from "../lib/platform/test-audio";
import { FakeMedia } from "./fake-media";
import { FakeTime } from "./fake-time";
import { FakeWebSocket } from "./fake-websocket";
import {
  WebController,
  type NetworkWatcher,
  type TalkMicPort,
} from "../lib/platform/web-controller";
import { linkStatus } from "./link-status";

/** Shared fixtures of the web controller test files: a scripted core, a recording alert sink, setup. */

export const realCore = loadCoreNode();
export const RELAY = "wss://relay.test/sig";
export const RELAY_MAILBOX: InviteMailbox = { kind: "relay", url: RELAY };

/** The real invite codec; the link itself is scripted so a test decides what the core "says". */
export class ScriptedCore {
  readonly configs: LinkConfig[] = [];
  readonly inputs: LinkInput[] = [];
  /** The wall clock reports, kept apart so the input assertions stay about behaviour. */
  readonly wallClocks: number[] = [];
  freed = 0;
  script: (input: LinkInput) => LinkAction[] = () => [];
  createLink(config: LinkConfig): CoreLink {
    this.configs.push(config);
    return {
      handle: (_at, input) => {
        if (input.type === "wall_clock") {
          this.wallClocks.push(input.unix_s);
          return [];
        }
        this.inputs.push(input);
        return this.script(input);
      },
      roomId: () => "room",
      free: () => {
        this.freed++;
      },
    };
  }
  buildInvite: CoreApi["buildInvite"] = (psk, mailboxes, exp) =>
    realCore.buildInvite(psk, mailboxes, exp);
  filterOnlyLocal: CoreApi["filterOnlyLocal"] = (mailboxes, host) =>
    realCore.filterOnlyLocal(mailboxes, host);
  parseInvite: CoreApi["parseInvite"] = (text, now) => realCore.parseInvite(text, now);
  resolveAlarmTone: CoreApi["resolveAlarmTone"] = (id) => realCore.resolveAlarmTone(id);
  deriveAdmissionKey: CoreApi["deriveAdmissionKey"] = (psk) => realCore.deriveAdmissionKey(psk);
  minNoiseThreshold: CoreApi["minNoiseThreshold"] = () => realCore.minNoiseThreshold();
  peerSilence: CoreApi["peerSilence"] = (status) => realCore.peerSilence(status);
  silenceRequestWindowMs: CoreApi["silenceRequestWindowMs"] = () =>
    realCore.silenceRequestWindowMs();
  alertPresetSetting: CoreApi["alertPresetSetting"] = (p) => realCore.alertPresetSetting(p);
  customAlertSetting: CoreApi["customAlertSetting"] = (v, s) => realCore.customAlertSetting(v, s);
  alertSettingRisks: CoreApi["alertSettingRisks"] = (s) => realCore.alertSettingRisks(s);
  alertDelaysMs: CoreApi["alertDelaysMs"] = () => realCore.alertDelaysMs();
  gateWarning: CoreApi["gateWarning"] = (threshold, holdMs) =>
    realCore.gateWarning(threshold, holdMs);
  types(): string[] {
    return this.inputs.map((i) => i.type);
  }
}

export const emitStatus = (
  status: Partial<LinkStatus> & Pick<LinkStatus, "state">,
): LinkAction => ({
  type: "emit",
  event: { type: "status", status: linkStatus(status.state, status) },
});

export class RecordingSink implements AlertSink {
  log: string[] = [];
  noise: Array<[NoiseKind, boolean]> = [];
  linkState(_s: LinkSnapshot): void {
    this.log.push("linkState");
  }
  linkLost(): void {
    this.log.push("linkLost");
  }
  noiseAlert(kind: NoiseKind, probe: boolean): void {
    this.log.push("noiseAlert");
    this.noise.push([kind, probe]);
  }
  noiseEnded(): void {
    this.log.push("noiseEnded");
  }
  vibrations = 0;
  vibrate(): void {
    this.log.push("vibrate");
    this.vibrations++;
  }
  pulses = 0;
  pulseOnce(): void {
    this.log.push("pulse");
    this.pulses++;
  }
  notices: Notice[] = [];
  stopNoiseSound(): void {
    this.log.push("stopNoiseSound");
  }
  notice(n: Notice): void {
    this.log.push("notice");
    this.notices.push(n);
  }
  chainTone(kind: ChainToneKind): void {
    this.log.push(`chainTone:${kind}`);
  }
  connectedChime(): void {
    this.log.push("connectedChime");
  }
  clear(): void {
    this.log.push("clear");
  }
}

export const flush = async (): Promise<void> => {
  for (let i = 0; i < 10; i++) await Promise.resolve();
};

export function setup(
  options: {
    micDenied?: boolean;
    core?: ScriptedCore;
    defaultUrls?: string[];
    projectServer?: { mailboxUrl: string; host: string; enabled: boolean };
    connectAllowed?: (url: string) => boolean;
    talkMic?: TalkMicPort;
    page?: PageWatch;
    tones?: AlarmToneControl;
    battery?: Readable<DeviceBattery | null>;
    /** Local PC mode: the page is the local binary's UI; `lanAddress` stands in for `GET /lan`. */
    localMode?: boolean;
    lanAddress?: () => Promise<LanAddress | null>;
    /** Local PC mode: stands in for the loopback hand-over of the admission key. */
    admission?: AdmissionRegistry;
    /** The browser can vibrate (a touch device with the function); default true. */
    canVibrate?: boolean;
    /** The store behind "Remember this browser"; none means the page has no such store. */
    rememberStore?: RememberStore;
  } = {},
) {
  FakeWebSocket.instances = [];
  const time = new FakeTime();
  const core = options.core ?? new ScriptedCore();
  const medias: FakeMedia[] = [];
  const media = { requests: [] as Array<{ role: string; ice: RTCIceServer[] }> };
  const ctx = new FakeAudioContext();
  const gate = createSoundGate(() => asContext(ctx));
  const alerts = new RecordingSink();
  const network = { started: 0, stopped: 0, fire: (): void => undefined };
  const watcher: NetworkWatcher = {
    start(cb) {
      network.started++;
      network.fire = cb;
    },
    stop() {
      network.stopped++;
    },
  };
  let counter = 0;
  const controller = new WebController({
    core,
    clock: time,
    timers: time,
    signaling: createWebSocketSignaling(FakeWebSocket),
    createMedia: async (role, ice) => {
      media.requests.push({ role, ice });
      if (options.micDenied && role === "baby") {
        throw new DOMException("denied", "NotAllowedError");
      }
      const m = new FakeMedia();
      medias.push(m);
      return m;
    },
    gate,
    alerts,
    network: watcher,
    randomBytes: (n) => Uint8Array.from({ length: n }, () => ++counter % 251),
    entropy: () => 99,
    defaultMailboxUrls: () => options.defaultUrls ?? [RELAY],
    projectServer: options.projectServer,
    connectAllowed: options.connectAllowed,
    talkMic: options.talkMic,
    page: options.page,
    tones: options.tones,
    battery: options.battery,
    localMode: options.localMode,
    lanAddress: options.lanAddress,
    admission: options.admission,
    alertStorage: window.localStorage,
    canVibrate: options.canVibrate ?? true,
    rememberStore: options.rememberStore,
  });
  return { controller, time, core, medias, media, ctx, gate, alerts, network };
}

export type Setup = ReturnType<typeof setup>;

export async function pairedParent(t: Setup): Promise<void> {
  t.core.script = (input) => (input.type === "start" ? [emitStatus({ state: "connecting" })] : []);
  await submitInvite(t, {
    psk: Uint8Array.from({ length: 32 }, (_, i) => i + 1),
    mailboxes: [RELAY_MAILBOX],
    expiresS: t.time.wallMs() / 1000 + 300,
  });
  t.core.script = () => [emitStatus({ state: "connected" })];
  t.time.advance(250);
  expect(get(t.controller.pairing)?.phase).toBe("paired");
}

export const SECRET = "ab".repeat(32);

export const emit = (event: Extract<LinkAction, { type: "emit" }>["event"]): LinkAction => ({
  type: "emit",
  event,
});

/** The baby chooses its role and starts the pairing; the invite is shown after the flush. */
export async function startBabyPairing(t: Pick<Setup, "controller">): Promise<void> {
  t.controller.chooseRole("baby");
  t.controller.startPairing();
  await flush();
}

/** The parent submits an invite (psk bytes all `fill`) and the pairing run starts. */
export async function submitInvite(
  t: Pick<Setup, "controller">,
  invite: { fill?: number; psk?: Uint8Array; mailboxes: InviteMailbox[]; expiresS?: number },
): Promise<void> {
  t.controller.chooseRole("parent");
  const psk = invite.psk ?? new Uint8Array(32).fill(invite.fill ?? 3);
  const built = realCore.buildInvite(psk, invite.mailboxes, invite.expiresS ?? 1e10);
  if (!built.ok) throw new Error("invite");
  t.controller.submitPairingCode(built.text);
  await flush();
}

/** Ends the monitoring run and starts the next one from the kept pairing. */
export async function restartMonitoring(t: Pick<Setup, "controller" | "time">): Promise<void> {
  t.controller.stopMonitoring();
  t.time.advance(600);
  await flush();
  t.controller.startMonitoring();
  await flush();
}

/** Every string a page could leak the pairing through: the stores, the socket URLs, local storage. */
export function everythingVisible(t: Pick<Setup, "controller">): string[] {
  return [
    JSON.stringify(get(t.controller.app)),
    JSON.stringify(get(t.controller.pairing)),
    JSON.stringify(get(t.controller.settings)),
    JSON.stringify(get(t.controller.parent)),
    JSON.stringify(get(t.controller.baby)),
    ...FakeWebSocket.instances.map((w) => w.url),
    ...Object.values(window.localStorage),
  ];
}

/** The baby reports a new mailbox set; the mailboxes the next monitoring run starts with. */
export async function nextRunMailboxes(
  t: Pick<Setup, "controller" | "core" | "time">,
  update: InviteMailbox[],
): Promise<InviteMailbox[] | undefined> {
  t.core.script = () => [emit({ type: "mailboxes_updated", mailboxes: update })];
  t.time.advance(250);
  t.controller.stopMonitoring();
  t.time.advance(600);
  await flush();
  t.core.script = () => [];
  t.controller.startMonitoring();
  await flush();
  return t.core.configs[t.core.configs.length - 1]?.mailboxes;
}
