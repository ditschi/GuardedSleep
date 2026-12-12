import type { CoreApi } from "@guardedsleep/core-wasm";
import { loadCore } from "@guardedsleep/core-wasm/web";
// Vite emits the wasm file and hands over its URL; the glue code would otherwise guess it.
import wasmUrl from "@guardedsleep/core-wasm/pkg/guardedsleep_wasm_bg.wasm?url";
import type { AppController, CodeScanner, ProjectServerInfo } from "../contract";
import { canVibrate } from "./vibration";
import { AlertPlayer, createSoundGate } from "./audio";
import { watchBattery, type BatteryManagerLike } from "./battery";
import { PROJECT_SERVER } from "../public-lists/generated/public-lists";
import {
  devSignalingUrl,
  loopbackAllowed,
  projectServerEnabled,
  projectServerMailboxUrl,
} from "./build-mode";
import { createClock, createTimers } from "./clock";
import { createAdmissionRegistry, type AdmissionRegistry } from "./admission-registry";
import { localLanDeps } from "./lan-candidates";
import { isLocalMode, localModeOrigin } from "./local-mode";
import { createRememberStore, type RememberStore } from "./remember-store";
import { connectedUrl, withLanBridge } from "./lan-bridge";
import { createPageWatch, type WakeLockApi } from "./page-watch";
import { createQrScanner, type BarcodeDetectorCtor } from "./qr-scanner";
import { cspAllows, defaultMailboxUrls, deploymentConnectSources } from "./mailbox-policy";
import { createWebSocketSignaling, type WebSocketCtor } from "./signaling";
import { createAmbientMeasurer } from "./ambient-measurer";
import { browserTalkSupported, microphonePermission, requestMicrophone } from "./talk-audio";
import { createWebMediaEngine } from "./web-media";
import { WebController, type NetworkWatcher } from "./web-controller";
import type { ElapsedMs } from "../time";

function browserNetwork(): NetworkWatcher {
  let handler: (() => void) | null = null;
  return {
    start(onAvailable) {
      this.stop();
      handler = onAvailable;
      window.addEventListener("online", handler);
    },
    stop() {
      if (handler) window.removeEventListener("online", handler);
      handler = null;
    },
  };
}

// One clock for the controller and for the screens' countdowns, so both agree.
const clock = createClock();

/** Monotonic milliseconds as the controller counts them (the screens' ticker reads this). */
export function elapsedNow(): ElapsedMs {
  return clock.elapsedMs();
}

/** 53 random bits: the core seeds its jitter with them and needs no entropy source of its own. */
function entropy53(): number {
  const [hi = 0, lo = 0] = crypto.getRandomValues(new Uint32Array(2));
  return (hi & 0x1f_ffff) * 2 ** 32 + lo;
}

/** The tone recipes the alert player takes from the core. */
function alertTones(core: CoreApi) {
  const { alarmToneDemo, urgentTone, connectedChime } = core;
  return { resolveTone: core.resolveAlarmTone, alarmToneDemo, urgentTone, connectedChime };
}

/** This page's browser; `matchMedia` is absent in some test environments. */
function browserCanVibrate(): boolean {
  return canVibrate(navigator, window.matchMedia?.bind(window));
}

/** One player for the alert tones and the picker's preview; the core resolves the stored tone. */
function createAlertPlayer(
  core: CoreApi,
  gate: ReturnType<typeof createSoundGate>,
  timers: ReturnType<typeof createTimers>,
): AlertPlayer {
  return new AlertPlayer({
    gate,
    timers,
    ...alertTones(core),
    // Absent where the browser cannot really vibrate (desktop, iOS Safari, Firefox): no call is made.
    vibrate: browserCanVibrate() ? (p) => navigator.vibrate(p) : undefined,
  });
}

/** `getUserMedia`, rejecting like a refusal of the browser where the page has no media devices. */
function getUserMedia(constraints: MediaStreamConstraints): Promise<MediaStream> {
  // Absent on a page that is not a secure context (plain http on a LAN address).
  if (!navigator.mediaDevices) {
    return Promise.reject(new DOMException("no media devices", "NotSupportedError"));
  }
  return navigator.mediaDevices.getUserMedia(constraints);
}

/**
 * The own relay: the TLS front of `just dev` (scripts/dev.sh) is wss on a host name, so its mailbox
 * is an `r:` entry (hello and room id); the invite grammar refuses an IP literal there.
 */
function ownMailboxUrls(): string[] {
  const dev = devSignalingUrl(import.meta.env);
  return dev === null ? defaultMailboxUrls(window.location) : [dev];
}

/**
 * The page's own connect policy as a predicate. A LAN mailbox in local mode is reached through the
 * loopback bridge, so that is the socket the policy has to let through (it is 'self').
 */
function connectPolicy(
  connectSources: ReturnType<typeof deploymentConnectSources>,
): (url: string) => boolean {
  return (url) =>
    connectSources === null ||
    cspAllows(connectSources, window.location, connectedUrl(url, window.location));
}

/** Local PC mode only: the LAN discovery and address deps, and the page's admission keys. */
function localModeDeps(
  core: CoreApi,
  timers: ReturnType<typeof createTimers>,
  allowDevLoopback: boolean,
) {
  const local = localLanDeps(window.location, allowDevLoopback);
  return {
    ...local,
    localOrigin: localModeOrigin(window.location, allowDevLoopback) ?? undefined,
    admission: local.localMode ? localAdmission(core, timers) : undefined,
  };
}

