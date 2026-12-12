import type { CoreApi, DeviceStatus, IceServer, InviteMailbox } from "@guardedsleep/core-wasm";
import { get, readable, writable, type Readable } from "svelte/store";
import {
  defaultAppState,
  defaultBabyMonitor,
  defaultParentMonitor,
  defaultParentTalkFields,
  defaultWebTalk,
  defaultSettings,
  makePairingState,
  MAX_NAME_LENGTH,
  snapTalkVolume,
  type AlarmTonePlayback,
  type AlertPresetUi,
  type AlertSettingUi,
  type AppController,
  type AppState,
  type BabyMonitorState,
  type BabyTalkFields,
  type ChannelPlanUi,
  type ConnectionUi,
  type DeviceBattery,
  type ListenMode,
  type PageGuardState,
  type PairingState,
  type ParentMonitorState,
  type ParentTalkFields,
  type Role,
  type SettingsState,
  type WebTalkState,
  type TurnSaveResult,
  type ProjectServerInfo,
} from "../contract";
import {
  SMART_HOME_UNAVAILABLE,
  type SmartHomeSaveResult,
  type SmartHomeTestOutcome,
} from "../contract/smart-home";
import { resolveTurnSave, turnSettings, type TurnEntry } from "../contract/turn";
import type { AlarmToneControl, AlertSink } from "./alert-sink";
import type { SoundGate } from "./audio";
import { readAlertSettings, storeAlertSettings } from "../alert-setting";
import { settingFromCore, settingToCore } from "./alert-setting-wire";
import { BabyModel } from "./baby-model";
import type { Clock, Timers } from "./clock";
import { encodeBase64Url } from "./encoding";
import { toRtcIceServer } from "./ice-servers";
import { mailboxesForUrls, signalingUrlsOf } from "./invite-mailboxes";
import { buildLinkConfig, type LinkConfigSource, type NoiseGate } from "./link-config";
import { LinkDriver, type LinkDriverOptions } from "./link-driver";
import type { MediaEngine } from "./media-engine";
import { idleWatch, type PageWatch } from "./page-watch";
import { BabyTalkModel, ParentTalkModel, preemptingAlerts } from "./talk-model";
import { AdaptStartVolume } from "./adapt-volume";
import type { AmbientMeasurer } from "./ambient-measurer";
import { ParentModel } from "./parent-model";
import { INVITE_VALIDITY_MS, OWN_BATTERY_LOW_PCT, PSK_BYTES } from "./policy";
import type { SignalingFactory } from "./signaling";
import { ParentTalkControls, type TalkMicPort } from "./parent-talk";
import type { MicrophonePermission } from "./talk-audio";
import { MergedState } from "./merged-state";
import type { RememberedRecord, RememberStore } from "./remember-store";
import { PairingKeeper } from "./pairing-keeper";
import { createRunListener, type RunHost } from "./run-listener";
import { newPendingPairing, type RunStart, type Run } from "./run-state";
import { elapsedAt } from "../time";
import type { AdmissionRegistry } from "./admission-registry";
import { formatLanAddress, isPrivateLanHost, type LanAddress } from "./lan-address";

/** Tells the controller when the network came back (the core then retries at once). */
export interface NetworkWatcher {
  start(onAvailable: () => void): void;
  stop(): void;
}

export type { TalkMicPort };

export interface ControllerDeps {
  core: Pick<
    CoreApi,
    | "createLink"
    | "buildInvite"
    | "parseInvite"
    | "filterOnlyLocal"
    | "resolveAlarmTone"
    | "peerSilence"
    | "silenceRequestWindowMs"
    | "minNoiseThreshold"
    | "alertPresetSetting"
    | "alertDelaysMs"
    | "alertSettingRisks"
    | "customAlertSetting"
  >;
  clock: Clock;
  timers: Timers;
  signaling: SignalingFactory;
  /**
   * Opens the microphone (baby) or builds the playout chain (parent); rejects on a refusal.
   * `userIceServers` is the user-entered TURN (credentials included, memory only); the engine
   * appends it to the core's ICE list of every attempt.
   */
  createMedia(role: Role, userIceServers: RTCIceServer[]): Promise<MediaEngine>;
  gate: SoundGate;
  alerts: AlertSink;
  /** The connection alarm tone choice, preview and test (the `AlertPlayer`); absent in tests. */
  tones?: AlarmToneControl;
  /** The page is the local PC binary's (`isLocalMode`); the parent screen then adds the laptop checks. */
  localMode?: boolean;
  /** The page's origin in local PC mode; the microphone disclosure names it. */
  localOrigin?: string;
  network: NetworkWatcher;
  randomBytes(length: number): Uint8Array;
  /** 53 random bits for the core's jitter. */
  entropy(): number;
  /** Where the invite of a NEW pairing points when this build does not offer the project server. */
  defaultMailboxUrls(): string[];
  /**
   * The project server (generated `PROJECT_SERVER`): `mailboxUrl` is its relay address, `host` its
   * lower-case DNS name (what the core matches for `only_local`), `enabled` the build flag
   * (`projectServerEnabled`, design section 8). Absent in tests without one.
   */
  projectServer?: {
    mailboxUrl: string;
    host: string;
    enabled: boolean;
    /** Who runs it, for the disclosure (generated `PROJECT_SERVER`). */
    info?: ProjectServerInfo;
  };
  /**
   * Whether the deployment CSP `connect-src` lets the page open this address; an address it does
   * not list is ignored in invites and updates (design section 5, version skew). Absent: all pass.
   */
  connectAllowed?: (url: string) => boolean;
  /** Baby in local mode: the PC's private LAN address (`GET /lan`); absent elsewhere. */
  lanAddress?: () => Promise<LanAddress | null>;
  /** Baby in local mode: hands the pairing's admission key to the local binary; absent elsewhere. */
  admission?: AdmissionRegistry;
  /** Parent in local mode: the discovery stream of the local server; absent elsewhere. */
  lanCandidates?: LinkDriverOptions["lanCandidates"];
  /** Baby: the browser's own state (battery, page visibility, ...). A browser reports no ringer. */
  deviceStatus?: () => DeviceStatus;
  /** The device's battery for the baby screen; absent where the browser has no Battery API. */
  battery?: Readable<DeviceBattery | null>;
  /** Development builds only: the core also accepts loopback mailboxes in a received update. */
  allowDevLoopback?: boolean;
  /** Parent: talk-back's microphone permission; absent = talk-back is "not supported" here. */
  talkMic?: TalkMicPort;
  /**
   * Parent: the room measurement for the adapted start volume, given the permission check that
   * never asks. Absent: an alert starts at the fixed level.
   */
  ambient?: (permission: () => Promise<MicrophonePermission>) => AmbientMeasurer;
  /**
   * Where the default alert setting and the seen risky warnings are kept on this device
   * (`localStorage`; never the PSK). Absent: they last until the page closes.
   */
  alertStorage?: Pick<Storage, "getItem" | "setItem">;
  /**
   * The browser can really vibrate (`canVibrate`, platform/vibration.ts). The browser parent has no
   * alert style: it always gets sound at once, with vibration only where it exists
   * (`web-client` "Browser parent keeps the sound alert style"). Absent: false.
   */
  canVibrate?: boolean;
  /** Wake lock, page visibility and sleep detection; absent in tests that do not need them. */
  page?: PageWatch;
  /** The store behind "Remember this browser"; absent: the page has none and the switch is off. */
  rememberStore?: RememberStore;
}

