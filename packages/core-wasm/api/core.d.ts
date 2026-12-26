/* tslint:disable */
/* eslint-disable */
/**
 * A hub-local link id: the position of the pairing in [`HubConfig::links`].
 */
export type LinkId = number;

/**
 * A stretch of sound, or of silence when `partials` is empty.
 */
export interface ToneSegment {
    partials: TonePartial[];
    ms: number;
    /**
     * Fade in and fade out, so a tone never clicks.
     */
    fade_ms: number;
}

/**
 * A tone: a soft reminder (level 2, every 10 s, and a baby device stopped on purpose) and one
 * cycle of the looping alarm (level 3). The alarm cycle includes its trailing pause.
 */
export interface AlarmTone {
    /**
     * One of the stable ids (`AlarmToneId::as_str`).
     */
    id: string;
    soft: ToneSegment[];
    alarm: ToneSegment[];
}

/**
 * An alert channel that has a plan.
 */
export type AlertChannel = "vibration" | "sound";

/**
 * Coarse baby-phone state shown to the parent (ADR-018). Every field may be unknown (`None`).
 */
export interface DeviceStatus {
    /**
     * Rounded to 5 by [`DeviceStatus::normalized`].
     */
    battery_pct?: number;
    charging?: boolean;
    ringer?: Ringer;
    dnd?: Dnd;
    alarms_allowed?: boolean;
    /**
     * The app may control Do Not Disturb.
     */
    dnd_access?: boolean;
    /**
     * Our own silence rule is active.
     */
    quiet_active?: boolean;
    /**
     * Minutes until the next alarm clock, rounded to multiples of 15 and capped at
     * [`MAX_NEXT_ALARM_MIN`].
     */
    next_alarm_min?: number;
    /**
     * The microphone delivered only digital silence for 30 s (set by the core, not the platform).
     */
    mic_silent?: boolean;
    /**
     * The baby's live noise-gate threshold (`MIN_NOISE_THRESHOLD..=MAX_NOISE_THRESHOLD`), set by the core.
     */
    noise_threshold?: number;
    /**
     * The baby's live noise-gate hold in milliseconds for this recipient (set by the core).
     */
    noise_hold_ms?: number;
    /**
     * The baby's live window of the loud-time rule in milliseconds for this recipient (set by the
     * core); absent from an old baby (`alarm-on-intermittent-crying`).
     */
    noise_window_ms?: number;
    /**
     * Reliability warnings reported by the baby platform; sorted and deduplicated by
     * [`DeviceStatus::normalized`] and the parser, omitted on the wire when empty.
     */
    unit_warnings?: UnitWarning[];
    /**
     * Talk-back as this recipient sees it (set by the core of the baby, never by the platform).
     */
    talk?: TalkStatus;
    /**
     * Who talks right now, from this recipient's point of view (set by the core).
     */
    talker?: Talker;
    /**
     * Noise detection is paused while a talk plays (set by the core; omitted when not paused).
     */
    noise_paused?: boolean;
    /**
     * While a talk is denied for the cooldown or the budget: milliseconds until the next request
     * can pass, counted from when this status was sent (set by the core).
     */
    talk_retry_in_ms?: number;
    /**
     * `uncertain` after three talks in a row that the playback check could not confirm.
     */
    talk_audible?: TalkAudible;
    /**
     * The other parent device as this recipient sees it (set by the hub core).
     */
    other_parent?: OtherParent;
    /**
     * How the other connected parent's gate compares to this recipient's (set by the hub core).
     */
    other_parent_gate?: GateRelation;
    /**
     * Baby: the send rate in kbit/s measured while the baby was meant to send nothing
     * (`quiet-link-no-rtp`, set by the core).
     */
    send_leak_kbps?: number;
    /**
     * Baby: the kind of its local candidate (never an address).
     */
    local_candidate?: CandidateType;
    /**
     * Baby: the type of its network.
     */
    network?: NetworkType;
    /**
     * Baby: the microphone did not resume after a retry, so no sound reaches the parent (set by
     * the core).
     */
    no_sound?: boolean;
    /**
     * Baby hub: this pairing may manage the saved parent devices (set by the core). Its presence
     * also tells the parent that the baby unit knows the manage messages.
     */
    manager?: boolean;
    /**
     * Baby hub: manage changes done in this run, a count for the notice and no limit (set by the
     * core).
     */
    manage_changes?: number;
}

/**
 * How the connection alarm of levels 2 and 3 reaches the user on this device
 * (`one-quiet-rule` D7): the device that holds a child state is with the child, so its alarm is
 * screen and vibration without a tone; every other device rings.
 */
export type AlertMode = "tone" | "screen_vibration";

/**
 * How the other parent's gate compares to the recipient's own (`parent-adjusts-sensitivity` D8):
 * never values, only the relation. Sent as `device_status.other_parent_gate`, left out when no
 * other parent is connected.
 */
export type GateRelation = "more_sensitive" | "same" | "less_sensitive";

/**
 * How well the alert path works.
 */
export type LinkQuality = { kind: "good" } | { kind: "slow"; expected_delay_s: number } | { kind: "poor" };

/**
 * One WebRTC ICE server entry of an attempt. STUN entries carry no user name or credential.
 */
export interface IceServer {
    urls: string[];
    username?: string;
    credential?: string;
}

/**
 * One baby [`LinkConfig`] per saved parent pairing (1 to 5, distinct PSKs, each with its own
 * seed).
 */
