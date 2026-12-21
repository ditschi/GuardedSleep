/**
 * Wire types of the Rust core's Link API. The interfaces are generated from the Rust definitions
 * (`crates/guardedsleep-core/src/link.rs`, `protocol.rs`) by tsify in the `guardedsleep-wasm` build
 * and re-exported from the wasm-bindgen output (`pkg/`, built by `pnpm --filter
 * @guardedsleep/core-wasm build`). Field names are snake_case on purpose: this is the wire form
 * that crosses the WASM boundary. Only the runtime tables below are hand-written;
 * `core-wasm.test.ts` checks them against `messageKeys()` and a recorded sample of real actions.
 */

import type { InviteMailbox, LinkAction, LinkEvent } from "../pkg/guardedsleep_wasm.js";

export type {
  AlarmTone,
  AlertPreset,
  AlertSetting,
  AlertSettingError,
  CandidateType,
  ChainToneKind,
  ChannelPlan,
  AlarmToneDemo,
  AlarmToneDemoKind,
  DeviceStatus,
  Dnd,
  IceCandidate,
  IceServer,
  IceStats,
  LinkAction,
  LinkConfig,
  InviteMailbox,
  LinkEvent,
  LinkInput,
  LinkQuality,
  LinkState,
  LinkStatus,
  MailboxKind,
  NetworkType,
  PeerSilence,
  QualityCause,
  Ringer,
  Role,
  SilenceStatus,
  TalkLevel,
  TonePartial,
  ToneSegment,
  UnitWarning,
} from "../pkg/guardedsleep_wasm.js";

/**
 * Every UI key the core can put into `LinkStatus.key`, `LinkStatus.cause`, a security warning or a
 * calm hint (`hint` event: `clock_skew`, `recovery_path_unavailable`).
 */
export const LINK_MESSAGE_KEYS = [
  "pairing_key_mismatch",
  "update_required",
  "server_unreachable",
  "lan_unreachable",
  "peer_absent",
  "media_blocked",
  "wrong_key_attempt",
  "unknown_parent_attempt",
  "talk_audio_outside_grant",
  "clock_skew",
  "recovery_path_unavailable",
  "pair_again",
  "baby_unrecognised",
  "removed",
  "baby_unreachable",
] as const;
export type LinkMessageKey = (typeof LINK_MESSAGE_KEYS)[number];

/** Exhaustive tag tables: adding a variant to the Rust enum (hence the generated union) without listing it here fails `tsc`. */
export const LINK_ACTION_TYPES = {
  open_mailbox: true,
  mailbox_send: true,
  close_mailbox: true,
  create_attempt: true,
  close_attempt: true,
  create_offer: true,
  set_remote_description: true,
  create_answer: true,
  add_ice_candidate: true,
  send_data: true,
  set_mic_enabled: true,
  probe_tone: true,
  apply_quiet: true,
  measure_ambient: true,
  set_talk_mic: true,
  set_playback_ducked: true,
  play_talk_chime: true,
  set_talk_playback: true,
  persist_connected: true,
  clear_resume: true,
  emit: true,
  output: true,
} as const satisfies Record<LinkAction["type"], true>;

export const LINK_EVENT_TYPES = {
  status: true,
  link_lost: true,
  link_restored: true,
  security_warning: true,
  peer_stopped: true,
  chain_tone: true,
  chain_prompt: true,
  connected_chime: true,
  alarm_acknowledged: true,
  noise_alert: true,
  alert_channel_due: true,
  alert_tone_due: true,
  notification_realert_due: true,
  alert_volume_step: true,
  noise_ended: true,
  pause_started: true,
  pause_changed: true,
  pause_ended: true,
  noise_alert_started: true,
  soft_window_opened: true,
  soft_window_closed: true,
  peer_heartbeat: true,
  peer_status: true,
  noise_gate_request: true,
  noise_gate_request_too_soon: true,
  noise_gate_undo: true,
  gate_control: true,
  low_battery: true,
  charger_unplugged: true,
  missed_events: true,
  noise_gate_changed: true,
  noise_alert_sent: true,
  listen_changed: true,
  listen_until: true,
  failed: true,
  parent_pinned: true,
  parent_connected: true,
  baby_connected: true,
  mailboxes_updated: true,
  hint: true,
  talk_changed: true,
  talk_active: true,
  noise_paused: true,
  talk_playback: true,
  child_state_result: true,
  ask_loud_child: true,
  child_state_ask: true,
  child_state_ended: true,
  own_child_state_time: true,
  other_child_state: true,
  start_volume_tested: true,
  places_full: true,
  refused_places_full: true,
  removed: true,
  refused_removed: true,
  quality_changed: true,
  quiet_send_leak: true,
  manage_places: true,
  manage_result: true,
  check_code: true,
  invite_declined: true,
  invite_offered: true,
  invite_refused: true,
  invite_joined: true,
  short_vibration: true,
} as const satisfies Record<LinkEvent["type"], true>;

export function isLinkAction(v: unknown): v is LinkAction {
  if (typeof v !== "object" || v === null) return false;
  const t = (v as { type?: unknown }).type;
  if (typeof t !== "string" || !(t in LINK_ACTION_TYPES)) return false;
  if (t !== "emit") return true;
  const ev = (v as { event?: { type?: unknown } }).event;
  return typeof ev?.type === "string" && ev.type in LINK_EVENT_TYPES;
}

/** Why an invite text was rejected; the snake_case keys of the core's `InviteError`. */
export const INVITE_ERRORS = {
  not_our_code: true,
  incomplete_paste: true,
  expired: true,
} as const;
export type InviteErrorKey = keyof typeof INVITE_ERRORS;

export function isInviteErrorKey(v: unknown): v is InviteErrorKey {
  return typeof v === "string" && Object.hasOwn(INVITE_ERRORS, v);
}

/** A valid, unexpired invite. `psk` is the pairing key: keep it in memory only, never log it. */
export interface Invite {
  psk: Uint8Array;
  /** Kind and URL of each mailbox, in invite order (`relay`, `lan`). */
  mailboxes: InviteMailbox[];
  expiresAtEpochS: number;
}

export type ParseInviteResult = { ok: true; invite: Invite } | { ok: false; error: InviteErrorKey };

export type BuildInviteResult = { ok: true; text: string } | { ok: false; error: InviteErrorKey };
