import { loadCoreNode } from "@guardedsleep/core-wasm/node";
import type { CoreApi } from "@guardedsleep/core-wasm";
import { writable, type Writable } from "svelte/store";
import { settingFromCore, settingToCore } from "../platform/alert-setting-wire";
import type { AppController } from "./controller";
import { ScanError, type CodeScanner, type ScanFailure } from "./scanner";
import {
  defaultAppState,
  defaultBabyMonitor,
  defaultParentMonitor,
  defaultWebTalk,
  defaultSettings,
  makePairingState,
  type AlarmTonePlayback,
  type AppState,
  type BabyMonitorState,
  type DeviceBattery,
  type PageGuardState,
  type PairingState,
  type ParentMonitorState,
  type WebTalkState,
  type SettingsState,
} from "./models";
import { SMART_HOME_UNAVAILABLE } from "./smart-home";
import { resolveTurnSave, turnSettings, type TurnEntry } from "./turn";

/** A controller whose state tests and screenshots set directly, and whose calls are recorded. */
export interface FakeController extends AppController {
  readonly app: Writable<AppState>;
  readonly settings: Writable<SettingsState>;
  readonly parent: Writable<ParentMonitorState>;
  readonly baby: Writable<BabyMonitorState>;
  readonly pairing: Writable<PairingState | null>;
  readonly soundUnlocked: Writable<boolean>;
  readonly deviceBattery: Writable<DeviceBattery | null>;
  readonly pageGuard: Writable<PageGuardState>;
  readonly webTalk: Writable<WebTalkState>;
  readonly alarmTonePlayback: Writable<AlarmTonePlayback>;
  readonly flashLit: Writable<boolean>;
  readonly lanAddress: Writable<string | null>;
  /** Every action call as `[method, ...args]`, oldest first. */
  readonly calls: Array<[string, ...unknown[]]>;
}

type Stores = Pick<
  FakeController,
  | "app"
  | "settings"
  | "parent"
  | "baby"
  | "pairing"
  | "soundUnlocked"
  | "deviceBattery"
  | "pageGuard"
  | "webTalk"
  | "alarmTonePlayback"
  | "flashLit"
  | "lanAddress"
>;

/** The core's default Quiet and its "+10 min", only so the banner can be seen in tests. */
const FAKE_QUIET_MS = 600_000;
const FAKE_QUIET_CAP_MS = 1_800_000;

let core: CoreApi | null = null;
/** The real core for the pure questions (presets, delays, risk); loaded once, tests only. */
const testCore = (): CoreApi => (core ??= loadCoreNode());

/** Records one action call as `[method, ...args]`. */
type Log = (name: string, ...args: unknown[]) => void;

/** An action that only records its call. */
const stub =
  (log: Log, name: string) =>
  (...args: unknown[]): void => {
    log(name, ...args);
  };

/** Role, onboarding, start and stop, saved connections. */
function appActions({ app, soundUnlocked }: Stores, log: Log) {
  return {
    chooseRole(role) {
      log("chooseRole", role);
      app.update((s) => ({ ...s, role, lastRole: role }));
    },
    startConnection: stub(log, "startConnection"),
    setUpNewDevices: stub(log, "setUpNewDevices"),
    setDefaultRole(role) {
      log("setDefaultRole", role);
      app.update((s) => ({ ...s, defaultRole: role }));
    },
    runDeviceCheck: stub(log, "runDeviceCheck"),
    selectConnection: stub(log, "selectConnection"),
    renameConnection(role, id, name) {
      log("renameConnection", role, id, name);
      return false;
    },
    setDefaultConnection: stub(log, "setDefaultConnection"),
    clearDefaultConnection: stub(log, "clearDefaultConnection"),
    setConnectionManager: stub(log, "setConnectionManager"),
    chooseAnotherConnection: stub(log, "chooseAnotherConnection"),
    forgetConnection: stub(log, "forgetConnection"),
    forgetAll() {
      log("forgetAll");
      return false;
    },
    completeOnboarding() {
      log("completeOnboarding");
      app.update((s) => ({ ...s, onboardingDone: true }));
    },
    completePermissionsIntro() {
      log("completePermissionsIntro");
      app.update((s) => ({ ...s, onboardingDone: true, permissionsIntroDone: true }));
    },
    allowMicrophone: stub(log, "allowMicrophone"),
    startMonitoring() {
      log("startMonitoring");
      app.update((s) => ({ ...s, monitoring: true }));
    },
    keepTrying: stub(log, "keepTrying"),
    stopMonitoring() {
      log("stopMonitoring");
      app.update((s) => ({ ...s, monitoring: false }));
    },
    forgetPairing() {
      log("forgetPairing");
      app.update((s) => ({ ...s, paired: false, peerName: null, monitoring: false }));
    },
    unlockSound() {
      log("unlockSound");
      soundUnlocked.set(true);
    },
  } satisfies Partial<AppController>;
}