export interface HubConfig {
    links: LinkConfig[];
}

/**
 * One event of the output set. It carries no time stamp (the platform renders it with its wall
 * clock) and no identifier of a person or device.
 */
export type OutputEvent = { type: "noise_alert_started"; level: number } | { type: "volume_step"; step: number; level: number } | { type: "noise_alert_ended"; reacted: boolean } | { type: "pause_started"; in_ms: number } | { type: "connection_alarm"; stage: number } | { type: "baby_battery_low"; percent: number; critical: boolean } | { type: "test" };

/**
 * One mailbox of an invite: its kind and the URL the platform opens (`wss://host[:port][/path]` for a relay, `ws://ip:port` for a LAN mailbox).
 */
export interface InviteMailbox {
    kind: MailboxKind;
    url: string;
}

/**
 * One saved parent device in the manager's list.
 */
export interface ManagedPlace {
    /**
     * The hub's random id of this place for the running session.
     */
    id: number;
    /**
     * The device name the parent itself sent in its pin, never the baby's local connection name.
     */
    name: string;
    connected: boolean;
    manager: boolean;
    /**
     * This is the requesting device.
     */
    you: boolean;
    /**
     * The baby unit would accept a removal of this place right now.
     */
    removable: boolean;
}

/**
 * One sine component of a segment.
 */
export interface TonePartial {
    freq_hz: number;
    /**
     * Linear amplitude, 0..1 of full scale. The peak of a segment is the sum of its partials.
     */
    amplitude: number;
}

/**
 * Talk-back volume of the baby unit in percent of the alarm stream maximum, a step from
 * [`TALK_LEVEL_MIN_PCT`] to [`TALK_LEVEL_MAX_PCT`]. A setting of the baby platform
 * (`set_talk_back`); no message from the parent carries it. On the wire it is the plain number.
 */
export type TalkLevel = number;

/**
 * The baby unit's answer to a removal request.
 */
export type ManageOutcome = "removed" | "only_baby_device";

/**
 * The baby unit's playback check of one talk (`talk_playback`, `talk-back` "Playback check").
 */
export type PlaybackResult = "heard" | "unconfirmed" | "unknown";

/**
 * The baby's network type as the platform reports it.
 */
export type NetworkType = "wifi" | "cellular" | "other";

/**
 * The five presets; "Custom" is any [`AlertSetting::custom`].
 */
export type AlertPreset = "sound_and_vibration" | "vibrate_first" | "screen_and_sound" | "vibrate_only" | "screen_only";

/**
 * The hub's actions: the link actions with their link, the microphone per link, hub events.
 */
export type HubAction = { type: "link"; link: LinkId; action: LinkAction } | { type: "set_mic"; link: LinkId; enabled: boolean } | { type: "emit"; event: HubEvent };

/**
 * The hub's inputs. Link-local ids (mailbox, attempt) only travel inside [`HubInput::Link`].
 */
export type HubInput = { type: "start"; entropy: number } | { type: "stop" } | { type: "tick" } | { type: "reopen_join" } | { type: "reset_all_parents" } | { type: "audio_level"; rms: number } | { type: "shared"; input: LinkInput } | { type: "forget_link"; link: LinkId } | { type: "open_invite"; by: Inviter; config: LinkConfig; invite: InviteText } | { type: "request_local_invite" } | { type: "answer_local_invite"; accept: boolean | null } | { type: "local_invite_alive" } | { type: "set_manager"; link: LinkId; manager: boolean } | { type: "set_saved_name"; link: LinkId; name: string } | { type: "link"; link: LinkId; input: LinkInput };

/**
 * The kind of the baby's local ICE candidate of the selected pair (`quiet-link-no-rtp`): never
 * an address.
 */
export type CandidateType = "host" | "srflx" | "relay";

/**
 * The other parent device of a baby hub, from this recipient's point of view
 * (`multi-parent-pairings`). The field is left out when the baby does not tell (older peer).
 */
export type OtherParent = "none" | "connected" | "absent";

/**
 * The parent's alert setting: when vibration and sound start. The display is always on.
 */
export interface AlertSetting {
    vibration: ChannelPlan;
    sound: ChannelPlan;
}

/**
 * The parent's whole view of the baby's silence: the value and whether the baby is a browser.
 */
export interface PeerSilence {
    status: SilenceStatus;
    web_client: boolean;
}

/**
 * The platform's ICE statistics of the selected candidate pair, every 5 s. The consent counters
 * count the checks of the 5 s since the previous report, not since the start.
 */
export interface IceStats {
    rtt_ms: number | null;
    consent_sent: number;
    consent_received: number;
    local_candidate_type: CandidateType | null;
    network: NetworkType | null;
}

/**
 * The single silence value the parent sees. Variant names are the wire/UI words.
 */
export type SilenceStatus = "silent" | "screen_may_light" | "may_buzz" | "may_ring" | "no_access" | "unknown";

/**
 * The state of one parent link as the baby unit shows it.
 */
export type HubLinkState = "stopped" | "waiting" | "connected" | "recovering" | "peer_stopped" | "failed" | "released" | "allowed" | "places_full" | "needs_pair_again";

/**
 * The talk state a parent UI shows (`LinkEvent::TalkChanged`).
 */
export type TalkState = { state: "requesting" } | { state: "talking"; until_ms: number } | { state: "ended"; reason: TalkEndReason } | { state: "denied"; reason: TalkDenyReason | null };