/** The browser has not allowed the microphone; "unknown" decides at the start as before. */
function micBlocked(state: MicrophonePermission): boolean {
  return state === "prompt" || state === "denied";
}

/** True when any of the named settings differs between two states. */
function settingChanged(
  before: SettingsState,
  after: SettingsState,
  ...keys: (keyof SettingsState)[]
): boolean {
  return keys.some((key) => before[key] !== after[key]);
}

/** The failure key of a microphone that could not be opened: refused by the user, or missing. */
function micFailureKey(error: DOMException | null): string {
  const refused = error?.name === "NotAllowedError" || error?.name === "SecurityError";
  return refused ? "mic_denied" : "mic_unavailable";
}

/** The id of the one in-memory pairing; the web has no list, so it is a constant. */
const WEB_CONNECTION_ID = "web";
/** The web keeps one in-memory pairing per role. */
const WEB_CONNECTION_CAPS = { parent: 1, baby: 1 };

/** Today as a local epoch day (days since 1970-01-01 on the wall clock, as Android's LocalDate). */
function localEpochDay(): number {
  const now = new Date();
  return Math.floor(Date.UTC(now.getFullYear(), now.getMonth(), now.getDate()) / 86_400_000);
}

/** The first app state: today's date and the cap of one in-memory pairing per role. */
function initialApp(): AppState {
  return {
    ...defaultAppState(),
    todayEpochDay: localEpochDay(),
    connectionCaps: WEB_CONNECTION_CAPS,
  };
}

/**
 * The platform layer's single entry point for the UI (the web `LinkController`). Owns at most one
 * `LinkDriver` (one core `Link`) per monitoring or pairing run, keeps the page's choices in
 * memory, and maps the core's status and events onto the contract stores. Decisions about the
 * link itself stay in the core.
 */
export class WebController implements AppController {
  private readonly appStore = writable<AppState>(initialApp());
  private readonly settingsStore = writable<SettingsState>(defaultSettings());
  private readonly pairingStore = writable<PairingState | null>(null);
  /** Bumped by every pairing start and cancel: a late permission answer must not start a code. */
  private pairGate = 0;
  private readonly soundStore = writable(false);
  private readonly parentModel: ParentModel;
  private readonly babyModel: BabyModel;
  // The models publish their own part; the stores always carry the merged state.
  private readonly parentState = new MergedState<ParentMonitorState, ParentTalkFields>(
    defaultParentMonitor(),
    defaultParentTalkFields(),
  );
  private readonly babyState = new MergedState<BabyMonitorState, BabyTalkFields>(
    defaultBabyMonitor(),
    { parentTalking: false, lastTalk: null },
  );
  private readonly webTalkStore = writable<WebTalkState>(defaultWebTalk());
  private readonly talkModel: ParentTalkModel;
  private readonly babyTalkModel: BabyTalkModel;
  private readonly alerts: AlertSink;
  private readonly talkControls: ParentTalkControls;
  /** The deployment CSP as the page's own check (version skew); used for the config and the driver. */
  private readonly mailboxAllowed: NonNullable<ControllerDeps["connectAllowed"]>;
  private readonly runHost: RunHost;

  readonly app: Readable<AppState> = this.appStore;
  readonly settings: Readable<SettingsState> = this.settingsStore;
  readonly pairing: Readable<PairingState | null> = this.pairingStore;
  readonly soundUnlocked: Readable<boolean> = this.soundStore;
  readonly parent: Readable<ParentMonitorState> = this.parentState.readable;
  readonly baby: Readable<BabyMonitorState> = this.babyState.readable;
  readonly webTalk: Readable<WebTalkState> = this.webTalkStore;
  readonly alarmTonePlayback: Readable<AlarmTonePlayback>;
  /** Android lights the screen as an alert channel; the browser has no flash, so never lit. */
  readonly flashLit: Readable<boolean> = readable(false);
  readonly deviceBattery: Readable<DeviceBattery | null>;
  readonly pageGuard: Readable<PageGuardState>;
  readonly localMode: boolean;
  readonly localOrigin: string | null;
  /** Only in local PC mode: the key of the pairing in use is on the local binary while a baby run is. */
  private readonly admission: AdmissionRegistry | undefined;
  private readonly lanAddressStore = writable<string | null>(null);
  readonly lanAddress: Readable<string | null> = this.lanAddressStore;

  private readonly page: PageWatch;
  private appState: AppState = initialApp();
  private settingsState: SettingsState = defaultSettings();
  private readonly adaptVolume: AdaptStartVolume;
  private readonly keeper = new PairingKeeper({
    pairingStore: this.pairingStore,
    setApp: (patch) => this.setApp(patch),
    endPendingRun: (run) => this.endPendingRun(run),
  });
  /** The TURN entry with its password: here only, never in a store, a log or browser storage. */
  private turn: TurnEntry | null = null;
  private run: Run | null = null;
  /** The role the in-memory pairing was made for, and the day it was last used (memory only). */
  private pairedRole: Role | null = null;
  private lastUsedDay: number | null = null;
  /** Settles once the remembered pairing, if any, is back (or there is none); `createWebApp` awaits it. */
  readonly restored: Promise<void>;
  /** This page holds the Web Lock, so it alone may restore and write the remembered pairing. */
  private rememberLock = false;
  private restoring = false;

  /**
   * The link verified once since the user started monitoring. Memory only (a reload is a new page
   * and starts quietly); never written to any browser storage.
   */
  private connectedSinceStart = false;
  private runCounter = 0;
  private lastBattery: DeviceBattery | null = null;
  /** The setting switched to in this session; null while the stored default runs. */
  private sessionSetting: AlertSettingUi | null = null;

