import type { InviteMailbox, LinkConfig } from "@guardedsleep/core-wasm";
import { NoiseChoices, type Role, type SettingsState } from "../contract";
import { mailboxesForUrls } from "./invite-mailboxes";
import { ALARM_AFTER_MS, MAX_HEARTBEAT_MS, MIN_HEARTBEAT_MS } from "./policy";
import type { PendingPairing } from "./run-state";

/** Length of the core's CSPRNG seed (the seed field of the link config, sent as hex). */
const SEED_BYTES = 32;

function toHex(bytes: Uint8Array): string {
  return Array.from(bytes, (b) => b.toString(16).padStart(2, "0")).join("");
}

/** The noise gate as the core takes it. */
export interface NoiseGate {
  threshold: number;
  hold_ms: number;
}

/** What the config of one run takes from the controller besides the run itself. */
export interface LinkConfigSource {
  randomBytes(length: number): Uint8Array;
  /** The noise gate of the settings, with the threshold raised to the core's lowest. */
  noiseGate(settings: SettingsState): NoiseGate;
  /** The "only same Wi-Fi or my own server" filter of a mailbox set. */
  withOnlyLocal(mailboxes: InviteMailbox[]): InviteMailbox[];
  /** The deployment CSP as the page's own check (version skew). */
  mailboxAllowed(url: string): boolean;
  /** The name the user gave this device; empty until they do. */
  deviceName(): string;
  allowDevLoopback: boolean;
  projectHost: string | null;
}

/** The heartbeat, the liveness window and the alarm delay of one run, in milliseconds. */
function timing(settings: SettingsState): { heartbeat: number; alarmAfter: number } {
  const heartbeat = Math.min(
    MAX_HEARTBEAT_MS,
    Math.max(MIN_HEARTBEAT_MS, settings.heartbeatSeconds * 1000),
  );
  const liveness = 2 * heartbeat + 5_000;
  // The core rejects a link whose loss detection is not at least 20 s ahead of the alarm.
  return { heartbeat, alarmAfter: Math.max(ALARM_AFTER_MS, liveness + 20_000) };
}

/** The pairing parts of the config: the pinned parent and its first-pairing window. */
function pinFields(pending: PendingPairing): Partial<LinkConfig> {
  return {
    ...(pending.parentSecret === null ? {} : { pinned_parent: pending.parentSecret }),
    ...(pending.pinUntilS === null ? {} : { pin_window_until_s: pending.pinUntilS }),
  };
}

export interface RunConfigInput {
  role: Role;
  pending: PendingPairing;
  pairedBefore: boolean;
  /** The link verified once since the user started monitoring (this page's memory only). */
  connectedSinceStart: boolean;
  settings: SettingsState;
}

/** The tail in ms; the core clamps to 2..=60 s, this keeps the value inside before it asks. */
export function audioTailMs(s: SettingsState): number {
  const longest = NoiseChoices.tailSeconds[NoiseChoices.tailSeconds.length - 1] ?? 60;
  return Math.min(longest, Math.max(NoiseChoices.minTailSeconds, s.audioTailSeconds)) * 1000;
}

export function buildLinkConfig(source: LinkConfigSource, input: RunConfigInput): LinkConfig {
  const { role, pending, pairedBefore, connectedSinceStart, settings: s } = input;
  const { heartbeat, alarmAfter } = timing(s);
  const gate = source.noiseGate(s);
  return {
    role,
    psk_b64url: pending.pskB64Url,
    // Fresh for every run: the core derives every nonce from it, so a reused seed would repeat them.
    seed: toHex(source.randomBytes(SEED_BYTES)),
    paired_before: pairedBefore,
    connected_since_start: connectedSinceStart,
    heartbeat_interval_ms: heartbeat,
    alarm_after_ms: alarmAfter,
    noise_threshold: gate.threshold,
    noise_hold_ms: gate.hold_ms,
    audio_tail_ms: audioTailMs(s),
    ...pinFields(pending),
    // Both roles send the name the user set; empty means none (the other device names it).
    device_name: source.deviceName(),
    // The relay mailboxes of the pairing record: the core opens each at its own address, and a
    // record without any works LAN-only (no fallback to a default or a setting; the owner
    // decision of 2026-11-07). The baby also sends the set to the parent after each verification.
    mailboxes: source
      .withOnlyLocal(mailboxesForUrls(pending.urls))
      .filter((m) => source.mailboxAllowed(m.url)),
    allow_dev_loopback: source.allowDevLoopback,
    // The core drops the relay entries of `project_host` only when it gets the host: `only_local`
    // alone filters nothing. Takes effect from the next run.
    only_local: s.onlyLocal,
    ...(s.onlyLocal && source.projectHost !== null ? { project_host: source.projectHost } : {}),
  };
}