/**
 * What the picker plays: segments one after another, each partial scaled by `gain`.
 */
export interface AlarmToneDemo {
    /**
     * The resolved tone id.
     */
    id: string;
    segments: ToneSegment[];
    gain: number;
}

/**
 * What the platform can name as the likely reason (never an address).
 */
export type QualityCause = "mobile_data" | "relayed";

/**
 * What the platform persisted about one pairing before the baby process died
 * (`multi-parent-pairings`, design section 2 "Resume"). Two non-secret bits.
 */
export interface LinkResume {
    /**
     * The link was trusted or in its grace period when the process died: it starts in grace.
     */
    in_grace: boolean;
    /**
     * The link was trusted at some point of the session (cleared only by a user start, stop or
     * forget): a released link with it keeps its probe.
     */
    trusted_in_session: boolean;
}

/**
 * What the test alert sheet says about the start volume: the band in words, that the volume is
 * fixed (setting off, no permission, headphones or the 60 s limiter) or that the capture is not
 * working. The one place a band leaves the core, for the sheet only; `Debug` hides it (and the
 * event that carries it is never logged, `parent-alerts` "The measurer holds nothing").
 */
export type StartVolumeWord = "fixed" | "not_working" | "quiet" | "normal" | "loud" | "very_loud";

/**
 * When one alert channel (vibration or sound) starts: `on` and the delay after the event start.
 */
export interface ChannelPlan {
    on: boolean;
    delay_ms: number;
}

/**
 * Where a parent's request for its own gate stands (`parent-adjusts-sensitivity` D6).
 */
export type GateRequestState = "pending" | "applied" | "failed";

/**
 * Whether the baby unit lets this parent talk (`device_status.talk`, `talk-back` "Honest
 * playability").
 */
export type TalkStatus = "on" | "off" | "muted" | "unsupported";

/**
 * Which sequence the tone picker plays.
 */
export type AlarmToneDemoKind = "preview" | "test";

/**
 * Which tone of the not-connected chain.
 */
export type ChainToneKind = "soft" | "urgent";

/**
 * Who changed a baby's noise gate: the baby's own settings or a parent's request over its own
 * link (`parent-adjusts-sensitivity` D1). The baby's screen follows only the first.
 */
export type GateSource = "local" | "parent";

/**
 * Who opened an invite: a connected manager parent, or the unlocked baby unit itself.
 */
export type Inviter = { parent: LinkId } | "baby_unit";

/**
 * Who talks to the child right now, from the recipient's point of view
 * (`device_status.talker`).
 */
export type Talker = "none" | "you" | "other";

/**
 * Why Quiet ended (`one-quiet-rule`, design D1): its time, the user's tap, or the breakthrough.
 */
export type PauseEndReason = "duration" | "manual" | "breakthrough";

/**
 * Why a baby unit may stop monitoring reliably (mainly a web/laptop baby). Variant order is the
 * stable wire order.
 */
export type UnitWarning = "page_hidden" | "wake_lock_off" | "resumed_from_sleep" | "not_charging" | "mic_permission_lost";

/**
 * Why a custom setting is refused.
 */
export type AlertSettingError = "no_channel_now" | "delay_not_offered";

/**
 * Why a talk ended on the parent (`TalkState::Ended`).
 */
export type TalkEndReason = "released" | "limit" | "no_answer" | "link_lost" | "mic_failed" | "alert" | "switched_off" | "stopped";

/**
 * Why a talk ended, as the optional `reason` of `talk_end` says. A peer that does not send it
 * leaves the receiver to infer the reason.
 */
export type TalkEndWire = "released" | "limit" | "switched_off" | "link";

/**
 * Why a tombstone ended.
 */
export type TombstoneEnd = "delivered" | "expired" | "dropped";

/**
 * Why the baby unit denied a `talk_request`. The retry hints are milliseconds from the denial.
 */
export type TalkDenyReason = { kind: "off" } | { kind: "unsupported" } | { kind: "muted" } | { kind: "busy" } | { kind: "cooldown"; retry_in_ms: number } | { kind: "budget"; retry_in_ms: number } | { kind: "rate" };

/**
 * Why the baby unit does not make an invite: an authenticated answer on the DataChannel, so a
 * man in the middle cannot fake it.
 */
export type InviteRefusal = "busy" | "full" | "unavailable" | "burned" | "expired" | "unnamed" | "unsupported";

/**
 * Why the baby unit's own invite ended.
 */
export type LocalInviteEnd = "added" | "declined" | "expired" | "unanswered" | "burned" | "busy" | "full" | "unnamed" | "unsupported" | "cancelled";

/**
 * Why the hub let go of a link, when the reason is not the usual one.
 */
export type ReleaseReason = "places_full";

/**
 * `device_status.talk_audible`: the baby unit's own microphone could not hear three talks in a
 * row, so the voice may not be audible there. A warning only, never a denial.
 */
export type TalkAudible = "ok" | "uncertain";

export interface HubLinkStatus {
    link: LinkId;
    state: HubLinkState;
    /**
     * The baby device lets this parent pairing manage it. Shown on the baby device only: no
     * message to a parent, relay frame or log line carries it.
     */
    manager: boolean;
}

export interface HubStatus {
    /**
     * Parent devices connected right now.
     */
    connected: number;
    /**
     * Saved parent pairings of this hub.
     */
    total: number;
    links: HubLinkStatus[];
}