/** The pairing screens. */
function pairingActions({ pairing }: Stores, log: Log) {
  return {
    startPairing() {
      log("startPairing");
      pairing.set(makePairingState("showing_code"));
    },
    cancelPairing() {
      log("cancelPairing");
      pairing.set(null);
    },
    submitPairingCode: stub(log, "submitPairingCode"),
    refreshPairingCode: stub(log, "refreshPairingCode"),
  } satisfies Partial<AppController>;
}

/** Settings updates and the user's TURN entry (kept here as the real controller keeps it). */
function settingsActions({ settings }: Stores, log: Log) {
  let turn: TurnEntry | null = null;
  return {
    updateSettings(transform) {
      log("updateSettings");
      settings.update((s) => ({ ...transform(s), ...turnSettings(turn) }));
    },
    setTurnServer(url, username, password) {
      log("setTurnServer", url, username);
      const { result, entry } = resolveTurnSave(turn, url, username, password);
      turn = entry;
      settings.update((s) => ({ ...s, ...turnSettings(turn) }));
      return result;
    },
    clearTurnServer() {
      log("clearTurnServer");
      turn = null;
      settings.update((s) => ({ ...s, ...turnSettings(null) }));
    },
    ...smartHomeActions(log),
  } satisfies Partial<AppController>;
}

/** Smart home outputs are Android-only (`alert-outputs`): recorded, never stored. */
function smartHomeActions(log: Log) {
  return {
    saveWebhookOutput(url) {
      log("saveWebhookOutput", url);
      return Promise.resolve(SMART_HOME_UNAVAILABLE);
    },
    saveMqttOutput(entry) {
      log("saveMqttOutput", entry.host);
      return Promise.resolve(SMART_HOME_UNAVAILABLE);
    },
    clearSmartHomeOutput: stub(log, "clearSmartHomeOutput"),
    sendSmartHomeTestEvent() {
      log("sendSmartHomeTestEvent");
      return Promise.resolve([]);
    },
    trustSmartHomeCertificate: stub(log, "trustSmartHomeCertificate"),
  } satisfies Partial<AppController>;
}

/** The alert presets: the fake asks the real core, never a table. */
function alertPresetActions() {
  return {
    alertPreset(preset) {
      return settingFromCore(testCore().alertPresetSetting(preset));
    },
    alertDelaysMs() {
      return testCore().alertDelaysMs();
    },
    customAlertSetting(vibration, sound) {
      const wire = settingToCore({ vibration, sound });
      const result = testCore().customAlertSetting(wire.vibration, wire.sound);
      return result.ok ? settingFromCore(result.setting) : null;
    },
    alertSettingRisky(setting) {
      return testCore().alertSettingRisks(settingToCore(setting));
    },
  } satisfies Partial<AppController>;
}

/** The places notices and "Manage places" (Android only, `parent-manager-role`): web intents only record. */
function manageActions(log: Log) {
  return {
    acknowledgePlacesFull: stub(log, "acknowledgePlacesFull"),
    acknowledgeRemoved: stub(log, "acknowledgeRemoved"),
    letAnotherParentJoin: stub(log, "letAnotherParentJoin"),
    requestManagePlaces: stub(log, "requestManagePlaces"),
    requestInvite: stub(log, "requestInvite"),
    cancelInvite: stub(log, "cancelInvite"),
    confirmInvite: stub(log, "confirmInvite"),
    addParentDevice: stub(log, "addParentDevice"),
    answerBabyInvite: stub(log, "answerBabyInvite"),
    cancelBabyInvite: stub(log, "cancelBabyInvite"),
    babyInviteInFront: stub(log, "babyInviteInFront"),
    removeParentDevice: stub(log, "removeParentDevice"),
    acknowledgeRemovalNotice: stub(log, "acknowledgeRemovalNotice"),
  } satisfies Partial<AppController>;
}