  constructor(private readonly deps: ControllerDeps) {
    this.mailboxAllowed = deps.connectAllowed ?? (() => true);
    this.deviceBattery = deps.battery ?? readable<DeviceBattery | null>(null);
    this.alarmTonePlayback = deps.tones?.playback ?? readable<AlarmTonePlayback>({ kind: "idle" });
    this.localMode = deps.localMode ?? false;
    this.localOrigin = deps.localOrigin ?? null;
    this.updateSettingsState({
      projectHost: deps.projectServer?.host ?? null,
      projectServer: deps.projectServer?.enabled ? (deps.projectServer.info ?? null) : null,
    });
    this.restored = this.readRememberState();
    this.admission = this.localMode ? deps.admission : undefined;
    if (this.localMode) void this.readLanAddress();
    this.page = deps.page ?? idleWatch();
    this.pageGuard = this.page.state;
    // After a sleep or a return from the background the sockets are likely dead: the core retries
    // at once on this existing input and decides everything else itself.
    this.page.onResumed(() => this.run?.driver?.input({ type: "network_available" }));
    this.alerts = preemptingAlerts(deps.alerts, () => this.talkControls.preempt());
    this.parentModel = this.createParentModel(deps);
    this.babyModel = new BabyModel(deps.clock, (state) => {
      this.babyState.setBase(state);
    });
    this.talkModel = new ParentTalkModel(
      deps.clock,
      (fields) => {
        this.parentState.setFields(fields);
      },
      () => this.alerts.pulseOnce?.(),
    );
    this.talkControls = new ParentTalkControls({
      model: this.talkModel,
      mic: deps.talkMic,
      currentRun: () => this.run,
    });
    this.adaptVolume = this.createAdaptVolume(deps);
    this.talkModel.setBrowserSupported(deps.talkMic?.supported ?? false);
    this.webTalkStore.set({
      ...defaultWebTalk(),
      micUnsupported: !(deps.talkMic?.supported ?? false),
    });
    this.babyTalkModel = new BabyTalkModel(
      deps.clock,
      () => this.babyModel.parentDisplayName,
      (fields) => {
        this.babyState.setFields(fields);
      },
    );
    this.runHost = {
      timers: deps.timers,
      parentModel: this.parentModel,
      babyModel: this.babyModel,
      talkModel: this.talkModel,
      babyTalkModel: this.babyTalkModel,
      isCurrent: (run) => this.run === run,
      stopMonitoring: () => this.stopMonitoring(),
      refreshTalkPermission: (run) => this.talkControls.refreshPermission(run),
      onPairingStatus: (run, status) => this.keeper.onStatus(run, status),
      keepParentSecret: (run, secret, untilS) => {
        this.keeper.keepParentSecret(run, secret, untilS);
        this.persistRemembered();
      },
      keepMailboxes: (run, mailboxes) => {
        this.keeper.keepMailboxes(run, mailboxes);
        this.persistRemembered();
      },
      checkPairingTimers: (run, now) => this.keeper.checkTimers(run, now),
    };
    this.babyModel.setGate(this.settingsState);
    this.restoreAlertSettings();
    this.watchPage();
    this.watchSound();
    this.watchBattery();
  }

  /** The parent's model, wired to the run's driver and the settings. */
  private createParentModel(deps: ControllerDeps): ParentModel {
    return new ParentModel({
      clock: deps.clock,
      sink: this.alerts,
      effects: {
        muteRemote: (muted) => this.run?.driver?.media((m) => m.setPlaybackMuted(muted)),
        listenStopped: () => this.run?.driver?.input({ type: "set_listen", enabled: false }),
        testAlertArrived: (wallMs) => this.updateSettingsState({ lastTestWallMs: wallMs }),
        // Listen and the alert share one playout: after an alert ends it returns to the user's gain.
        alertEnded: () =>
          this.run?.driver?.media((m) => m.setPlaybackGainPct(this.settingsState.alertGainPct)),
        // The core owns the pause and its end; the browser schedules nothing for it.
        pauseChanged: () => undefined,
      },
      threshold: () => this.settingsState.threshold,
      peerSilence: (status) => deps.core.peerSilence(status),
      silenceRequestWindowMs: () => deps.core.silenceRequestWindowMs(),
      onChange: (state) => {
        this.parentState.setBase(state);
      },
    });
  }

  /** The adapt-start-volume setting: the permission at the switch, the measurement for the core. */
  private createAdaptVolume(deps: ControllerDeps): AdaptStartVolume {
    return new AdaptStartVolume({
      mic: deps.talkMic,
      set: (patch) => {
        const { adaptMicDenied, ...settings } = patch;
        if (adaptMicDenied !== undefined)
          this.webTalkStore.update((w) => ({ ...w, adaptMicDenied }));
        if (Object.keys(settings).length > 0) this.updateSettingsState(settings);
      },
      driver: () => (this.run?.role === "parent" ? (this.run.driver ?? null) : null),
      enabled: () => this.settingsState.adaptStartVolume,
    });
  }

  /** The default setting and the warnings seen come back from this device's storage. */
  private restoreAlertSettings(): void {
    if (!this.deps.alertStorage) return;
    const { defaultSetting, acknowledged } = readAlertSettings(this.deps.alertStorage);
    this.updateSettingsState({
      defaultAlertSetting: defaultSetting ?? this.settingsState.defaultAlertSetting,
      acknowledgedRiskyWarnings: acknowledged,
    });
  }

  /** One read of the PC's own address for the Advanced readout; the value is never logged. */
  /**
   * The switch is on exactly when the remembered store exists (design D13). Only the page that holds
   * the Web Lock restores (D14); a store that cannot be read for a transient reason keeps its data
   * and makes the switch unavailable for this page (D29).
   */
  private async readRememberState(): Promise<void> {
    const store = this.deps.rememberStore;
    if (!store) return;
    try {
      if ((await store.probe()) === "unavailable") return this.rememberIs("unavailable");
      if (!(await store.exists())) return this.rememberIs("off");
      if ((await store.acquire()) === "other_tab") return this.rememberIs("other_tab");
      this.rememberLock = true;
      const record = await store.load();
      if (record) this.restorePairing(record);
      // On exactly while the store exists (D13); a record that could not be opened deleted it.
      this.rememberIs((await store.exists()) ? "on" : "off");
    } catch {
      this.rememberIs("unavailable");
    }
  }

  private rememberIs(state: SettingsState["rememberBrowser"]): void {
    this.updateSettingsState({ rememberBrowser: state });
  }

  /** The remembered pairing is back as the one connection row; nothing starts (design D12). */
  private restorePairing(record: RememberedRecord): void {
    this.restoring = true;
    this.keeper.stored = {
      pskB64Url: record.pskB64Url,
      urls: record.urls,
      pairedBefore: record.pairedBefore,
      parentSecret: record.parentSecret,
      pinUntilS: record.pinUntilS,
    };
    this.setApp({ paired: true, peerName: record.name });
    // `setApp` took the role of a pairing made now; this one was made before, for its own role.
    this.pairedRole = record.role;
    this.lastUsedDay = record.lastUsedDay;
    this.setApp({});
    this.restoring = false;
  }

  setRememberBrowser(on: boolean): void {
    void (on ? this.enableRemember() : this.disableRemember());
  }