export interface IceCandidate {
    candidate: string;
    sdp_mid: string | null;
    sdp_m_line_index: number | null;
}

export interface LinkConfig {
    role: Role;
    /**
     * Pairing PSK (base64url). The room id is derived from it.
     */
    psk_b64url: string;
    /**
     * 32 fresh random bytes for the in-core CSPRNG (envelope nonces, session nonces, parent
     * secret). The platform draws a new seed for every run (Android `SecureRandom`, web
     * `crypto.getRandomValues`); reusing one would repeat nonces under a long-lived key.
     * Secret-class: never logged. `Link::new` fails without exactly 32 bytes, takes the bytes
     * and wipes its copy. JSON form: 64 hex characters.
     */
    seed: string;
    /**
     * The PSK was verified successfully in an earlier run, so a mismatch is never terminal.
     */
    paired_before?: boolean;
    /**
     * This run belongs to a session that has already connected since the user started it
     * (a resume after process death); a user start passes `false`.
     */
    connected_since_start?: boolean;
    /**
     * 5000..=10000 (`MAX_HEARTBEAT_MS`, tied to the loud window).
     */
    heartbeat_interval_ms: number;
    /**
     * Escalation level 2 starts this long after the last sign of life.
     */
    alarm_after_ms: number;
    noise_threshold: number;
    noise_hold_ms: number;
    /**
     * The window of the loud-time rule, 2000..=60000 and at least twice the hold time.
     */
    window_ms?: number;
    /**
     * How long the microphone path stays open after the last loud sample, 2000..=60000. Not
     * synced to the parent (`noise-hold-and-audio-tail`, D5).
     */
    audio_tail_ms?: number;
    /**
     * A link only becomes verified once the platform also reported the remote DTLS certificate
     * fingerprint (`attempt_dtls_fingerprint`) and it matches the remote SDP. Defaults to `true`;
     * switch off only for a platform that cannot read WebRTC certificate stats.
     */
    require_dtls_fingerprint?: boolean;
    /**
     * The parent secret the platform persisted from the last [`LinkEvent::ParentPinned`] (baby:
     * the pinned parent; parent: the secret it drew, acknowledged or not). `None` before the first
     * pairing. Secret-class: never logged; `Link::new` takes the bytes and wipes its copy. JSON
     * form: 64 hex characters.
     */
    pinned_parent?: string;
    /**
     * The end of the first-pairing window in Unix seconds: the expiry of the invite. Parent:
     * the raw secret is sent only before it (give the parsed invite's expiry on the first run and
     * the last `window_until_s` of `ParentPinned` on later runs; `None` after the baby
     * acknowledged, so the parent only proves). Baby: `parent_pin` is accepted only before it;
     * with `None` a baby that was paired before accepts no first parent at all.
     */
    pin_window_until_s?: number;
    /**
     * Parent: this device's name, sent to the baby over the verified DataChannel only (at most 64
     * characters, control characters removed). Empty: no name. Never a fingerprint or an id.
     */
    device_name?: string;
    /**
     * The pairing's mailbox set: every `relay` and `lan` entry is one relay mailbox the core opens
     * at that address. Baby: the set is also sent to the parent after each verification (the
     * mailbox update); empty: none is sent.
     */
    mailboxes?: InviteMailbox[];
    /**
     * Development builds only: accept loopback `l:` entries in a received mailbox update, like
     * `parse_invite`'s flag of the same name.
     */
    allow_dev_loopback?: boolean;
    /**
     * "Only same Wi-Fi or my own server" (`alpha-connection-model` design section 8). With it on
     * the core drops every `relay` entry whose host is `project_host`: from `mailboxes` at start
     * and from every received mailbox update (an update left empty is ignored). It never opens or
     * retries such a mailbox, so it asks for no project STUN or TURN either, and the set the baby
     * sends to the parent leaves it out. Without a `project_host` it filters nothing.
     */
    only_local?: boolean;
    /**
     * The project server's host (`data/project-server.json`), lower-case DNS name, for
     * `only_local`. `Link::new` rejects anything else (`InvalidProjectHost`).
     */
    project_host?: string;
    /**
     * Baby: this parent pairing may manage the baby device (`parent-manager-role`). Off for a
     * record that has no such field. Set only by the baby device's own switch (stored with the
     * pairing, changed on a running link by `HubInput::SetManager`); no parent message touches it,
     * no signal or data message carries it and it is not part of `Debug`.
     */
    manager?: boolean;
    /**
     * Baby: the device name this parent itself sent in its pin or proof, kept with the pairing so
     * that a manager sees it for a device that is offline. Never the baby's local connection
     * name; only shown to a manager, never logged and not part of `Debug`.
     */
    parent_name?: string;
    /**
     * Baby: the name the baby unit's user saved or renamed for this parent device, empty when
     * the user set none. It wins over `parent_name` in the child-state lines and is never
     * overwritten by an announcement; changed on a running link by `HubInput::SetSavedName`.
     * Stays on the baby device, not part of `Debug`.
     */
    saved_name?: string;
    /**
     * Baby: this pairing was removed by a manager at this wall-clock second (Unix seconds); the
     * link is a tombstone that only answers its parent with `places_removed` until it is
     * delivered or older than 30 days (`parent-manager-role` D6). `None` for a saved pairing.
     */
    removed_at_s?: number;
}