/** The Quiet pause of the fake parent: start, extend, end. */
function pauseActions(parent: Stores["parent"], log: Log) {
  return {
    startPause() {
      log("startPause");
      parent.update((s) =>
        s.pause
          ? s
          : { ...s, pause: { untilWallMs: Date.now() + FAKE_QUIET_MS }, pauseEndedByTap: false },
      );
    },
    extendPause() {
      log("extendPause");
      const now = Date.now();
      parent.update((s) =>
        s.pause
          ? {
              ...s,
              pause: {
                untilWallMs: Math.min(s.pause.untilWallMs + FAKE_QUIET_MS, now + FAKE_QUIET_CAP_MS),
              },
            }
          : s,
      );
    },
    endPause() {
      log("endPause");
      parent.update((s) => ({
        ...s,
        pause: null,
        pauseEndedNoteUntilWallMs: Date.now() + 10_000,
        pauseEndedByTap: true,
      }));
    },
  } satisfies Partial<AppController>;
}

function parentStubs(log: Log) {
  return {
    acknowledgeAlarm: stub(log, "acknowledgeAlarm"),
    alertsOn: stub(log, "alertsOn"),
    requestSilenceBaby: stub(log, "requestSilenceBaby"),
    tryReconnectNow: stub(log, "tryReconnectNow"),
  };
}

/** The parent monitor: listen, pause, alerts, restored and missed notices, the page guard. */
function parentActions({ parent, pageGuard }: Stores, log: Log) {
  return {
    ...alertPresetActions(),
    setListen(mode) {
      log("setListen", mode);
      parent.update((s) => ({
        ...s,
        listen: mode,
        listenUntilElapsedMs: mode === "off" ? null : s.listenUntilElapsedMs,
      }));
    },
    extendListen: stub(log, "extendListen"),
    requestTestAlert: stub(log, "requestTestAlert"),
    closeTestSheet: stub(log, "closeTestSheet"),
    ...pauseActions(parent, log),
    switchSessionAlertSetting(setting) {
      log("switchSessionAlertSetting", setting);
      parent.update((s) => ({ ...s, alertSetting: setting }));
    },
    dismissRiskyChip() {
      log("dismissRiskyChip");
      parent.update((s) => ({ ...s, riskyChipDismissed: true }));
    },
    ...parentStubs(log),
    dismissMissedEvents() {
      log("dismissMissedEvents");
      parent.update((s) => ({ ...s, missed: null }));
    },
    dismissRestored() {
      log("dismissRestored");
      parent.update((s) => ({ ...s, restoredAfterMs: null, missed: null }));
    },
    acknowledgePeerStopped: stub(log, "acknowledgePeerStopped"),
    ...manageActions(log),
    retryKeepAwake: stub(log, "retryKeepAwake"),
    dismissAwayReport() {
      log("dismissAwayReport");
      pageGuard.update((s) => ({ ...s, away: null }));
    },
    reportTestResult: stub(log, "reportTestResult"),
  } satisfies Partial<AppController>;
}

/** The baby monitor: kiosk lock and notices. */
function babyActions({ baby }: Stores, log: Log) {
  return {
    setKioskLocked(locked) {
      log("setKioskLocked", locked);
      baby.update((s) => ({ ...s, kioskLocked: locked }));
    },
    dismissQuietSend() {
      log("dismissQuietSend");
      baby.update((s) => ({ ...s, quietSendMegabytes: null }));
    },
    dismissSilenceRestoredNotice() {
      log("dismissSilenceRestoredNotice");
      baby.update((s) => ({ ...s, silenceRestoredNotice: false }));
    },
  } satisfies Partial<AppController>;
}