  private async enableRemember(): Promise<void> {
    const store = this.deps.rememberStore;
    if (!store || this.settingsState.rememberBrowser !== "off") return;
    try {
      if (!this.rememberLock) {
        if ((await store.acquire()) === "other_tab") return this.rememberIs("other_tab");
        this.rememberLock = true;
      }
      await store.create();
      this.rememberIs("on");
      this.persistRemembered();
      // Ask once; a refusal changes nothing (D6).
      void store.requestPersistence();
    } catch {
      this.rememberIs("unavailable");
    }
  }

  private async disableRemember(): Promise<void> {
    const store = this.deps.rememberStore;
    if (!store || this.settingsState.rememberBrowser !== "on") return;
    try {
      await this.removeRemembered();
      this.rememberIs("off");
    } catch {
      this.rememberIs("unavailable");
    }
  }

  /** The one delete path: off, Forget, Forget all and a role change (D30). */
  private removeRemembered(): Promise<void> {
    return this.deps.rememberStore?.remove() ?? Promise.resolve();
  }

  /** The pairing as remembered, or null while there is none. */
  private rememberedRecord(): RememberedRecord | null {
    const stored = this.keeper.stored;
    if (!stored || !this.appState.paired || this.pairedRole === null) return null;
    return {
      role: this.pairedRole,
      pskB64Url: stored.pskB64Url,
      urls: stored.urls,
      pairedBefore: stored.pairedBefore,
      parentSecret: stored.parentSecret,
      pinUntilS: stored.pinUntilS,
      name: this.appState.peerName,
      lastUsedDay: this.lastUsedDay,
    };
  }

  /** Writes the pairing when the switch is on and this page holds the lock. */
  private persistRemembered(): void {
    const store = this.deps.rememberStore;
    const record = this.rememberedRecord();
    if (!store || !record || this.restoring) return;
    if (this.settingsState.rememberBrowser !== "on" || !this.rememberLock) return;
    store.save(record).catch(() => this.rememberIs("unavailable"));
  }

  private async readLanAddress(): Promise<void> {
    const address = await this.deps.lanAddress?.();
    if (address) this.lanAddressStore.set(formatLanAddress(address));
  }

  /** A page that leaves the front must not keep the microphone: the talk ends at once. */
  private watchPage(): void {
    this.page.state.subscribe((guard) => {
      if (guard.hidden) this.talkControls.interrupt();
    });
  }

  private watchSound(): void {
    this.deps.gate.onChange((unlocked) => {
      this.soundStore.set(unlocked);
      this.onSoundState(unlocked);
    });
  }

  /** This device's own battery feeds the parent's readiness: the only issue a browser can know. */
  private watchBattery(): void {
    this.deps.battery?.subscribe((b) => {
      this.lastBattery = b;
      // "Charger seen" lives here, as Android keeps it in the platform: only while a baby run is on.
      if (this.run?.role === "baby") this.babyModel.noteCharging(b?.charging ?? null);
      const low = b !== null && b.pct < OWN_BATTERY_LOW_PCT && b.charging !== true;
      this.parentModel.setReadiness(low ? ["parent_battery_low"] : [], b?.pct ?? null);
    });
  }

  // ---- app ---------------------------------------------------------------------------------

  // The web client keeps one in-memory pairing, so a role change still forgets it; per-role
  // pairings and a stored start mode are the web-parity IDEA in docs/backlog.md.
  chooseRole(role: Role): void {
    // After a restore `appState.role` is still null, so the pairing's own role decides (D22).
    const otherRole = this.appState.role !== null && this.appState.role !== role;
    const otherPairing = this.appState.paired && this.pairedRole !== role;
    if (otherRole || otherPairing) this.forgetPairing();
    this.setApp({ role, lastRole: role });
  }

  // A tap on the one in-memory connection row starts monitoring with that pairing; a running
  // session or another id starts nothing (`web-client` "Row tap starts in the browser").
  startConnection(role: Role, id: string): void {
    if (this.appState.monitoring || !this.isTheConnection(role, id)) return;
    this.chooseRole(role);
    this.beginMonitoring();
  }

  setUpNewDevices(role: Role): void {
    if (this.appState.monitoring) return;
    this.chooseRole(role);
    this.startPairing();
  }

  setDefaultRole(role: Role | null): void {
    this.setApp({ defaultRole: role });
  }

  // The web client has no baby device check yet (browser facts differ); `deviceCheck` stays
  // "unknown" and no screen shows it.
  runDeviceCheck(_force = false): void {}

  // The web keeps one in-memory pairing, shown as the one connection `WEB_CONNECTION_ID` of the
  // role that made it. There is no list to choose from, so selecting does nothing; renaming and
  // forgetting work on that one pairing (`manage-saved-connections`, web client).
  selectConnection(_id: string): void {}

  /** The name lives in memory only (never in browser storage), next to the pairing it names. */
  renameConnection(role: Role, id: string, name: string): boolean {
    if (!this.isTheConnection(role, id)) return false;
    const trimmed = name.trim();
    const length = [...trimmed].length;
    if (length < 1 || length > MAX_NAME_LENGTH) return false;
    this.setApp({ peerName: trimmed });
    return true;
  }

  setDefaultConnection(_role: Role, _id: string): void {}

  // The web client keeps no saved pairings, so there is no default to remove.
  clearDefaultConnection(_role: Role): void {}

  // No automatic start on the web client, so there is nothing to leave.
  chooseAnotherConnection(): void {}

  /** A running session's connection is not forgotten (Android's guard); stop monitoring first. */
  forgetConnection(role: Role, id: string): void {
    if (this.appState.monitoring || !this.isTheConnection(role, id)) return;
    this.forgetPairing();
  }

  private isTheConnection(role: Role, id: string): boolean {
    return this.appState.paired && id === WEB_CONNECTION_ID && role === this.pairedRole;
  }

  // One in-memory pairing: forgetting all clears it, unless a session is running.
  forgetAll(): boolean {
    if (this.appState.monitoring) return false;
    this.forgetPairing();
    return true;
  }

  completeOnboarding(): void {
    this.setApp({ onboardingDone: true });
  }

  completePermissionsIntro(): void {
    this.setApp({ onboardingDone: true, permissionsIntroDone: true });
  }

  updateSettings(transform: (settings: SettingsState) => SettingsState): void {
    const before = this.settingsState;
    const changed = { ...transform(before), ...turnSettings(this.turn) };
    // The core decides: an unknown stored or chosen tone is the default tone, never silence.
    const after = {
      ...changed,
      connectionAlarmTone: this.deps.core.resolveAlarmTone(changed.connectionAlarmTone).id,
    };
    if (JSON.stringify(after) === JSON.stringify(before)) return;
    this.settingsState = after;
    this.settingsStore.set(after);
    if (settingChanged(before, after, "connectionAlarmTone")) {
      this.deps.tones?.setAlarmTone(after.connectionAlarmTone);
    }
    if (
      this.deps.alertStorage &&
      settingChanged(before, after, "defaultAlertSetting", "acknowledgedRiskyWarnings")
    ) {
      storeAlertSettings(this.deps.alertStorage, {
        defaultSetting: after.defaultAlertSetting,
        acknowledged: after.acknowledgedRiskyWarnings,
      });
    }
    this.babyModel.setGate(after);
    if (this.run?.driver) this.applySettingsToRun(this.run, before, after);
  }