export interface LinkStatus {
    state: LinkState;
    /**
     * Escalation level 0-3 while `connecting` / `reconnecting`, otherwise 0.
     */
    level: number;
    /**
     * `failed_needs_user` key (see [`message_keys`]).
     */
    key: string | null;
    /**
     * Troubleshooter hint from level 2 (see [`message_keys`]).
     */
    cause: string | null;
    /**
     * Parent: sound and vibration of levels 2-3 are muted until this time.
     */
    acknowledged_until: number | null;
    /**
     * Monotonic time (same clock as the inputs) of the last verified contact with the peer, so a
     * UI can show "last contact N min ago". Set while `connecting` (after a first contact),
     * `reconnecting` and `peer_stopped`; `None` while `connected` (the contact is "now", and a
     * moving value would re-emit the status on every message) and before any contact.
     */
    last_alive_ms: number | null;
    /**
     * Core-clock time the outage started: the last verified contact, or the run start before any
     * contact. Set while `connecting` and `reconnecting`, otherwise `None`. Read-only, from stored
     * times (never from `now`), so it stays constant within a level and adds no re-emission.
     */
    down_since_ms: number | null;
    /**
     * Core-clock time the next escalation level starts, from the configured thresholds. `None`
     * at level 3, while acknowledged, and outside `connecting` / `reconnecting`. Constant within
     * a level, like `down_since_ms`.
     */
    next_level_at_ms: number | null;
    /**
     * Parent: `screen_vibration` for levels 2 and 3 while this device holds a child state, else
     * `tone`.
     */
    alert_mode?: AlertMode;
    /**
     * Holder: the hub's loud-child question is open (`one-quiet-rule` D6), from its first ask
     * until a tap, the end of the state or 45 s without another ask. A missing field means false.
     */
    ask_loud_child?: boolean;
}

export interface SessionConfig {
    role: Role;
    room_id: string;
    /**
     * QR pairing PSK (base64url). `None` disables `pair_proof` (dev only).
     */
    psk_b64url: string | null;
    heartbeat_interval_ms: number;
    /**
     * The session ends (parent: with `LinkLost`) when the verified peer sent no DataChannel
     * message for this long.
     */
    heartbeat_stale_ms: number;
    pairing_timeout_ms: number;
    noise_threshold: number;
    noise_hold_ms: number;
}

export type Action = { type: "send_signaling"; text: string } | { type: "create_offer" } | { type: "set_remote_description"; sdp_type: string; sdp: string } | { type: "create_answer" } | { type: "add_ice_candidate"; candidate: IceCandidate } | { type: "send_data"; text: string } | { type: "set_mic_enabled"; enabled: boolean } | { type: "emit"; event: SessionEvent } | { type: "close_transport" };

export type Dnd = "off" | "alarms_only" | "priority" | "total" | "unknown";

export type HubEvent = { type: "status"; status: HubStatus } | { type: "link_released"; link: LinkId; reason?: ReleaseReason } | { type: "link_forgotten"; link: LinkId } | { type: "parent_removed"; link: LinkId } | { type: "tombstone_kept"; link: LinkId; removed_at_s: number } | { type: "tombstone_ended"; link: LinkId; reason: TombstoneEnd } | { type: "forget_refused"; link: LinkId } | { type: "invite_needed"; by: Inviter } | { type: "local_invite_offer"; invite: InviteText; deadline_ms: number } | { type: "local_invite_joined"; device_name: string; check: string; deadline_ms: number } | { type: "local_invite_ended"; reason: LocalInviteEnd } | { type: "invite_opened"; link: LinkId } | { type: "invite_ended"; link: LinkId; added: boolean } | { type: "resume"; links: LinkResume[] };

export type Input = { type: "signaling_open" } | { type: "signaling_message"; text: string } | { type: "signaling_closed" } | { type: "local_description"; sdp_type: string; sdp: string } | { type: "local_ice_candidate"; candidate: IceCandidate } | { type: "data_channel_open" } | { type: "data_channel_message"; text: string } | { type: "data_channel_closed" } | { type: "peer_connection_state"; state: string } | { type: "audio_level"; rms: number } | { type: "set_listen"; enabled: boolean } | { type: "request_probe" } | { type: "tick" } | { type: "close" };

export type LinkAction = { type: "open_mailbox"; id: MailboxId; kind: MailboxKind; url: string } | { type: "mailbox_send"; id: MailboxId; frame: string } | { type: "close_mailbox"; id: MailboxId } | { type: "create_attempt"; attempt: number; offerer: boolean; ice_servers?: IceServer[] } | { type: "close_attempt"; attempt: number } | { type: "create_offer"; attempt: number } | { type: "set_remote_description"; attempt: number; sdp_type: string; sdp: string } | { type: "create_answer"; attempt: number } | { type: "add_ice_candidate"; attempt: number; candidate: IceCandidate } | { type: "send_data"; attempt: number; text: string } | { type: "set_mic_enabled"; enabled: boolean } | { type: "probe_tone"; hz: number; ms: number; rms: number } | { type: "apply_quiet" } | { type: "set_talk_mic"; attempt: number; enabled: boolean } | { type: "set_playback_ducked"; attempt: number; ducked: boolean } | { type: "play_talk_chime"; attempt: number; level: TalkLevel } | { type: "set_talk_playback"; attempt: number; enabled: boolean; level: TalkLevel; fade_in_ms: number; until_ms: number } | { type: "measure_ambient"; window_ms: number } | { type: "persist_connected" } | { type: "clear_resume" } | { type: "emit"; event: LinkEvent } | { type: "output"; event: OutputEvent };

