import type { Readable } from "svelte/store";
import type {
  AlertPresetUi,
  AlertSettingUi,
  GateWarningUi,
  NoiseGate,
  ChannelPlanUi,
  AlarmTonePlayback,
  AppState,
  BabyMonitorState,
  DeviceBattery,
  ListenMode,
  MqttEntry,
  PageGuardState,
  PairingState,
  ParentMonitorState,
  Role,
  SettingsState,
  WebTalkState,
} from "./models";
import type { SmartHomeSaveResult, SmartHomeTarget, SmartHomeTestOutcome } from "./smart-home";
import type { TurnSaveResult } from "./turn";

/**
 * What the screens read and call; the platform layer implements it. The state is a set of stores
 * (the web counterpart of the `StateFlow`s in `AppController` of UiContract.kt); the actions are
 * the same methods. The UI imports this interface and the models, nothing from the core bindings.
 */
export interface AppController {
  readonly app: Readable<AppState>;
  readonly settings: Readable<SettingsState>;
  readonly parent: Readable<ParentMonitorState>;
  readonly baby: Readable<BabyMonitorState>;
  readonly pairing: Readable<PairingState | null>;
  /**
   * Web only (no counterpart in UiContract.kt): browsers keep audio locked until a user gesture.
   * False until `unlockSound()` ran from one; alerts and baby audio are silent before.
   */
  readonly soundUnlocked: Readable<boolean>;
  /**
   * Web only: this device's battery from the Battery API, null where the browser has none
   * (Firefox, Safari). The baby device also reports it to the parent.
   */
  readonly deviceBattery: Readable<DeviceBattery | null>;
  /**
   * Web only: wake lock, page visibility and away reports while monitoring (a browser can pause
   * or freeze a page that is not in front; the screens warn about it).
   */
  readonly pageGuard: Readable<PageGuardState>;
  /**
   * Web only: the page is served by the local PC binary on loopback (local PC mode). A parent unit
   * here is a laptop, so its screen runs the alarm-safety checks before it says monitoring started
   * (`offline-lan`, "Alarm safety on a laptop parent"). Fixed for the life of the page.
   */
  readonly localMode: boolean;
  /**
   * Web only: the page's origin in local PC mode (the origin the browser's microphone permission
   * belongs to), null elsewhere.
   */
  readonly localOrigin: string | null;
  /**
   * Web only: the PC's own LAN address as `host:port` (what the local binary reports), for the
   * hidden Advanced diagnostic row; null outside local mode or while there is none. The invite
   * carries the address itself; this is only a readout for a human.
   */
  readonly lanAddress: Readable<string | null>;

  /**
   * Web only: what the browser adds to talk-back (no microphone support here, audio suspended on
   * the baby device); the talk models themselves are in `parent` and `baby`.
   */
  readonly webTalk: Readable<WebTalkState>;

  /** Parent: what the alarm tone picker plays now (`add-connection-alarm-tone`). */
  readonly alarmTonePlayback: Readable<AlarmTonePlayback>;

  /** Android: the screen flash is lit now. The browser has no flash, so it is always false. */
  readonly flashLit: Readable<boolean>;