  /** What a running link is told when a setting it depends on changed. */
  private applySettingsToRun(r: Run, before: SettingsState, after: SettingsState): void {
    const driver = r.driver;
    if (!driver) return;
    if (r.role === "baby" && settingChanged(before, after, "threshold", "holdSeconds")) {
      driver.input({ type: "set_noise_gate", ...this.noiseGateOf(after) });
    }
    if (settingChanged(before, after, "alertGainPct")) {
      driver.media((m) => m.setPlaybackGainPct(after.alertGainPct));
    }
    if (
      r.role === "parent" &&
      settingChanged(before, after, "softAlertEnabled", "softAlertWindowMin")
    ) {
      this.sendSoftAlert(driver);
      if (!after.softAlertEnabled) this.parentModel.closeSoftWindow();
    }
    if (settingChanged(before, after, "talkBackEnabled", "talkVolumePct", "talkChime")) {
      this.sendTalkSettings();
    }
  }

  setTurnServer(url: string, username: string, password: string): TurnSaveResult {
    const { result, entry } = resolveTurnSave(this.turn, url, username, password);
    this.turn = entry;
    this.updateSettingsState(turnSettings(entry));
    return result;
  }

  clearTurnServer(): void {
    this.turn = null;
    this.updateSettingsState(turnSettings(null));
  }

  // Smart home outputs are Android-only (spec alert-outputs): nothing is stored on the web.
  saveWebhookOutput(): Promise<SmartHomeSaveResult> {
    return Promise.resolve(SMART_HOME_UNAVAILABLE);
  }

  saveMqttOutput(): Promise<SmartHomeSaveResult> {
    return Promise.resolve(SMART_HOME_UNAVAILABLE);
  }

  clearSmartHomeOutput(): void {}

  sendSmartHomeTestEvent(): Promise<SmartHomeTestOutcome[]> {
    return Promise.resolve([]);
  }

  trustSmartHomeCertificate(): void {}

  forgetPairing(): void {
    const wasPaired = this.appState.paired;
    this.stopMonitoring();
    this.cancelPairing();
    this.keeper.forget();
    this.setApp({ paired: false, peerName: null, onlyLocalPeerHint: false });
    // The switch stays on; the next pairing re-creates the store under a fresh key (D30).
    if (wasPaired && this.settingsState.rememberBrowser === "on") {
      this.removeRemembered().catch(() => this.rememberIs("unavailable"));
    }
  }

  unlockSound(): void {
    void this.deps.gate.unlock();
  }

  dismissCoach(): void {
    this.setApp({ coachPending: false });
  }

  // ---- pairing -----------------------------------------------------------------------------

  /**
   * The microphone gate (`device-setup` "Baby unit permission gate before connecting"): while the
   * browser has not allowed the microphone ("prompt" or "denied") no code is made and nothing
   * connects; the screen offers "Allow" and the code appears once it is granted. A browser that
   * cannot say ("unknown") or a build without the port decides at the start as before.
   */
  startPairing(): void {
    if (this.appState.role !== "baby") return;
    const mic = this.deps.talkMic;
    if (!mic) {
      this.beginInvite();
      return;
    }
    const gen = ++this.pairGate;
    void mic.query().then((state) => {
      if (gen !== this.pairGate) return;
      if (micBlocked(state)) {
        this.cancelPairing();
        this.pairGate = gen;
        this.pairingStore.set(makePairingState("needs_microphone"));
        return;
      }
      this.beginInvite();
    });
  }

  allowMicrophone(): void {
    const mic = this.deps.talkMic;
    if (!mic) return;
    void mic.request().then((result) => {
      if (result !== "granted") return;
      this.setApp({ microphoneNeeded: false });
      if (get(this.pairingStore)?.phase === "needs_microphone") this.startPairing();
    });
  }

  private beginInvite(): void {
    this.deps.gate.unlock().catch(() => undefined);
    this.cancelPairing();
    this.stopRun(true);
    if (!this.localMode) {
      this.showInvite(null);
      return;
    }
    // Local PC mode: the binary reports this PC's private address; ask again for every code,
    // it may have changed. The page passes it on unchanged, the core validates it.
    const gen = ++this.pairGate;
    void (this.deps.lanAddress?.() ?? Promise.resolve(null)).then((address) => {
      if (gen === this.pairGate) this.showInvite(address);
    });
  }

  private showInvite(lan: LanAddress | null): void {
    const urls = this.newPairingUrls();
    const lanMailboxes: InviteMailbox[] = lan
      ? [{ kind: "lan", url: `ws://${formatLanAddress(lan)}` }]
      : [];
    // The local binary's own loopback mailbox is for this page only: no other device can reach
    // it, and a release core rejects a loopback `l:` entry as a whole invite.
    const shared = this.withOnlyLocal(mailboxesForUrls(urls)).filter(
      (m) => m.kind !== "lan" || isPrivateLanHost(new URL(m.url).hostname),
    );
    const mailboxes = [...lanMailboxes, ...shared];
    const now = this.deps.clock.elapsedMs();
    const psk = this.deps.randomBytes(PSK_BYTES);
    const expiresAtS = Math.floor(this.deps.clock.wallMs() / 1000) + INVITE_VALIDITY_MS / 1000;
    const invite = mailboxes.length ? this.deps.core.buildInvite(psk, mailboxes, expiresAtS) : null;
    const pskB64Url = encodeBase64Url(psk);
    psk.fill(0);
    if (!invite?.ok) {
      this.pairingStore.set(makePairingState("failed", { error: "unreachable" }));
      return;
    }
    const pending = newPendingPairing({
      pskB64Url,
      urls,
      startedAt: now,
      expiresAtElapsedMs: elapsedAt(now + INVITE_VALIDITY_MS),
      parentSecret: null,
      pinUntilS: expiresAtS,
    });
    this.pairingStore.set(
      makePairingState("showing_code", {
        codePayload: invite.text,
        expiresAtElapsedMs: pending.expiresAtElapsedMs,
        lanInInvite: lanMailboxes.length > 0,
      }),
    );
    void this.startRun({ role: "baby", pending, pairedBefore: false, monitoring: false });
  }

  refreshPairingCode(): void {
    this.startPairing();
  }

  cancelPairing(): void {
    this.pairGate++;
    if (this.run?.pending) this.stopRun(true);
    this.pairingStore.set(null);
  }