export type LinkEvent = { type: "status"; status: LinkStatus } | { type: "link_lost"; down_ms: number } | { type: "link_restored"; down_ms: number } | { type: "security_warning"; key: string } | { type: "peer_stopped" } | { type: "chain_tone"; tone: ChainToneKind } | { type: "chain_prompt" } | { type: "connected_chime" } | { type: "alarm_acknowledged"; until_ms: number } | { type: "quality_changed"; quality: LinkQuality; cause: QualityCause | null } | { type: "quiet_send_leak"; kbps: number; mb_per_night: number } | { type: "manage_places"; places: ManagedPlace[]; connected: number } | { type: "manage_result"; id: number; outcome: ManageOutcome } | { type: "check_code"; code: string } | { type: "invite_offered"; invite: string } | { type: "invite_refused"; reason: InviteRefusal } | { type: "invite_declined" } | { type: "invite_joined"; name: string; check: string } | { type: "noise_alert"; rms: number; probe: boolean; event_id: number; continued: boolean } | { type: "short_vibration"; event_id: number } | { type: "noise_ended"; event_id: number; last_loud_ms: number; ended_ms: number; reacted: boolean } | { type: "alert_channel_due"; event_id: number; channel: AlertChannel } | { type: "alert_tone_due"; event_id: number; index: number } | { type: "notification_realert_due"; event_id: number; index: number } | { type: "alert_volume_step"; event_id: number; index: number } | { type: "start_volume_tested"; event_id: number; word: StartVolumeWord } | { type: "child_state_result"; id: number; delivered: boolean; nobody_else: boolean; held: boolean; ask: boolean; other_name: string } | { type: "other_child_state"; mode: ChildStateMode; name: string; reason: ChildStateReason | null; until_in_ms: number | null } | { type: "child_state_ask"; attempt: number } | { type: "ask_loud_child"; other_name: string } | { type: "own_child_state_time"; next_ask_in_ms: number | null } | { type: "child_state_ended"; reason: ChildStateReason } | { type: "pause_started"; until_ms: number } | { type: "pause_changed"; until_ms: number } | { type: "pause_ended"; reason: PauseEndReason } | { type: "noise_alert_started"; event_id: number; soft: boolean; test: boolean } | { type: "soft_window_opened"; until_ms: number } | { type: "soft_window_closed" } | { type: "peer_heartbeat"; seq: number; rms: number | null; active: boolean } | { type: "peer_status"; status: DeviceStatus } | { type: "noise_gate_request"; state: GateRequestState } | { type: "gate_control"; allowed: boolean } | { type: "noise_gate_request_too_soon" } | { type: "noise_gate_undo"; available: boolean } | { type: "low_battery"; pct: number; critical: boolean } | { type: "charger_unplugged" } | { type: "missed_events"; count: number; max_rms: number; complete: boolean; down_ms: number } | { type: "noise_alert_sent"; rms: number } | { type: "noise_gate_changed"; threshold: number; hold_ms: number; window_ms: number; source: GateSource } | { type: "listen_changed"; enabled: boolean } | { type: "listen_until"; until_ms: number } | { type: "places_full" } | { type: "refused_places_full" } | { type: "removed" } | { type: "refused_removed" } | { type: "failed"; reason: string } | { type: "parent_pinned"; secret: string; window_until_s?: number } | { type: "parent_connected"; name: string } | { type: "baby_connected"; name: string } | { type: "mailboxes_updated"; mailboxes: InviteMailbox[] } | { type: "hint"; key: string; active: boolean } | { type: "talk_changed"; state: TalkState } | { type: "talk_active"; active: boolean; duration_ms: number } | { type: "noise_paused"; paused: boolean } | { type: "talk_playback"; result: PlaybackResult };

