import type { Readable } from "svelte/store";
import type { ChainToneKind } from "@guardedsleep/core-wasm";
import type { AlarmTonePlayback, CauseHint, LinkPhase } from "../contract";

export type NoiseKind = "new" | "continue";

/** One-shot parent notices (alpha-ux-flows 4.13): none repeats, none loops. */
export type Notice =
  | { type: "peer_stopped" }
  /** The baby device is full (`baby-hub-five-parents`): one soft tone, no system notification. */
  | { type: "places_full" }
  /** A manager removed this device from the baby device: one soft tone, no notification. */
  | { type: "removed" }
  | { type: "link_restored"; downMs: number }
  | { type: "low_battery"; pct: number; critical: boolean }
  | { type: "charger_unplugged" }
  | { type: "security_warning" }
  /** `count` is null unless the baby's summary was complete. */
  | { type: "missed_events"; count: number | null; downMs: number }
  /** An alert ran and nobody reacted (`parent-alerts` "Missed alert"); not for a test alert. */
  | { type: "missed_alert"; startedWallMs: number };

/** What the alert layer needs to know about the link to drive levels 1 to 3. */
export interface LinkSnapshot {
  phase: LinkPhase;
  level: number;
  /** "I'm checking": sound is muted while true. */
  acknowledged: boolean;
  causeHint: CauseHint | null;
  /** The link had verified before; a terminal failure then still alarms (defence in depth). */
  wasConnected: boolean;
}

/**
 * Everything the parent model can ask the platform to do with the user's attention. The web
 * implementation is `AlertPlayer` (tones after the sound-unlock gesture); tests record the calls.
 * Copy is never resolved here: a notice carries data and, where the core has one, its message key.
 */
export interface AlertSink {
  linkState(snapshot: LinkSnapshot): void;
  /** `link_lost`: escalation reached level 2 (once per outage). */
  linkLost(downMs: number): void;
  noiseAlert(kind: NoiseKind, probe: boolean): void;
  noiseEnded(): void;
  /** The core's `alert_channel_due(vibration)`: one haptic pattern, `navigator.vibrate` if any. */
  vibrate(): void;
  /** One short pulse (the end of the after-talk listen), apart from the alert's vibration. */
  pulseOnce?(): void;
  /** Another parent claimed the event: tone and vibration stop (true) or resume (false). */
  claimedElsewhere?(active: boolean): void;
  /** "Stop sound": ends the sound of the current noise event. */
  stopNoiseSound(): void;
  notice(notice: Notice): void;
  /**
   * One tone of the not-connected chain (`quiet-until-first-connection`), when the core says so:
   * soft or the fixed urgent one. Soft output only, never the alarm loop.
   */
  chainTone(kind: ChainToneKind): void;
  /** The short positive tone on a connection, from the core's recipe; baby devices never get it. */
  connectedChime(): void;
  /** Monitoring ended: cancel every loop. */
  clear(): void;
}

/**
 * The connection alarm tone side of the web alert player (`add-connection-alarm-tone`): which tone
 * is chosen and the preview and test of the picker. Previews need the sound gate; a real alert
 * always stops them.
 */
export interface AlarmToneControl {
  /** The stored choice; a running alarm switches at its next cycle. */
  setAlarmTone(id: string): void;
  preview(id: string): void;
  test(id: string): void;
  stopDemo(): void;
  readonly playback: Readable<AlarmTonePlayback>;
}