  submitPairingCode(payload: string): void {
    if (this.appState.role !== "parent") return;
    this.deps.gate.unlock().catch(() => undefined);
    const parsed = this.deps.core.parseInvite(payload, Math.floor(this.deps.clock.wallMs() / 1000));
    if (!parsed.ok) {
      this.pairingStore.set(makePairingState("failed", { error: parsed.error }));
      return;
    }
    this.stopRun(true);
    if (this.appState.onlyLocalPeerHint) this.setApp({ onlyLocalPeerHint: false });
    const pskB64Url = encodeBase64Url(parsed.invite.psk);
    parsed.invite.psk.fill(0);
    this.pairingStore.set(makePairingState("connecting"));
    // Kept only after the first verification, so a wrong code never leaves a pairing behind.
    const pending = newPendingPairing({
      pskB64Url,
      urls: signalingUrlsOf(parsed.invite.mailboxes),
      startedAt: this.deps.clock.elapsedMs(),
      expiresAtElapsedMs: null,
      parentSecret: null,
      pinUntilS: parsed.invite.expiresAtEpochS,
    });
    void this.startRun({ role: "parent", pending, pairedBefore: false, monitoring: false });
  }

  // ---- monitoring --------------------------------------------------------------------------

  startMonitoring(): void {
    const mic = this.deps.talkMic;
    if (!mic || !this.needsMicrophoneCheck()) {
      this.beginMonitoring();
      return;
    }
    // Baby without the browser's microphone permission: nothing starts; the screen says why.
    void mic.query().then((state) => {
      const blocked = micBlocked(state);
      this.setApp({ microphoneNeeded: blocked });
      if (!blocked) this.beginMonitoring();
    });
  }

  /** Only a baby that starts a fresh run depends on the browser's microphone permission. */
  private needsMicrophoneCheck(): boolean {
    return this.appState.role === "baby" && this.run === null;
  }

  private beginMonitoring(): void {
    this.deps.gate.unlock().catch(() => undefined);
    const role = this.appState.role;
    if (role === null) return;
    const existing = this.run;
    if (existing) {
      // The pairing link becomes the monitoring run; the other device never sees a gap.
      existing.monitoring = true;
      this.setApp({ monitoring: true });
      return;
    }
    const stored = this.keeper.stored;
    if (!stored) return;
    this.connectedSinceStart = false;
    this.setApp({ monitoring: true });
    const pending = newPendingPairing({
      pskB64Url: stored.pskB64Url,
      urls: stored.urls,
      startedAt: this.deps.clock.elapsedMs(),
      expiresAtElapsedMs: null,
      parentSecret: stored.parentSecret,
      pinUntilS: stored.pinUntilS,
    });
    void this.startRun({ role, pending, pairedBefore: stored.pairedBefore, monitoring: true });
  }

  stopMonitoring(): void {
    this.connectedSinceStart = false;
    this.setApp({ monitoring: false });
    this.stopRun(true);
  }

  // ---- parent intents ----------------------------------------------------------------------

  setListen(mode: ListenMode): void {
    const r = this.run;
    if (!r?.driver) return;
    if (this.parentModel.setListen(mode, this.deps.clock.elapsedMs())) {
      this.talkModel.clearAfterListen();
      r.driver.input({ type: "set_listen", enabled: mode !== "off" });
    }
  }

  closeTestSheet(): void {}

  requestTestAlert(): void {
    const driver = this.run?.driver;
    if (driver && this.parentModel.state.link.phase === "connected") {
      // The test runs with the setting of this session, so it proves what the night will do.
      this.sendAlertSetting(driver);
      driver.input({ type: "request_probe" });
    } else {
      // Tested this device only: the chain runs locally with the baby device not involved.
      this.alerts.noiseAlert("new", true);
      this.updateSettingsState({ lastTestWallMs: this.deps.clock.wallMs() });
    }
  }

  /** Hands the core the setting of this session; the model shows the same one. */
  private sendAlertSetting(driver: LinkDriver): void {
    // Whatever an older build stored: a vibration-only style could leave the browser silent.
    const setting = this.alertPreset(
      this.deps.canVibrate ? "sound_and_vibration" : "screen_and_sound",
    );
    this.sessionSetting = setting;
    this.parentModel.setAlertSetting(setting);
    driver.input({ type: "set_alert_setting", ...settingToCore(setting) });
  }

  // ---- pause and alert setting: the core decides, the controller hands over --------------------

  startPause(minutes: number, undoExtended: boolean): void {
    this.run?.driver?.input({
      type: "start_pause",
      duration_ms: minutes * 60_000,
      undo_extended: undoExtended,
    });
  }

  changePause(minutes: number): void {
    this.run?.driver?.input({ type: "change_pause", duration_ms: minutes * 60_000 });
  }

  undoPause(): void {
    this.run?.driver?.input({ type: "undo_pause" });
  }

  endPause(): void {
    this.run?.driver?.input({ type: "end_pause" });
  }

  alertPreset(preset: AlertPresetUi): AlertSettingUi {
    return settingFromCore(this.deps.core.alertPresetSetting(preset));
  }

  alertDelaysMs(): number[] {
    return this.deps.core.alertDelaysMs();
  }

  customAlertSetting(vibration: ChannelPlanUi, sound: ChannelPlanUi): AlertSettingUi | null {
    const wire = settingToCore({ vibration, sound });
    const result = this.deps.core.customAlertSetting(wire.vibration, wire.sound);
    return result.ok ? settingFromCore(result.setting) : null;
  }

  alertSettingRisky(setting: AlertSettingUi): boolean {
    return this.deps.core.alertSettingRisks(settingToCore(setting));
  }

  setAdaptStartVolume(enabled: boolean): void {
    void this.adaptVolume.switchTo(enabled);
  }

  refreshAdaptStartVolume(): void {
    void this.adaptVolume.refresh();
  }

  /** The running session only; the stored default stays as it is. */
  switchSessionAlertSetting(_setting: AlertSettingUi): void {
    const driver = this.run?.driver;
    if (driver) this.sendAlertSetting(driver);
  }

  dismissRiskyChip(): void {
    this.parentModel.dismissRiskyChip();
  }

  /** The claim of a running alert (`multi-parent-pairings` 7.3); the core decides if it holds. */
  claimNoise(): void {
    const driver = this.run?.driver;
    if (!driver) return;
    this.parentModel.markClaimSent(this.deps.clock.elapsedMs());
    driver.input({ type: "claim_noise" });
  }

  acknowledgeAlarm(): void {
    this.run?.driver?.input({ type: "acknowledge_alarm" });
  }

  acknowledgePeerStopped(): void {
    const r = this.run;
    if (r?.role !== "parent") return;
    // The core decides: it stops only while the link is still `peer_stopped`, and a stale tap
    // changes nothing. The run ends when its status says stopped (`listenerFor`).
    r.ackStopPending = true;
    r.driver?.input({ type: "acknowledge_peer_stopped" });
  }

  /** OK on the places-full notice: the run ends and the device is back on Home, still paired. */
  acknowledgePlacesFull(): void {
    this.parentModel.acknowledgePlacesFull();
    this.stopMonitoring();
  }