export type LinkInput = { type: "start"; entropy: number } | { type: "wall_clock"; unix_s: number } | { type: "stop" } | { type: "acknowledge_alarm" } | { type: "acknowledge_peer_stopped" } | { type: "keep_trying" } | { type: "network_available" } | { type: "mailbox_opened"; id: MailboxId } | { type: "mailbox_closed"; id: MailboxId; reason: string } | { type: "mailbox_frame"; id: MailboxId; bytes: string } | { type: "lan_candidate"; host: string; port: number } | { type: "lan_listener"; host: string; port: number; join?: boolean } | { type: "lan_listener_stopped" } | { type: "attempt_local_description"; attempt: number; sdp_type: string; sdp: string } | { type: "attempt_local_ice"; attempt: number; candidate: IceCandidate } | { type: "attempt_data_open"; attempt: number } | { type: "attempt_data_message"; attempt: number; text: string } | { type: "attempt_data_closed"; attempt: number } | { type: "attempt_dtls_fingerprint"; attempt: number; fingerprint: string } | { type: "attempt_pc_state"; attempt: number; state: string } | { type: "audio_level"; rms: number } | { type: "device_status"; status: DeviceStatus } | { type: "set_noise_gate"; threshold: number; hold_ms: number; window_ms: number | null } | { type: "restore_own_gate"; threshold: number; hold_ms: number; window_ms: number } | { type: "set_audio_tail"; tail_ms: number } | { type: "ice_stats"; attempt: number; stats: IceStats } | { type: "rtp_loss"; fraction: number } | { type: "quiet_send_leak"; kbps: number } | { type: "audio_resume_failed" } | { type: "set_listen"; enabled: boolean } | { type: "extend_listen" } | { type: "request_probe" } | { type: "set_alert_setting"; vibration: ChannelPlan; sound: ChannelPlan } | { type: "set_adapt_start_volume"; enabled: boolean } | { type: "set_fixed_start_level"; step: number } | { type: "set_microphone_allowed"; allowed: boolean } | { type: "set_speaker_route"; speaker: boolean } | { type: "ambient_frames"; values: number[] } | { type: "ambient_unavailable" } | { type: "start_pause" } | { type: "end_pause" } | { type: "extend_pause" } | { type: "restore_pause"; until_ms: number } | { type: "restore_soft_window"; until_ms: number } | { type: "acknowledge_noise" } | { type: "start_child_state"; mode: ChildStateMode } | { type: "end_child_state"; reason: ChildStateReason } | { type: "confirm_child_state" } | { type: "alerts_on" } | { type: "request_rejoin" } | { type: "request_manage_list" } | { type: "remove_parent_device"; id: number } | { type: "request_invite" } | { type: "cancel_invite" } | { type: "confirm_invite"; accept: boolean } | { type: "set_other_parent"; state: OtherParent; gate: GateRelation | null } | { type: "set_manage_info"; manager: boolean; changes: number } | { type: "request_quiet" } | { type: "request_noise_gate"; threshold: number | null; hold_ms: number | null; window_ms: number | null } | { type: "undo_noise_gate" } | { type: "quiet_applied"; state: DeviceStatus } | { type: "set_talk"; pressed: boolean } | { type: "talk_mic_attached" } | { type: "talk_mic_failed" } | { type: "alert_preempts_talk" } | { type: "talk_chime_done"; attempt: number } | { type: "set_talk_back"; enabled: boolean; level: TalkLevel; chime: boolean } | { type: "talk_settings_opened" } | { type: "set_talk_muted"; muted: boolean } | { type: "set_raw_capture"; raw: boolean } | { type: "talk_rtp_outside_grant"; attempt: number } | { type: "talk_level"; rms: number } | { type: "tick" };

export type LinkState = "connecting" | "connected" | "reconnecting" | "peer_stopped" | "failed_needs_user" | "stopped";

export type MailboxKind = "relay" | "lan";

export type Ringer = "normal" | "vibrate" | "silent" | "unknown";

export type Role = "baby" | "parent";

export type SessionEvent = { type: "state_changed"; state: SessionState } | { type: "pairing_verified" } | { type: "heartbeat"; seq: number; rms: number | null; battery: number | null } | { type: "noise_alert"; rms: number; probe: boolean } | { type: "link_lost"; reason: string } | { type: "failed"; reason: string };

export type SessionState = "connecting" | "joined" | "connected" | "verified" | "failed" | "closed";


/**
 * The baby unit's hub (`multi-parent-pairings`): one link per parent pairing. The web baby unit
 * stays single, so only tests and tools drive it today.
 */
export class WasmBabyHub {
    free(): void;
    [Symbol.dispose](): void;
    /**
     * Returns a JSON array of `HubAction`s.
     */
    handle(now_ms: number, input_json: string): string;
    constructor(config_json: string);
}

/**
 * ADR-017 link. `now_ms` must be monotonic (clamp `Date.now()` so it never goes backwards).
 */
export class WasmLink {
    free(): void;
    [Symbol.dispose](): void;
    /**
     * Returns a JSON array of `LinkAction`s.
     */
    handle(now_ms: number, input_json: string): string;
    constructor(config_json: string);
    roomId(): string;
}

export class WasmSession {
    free(): void;
    [Symbol.dispose](): void;
    /**
     * Returns a JSON array of actions.
     */
    handle(now_ms: number, input_json: string): string;
    constructor(config_json: string);
}

/**
 * JSON of the `AlarmToneDemo` (segments and gain) for a stored id and `kind` (`"preview"` or
 * `"test"`). Throws `not_our_code` for any other kind.
 */
export function alarmToneDemo(id: string, kind: string): string;

/**
 * JSON array of the built-in connection alarm tones (`AlarmTone[]`) in picker order. Throws
 * `not_our_code` if serialization fails (it cannot for these types).
 */
export function alarmTones(): string;

/**
 * JSON array of the delays (milliseconds) a custom channel offers besides Off.
 */
export function alertDelaysMs(): string;

/**
 * JSON of the `AlertSetting` of a preset (`"sound_and_vibration"`, `"vibrate_first"`,
 * `"screen_and_sound"`, `"vibrate_only"`, `"screen_only"`). Throws `not_our_code` for any other id.
 */
export function alertPresetSetting(preset: string): string;

/**
 * Whether the `AlertSetting` JSON is risky (no sound). Throws `not_our_code` for malformed JSON.
 */
export function alertSettingRisks(setting: string): boolean;

/**
 * Builds the v4 invite text from a JSON array of `{"kind","url"}` mailboxes (the
 * `packages/core-wasm` wrapper passes typed values). Throws the snake_case error key if the inputs
 * are not a valid invite or the protected entries alone exceed the size budget.
 */
export function buildInvite(psk: Uint8Array, mailboxes_json: string, expires_at_epoch_s: number, allow_dev_loopback: boolean): string;

export function conformanceEval(case_json: string): string;

/**
 * JSON array (`ToneSegment[]`) of the positive tone on connection.
 */
export function connectedChime(): string;