/** The admission keys of this page on the local binary; they also go when the page is left. */
function localAdmission(core: CoreApi, timers: ReturnType<typeof createTimers>): AdmissionRegistry {
  const registry = createAdmissionRegistry({
    fetchFn: (input, init) => fetch(input, init),
    deriveKey: (psk) => core.deriveAdmissionKey(psk),
    randomBytes: (length) => crypto.getRandomValues(new Uint8Array(length)),
    timers,
  });
  window.addEventListener("pagehide", () => registry.release());
  return registry;
}

/** The remembered-pairing store on this page's own IndexedDB, WebCrypto and Web Locks. */
function browserRememberStore(allowDevLoopback: boolean): RememberStore {
  return createRememberStore({
    indexedDB: window.indexedDB,
    isSecureContext: window.isSecureContext,
    localMode: isLocalMode(window.location, allowDevLoopback),
    subtle: window.crypto?.subtle,
    locks: navigator.locks,
    storage: navigator.storage,
  });
}

/**
 * Builds the real controller on the browser APIs: the WASM core, WebSocket, RTCPeerConnection and
 * Web Audio. The only place that wires the platform together; `main.ts` calls it and hands the
 * result to the UI.
 */
export async function createWebApp(): Promise<AppController> {
  // Dev builds (`just dev`, the browser E2E) run the signaling server on loopback, which the invite
  // codec refuses in a release build.
  const allowDevLoopback = loopbackAllowed(import.meta.env);
  const core = await loadCore(wasmUrl, { allowDevLoopback });
  const timers = createTimers();
  const gate = createSoundGate(() => new AudioContext({ latencyHint: "interactive" }));
  const battery = watchBattery(
    navigator as unknown as { getBattery?: () => Promise<BatteryManagerLike> },
  );
  const page = createPageWatch({
    doc: document,
    win: window,
    wakeLock: (navigator as unknown as { wakeLock?: WakeLockApi }).wakeLock,
    clock,
    timers,
  });
  // The policy the page was served with: addresses it does not list are ignored, not tried.
  const connectSources = deploymentConnectSources(document);
  // iOS Safari cannot talk: alert audio after getUserMedia is not proven there (spec `web-client`).
  const talkSupported = browserTalkSupported(navigator);
  const alerts = createAlertPlayer(core, gate, timers);
  const controller = new WebController({
    core,
    clock,
    page,
    timers,
    signaling: withLanBridge(
      createWebSocketSignaling(WebSocket as unknown as WebSocketCtor),
      window.location,
    ),
    createMedia: (role, userIceServers) =>
      createWebMediaEngine(role, {
        PeerConnection: RTCPeerConnection,
        userIceServers,
        timers,
        gate,
        getUserMedia,
        createSink: () => new Audio(),
        createStream: (track) => new MediaStream([track]),
        talkSend: talkSupported,
      }),
    alertStorage: storageOrUndefined(),
    rememberStore: browserRememberStore(allowDevLoopback),
    canVibrate: browserCanVibrate(),
    talkMic: {
      supported: talkSupported,
      query: () => microphonePermission(navigator),
      request: () => requestMicrophone(getUserMedia),
    },
    ambient: (permission) => createAmbientMeasurer({ getUserMedia, gate, timers, permission }),
    gate,
    alerts,
    tones: alerts,
    network: browserNetwork(),
    randomBytes: (length) => crypto.getRandomValues(new Uint8Array(length)),
    entropy: entropy53,
    battery: battery.state,
    deviceStatus: () => {
      const unit_warnings = page.unitWarnings();
      return { ...battery.deviceStatus(), ...(unit_warnings.length > 0 ? { unit_warnings } : {}) };
    },
    defaultMailboxUrls: ownMailboxUrls,
    projectServer: projectServerDeps(),
    connectAllowed: connectPolicy(connectSources),
    ...localModeDeps(core, timers, allowDevLoopback),
    allowDevLoopback,
  });
  // The remembered pairing, if any, is back before the first screen (design D12).
  await controller.restored;
  controller.watchRememberLock(window);
  return controller;
}

/** The camera scanner of the parent pairing screen (native `BarcodeDetector`, zxing otherwise). */
export function createWebScanner(): CodeScanner {
  return createQrScanner({
    // Absent on a page that is not a secure context (plain http on a LAN address).
    mediaDevices: navigator.mediaDevices,
    barcodeDetector: (window as unknown as { BarcodeDetector?: BarcodeDetectorCtor })
      .BarcodeDetector,
    // Loaded only when the browser has no native detector, so most visitors never fetch it.
    loadFallback: async () => {
      const { BrowserQRCodeReader } = await import("@zxing/browser");
      const reader = new BrowserQRCodeReader();
      return (canvas) => {
        try {
          return reader.decodeFromCanvas(canvas).getText();
        } catch {
          // "No QR code in this frame" is an exception in zxing; the next frame tries again.
          return null;
        }
      };
    },
    createCanvas: () => document.createElement("canvas"),
    timers: createTimers(),
  });
}

/** `localStorage` can throw (blocked site data); the setting then lasts until the page closes. */
function storageOrUndefined(): Storage | undefined {
  try {
    return window.localStorage;
  } catch {
    return undefined;
  }
}

/** The project server as this build sees it: mailbox, host, release gate and disclosure facts. */
function projectServerDeps() {
  return {
    mailboxUrl: projectServerMailboxUrl(),
    host: PROJECT_SERVER.host,
    enabled: projectServerEnabled(import.meta.env),
    info: projectServerInfo(),
  };
}

/** The disclosure facts; none while the vetted list lacks the two policy links. */
function projectServerInfo(): ProjectServerInfo | undefined {
  const { operator, country, privacyPolicy, imprint } = PROJECT_SERVER;
  if (privacyPolicy === null || imprint === null) return undefined;
  return { operator, country, privacyPolicy, imprint };
}