  /** The core decides whether a place opens; a refusal changes nothing here. */
  letAnotherParentJoin(): void {
    this.run?.driver?.input({ type: "request_rejoin" });
  }

  requestSilenceBaby(): void {
    const driver = this.run?.driver;
    if (!driver) return;
    this.parentModel.requestSilence(this.deps.clock.elapsedMs());
    driver.input({ type: "request_quiet" });
  }

  keepTrying(): void {
    this.parentModel.keepTrying();
    this.run?.driver?.input({ type: "keep_trying" });
  }

  tryReconnectNow(): void {
    this.run?.driver?.input({ type: "network_available" });
  }

  dismissMissedEvents(): void {
    this.parentModel.dismissMissed();
  }

  dismissRestored(): void {
    this.parentModel.dismissRestored();
  }

  retryKeepAwake(): void {
    this.page.retryKeepAwake();
  }

  dismissAwayReport(): void {
    this.page.dismissAway();
  }

  reportTestResult(heardAndFelt: boolean): void {
    if (heardAndFelt) this.updateSettingsState({ lastTestWallMs: this.deps.clock.wallMs() });
  }

  // ---- talk-back (parent) ------------------------------------------------------------------

  setTalk(pressed: boolean): void {
    this.talkControls.setTalk(pressed);
  }

  interruptTalk(): void {
    this.talkControls.interrupt();
  }

  requestTalkPermission(): void {
    this.talkControls.requestPermission();
  }

  talkPermissionResult(granted: boolean): void {
    this.talkControls.permissionResult(granted);
  }

  dismissTalkPermission(): void {
    this.talkControls.dismissPermission();
  }

  keepBluetooth(): void {
    // Deliberate no-op: the browser never raises the Bluetooth readiness warning.
  }

  dismissTalkCoach(): void {
    this.updateSettingsState({ talkCoachSeen: true });
  }

  // ---- talk-back (baby) --------------------------------------------------------------------

  // ---- connection alarm tone (parent) --------------------------------------------------------

  previewAlarmTone(id: string): void {
    // The click is the gesture that unlocks the sound; nothing plays when the browser refuses.
    void this.deps.gate.unlock().then(() => this.deps.tones?.preview(id));
  }

  testAlarmTone(id: string): void {
    void this.deps.gate.unlock().then(() => this.deps.tones?.test(id));
  }

  stopAlarmTone(): void {
    this.deps.tones?.stopDemo();
  }

  playTalkChimeSample(): void {
    this.deps.gate.unlock().catch(() => undefined);
    const level = snapTalkVolume(this.settingsState.talkVolumePct);
    this.run?.driver?.media((m) => m.playTalkChime(level, () => undefined));
  }

  talkSettingsOpened(): void {
    this.run?.driver?.input({ type: "talk_settings_opened" });
  }

  /**
   * The noise gate of the settings; a threshold below the core's lowest is raised to it (the
   * core's own constant, no copy).
   */
  private noiseGateOf(s: SettingsState): NoiseGate {
    const threshold = Math.min(1, Math.max(this.deps.core.minNoiseThreshold(), s.threshold));
    return { threshold, hold_ms: s.holdSeconds * 1000 };
  }

  private sendTalkSettings(): void {
    const driver = this.run?.driver;
    if (!driver || this.run?.role !== "baby") return;
    const { talkBackEnabled: enabled, talkVolumePct, talkChime: chime } = this.settingsState;
    driver.input({ type: "set_talk_back", enabled, level: snapTalkVolume(talkVolumePct), chime });
  }

  /**
   * The browser suspended or resumed this device's audio. A suspended baby cannot play a talk, so
   * the core reports `muted` and the black screen shows how to turn sound back on.
   */
  private onSoundState(unlocked: boolean): void {
    const r = this.run;
    if (r?.role !== "baby") return;
    this.webTalkStore.update((w) => ({ ...w, soundSuspended: !unlocked }));
    r.driver?.input({ type: "set_talk_muted", muted: !unlocked });
  }

  // ---- baby intents ------------------------------------------------------------------------

  setKioskLocked(locked: boolean): void {
    this.babyModel.setKioskLocked(locked);
  }

  dismissQuietSend(): void {
    this.babyModel.dismissQuietSend();
  }

  dismissSilenceRestoredNotice(): void {
    this.babyModel.setSilenceRestoredNotice(false);
  }

  // ---- runs --------------------------------------------------------------------------------

  private async startRun(start: RunStart): Promise<void> {
    const run = this.openRun(start);
    let media: MediaEngine;
    try {
      media = await this.deps.createMedia(run.role, userTurnServers(this.turn));
    } catch (e) {
      if (this.run === run) this.onMediaFailed(run, e instanceof DOMException ? e : null);
      return;
    }
    if (this.run !== run) {
      // Cancelled while the browser asked for the microphone.
      media.release();
      return;
    }
    const driver = this.createDriver(run, start, media);
    run.driver = driver;
    this.deps.network.start(() => driver.input({ type: "network_available" }));
    driver.start();
    if (run.role === "baby") this.initBabyRun(driver);
    else this.initParentRun(run, driver);
  }

  /** Replaces the current run with a new one and resets everything the models kept of the last. */
  private openRun(start: RunStart): Run {
    const { role, pending, monitoring } = start;
    this.stopRun(false);
    if (role === "baby") this.admission?.use(pending.pskB64Url);
    const run: Run = {
      id: ++this.runCounter,
      role,
      pending: monitoring ? null : pending,
      monitoring,
      driver: null,
    };
    this.run = run;
    this.parentModel.reset();
    if (role === "parent") this.parentModel.beginRun(this.deps.clock.elapsedMs());
    this.babyModel.reset();
    // A charger that is plugged in when the run starts counts as seen.
    if (role === "baby") this.babyModel.noteCharging(this.lastBattery?.charging ?? null);
    this.talkModel.reset();
    this.babyTalkModel.reset();
    this.webTalkStore.update((w) => ({ ...w, soundSuspended: false }));
    return run;
  }

  private createDriver(run: Run, start: RunStart, media: MediaEngine): LinkDriver {
    const { role, pending, pairedBefore } = start;
    const settings = this.settingsState;
    // A browser cannot silence its device; the parent then sees "unknown", never a promise.
    const deviceStatus = role === "baby" ? (this.deps.deviceStatus ?? (() => ({}))) : undefined;
    return new LinkDriver({
      config: buildLinkConfig(this.configSource(), {
        role,
        pending,
        pairedBefore,
        connectedSinceStart: this.connectedSinceStart,
        settings,
      }),
      core: this.deps.core,
      signaling: this.deps.signaling,
      media,
      clock: this.deps.clock,
      timers: this.deps.timers,
      listener: createRunListener(this.runHost, run),
      entropy: this.deps.entropy(),
      mailboxAllowed: this.mailboxAllowed,
      lanAddress: role === "baby" ? this.deps.lanAddress : undefined,
      lanCandidates: role === "parent" ? this.deps.lanCandidates : undefined,
      deviceStatus,
      applyQuiet: deviceStatus,
      ambient:
        role === "parent" ? this.deps.ambient?.(() => this.adaptVolume.permission()) : undefined,
      onConnectionPath:
        role === "parent" ? (path) => this.parentModel.setConnectionPath(path) : undefined,
      onConnectedOnce: () => {
        this.connectedSinceStart = true;
      },
      onResumeCleared: () => {
        this.connectedSinceStart = false;
      },
    });
  }