/**
 * Validates a custom alert setting from JSON `ChannelPlan`s. Throws `no_channel_now` or
 * `delay_not_offered` when refused, `not_our_code` for malformed JSON; otherwise returns the
 * `AlertSetting` JSON.
 */
export function customAlertSetting(vibration: string, sound: string): string;

/**
 * The relay admission key of a pairing (base64url, 43 characters) from its PSK in base64url, the
 * form the web controller holds. Local PC mode hands it to the local binary (`PUT /admission`);
 * the PSK itself never leaves the page. Throws `not_our_code` for a PSK that is not base64url.
 */
export function deriveAdmissionKey(psk_b64url: string): string;

export function deriveRoomId(psk: Uint8Array): string;

/**
 * "Only same Wi-Fi or my own server" for a new invite: a JSON array of `{"kind","url"}` mailboxes
 * without the relay entries whose host is `project_host`. Throws `not_our_code` for bad JSON.
 */
export function filterOnlyLocal(mailboxes_json: string, project_host: string): string;

/**
 * Which warning a noise gate earns: `none`, `alerts_late` (hold above 10 s) or
 * `may_not_hear_quiet_crying` (threshold above -30 dBFS, which wins when both apply).
 */
export function gateWarning(threshold: number, hold_ms: number): string;

/**
 * JSON array of every UI key the core can emit.
 */
export function messageKeys(): string;

/**
 * Lowest noise-gate threshold any message or setting may carry (linear RMS, about -56 dBFS).
 */
export function minNoiseThreshold(): number;

/**
 * Parses a scanned or pasted v4 invite. Returns JSON, `{"type":"ok","psk_b64url":..,"mailboxes":
 * [{"kind":"relay"|"lan","url":..}],"expires_at_epoch_s":..}` or `{"type":"error","error":
 * "not_our_code"|"incomplete_paste"|"expired"}`; the `packages/core-wasm` wrapper turns it into a
 * typed result. `now_epoch_s` is wall-clock seconds; `allow_dev_loopback` is for dev builds only.
 */
export function parseInvite(text: string, now_epoch_s: number, allow_dev_loopback: boolean): string;

/**
 * JSON of the `PeerSilence` (`{status, web_client}`) for a baby's `DeviceStatus` as JSON, or
 * `null` when no status arrived yet. Throws `not_our_code` for JSON that is not a status.
 */
export function peerSilence(status_json: string): string;

/**
 * JSON of the `AlarmTone` for a stored id; an unknown, empty or overlong value gives `classic`.
 * Throws `not_our_code` if serialization fails (it cannot for these types).
 */
export function resolveAlarmTone(id: string): string;

/**
 * How long a parent waits for a quiet request to be answered before it shows a failure (ms).
 */
export function silenceRequestWindowMs(): number;

/**
 * JSON array (`ToneSegment[]`) of the urgent tone of the not-connected chain (fixed).
 */
export function urgentTone(): string;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly __wbg_wasmbabyhub_free: (a: number, b: number) => void;
    readonly __wbg_wasmlink_free: (a: number, b: number) => void;
    readonly __wbg_wasmsession_free: (a: number, b: number) => void;
    readonly alarmToneDemo: (a: number, b: number, c: number, d: number, e: number) => void;
    readonly alarmTones: (a: number) => void;
    readonly alertDelaysMs: (a: number) => void;
    readonly alertPresetSetting: (a: number, b: number, c: number) => void;
    readonly alertSettingRisks: (a: number, b: number, c: number) => void;
    readonly buildInvite: (a: number, b: number, c: number, d: number, e: number, f: number, g: number) => void;
    readonly conformanceEval: (a: number, b: number, c: number) => void;
    readonly connectedChime: (a: number) => void;
    readonly customAlertSetting: (a: number, b: number, c: number, d: number, e: number) => void;
    readonly deriveAdmissionKey: (a: number, b: number, c: number) => void;
    readonly deriveRoomId: (a: number, b: number, c: number) => void;
    readonly filterOnlyLocal: (a: number, b: number, c: number, d: number, e: number) => void;
    readonly gateWarning: (a: number, b: number, c: number) => void;
    readonly messageKeys: (a: number) => void;
    readonly minNoiseThreshold: () => number;
    readonly parseInvite: (a: number, b: number, c: number, d: number, e: number) => void;
    readonly peerSilence: (a: number, b: number, c: number) => void;
    readonly resolveAlarmTone: (a: number, b: number, c: number) => void;
    readonly silenceRequestWindowMs: () => number;
    readonly urgentTone: (a: number) => void;
    readonly wasmbabyhub_handle: (a: number, b: number, c: number, d: number, e: number) => void;
    readonly wasmbabyhub_new: (a: number, b: number, c: number) => void;
    readonly wasmlink_handle: (a: number, b: number, c: number, d: number, e: number) => void;
    readonly wasmlink_new: (a: number, b: number, c: number) => void;
    readonly wasmlink_roomId: (a: number, b: number) => void;
    readonly wasmsession_handle: (a: number, b: number, c: number, d: number, e: number) => void;
    readonly wasmsession_new: (a: number, b: number, c: number) => void;
    readonly __wbindgen_add_to_stack_pointer: (a: number) => number;
    readonly __wbindgen_export: (a: number, b: number) => number;
    readonly __wbindgen_export2: (a: number, b: number, c: number, d: number) => number;
    readonly __wbindgen_export3: (a: number, b: number, c: number) => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