  /** The first-start choice: sets the session role without touching the start mode. */
  chooseRole(role: Role): void;
  /**
   * Home "Start" on a saved connection of `role`: runs the session as that role and starts
   * monitoring. A no-op while monitoring or for an unknown id (the web has no saved connections).
   */
  startConnection(role: Role, id: string): void;
  /** Home "Set up new devices" of `role`: sets the role and opens its pairing; no-op while monitoring. */
  setUpNewDevices(role: Role): void;
  /**
   * Baby: runs the device check in the background; the result lands in `AppState`. A result
   * younger than a minute is reused unless `force` ("Check again").
   */
  runDeviceCheck(force?: boolean): void;
  /** Sets the start mode: a role, or null for "Ask every time". */
  setDefaultRole(role: Role | null): void;
  /** Named connections (`multi-parent-pairings`): picks the connection of this session. */
  selectConnection(id: string): void;
  /** Renames a connection; false when the name is not 1 to 30 characters. */
  renameConnection(role: Role, id: string, name: string): boolean;
  setDefaultConnection(role: Role, id: string): void;
  clearDefaultConnection(role: Role): void;
  /** Baby: lets a parent device manage this one; a no-op on the web (single parent, no manager). */
  setConnectionManager(role: Role, id: string, enabled: boolean): void;
  chooseAnotherConnection(): void;
  /** Forgets exactly one connection; monitoring stops first when it is the one in use. */
  forgetConnection(role: Role, id: string): void;
  /** Forgets every connection; false (nothing deleted) while a session is active. */
  forgetAll(): boolean;
  completeOnboarding(): void;
  /** Android's first-start permission screen is left; a no-op marker on the web. */
  completePermissionsIntro(): void;
  startPairing(): void;
  /** Baby (web only): the permission step of the microphone gate; asks the browser once. */
  allowMicrophone(): void;
  cancelPairing(): void;
  /** Parent: decoded QR text or pasted code. */
  submitPairingCode(payload: string): void;
  refreshPairingCode(): void;
  startMonitoring(): void;
  stopMonitoring(): void;
  /** Parent: "Keep trying" on the not-connected question; the core restarts the chain. */
  keepTrying(): void;
  forgetPairing(): void;
  /** `turnUrl`, `turnUsername` and `turnPasswordSaved` change only through `setTurnServer`. */
  updateSettings(transform: (settings: SettingsState) => SettingsState): void;
  /**
   * Web: memory only, used as an ICE server for every new attempt. An empty URL clears the entry;
   * an empty password keeps the saved one when URL and user name are unchanged.
   */
  setTurnServer(url: string, username: string, password: string): TurnSaveResult;
  clearTurnServer(): void;
  /**
   * Smart home outputs are Android-only (`alert-outputs`): the web implementations do nothing and
   * store nothing; the screen is never shown here (`SmartHomeUi.available` is false).
   */
  saveWebhookOutput(url: string, confirmedHost?: string): Promise<SmartHomeSaveResult>;
  saveMqttOutput(entry: MqttEntry, confirmedHost?: string): Promise<SmartHomeSaveResult>;
  clearSmartHomeOutput(target: SmartHomeTarget): void;
  sendSmartHomeTestEvent(): Promise<SmartHomeTestOutcome[]>;
  trustSmartHomeCertificate(target: SmartHomeTarget, fingerprint: string): void;

  // Parent
  /** Starts the one Listen ("on") or stops it ("off"); the core owns its time. */
  setListen(mode: ListenMode): void;
  /** "+1 min": the core adds 60 s to the end of the running Listen, without a cap. */
  extendListen(): void;
  requestTestAlert(): void;
  /** The test sheet closed. The web sheet shows no start-volume word, so there is nothing to drop. */
  closeTestSheet(): void;
  /** Starts Quiet for the core's default 10 minutes; the core owns the end and the breakthrough. */
  startPause(): void;
  /** "+10 min": the core adds ten minutes, at most 30 minutes remaining. */
  extendPause(): void;
  endPause(): void;
  /** The core's setting for a preset (the UI never rebuilds presets). */
  alertPreset(preset: AlertPresetUi): AlertSettingUi;
  /** The delays a Custom channel offers besides Off, from the core; 0 is Now. */
  alertDelaysMs(): number[];
  /** The core's check of a Custom setting: the setting, or null while it refuses it. */
  customAlertSetting(vibration: ChannelPlanUi, sound: ChannelPlanUi): AlertSettingUi | null;
  /** Whether the core counts the setting as risky (no sound). */
  alertSettingRisky(setting: AlertSettingUi): boolean;
  /**
   * Parent: "Adapt start volume to surroundings". Turning it on asks the browser for the microphone
   * once, here and nowhere else; a refusal leaves it off. Turning it off never asks.
   */
  setAdaptStartVolume(enabled: boolean): void;
  /** Parent: Settings was opened; learns the browser's permission state without asking. */
  refreshAdaptStartVolume(): void;
  /**
   * Web only: "Remember this browser". On creates the encrypted store and writes the current
   * pairing; off deletes the whole store. Android has no counterpart (its pairings are stored).
   */
  setRememberBrowser(on: boolean): void;
  /** Switches the running session to the setting now; not stored. */
  switchSessionAlertSetting(setting: AlertSettingUi): void;
  /** Hides the risky chip for the running monitoring run only; never stored. */
  dismissRiskyChip(): void;
  /** Parent: changes its own gate on the baby (core units); null keeps a value. */
  requestNoiseGate(gate: NoiseGate): void;
  /** Parent: "Undo" of the last applied gate request. */
  undoNoiseGate(): void;
  /** The core's warning for a chosen gate (linear threshold, hold in ms). */
  gateWarning(gate: NoiseGate): GateWarningUi;
  /** Baby: forgets every parent's own gate. */
  resetAllParents(): void;
  acknowledgeAlarm(): void;
  /** "Alerts on" for the other parent's child state: ends the silence on this device only. */
  alertsOn(): void;
  requestSilenceBaby(): void;
  tryReconnectNow(): void;
  dismissMissedEvents(): void;
  /** Parent: OK on the "Connected again" card; it never goes away on its own. */
  dismissRestored(): void;
  /**
   * Parent: "OK, stop here too" on the notice that the baby device stopped on purpose. The core
   * stops this device's monitoring only while the link is still `peer_stopped`; a stale tap after
   * the baby device started again changes nothing.
   */
  acknowledgePeerStopped(): void;
  /** Stub (4.6, unwired): OK on the "places full" notice; returns to Home. */
  acknowledgePlacesFull(): void;
  /** OK on the "removed" card: the run ends and the device is back on Home. */
  acknowledgeRemoved(): void;
  /** Stub: a manager asks the baby unit for the list of saved parent devices (Android only). */
  requestManagePlaces(): void;
  /** Stub: a manager confirmed the removal of the place [id] (Android only). */
  removeParentDevice(id: number): void;
  /** Stub: a manager asks to invite a parent device (Android only; the web never offers it). */
  requestInvite(): void;
  /** Stub: ends the invite in progress (Android only). */
  cancelInvite(): void;
  /** Stub: the inviter's answer to "[name] wants to join" (Android only). */
  confirmInvite(accept: boolean): void;
  /** Stub: "Add parent device" on the unlocked baby unit (Android only; the web baby never offers it). */
  addParentDevice(): void;
  /** Stub: the baby unit's answer to "[name] wants to join" (Android only). */
  answerBabyInvite(accept: boolean): void;
  /** Stub: ends the invite the baby unit opened (Android only). */
  cancelBabyInvite(): void;
  /** Stub: the baby unit's code screen is in front or not (Android only). */
  babyInviteInFront(front: boolean): void;
  /** Stub: OK on "A parent device was removed"; the notice ends. */
  acknowledgeRemovalNotice(): void;
  /** Stub (4.6, unwired): a connected parent asks the baby device to open a rejoin window. */
  letAnotherParentJoin(): void;