/** Talk-back, its microphone permission and the alarm tone picker. */
function talkActions({ parent, settings, alarmTonePlayback }: Stores, log: Log) {
  return {
    setTalk: stub(log, "setTalk"),
    interruptTalk: stub(log, "interruptTalk"),
    talkPermissionResult(granted) {
      log("talkPermissionResult", granted);
      parent.update((s) => ({ ...s, talkPermission: granted ? "just_granted" : "refused" }));
    },
    requestTalkPermission() {
      log("requestTalkPermission");
      parent.update((s) => ({ ...s, talkPermission: "just_granted" }));
    },
    setAdaptStartVolume(enabled) {
      log("setAdaptStartVolume", enabled);
      settings.update((s) => ({ ...s, adaptStartVolume: enabled }));
    },
    refreshAdaptStartVolume: stub(log, "refreshAdaptStartVolume"),
    setRememberBrowser(on) {
      log("setRememberBrowser", on);
      settings.update((s) => ({ ...s, rememberBrowser: on ? "on" : "off" }));
    },
    dismissTalkPermission() {
      log("dismissTalkPermission");
      parent.update((s) => ({ ...s, talkPermission: "none" }));
    },
    keepBluetooth: stub(log, "keepBluetooth"),
    dismissTalkCoach() {
      log("dismissTalkCoach");
      settings.update((s) => ({ ...s, talkCoachSeen: true }));
    },
    previewAlarmTone(id) {
      log("previewAlarmTone", id);
      alarmTonePlayback.set({ kind: "preview", id });
    },
    testAlarmTone(id) {
      log("testAlarmTone", id);
      alarmTonePlayback.set({ kind: "test", id });
    },
    stopAlarmTone() {
      log("stopAlarmTone");
      alarmTonePlayback.set({ kind: "idle" });
    },
    playTalkChimeSample: stub(log, "playTalkChimeSample"),
    talkSettingsOpened: stub(log, "talkSettingsOpened"),
  } satisfies Partial<AppController>;
}

/**
 * In-memory controller with the state transitions that need no platform: choosing a role,
 * starting and stopping monitoring, settings updates, pause. Everything else only records the
 * call. The real controller (group 4) replaces it behind the same interface.
 */
export function createFakeController(): FakeController {
  const stores: Stores = {
    app: writable(defaultAppState()),
    settings: writable(defaultSettings()),
    parent: writable(defaultParentMonitor()),
    baby: writable(defaultBabyMonitor()),
    pairing: writable<PairingState | null>(null),
    soundUnlocked: writable(false),
    deviceBattery: writable<DeviceBattery | null>(null),
    pageGuard: writable<PageGuardState>({ wakeLock: "off", hidden: false, away: null }),
    webTalk: writable(defaultWebTalk()),
    alarmTonePlayback: writable<AlarmTonePlayback>({ kind: "idle" }),
    flashLit: writable(false),
    lanAddress: writable<string | null>(null),
  };
  const calls: Array<[string, ...unknown[]]> = [];
  const log: Log = (name, ...args) => {
    calls.push([name, ...args]);
  };
  return {
    ...stores,
    calls,
    localMode: false,
    localOrigin: null,
    ...appActions(stores, log),
    ...pairingActions(stores, log),
    ...settingsActions(stores, log),
    ...parentActions(stores, log),
    ...babyActions(stores, log),
    ...talkActions(stores, log),
    requestNoiseGate: (gate) => log("requestNoiseGate", gate),
    undoNoiseGate: stub(log, "undoNoiseGate"),
    gateWarning: () => "none",
    resetAllParents: stub(log, "resetAllParents"),
  };
}

/** A scanner whose camera tests drive: `emit` reads a code, `failNext` makes the next start fail. */
export interface FakeScanner extends CodeScanner {
  readonly started: HTMLVideoElement[];
  stops: number;
  emit(text: string): void;
  failNext(kind: ScanFailure): void;
}

export function createFakeScanner(): FakeScanner {
  let handler: ((text: string) => void) | null = null;
  let failure: ScanFailure | null = null;
  const fake: FakeScanner = {
    started: [],
    stops: 0,
    start(video, onCode) {
      if (failure !== null) {
        const kind = failure;
        failure = null;
        return Promise.reject(new ScanError(kind));
      }
      fake.started.push(video);
      handler = onCode;
      return Promise.resolve();
    },
    stop() {
      fake.stops++;
      handler = null;
    },
    emit(text) {
      const h = handler;
      handler = null;
      h?.(text);
    },
    failNext(kind) {
      failure = kind;
    },
  };
  return fake;
}