  private initBabyRun(driver: LinkDriver): void {
    // A browser captures raw (no echo cancellation), which the playback check needs; the
    // settings are this page's; a suspended audio context cannot play a talk.
    driver.input({ type: "set_raw_capture", raw: true });
    this.sendTalkSettings();
    this.webTalkStore.update((w) => ({ ...w, soundSuspended: !this.deps.gate.unlocked }));
    driver.input({ type: "set_talk_muted", muted: !this.deps.gate.unlocked });
  }

  private initParentRun(run: Run, driver: LinkDriver): void {
    this.talkControls.refreshPermission(run);
    driver.media((m) => m.setPlaybackGainPct(this.settingsState.alertGainPct));
    // Every run starts with the default; a switch of an earlier session does not carry over.
    this.sessionSetting = null;
    this.sendAlertSetting(driver);
    this.sendSoftAlert(driver);
    this.adaptVolume.send(driver);
  }

  /** The soft alert setting of this device; the core decides what the window does. */
  private sendSoftAlert(driver: LinkDriver): void {
    const { softAlertEnabled, softAlertWindowMin } = this.settingsState;
    driver.input({
      type: "set_soft_alert",
      enabled: softAlertEnabled,
      window_ms: softAlertWindowMin * 60_000,
    });
  }

  private onMediaFailed(run: Run, error: DOMException | null): void {
    this.run = null;
    this.alerts.clear();
    if (run.role === "baby") {
      this.babyModel.fail(micFailureKey(error));
    }
    if (run.pending) {
      // The detail (microphone) is on the baby state; pairing only learns that it cannot go on.
      this.pairingStore.set(makePairingState("failed", { error: "unreachable" }));
    }
  }

  private stopRun(userStop: boolean): void {
    const r = this.run;
    if (!r) return;
    this.run = null;
    this.admission?.release();
    this.deps.network.stop();
    if (userStop) r.driver?.stop();
    else r.driver?.abort();
    this.parentModel.reset();
    this.babyModel.reset();
    this.talkModel.reset();
    this.babyTalkModel.reset();
    this.alerts.clear();
  }

  private endPendingRun(r: Run): void {
    if (this.run !== r) return;
    this.run = null;
    this.admission?.release();
    this.deps.network.stop();
    r.driver?.stop();
    this.parentModel.reset();
    this.babyModel.reset();
    this.talkModel.reset();
    this.babyTalkModel.reset();
  }

  private configSource(): LinkConfigSource {
    return {
      randomBytes: (length) => this.deps.randomBytes(length),
      noiseGate: (settings) => this.noiseGateOf(settings),
      withOnlyLocal: (mailboxes) => this.withOnlyLocal(mailboxes),
      mailboxAllowed: this.mailboxAllowed,
      deviceName: () => this.settingsState.deviceName,
      allowDevLoopback: this.deps.allowDevLoopback ?? false,
      projectHost: this.deps.projectServer?.host ?? null,
    };
  }

  /**
   * The mailboxes of a NEW pairing (baby only): the advanced list when set, else the project server
   * when the build offers it and "Only same Wi-Fi or my own server" is off, else the deployment's
   * own `/signaling`. Existing records never consult this.
   */
  private newPairingUrls(): string[] {
    const s = this.settingsState;
    if (s.signalingUrls.length > 0) return s.signalingUrls;
    const project = this.deps.projectServer;
    if (project?.enabled && !s.onlyLocal) return [project.mailboxUrl];
    return this.deps.defaultMailboxUrls();
  }

  /**
   * The ONE place where "Only same Wi-Fi or my own server" (`SettingsState.onlyLocal`) filters the
   * project server out of a mailbox set (a new invite, an invite received here); the core owns the
   * rule. Without a project server (a build or test that has none) there is nothing to drop.
   */
  private withOnlyLocal(mailboxes: InviteMailbox[]): InviteMailbox[] {
    const project = this.deps.projectServer;
    if (!this.settingsState.onlyLocal || !project) return mailboxes;
    const kept = this.deps.core.filterOnlyLocal(mailboxes, project.host);
    // The other device named the project server and this one will not use it: say so once.
    if (this.appState.role === "parent" && kept.length < mailboxes.length) {
      this.setApp({ onlyLocalPeerHint: true });
    }
    return kept;
  }

  // ---- state -------------------------------------------------------------------------------

  private setApp(patch: Partial<AppState>): void {
    const becamePaired = patch.paired === true && !this.appState.paired;
    if (becamePaired) this.pairedRole = this.appState.role;
    if (becamePaired || patch.monitoring === true) this.lastUsedDay = localEpochDay();
    const merged = { ...this.appState, ...patch };
    this.appState = { ...merged, ...this.connectionFields(merged) };
    this.appStore.set(this.appState);
    if (patch.monitoring !== undefined) this.page.setMonitoring(patch.monitoring);
    if (becamePaired || "peerName" in patch || patch.monitoring === true) this.persistRemembered();
  }

  /**
   * What the connection row reads: the one in-memory pairing for its role, and today's date taken
   * afresh on every change so "Used today" is right when the page stays open past midnight.
   */
  private connectionFields(
    app: AppState,
  ): Pick<AppState, "connections" | "parentConnections" | "babyConnections" | "todayEpochDay"> {
    const role = app.paired ? this.pairedRole : null;
    const one: ConnectionUi[] =
      role === null
        ? []
        : [
            {
              id: WEB_CONNECTION_ID,
              name: app.peerName,
              isDefault: false,
              selected: true,
              lastUsedDay: this.lastUsedDay,
              connected: false,
            },
          ];
    return {
      connections: role === app.role ? one : [],
      parentConnections: role === "parent" ? one : [],
      babyConnections: role === "baby" ? one : [],
      todayEpochDay: localEpochDay(),
    };
  }

  private updateSettingsState(patch: Partial<SettingsState>): void {
    this.settingsState = { ...this.settingsState, ...patch };
    this.settingsStore.set(this.settingsState);
  }
}

/** The user-entered TURN entry as the browser takes it; the credentials stay in this array. */
function userTurnServers(turn: TurnEntry | null): RTCIceServer[] {
  if (turn === null) return [];
  const entry: IceServer = { urls: [turn.url] };
  if (turn.username !== "") entry.username = turn.username;
  if (turn.password !== "") entry.credential = turn.password;
  return [toRtcIceServer(entry)];
}