  // Talk-back (`add-talk-back`), the same intents as UiContract.kt.
  /**
   * Parent: the talk button went down (after its hold time) or up; also ends a talk when the
   * touch is cancelled. Without microphone permission a press opens the permission step and
   * sends nothing.
   */
  setTalk(pressed: boolean): void;
  /** Parent: the page left the front (hidden, blur): ends the talk and closes the microphone. */
  interruptTalk(): void;
  /** Parent: the answer of the browser's microphone prompt. */
  talkPermissionResult(granted: boolean): void;
  /**
   * Web only: "Allow microphone" in the permission step. The browser's prompt is page I/O, so the
   * controller runs it and reports through `talkPermissionResult`; on Android the screen hosts the
   * system dialog and calls `talkPermissionResult` itself.
   */
  requestTalkPermission(): void;
  dismissTalkPermission(): void;
  /** Android only: "Keep Bluetooth" on the readiness warning; the browser has no such warning. */
  keepBluetooth(): void;
  dismissTalkCoach(): void;

  // Baby
  setKioskLocked(locked: boolean): void;
  dismissSilenceRestoredNotice(): void;
  /** Baby: dismisses the notice that the sender kept sending while quiet. */
  dismissQuietSend(): void;
  /**
   * Parent: previews the tone with this id (soft once, then two alarm cycles) at reduced volume.
   * Call it from a click handler: it unlocks the sound first.
   */
  previewAlarmTone(id: string): void;
  /** Parent: plays tone `id` at full volume for about 8 seconds. Call it from a click handler. */
  testAlarmTone(id: string): void;
  /** Parent: ends a running preview or test. */
  stopAlarmTone(): void;
  /** Baby: "Play chime" in the settings, at the chosen level. */
  playTalkChimeSample(): void;
  /** Baby: an adult opened the talk-back settings (ends the "may not be audible" warning). */
  talkSettingsOpened(): void;

  /** Web only. Call it from a click handler ("Tap to turn on alert sound"); it unlocks audio. */
  unlockSound(): void;

  /** Web only. Takes the screen wake lock again after the system released it. */
  retryKeepAwake(): void;
  /** Web only. Clears the "page was in the background / device slept" report. */
  dismissAwayReport(): void;

  /** Parent answered "Did you hear and feel it?" after a test alert. */
  reportTestResult(heardAndFelt: boolean): void;
}
