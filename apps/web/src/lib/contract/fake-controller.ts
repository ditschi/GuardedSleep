import { writable, type Writable } from "svelte/store";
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
>;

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
    chooseAnotherConnection: stub(log, "chooseAnotherConnection"),
    forgetConnection: stub(log, "forgetConnection"),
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
    dismissCoach() {
      log("dismissCoach");
      app.update((s) => ({ ...s, coachPending: false }));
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
  } satisfies Partial<AppController>;
}

/** The parent monitor: listen, snooze, alerts, restored and missed notices, the page guard. */
function parentActions({ parent, pageGuard }: Stores, log: Log) {
  return {
    setListen(mode) {
      log("setListen", mode);
      parent.update((s) => ({ ...s, listen: mode }));
    },
    requestTestAlert: stub(log, "requestTestAlert"),
    snooze(minutes) {
      log("snooze", minutes);
      parent.update((s) => ({ ...s, snoozedUntilWallMs: Date.now() + minutes * 60_000 }));
    },
    cancelSnooze() {
      log("cancelSnooze");
      parent.update((s) => ({ ...s, snoozedUntilWallMs: null }));
    },
    startPause(minutes, undoExtended) {
      log("startPause", minutes, undoExtended);
      throw new Error("not implemented: rework-noise-alerting 6.2");
    },
    changePause: stub(log, "changePause"),
    undoPause: stub(log, "undoPause"),
    endPause: stub(log, "endPause"),
    alertPreset() {
      throw new Error("not implemented: rework-noise-alerting 6.2");
    },
    alertDelaysMs() {
      throw new Error("not implemented: rework-noise-alerting 6.2");
    },
    customAlertSetting() {
      throw new Error("not implemented: rework-noise-alerting 6.2");
    },
    alertSettingRisky() {
      throw new Error("not implemented: rework-noise-alerting 6.2");
    },
    switchSessionAlertSetting: stub(log, "switchSessionAlertSetting"),
    acknowledgeAlarm: stub(log, "acknowledgeAlarm"),
    stopAlertSound() {
      log("stopAlertSound");
      parent.update((s) => ({ ...s, noiseAlertActive: false }));
    },
    requestSilenceBaby: stub(log, "requestSilenceBaby"),
    tryReconnectNow: stub(log, "tryReconnectNow"),
    dismissMissedEvents() {
      log("dismissMissedEvents");
      parent.update((s) => ({ ...s, missed: null }));
    },
    dismissRestored() {
      log("dismissRestored");
      parent.update((s) => ({ ...s, restoredAfterMs: null, missed: null }));
    },
    acknowledgePeerStopped() {
      log("acknowledgePeerStopped");
    },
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
    dismissTalkPermission() {
      log("dismissTalkPermission");
      parent.update((s) => ({ ...s, talkPermission: "none" }));
    },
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
 * starting and stopping monitoring, settings updates, snooze. Everything else only records the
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
  };
  const calls: Array<[string, ...unknown[]]> = [];
  const log: Log = (name, ...args) => {
    calls.push([name, ...args]);
  };
  return {
    ...stores,
    calls,
    ...appActions(stores, log),
    ...pairingActions(stores, log),
    ...settingsActions(stores, log),
    ...parentActions(stores, log),
    ...babyActions(stores, log),
    ...talkActions(stores, log),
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
