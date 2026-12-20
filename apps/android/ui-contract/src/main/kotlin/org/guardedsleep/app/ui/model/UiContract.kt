// aihealth: disable=primitive_obsession -- the contract is the flat port of every screen value;
// adding the cap types pushed it past ten typed parameters and woke the check on old fields
package org.guardedsleep.app.ui.model

import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.StateFlow

/*
 * Contract between the Compose UI and the platform layer (ADR-018, alpha-ux-flows.md).
 * The UI renders only these plain models and calls only these actions; the platform layer maps the
 * Rust core's Link status/events (UniFFI) onto them. Keeping UniFFI types out of the UI lets
 * screenshot tests run on the JVM without the native core.
 *
 * Times: `*ElapsedMs` = SystemClock.elapsedRealtime() (durations, countdowns);
 * `*WallMs` = System.currentTimeMillis() (clock times shown to the user, e.g. "quiet since 02:14").
 */

enum class Role {
    BABY,
    PARENT,
}

/** Link state per ADR-017 §7; IDLE = monitoring not started. */
enum class LinkPhase {
    IDLE,
    CONNECTING,
    CONNECTED,
    RECONNECTING,
    PEER_STOPPED,
    FAILED_NEEDS_USER,
    STOPPED,
}

enum class CauseHint {
    SERVER_UNREACHABLE,
    /** A pairing with a LAN address: nothing joined, so internet advice would mislead. */
    LAN_UNREACHABLE,
    PEER_ABSENT,
    MEDIA_BLOCKED,
    /** This (baby) device holds no secret for the parent and its invite is over: pair again. */
    PAIR_AGAIN,
    /**
     * Parent: the baby device does not recognise this device. Only a new code on the baby device
     * recovers it.
     */
    BABY_UNRECOGNISED,
    /** A calm hint after a day without an answer; it claims nothing about a removal. */
    BABY_UNREACHABLE,
    /**
     * The connection message outgrew its sealed envelope, so it was never sent (the core's
     * `signal_oversized`): nothing will connect until the devices are updated or paired again.
     */
    SIGNAL_TOO_LARGE,
}

/**
 * A calm hint of the core (never an alarm): the clocks of the two devices differ by more than 10
 * minutes, or no mailbox was reachable at the last reachability check while the link is verified.
 */
enum class LinkHint {
    CLOCK_SKEW,
    RECOVERY_PATH_UNAVAILABLE,
}

data class LinkUi(
    val phase: LinkPhase = LinkPhase.IDLE,
    /** Escalation level 0..3 while not connected (ADR-017 §7); 0 when connected. */
    val level: Int = 0,
    /** Last contact with the peer; drives "not reachable for m:ss". */
    val lastAliveElapsedMs: Long? = null,
    /**
     * Start of the outage: the last contact, or the run start before any contact (core
     * `down_since_ms`). Set while connecting or reconnecting; the alert counter counts from here.
     */
    val downSinceElapsedMs: Long? = null,
    /**
     * When the next escalation level starts (core `next_level_at_ms`, same clock as
     * [lastAliveElapsedMs]); null at level 3, while acknowledged and outside an outage. The UI
     * turns it into a clock time and never keeps thresholds of its own.
     */
    val nextLevelAtElapsedMs: Long? = null,
    /** "I'm checking" mute end (parent, level ≥ 2). */
    val acknowledgedUntilElapsedMs: Long? = null,
    val causeHint: CauseHint? = null,
    /**
     * A connected-since-start parent learns that two other parent devices hold the baby device
     * (core cause `places_full`); the alarm shows that cause line without any connection name.
     */
    val placesTaken: Boolean = false,
    /** Message key of a terminal failure, e.g. `pairing_key_mismatch`, `update_required`. */
    val failureKey: String? = null,
    /** The core's rating of the link; SLOW and POOR show a chip, GOOD and UNKNOWN none. */
    val quality: LinkQuality = LinkQuality.UNKNOWN,
    /** Expected alert delay in seconds while [quality] is SLOW. */
    val slowDelaySeconds: Int? = null,
    /** Why the link is slow, when the core knows. */
    val slowCause: SlowCause? = null,
    /** Round-trip time of the selected ICE pair in ms (diagnostics only). */
    val rttMs: Long? = null,
    /**
     * The baby unit has been absent for over 10 minutes: hint that a re-paired baby needs a new
     * scan.
     */
    val stalePairingHint: Boolean = false,
    /** Calm hints currently raised by the core, shown by the UI as notes. */
    val hints: Set<LinkHint> = emptySet(),
)

enum class LinkQuality {
    GOOD,
    SLOW,
    POOR,
    UNKNOWN,
}

enum class SlowCause {
    MOBILE_DATA,
    RELAYED,
}

/** One value for the parent (ADR-018 §3.3). */
enum class SilenceStatus {
    SILENT,
    SCREEN_MAY_LIGHT,
    MAY_BUZZ,
    MAY_RING,
    UNKNOWN,
    NO_ACCESS,
}

data class PeerStatusUi(
    val batteryPct: Int? = null,
    val charging: Boolean? = null,
    val silence: SilenceStatus = SilenceStatus.UNKNOWN,
    val alarmsAllowed: Boolean? = null,
    val nextAlarmMinutes: Int? = null,
    val micSilent: Boolean? = null,
    /** Baby is a browser: silence can never be read or set. */
    val isWebClient: Boolean = false,
    /**
     * Wire names of the baby unit's own warnings, e.g. "not_charging", "mic_permission_lost",
     * "page_hidden".
     */
    val unitWarnings: List<String> = emptyList(),
    /** The baby device sends no sound although it should (the core's `no_sound`). */
    val noSound: Boolean = false,
    /** Data the baby's sender emits while quiet, in kbit/s; null when none was seen. */
    val sendLeakKbps: Int? = null,
) {
    /**
     * Megabytes per night the leak costs: 4.5 per kbit/s over a 10 h night. Same figure as the
     * core's `MB_PER_NIGHT_PER_KBPS_X10` (`link/quality_flow.rs`) and the web's `night-choices.ts`.
     */
    val sendLeakMegabytesPerNight: Int?
        get() = sendLeakKbps?.let { it * 45 / 10 }
}

enum class ReadinessIssue {
    NOTIFICATIONS_BLOCKED,
    ALARM_VOLUME_ZERO,
    FULL_SCREEN_BLOCKED,
    DND_BYPASS_MISSING,
    BATTERY_OPTIMIZED,
    PARENT_BATTERY_LOW,
    HEADPHONES_CONNECTED,
    NEVER_TESTED,
    /**
     * A hint, ranked below every failing item: the alarm volume is above zero but at or below 30
     * percent of its range (`parent-alerts` "Readiness covers the alert path").
     */
    ALARM_VOLUME_LOW,

    /** The phone is on silent (`parent-alerts` "Readiness covers the alert path"). */
    SILENT_MODE,

    /** Do Not Disturb is on. */
    DND_ON,

    /** The alert follows the system route and a Bluetooth output is connected. */
    BLUETOOTH_OUTPUT,

    /**
     * A smart home output failed all its tries for an alert event (`alert-outputs`); the lowest
     * priority, below every item that affects the parent's own alert.
     */
    OUTPUT_DELIVERY_FAILED,
}

/** Listen is a tap toggle (`audio-monitoring` "Listen mode"); there is no hold or lock state. */
enum class ListenMode {
    OFF,
    ON,
}

enum class SilenceRequest {
    IDLE,
    PENDING,
    APPLIED,
    FAILED,
}

/**
 * Where the loudness words of a missed-sound report switch ("quiet", "some sound", "loud"). The web
 * client has the same two numbers in `format.ts`.
 */
object LoudnessWords {
    const val SOME_FROM = 0.15f
    const val LOUD_FROM = 0.5f
}

data class MissedEventsUi(
    val downMs: Long,
    val count: Int?,
    val complete: Boolean,
    /** UI-pass addition: end of the gap (wall clock); null = now. Start is `end - downMs`. */
    val endWallMs: Long? = null,
    /** UI-pass addition: loudest level 0..1 during the gap, when known. */
    val loudest: Float? = null,
)

/** UI-pass addition: the last finished noise event, for "Sound at {time} · lasted {duration}". */
data class SoundEventUi(val atWallMs: Long, val durationMs: Long)

/** Talk-back volume of the baby device (a baby setting; `add-talk-back` design §7). */
object TalkVolumeSteps {
    const val MIN_PCT = 10
    const val MAX_PCT = 70
    const val STEP_PCT = 10
    const val DEFAULT_PCT = 50

    /** The step nearest to [pct] on the 10..70 grid (the core snaps the same way). */
    fun snap(pct: Int): Int =
        ((pct + STEP_PCT / 2) / STEP_PCT * STEP_PCT).coerceIn(MIN_PCT, MAX_PCT)
}

/** Why a talk ended on the parent device (core `TalkEndReason`). */
enum class TalkEnd {
    RELEASED,
    LIMIT,
    NO_ANSWER,
    LINK_LOST,
    MIC_FAILED,
    ALERT,
    SWITCHED_OFF,
    STOPPED,
}

/** Why the baby device refused a talk (core `TalkDenyReason`; UNKNOWN for a newer reason). */
enum class TalkDeny {
    OFF,
    UNSUPPORTED,
    MUTED,
    BUSY,
    BUDGET,
    RATE,
    UNKNOWN,
}

/** Why the talk button is disabled before a press. */
enum class TalkUnavailable {
    OFF,
    OTHER_TALKING,
    UNSUPPORTED,
    MUTED,
    NOT_CONNECTED,
    COOLDOWN,
}

/** The talk button's state; times are on the elapsed clock. */
sealed interface TalkUi {
    data object Idle : TalkUi

    /** "One moment…": the request is on its way. */
    data object Requesting : TalkUi

    /**
     * "Speak now": the microphone is attached; the baby device ends the talk at [untilElapsedMs].
     */
    data class Talking(val untilElapsedMs: Long) : TalkUi

    data class Denied(val reason: TalkDeny, val retryAtElapsedMs: Long? = null) : TalkUi

    data class Unavailable(val reason: TalkUnavailable, val retryAtElapsedMs: Long? = null) : TalkUi
}

/** Microphone permission step of the talk button (a press without permission sends nothing). */
enum class TalkPermission {
    NONE,
    NEEDED,
    JUST_GRANTED,
    REFUSED,
}

/** Who pauses noise detection: this device's own talk, or the other parent device's. */
enum class NoisePause {
    YOU,
    OTHER,
}

/**
 * Baby: the last talk, local only ("Last talk: {name}, {time}, {duration}"). [atWallMs] is the wall
 * time at which the talk started (its end minus [durationMs]), the same on every client.
 */
data class LastTalkUi(val name: String, val atWallMs: Long, val durationMs: Long)

/** The start volume of a local test alert in words; the sheet renders it, nothing else does. */
enum class StartVolumeUi {
    FIXED,
    NOT_WORKING,
    QUIET,
    NORMAL,
    LOUD,
    VERY_LOUD,
}

/** The other parent device of a baby unit with more than one parent pairing. */
enum class OtherParentUi {
    CONNECTED,
    ABSENT,
}

/** Parent devices connected right now, of those paired (touch-wake status of the baby unit). */
data class ParentDevicesUi(val connected: Int, val total: Int)

/**
 * The claimer's view of its own claim (`parent-alerts` "Claim delivered", "Claim not delivered").
 */
enum class ClaimResultUi {
    DELIVERED,
    NOT_DELIVERED,
}

/**
 * The other parent claimed the running event: "<name or default> is going to the baby · hh:mm".
 * [name] is null when the baby unit holds no pairing name (the UI shows the default copy).
 */
data class ClaimedElsewhereUi(val sinceWallMs: Long, val name: String? = null)

/** The two child states (`parent-alerts` "With the child"): going for a visit, or staying. */
enum class ChildModeUi {
    VISIT,
    STAY,
}

/**
 * This device holds the child state. [untilWallMs] is when the next question comes (wall clock);
 * null while staying, which shows no time. [nobodyElse] is set when no other parent device is
 * connected, so nobody else is alerted.
 */
data class ChildStateUi(
    val mode: ChildModeUi,
    val untilWallMs: Long? = null,
    val nobodyElse: Boolean = false,
)

/**
 * The question "Still with the child?" is open on this device; [loudChild] marks the loud-child
 * rule (a stay only), [otherName] names the other parent device when it keeps alerting.
 */
data class ChildQuestionUi(val loudChild: Boolean = false, val otherName: String? = null)

/** What this device's own start or end answered; it stays until the next start. */
sealed interface ChildNoteUi {
    /** The start was not delivered: the other parent's device keeps alerting. */
    data class NotReached(val otherName: String?) : ChildNoteUi

    /** The question was not answered: alerts are on again. */
    data object Unconfirmed : ChildNoteUi
}

/**
 * The other parent device holds a child state: this device is silent for noise. [name] is null when
 * the baby unit holds no name (the UI shows the default copy); [untilWallMs] is null while staying.
 */
data class OtherChildStateUi(
    val mode: ChildModeUi,
    val name: String? = null,
    val sinceWallMs: Long = 0L,
    val untilWallMs: Long? = null,
)

/** Why the other parent device's state ended, for the one line that replaces it. */
enum class OtherChildEndUi {
    ENDED,
    UNCONFIRMED,
    LOST,
}

data class OtherChildEndUiNote(val end: OtherChildEndUi, val name: String? = null)

/**
 * The screen-reader path to "staying" (`parent-alerts` "Staying with a screen reader"): the first
 * activation arms, a second within [WINDOW_MS] confirms. A pure rule of the contract so the UI and
 * the acceptance tests share it; the clock is passed in.
 */
class StayArming {
    /** True when this activation confirms; false when it only arms. */
    fun activate(nowMs: Long): Boolean = false

    companion object {
        const val WINDOW_MS = 5_000L
    }
}

data class ParentMonitorState(
    val link: LinkUi = LinkUi(),
    /**
     * The baby device refused this parent because two other parent devices are using it; the notice
     * screen shows until OK.
     */
    val placesFull: Boolean = false,
    /**
     * A manager removed this device from the baby device (`parent-manager-role`); the card shows
     * until OK. The text names no device.
     */
    val removed: Boolean = false,
    /** "Manage places" on the monitor (`parent-manager-role`). */
    val manageEntry: ManageEntryUi = ManageEntryUi.HIDDEN,
    /** The list the baby unit sent after [AppController.requestManagePlaces]; null before. */
    val places: ManagePlacesUi? = null,
    /**
     * Manage changes tonight that this device has not acknowledged; null when none. Shown as "A
     * parent device was removed" and "Tonight: N changes" until
     * [AppController.acknowledgeRemovalNotice]. Names no device.
     */
    val removalNotice: Int? = null,
    /** "Invite a parent device" on the monitor (`parent-invites-parent`). */
    val inviteEntry: InviteEntryUi = InviteEntryUi.HIDDEN,
    /** The invite in progress on this device; memory only, null when none. */
    val invite: InviteUi? = null,
    /** The path of the live link; null until a link is up. */
    val connectionPath: ConnectionPath? = null,
    /**
     * Whether the other parent device is connected (`connection-status` "Other parent status");
     * null with one parent pairing, before the baby says, and while this link is not connected.
     */
    val otherParent: OtherParentUi? = null,
    val peer: PeerStatusUi = PeerStatusUi(),
    /** Live level 0..1 of the received baby audio (meter). */
    val level: Float = 0f,
    /**
     * False while the baby's level is unknown (a heartbeat without a level, or none for 12 s while
     * no audio streams): the strip shows the no-sound look and "All quiet since" is hidden
     * (`audio-monitoring` "The parent shows an unknown level apart from silence").
     */
    val levelKnown: Boolean = true,
    /**
     * Start of the current quiet period; null while disconnected or unknown (never "All quiet"
     * then).
     */
    val quietSinceWallMs: Long? = null,
    val noiseAlertActive: Boolean = false,
    /**
     * The "I'm going to the baby" claim is offered: a real noise alert runs, a second parent device
     * is connected and no claim waits for its answer (`parent-alerts` "Going-to-the-baby claim").
     */
    val claimOffered: Boolean = false,
    /** The answer to this phone's claim; null before a claim and after the event ends. */
    val claimResult: ClaimResultUi? = null,
    /** Set while another parent's claim silences this phone's tone and vibration. */
    val claimedElsewhere: ClaimedElsewhereUi? = null,
    /**
     * "I'm going to the child" is offered: a real noise alert runs (also without a second parent).
     */
    val childGoOffered: Boolean = false,
    /** This device holds a child state; null when it holds none. */
    val childState: ChildStateUi? = null,
    /** The question "Still with the child?" is open. */
    val childQuestion: ChildQuestionUi? = null,
    /** The answer to this device's own start or end of a state, until the next start. */
    val childNote: ChildNoteUi? = null,
    /** The other parent device's state; this device is silent for noise while it runs. */
    val otherChildState: OtherChildStateUi? = null,
    /** The line that replaces the other parent's state after it ended,. */
    val otherChildEnd: OtherChildEndUiNote? = null,
    /**
     * The alert setting of this monitoring run as the parent platform last handed it to the core;
     * null before the run sends one. The quick switch changes it, never the stored default.
     */
    val alertSetting: AlertSettingUi? = null,
    /**
     * The parent dismissed the risky chip in this monitoring run (`risky-chip-warn-dismiss`). Held
     * in memory only and cleared at the next start; never stored.
     */
    val riskyChipDismissed: Boolean = false,
    /**
     * Start of the current room activity (`audio-monitoring` "Room activity is calm"); null while
     * the room is not active, the link is down or it is unknown.
     */
    val roomActiveSinceWallMs: Long? = null,
    /** The "Sensitivity" control of this link (`parent-adjusts-sensitivity`). */
    val sensitivity: SensitivityUi = SensitivityUi(),
    val listen: ListenMode = ListenMode.OFF,
    /**
     * The one mute state of the baby's audio, exactly what the engine is told: audible only while
     * the sound channel of the running event has started or Listen is on (`rework-noise-alerting`
     * 5.6). Muted before anything plays.
     */
    val audioMuted: Boolean = true,
    /**
     * Start of this monitoring run on the elapsed clock, for "Monitoring for {duration}"; null
     * before the run starts.
     */
    val monitoringSinceElapsedMs: Long? = null,
    val readiness: List<ReadinessIssue> = emptyList(),
    /** The alert output now and the hint after it fell back (Android only; web claims none). */
    val output: OutputUi = OutputUi(),
    val silenceRequest: SilenceRequest = SilenceRequest.IDLE,
    val missed: MissedEventsUi? = null,
    /**
     * Length of the last outage while the "Connected again" card is shown: set at recovery, kept
     * until [AppController.dismissRestored], replaced by a new outage.
     */
    val restoredAfterMs: Long? = null,
    val securityWarning: Boolean = false,
    /**
     * The 5-minute prompt card ("Keep trying", "Stop monitoring") is shown: no connection yet since
     * the user started monitoring and the core's chain reached its urgent step.
     */
    val connectionPrompt: Boolean = false,
    /** UI-pass additions (defaults keep the platform layer source compatible). */
    val noiseSinceWallMs: Long? = null,
    val noiseIsTest: Boolean = false,
    /**
     * The baby unit's real noise threshold (from peer_status), so the meter can draw it; null until
     * known.
     */
    val babyThreshold: Float? = null,
    val lastSound: SoundEventUi? = null,
    /** Parent phone's own battery percent, for "Your phone is at {percent}". */
    val ownBatteryPct: Int? = null,
    /**
     * What the test alert sheet says about the start volume (`parent-alerts` "Test alert names the
     * start volume"); null before a test decided it and after the sheet closed. Never saved state,
     * never a number: only the word.
     */
    val testStartVolume: StartVolumeUi? = null,
    /** Talk-back (`add-talk-back`). */
    val talk: TalkUi = TalkUi.Idle,
    /** How the last talk ended; null before the first and after the next press. */
    val talkEnd: TalkEnd? = null,
    val talkPermission: TalkPermission = TalkPermission.NONE,
    val noisePause: NoisePause? = null,
    /** The baby device's playback check could not hear the last voice ("may not be audible"). */
    val talkUnconfirmed: Boolean = false,
    /** Three unconfirmed talks in a row: shown before the next press, never a denial. */
    val talkAudibleUncertain: Boolean = false,
    /**
     * Your own microphone has picked up (almost) no sound for a while during the talk: shown as a
     * line, never spoken while the microphone is open.
     */
    val talkMicSilent: Boolean = false,
    /** The Listen runs until then (the core's end, in elapsed ms); null when none runs. */
    val listenUntilElapsedMs: Long? = null,
    /**
     * Noise alerts are paused (`rework-noise-alerting`); null when they are not. Rendered from the
     * core's pause events, never decided here.
     */
    val pause: PauseUi? = null,
    /**
     * The gentle-alert window after a pause is open until then (wall clock); null when it is not.
     * Rendered from the core's `SoftWindowOpened` (and the restored window), never decided here.
     */
    val softWindowUntilWallMs: Long? = null,
    /**
     * Quiet just ended: the end note shows until then (wall clock); null when it does not. Follows
     * the core's `PauseEnded` reason.
     */
    val pauseEndedNoteUntilWallMs: Long? = null,
    /** The end note follows the parent's own tap on the Quiet chip and reads "Watching.". */
    val pauseEndedByTap: Boolean = false,
)

/**
 * Quiet on this device (`one-quiet-rule`): it ends at [untilWallMs] or by a breakthrough, which the
 * core decides. There is no Undo and no duration choice. Kotlin keeps the core's word "pause".
 */
data class PauseUi(val untilWallMs: Long)

/** True while a pause is running at [wallNowMs]. */
fun ParentMonitorState.pausedAt(wallNowMs: Long): Boolean = (pause?.untilWallMs ?: 0L) > wallNowMs

/** The baby device's battery levels that matter (`parent-alerts` "Baby battery warnings"). */
object BabyBattery {
    /** Below this, while not charging, the baby unit asks to be plugged in. */
    const val LOW_PCT = 15

    /** Below this the warning is critical, charging or not. */
    const val CRITICAL_PCT = 5
}

/**
 * What the baby kiosk's parent chip says, derived from the core link states of all parent links
 * (`connection-status` "Baby parent-monitoring state table"); the platform runs no timer for it.
 */
enum class ParentChipUi {
    /** At least one parent link is `connected` and verified. */
    MONITORING,
    /** No link connected yet in this run, or the last one is reconnecting below level 2. */
    WAITING,
    /** The last connected link stopped on purpose, or the core raised `link_lost`. */
    NOT_MONITORING,
}

data class BabyMonitorState(
    val link: LinkUi = LinkUi(),
    /** The parent chip of the kiosk, set by the platform from the core link states. */
    val parentChip: ParentChipUi = ParentChipUi.WAITING,
    /** Connected of paired parent devices; null unless two parent pairings exist. */
    val parentDevices: ParentDevicesUi? = null,
    /**
     * Manage changes tonight a manager made, until the kiosk acknowledges them; null when none
     * (`parent-manager-role` "Notices after a removal stay until seen").
     */
    val removalNotice: Int? = null,
    val micLevel: Float = 0f,
    val threshold: Float = Sensitivity.DEFAULT_THRESHOLD,
    val holdSeconds: Int = 5,
    val silenceApplied: Boolean? = null,
    /**
     * Quiet mode was turned on by the parent's request, not by this device (platform memory only:
     * lost on a process restart, cleared when quiet mode ends or monitoring stops).
     */
    val silenceByParent: Boolean = false,
    val dndAccess: Boolean = false,
    val kioskLocked: Boolean = false,
    /** A previous DND rule was restored after a crash; show the notice once. */
    val silenceRestoredNotice: Boolean = false,
    val micSilent: Boolean = false,
    /** UI-pass addition: the parent is listening (shown on touch-wake only). */
    val parentListening: Boolean = false,
    /**
     * The name the pinned parent device sent over the verified DataChannel ("Connected to {name}");
     * null unless connected, empty when it sent none.
     */
    val parentName: String? = null,
    /**
     * Megabytes per night the sender wastes while quiet (browser that keeps sending); null if none.
     */
    val quietSendMegabytes: Int? = null,
    /** A device that is not the paired parent tried to connect (the core refused it). */
    val securityWarning: Boolean = false,
    /**
     * The elapsed-realtime time of the first verified contact with a parent device in this run;
     * null until then. The kiosk shows its set-up confirmation for 60 s from here.
     */
    val firstContactElapsedMs: Long? = null,
    /** This device's own battery percent; null until the platform has read it. */
    val ownBatteryPct: Int? = null,
    /** This device is plugged in (any power source), as the platform reads it. */
    val ownPlugged: Boolean = false,
    /** The charger was plugged in at some time in this run: a later unplug needs attention. */
    val chargerSeen: Boolean = false,
    /** A parent's voice plays now (static indicator under the edge). */
    val parentTalking: Boolean = false,
    /** The last finished talk of this run, local only. */
    val lastTalk: LastTalkUi? = null,
    /**
     * One entry per parent with its own gate values (`parent-adjusts-sensitivity` D9); empty while
     * every link follows the baby's default.
     */
    val parentGates: List<ParentGateUi> = emptyList(),
    /** The slider is the default for new and unchanged parents, not for every link. */
    val thresholdIsDefault: Boolean = false,
)

enum class PairingPhase {
    /** Baby: no microphone permission, so no code is made and nothing connects (`device-setup`). */
    NEEDS_MICROPHONE,
    SHOWING_CODE,
    EXPIRED,
    SCANNING,
    CONNECTING,
    PAIRED,
    FAILED,
}

enum class PairingError {
    CAMERA_DENIED,
    NOT_OUR_CODE,
    EXPIRED,
    KEY_MISMATCH,
    ALREADY_PAIRED,
    UNREACHABLE,
    INCOMPLETE_PASTE,

    /** The baby unit did not accept this device as a new parent (`parent-invites-parent`). */
    NOT_ACCEPTED,
}

data class PairingState(
    val phase: PairingPhase,
    /** Baby: QR / copyable payload. Never logged. */
    val codePayload: String? = null,
    val expiresAtElapsedMs: Long? = null,
    val error: PairingError? = null,
    /** Joining parent: the 4-digit check code to read out in the room; no key material. */
    val checkCode: String? = null,
) {
    // The payload contains the PSK: keep it out of logs and crash reports.
    override fun toString(): String =
        "PairingState(phase=$phase, codePayload=${if (codePayload == null) "null" else "<redacted>"}, error=$error)"
}

enum class Theme {
    DARK,
    LIGHT,
    SYSTEM,
}

enum class AlertOutput {
    DEFAULT,
    SPEAKER_ONLY,
}

/**
 * Night mode choice (`ui-appearance` "Night mode"): off, on, or by the daily time window
 * ([NightSchedule]). A presentation preference kept on the device; the core never sees it.
 */
enum class NightMode {
    OFF,
    ON,
    AUTO,
}

/**
 * A manual change made while the mode is [NightMode.AUTO]: it wins over the window until
 * [untilWallMs], the next start or end of the window (`ui-appearance` "Automatic night mode by
 * time").
 */
data class NightOverride(val active: Boolean, val untilWallMs: Long)

data class SettingsState(
    val theme: Theme = Theme.DARK,
    /** null = follow system; else "en", "de", "fr", "es". */
    val language: String? = null,
    val threshold: Float = Sensitivity.DEFAULT_THRESHOLD,
    val holdSeconds: Int = 5,
    /** Baby: the window of the loud-time rule (`alarm-on-intermittent-crying`), stored. */
    val windowSeconds: Int = NoiseChoices.DEFAULT_WINDOW_SECONDS,
    /** Baby: seconds the audio keeps running after the last loud sample (`audio-monitoring`). */
    val audioTailSeconds: Int = NoiseChoices.DEFAULT_TAIL_SECONDS,
    val alertOutput: AlertOutput = AlertOutput.DEFAULT,
    /**
     * Parent: the default alert setting every start of monitoring uses (`parent-alerts` "Default
     * alert setting"). Stays on this device. Sound and vibration is the built-in default.
     */
    val defaultAlertSetting: AlertSettingUi = AlertSettingUi.SOUND_AND_VIBRATION,
    /**
     * Parent: the risky settings whose warning the parent has seen (`parent-alerts` "Risky setting
     * warning": once per setting, not at every start). Stays on this device.
     */
    val acknowledgedRiskyWarnings: Set<AlertSettingUi> = emptySet(),
    val alertGainPct: Int = 100,
    /**
     * Parent: "Adapt start volume to surroundings" (`parent-alerts`), off by default, stored on
     * this device only; the microphone permission is asked when it is turned on.
     */
    val adaptStartVolume: Boolean = false,
    /** Parent: the offer on the test alert sheet was dismissed and does not come again. */
    val adaptOfferDismissed: Boolean = false,
    val silenceWhileMonitoring: Boolean = true,
    /**
     * Parent: "Also alert on my watch and wearables" (`parent-alerts`, design D2 of
     * `add-watch-and-assistive-alerts`); off posts alert notifications local-only. Never changes
     * the risk of a setting.
     */
    val alertWearables: Boolean = true,
    val advancedEnabled: Boolean = false,
    val signalingUrls: List<String> = emptyList(),
    /**
     * "Only same Wi-Fi or my own server": this device contacts no project server (no mailbox, STUN
     * or TURN) and keeps it out of the invites it builds. Task 5.3 adds the control.
     */
    val onlyLocal: Boolean = false,
    /**
     * The host of the project server from the generated public list (`data/project-server.json`),
     * set by the platform; null when the build names none. Only [signalingRows] reads it.
     */
    val projectHost: String? = null,
    /** Mirrors the sealed TURN entry; never persisted by `updateSettings`. */
    val turnUrl: String? = null,
    val turnUsername: String? = null,
    /** The password itself never leaves the platform layer. */
    val turnPasswordSaved: Boolean = false,
    val heartbeatSeconds: Int = 10,
    /** UI-pass addition: last successful test alert (settings line "Last test"). */
    val lastTestWallMs: Long? = null,
    /** Baby: parents may talk through this device (switch of the single pairing; default on). */
    val talkBackEnabled: Boolean = true,
    /** Percent of the alarm stream maximum, a step from 10 to 70 ([TalkVolumeSteps]). */
    val talkVolumePct: Int = TalkVolumeSteps.DEFAULT_PCT,
    /** Baby: a soft chime announces a talk. */
    val talkChime: Boolean = true,
    /**
     * Parent: the screen flash accompanies noise alerts and fault alerts (`parent-alerts` "Screen
     * flash option"); off unless the parent turns it on. Stays on this device.
     */
    val flashEnabled: Boolean = false,
    /** Parent: the one-time "hold to talk" coach mark was shown. */
    val talkCoachSeen: Boolean = false,
    /**
     * Parent: the connection alarm tone, always one of [AlarmTones.IDS] ([AlarmTones.normalize]
     * keeps an unknown stored value from reaching the UI; the core resolves it again for sound).
     */
    val connectionAlarmTone: AlarmToneId = AlarmTones.DEFAULT,
    /** Night mode choice and its daily window (`NightMode.kt`); a presentation preference. */
    val nightMode: NightMode = NightMode.OFF,
    val nightFromMinute: Int = NightSchedule.DEFAULT_FROM_MINUTE,
    val nightToMinute: Int = NightSchedule.DEFAULT_TO_MINUTE,
    /** A manual change while [nightMode] is Automatic, until the next window boundary. */
    val nightOverride: NightOverride? = null,
    /** Parent: Settings › Smart home status (`alert-outputs`). */
    val smartHome: SmartHomeUi = SmartHomeUi(),
    /**
     * Name of this device that the other device shows when you set up a new connection. Plain text
     * in app settings, empty by default (`pairing` "Default name", `device-setup`).
     */
    val deviceName: String = "",
) {
    // The device name is personal text that the other device shows: it never reaches a log. The
    // rest of this state is settings, so the name's presence is all that prints.
    override fun toString(): String = "SettingsState(deviceNameSet=${deviceName.isNotEmpty()})"

    /** The signaling list as rows; the UI never compares host names itself. */
    val signalingRows: List<SignalingRowUi>
        get() = signalingUrls.map { url ->
            val host = url.substringAfter("://").substringBefore('/')
            SignalingRowUi(url, host, projectHost != null && host.equals(projectHost, true))
        }
}

/** One signaling server of the Advanced list; [isProjectServer] has the Default chip, no trash. */
data class SignalingRowUi(val url: String, val host: String, val isProjectServer: Boolean)

/**
 * The connection alarm tones the picker offers, in picker order. The recipes and the fallback live
 * in the core (`alarm_tones()`); a platform test keeps this list equal to it.
 */
object AlarmTones {
    val DEFAULT = AlarmToneId("classic")
    val IDS = listOf("classic", "low", "beacon", "rising", "chime").map(::AlarmToneId)

    /** The tone that carries best for people who hear high tones poorly (picker tag and hint). */
    val HARD_OF_HEARING = AlarmToneId("low")

    /**
     * A stored or chosen id as the UI may show it: a known id, otherwise the default. The sound
     * itself always goes through the core's `resolve_alarm_tone` (platform `AlertController`), so
     * this check can never make an alarm silent.
     */
    fun normalize(id: AlarmToneId): AlarmToneId = id.takeIf { it in IDS } ?: DEFAULT

    /** [normalize] for a raw stored string. */
    fun parse(raw: String?): AlarmToneId = normalize(AlarmToneId(raw.orEmpty()))
}

/** What the alarm tone picker plays right now (a preview or the full-volume test). */
sealed interface AlarmTonePlayback {
    data object Idle : AlarmTonePlayback

    data class Preview(val id: AlarmToneId) : AlarmTonePlayback

    data class Test(val id: AlarmToneId) : AlarmTonePlayback
}

/** Outcome of [AppController.setTurnServer]. */
enum class TurnSaveResult {
    SAVED,
    CLEARED,
    INVALID_ADDRESS,
    INVALID_CREDENTIALS,
}

/** The stable local id of a saved pairing; it prints as the raw id (test tags build on it). */
@JvmInline
value class ConnectionId(val value: String) {
    override fun toString(): String = value
}

/** The id of an alarm tone (`AlarmTones`); it prints as the raw id. */
@JvmInline
value class AlarmToneId(val value: String) {
    override fun toString(): String = value
}

/** What the user typed for the TURN server (empty fields clear it); the password never prints. */
data class TurnServerEntry(val url: String, val username: String, val password: String) {
    override fun toString(): String = "TurnServerEntry(<redacted>)"
}

/**
 * How many saved connections a device keeps, by the role of the device: a parent device keeps up to
 * [parent] baby devices, a baby device up to [baby] parent devices (`manage-saved-connections`).
 */
data class RoleCaps(val parent: ConnectionCap, val baby: ConnectionCap) {
    operator fun get(role: Role): ConnectionCap = if (role == Role.PARENT) parent else baby
}

/** A number of saved connections a device keeps. */
@JvmInline value class ConnectionCap(val count: Int)

/**
 * One saved connection (pairing) of the session role. The name is local and private: it is not part
 * of [toString], so it never reaches a log.
 */
data class ConnectionUi(
    /** The stable local id of the pairing. */
    val id: ConnectionId,
    /** The connection name; null while there is none (the UI shows a numbered default). */
    val name: String?,
    val isDefault: Boolean,
    /** This is the connection monitoring uses (or will use) in this session. */
    val selected: Boolean,
    /**
     * The local day (epoch day) of the last verified session, already clamped by the platform; null
     * reads "Never used". Not part of [toString].
     */
    val lastUsedDay: Int? = null,
    /**
     * The baby hub has a verified link to this parent device right now; it cannot be forgotten then
     * (`baby-hub-five-parents` §5). False on the parent side.
     */
    val connected: Boolean = false,
    /**
     * Baby side: this parent device may remove parent devices that are not connected
     * (`parent-manager-role`). False on the parent side.
     */
    val manager: Boolean = false,
) {
    override fun toString(): String =
        "ConnectionUi(id=$id, isDefault=$isDefault, selected=$selected)"

    companion object {
        /** The longest connection name, counted in code points (`pairing` spec: 1 to 30). */
        const val MAX_NAME_LENGTH = 30
    }
}

data class AppState(
    /**
     * The session role: what this app start opens in or runs as. Null on Home until a connection is
     * started (start mode _Ask every time_), and on the first start before the choice.
     */
    val role: Role? = null,
    /**
     * The role this device used last (or chose first). Settings shows its rows and connections
     * while [role] is null; null only before the first choice.
     */
    val lastRole: Role? = null,
    /** The default role a start without monitoring opens in; null while no role is paired. */
    val defaultRole: Role? = null,
    val onboardingDone: Boolean = false,
    /**
     * The first-start permission screen was left (every row allowed or put off): it never shows
     * again, later requests come only from the feature that needs the permission.
     */
    val permissionsIntroDone: Boolean = false,
    /**
     * The baby unit has no microphone permission (read at every refresh; the screens re-check
     * locally after a grant): Home shows the blocking warning instead of the start rows.
     */
    val microphoneNeeded: Boolean = false,
    /** A saved pairing exists (home screen shows one-tap start). */
    val paired: Boolean = false,
    val peerName: String? = null,
    /**
     * The project server this build uses as a mailbox; null when it is not (release builds until
     * the owner switches it on, or the user turned it off): Settings then shows no disclosure.
     */
    val projectServer: ProjectServerUi? = null,
    /**
     * The only-local switch is on while the saved pairing names the project server (the peer could
     * not reach it): the UI says the peer must use the same setting.
     */
    val onlyLocalPeerHint: Boolean = false,
    /**
     * The saved pairings of the session role (the last role while there is none), in slot order:
     * what Settings lists, renames and marks as default.
     */
    val connections: List<ConnectionUi> = emptyList(),
    /**
     * Today as a local epoch day, from the platform's clock: what the last-used lines count from.
     */
    val todayEpochDay: Int = 0,
    /** Home: the saved parent connections, independent of the session role. */
    val parentConnections: List<ConnectionUi> = emptyList(),
    /** Home: the saved baby connections, independent of the session role. */
    val babyConnections: List<ConnectionUi> = emptyList(),
    /** The cap of saved connections per role (filled by the platform). */
    val connectionCaps: RoleCaps = RoleCaps(ConnectionCap(5), ConnectionCap(10)),
    val monitoring: Boolean = false,
    /** Parent: the running monitoring session was started by the automatic start. */
    val autoStarted: Boolean = false,
    /**
     * False while monitoring is on but Android is not running the foreground service: show red,
     * never green.
     */
    val backgroundProtection: Boolean = true,
    val deviceCheck: DeviceCheck = DeviceCheck.UNKNOWN,
    /** Why the device check is not OK, worst first; empty while unknown or OK. */
    val deviceCheckReasons: List<DeviceCheckReason> = emptyList(),
    /** The device check's mailbox probes (host only); empty while unknown or none to probe. */
    val deviceCheckMailboxes: List<MailboxReach> = emptyList(),
) {
    // The peer's name is personal text from the other device: it never reaches a log. Connections
    // print without names already ([ConnectionUi.toString]).
    override fun toString(): String =
        "AppState(role=$role, paired=$paired, monitoring=$monitoring, " +
            "peerNameSet=${peerName != null}, connections=$connections)"

    /**
     * The role Settings, setup and pairing act for: the session role, else the one used last, else
     * the parent (a device before its first choice).
     */
    val viewRole: Role
        get() = role ?: lastRole ?: Role.PARENT

    /** The saved connections of [role] (Home and Settings list both roles). */
    fun connectionsOf(role: Role): List<ConnectionUi> =
        if (role == Role.PARENT) parentConnections else babyConnections

    /** The roles with a saved pairing (`device-setup` "Role choice and default role"). */
    val pairedRoles: Set<Role>
        get() = Role.entries.filter { connectionsOf(it).isNotEmpty() }.toSet()
}

/** Baby self-test result (ADR-010) shown on the setup checklist. */
enum class DeviceCheck {
    UNKNOWN,
    OK,
    LIMITED,
    NOT_RECOMMENDED,
}

/** One plain reason behind a device check that is not OK (copy in the catalogue). */
enum class DeviceCheckReason {
    MIC_PERMISSION_MISSING,
    MIC_SILENT,
    BATTERY_UNHEALTHY,
    BATTERY_LOW_NOT_CHARGING,
    NO_MAILBOX_REACHABLE,
    NOT_CHARGING,
    BATTERY_OPTIMIZED,
    DND_ACCESS_MISSING,
    SOME_MAILBOXES_UNREACHABLE,

    /** The room's steady level is within about 6 dB of the alert threshold. */
    ROOM_NEAR_THRESHOLD,
}

/** Whether one mailbox of the pairing answered the device check's connect probe. */
data class MailboxReach(
    /** The mailbox host only: no path, query or credentials. */
    val host: String,
    val reachable: Boolean,
)

interface AppController {
    val app: StateFlow<AppState>
    val settings: StateFlow<SettingsState>
    val parent: StateFlow<ParentMonitorState>
    val baby: StateFlow<BabyMonitorState>
    val pairing: StateFlow<PairingState?>

    /**
     * The first-start choice: sets the session role (the pairing of each role is kept) without
     * touching the start mode, which only Settings › Open at start changes.
     */
    fun chooseRole(role: Role)

    /**
     * Home "Start" on a saved connection: runs this session as [role] with pairing [id] and starts
     * monitoring. Switches the role when it is the other one, without changing the start mode or
     * deleting a pairing. Does nothing while monitoring is active or when [id] is not saved.
     */
    fun startConnection(role: Role, id: ConnectionId)

    /**
     * Home "Set up new devices" of [role]: runs this session as [role] and opens its pairing (the
     * parent's scan screen, the baby unit's invite) without any automatic start. Does nothing while
     * monitoring is active.
     */
    fun setUpNewDevices(role: Role)

    /** Sets the start mode: a role, or null for "Ask every time". */
    fun setDefaultRole(role: Role?)

    fun completeOnboarding()

    /** Leaves the first-start permission screen for good; also marks [completeOnboarding]. */
    fun completePermissionsIntro()

    /**
     * Baby: runs the device check in the background; the result lands in [AppState]. A result
     * younger than a minute is reused (no new probes) unless [force] ("Check again").
     */
    fun runDeviceCheck(force: Boolean = false)

    fun startPairing()

    fun cancelPairing()

    /** Parent: decoded QR text or pasted code. */
    fun submitPairingCode(payload: String)

    fun refreshPairingCode()

    fun startMonitoring()

    fun stopMonitoring()

    /** Forgets the pairing this session uses (the selected connection). */
    fun forgetPairing()

    // Named connections (`multi-parent-pairings`).
    /** Picks the connection of this session (not while monitoring); the default is not changed. */
    fun selectConnection(id: ConnectionId)

    /**
     * Renames connection [id] of [role]; false when the name is not 1 to 30 characters. Settings
     * lists the connections of both roles, so every action names the role of its row.
     */
    fun renameConnection(role: Role, id: ConnectionId, name: String): Boolean

    /** Marks [id] as the default of [role]: the parent also starts it when the app opens. */
    fun setDefaultConnection(role: Role, id: ConnectionId)

    /** Parent: stops monitoring (user stop); Home then lists the saved connections. */
    fun chooseAnotherConnection()

    /** Removes the default mark of [role]; Home is shown at app start again. */
    fun clearDefaultConnection(role: Role)

    /**
     * Baby: lets the parent device of connection [id] manage this device (or not), at once, also
     * while monitoring. Ignored on the parent role.
     */
    fun setConnectionManager(role: Role, id: ConnectionId, enabled: Boolean)

    /** Forgets exactly one connection of [role]; the other role keeps its pairings. */
    fun forgetConnection(role: Role, id: ConnectionId)

    /**
     * Forgets every saved connection of both roles (`manage-saved-connections`, "Forget all"):
     * records, keys, the open invite and the pause; app settings stay. True only when no record and
     * no key is left; false when something remains or while a session is active (nothing is deleted
     * then).
     */
    fun forgetAll(): Boolean

    fun updateSettings(transform: (SettingsState) -> SettingsState)

    /**
     * Parent: ask the baby for this link's own threshold (linear RMS), hold (ms) or both, in the
     * core's units (the UI converts dBFS and seconds). [windowMs] is sent only to a baby that
     * reports a window.
     */
    fun requestNoiseGate(threshold: Double?, holdMs: Long?, windowMs: Long? = null)

    /** Parent: "Undo" of the last applied request (core `LinkInput::UndoNoiseGate`). */
    fun undoNoiseGate()

    /** The warning the core gives a chosen value (linear threshold, hold in ms); chip only. */
    fun gateWarning(threshold: Double, holdMs: Long): GateWarningUi

    /** Baby: "Reset all parents", every link follows the default again. */
    fun resetAllParents()

    /** The core's setting for [preset] (the UI never rebuilds the presets). */
    fun alertPreset(preset: AlertPresetUi): AlertSettingUi

    /** The delays (milliseconds) a Custom channel offers besides Off, from the core; 0 is Now. */
    fun alertDelaysMs(): List<Long>

    /**
     * The core's check of a Custom setting: the setting, or null while the core refuses it (no
     * channel is Now). The UI never decides validity itself.
     */
    fun customAlertSetting(vibration: ChannelPlanUi, sound: ChannelPlanUi): AlertSettingUi?

    /** Whether the core counts [setting] as risky (a late or missing sound or vibration). */
    fun alertSettingRisky(setting: AlertSettingUi): Boolean

    /**
     * Parent: switches the running session to [setting] now. It is not stored; the next start uses
     * [SettingsState.defaultAlertSetting] again.
     */
    fun switchSessionAlertSetting(setting: AlertSettingUi)

    /**
     * Parent: hides the risky chip for the running monitoring run only. It changes no setting, is
     * never stored and ends at the next start.
     */
    fun dismissRiskyChip()

    /**
     * Saves the one TURN server of this device. An empty [url] removes it. An empty [password]
     * keeps the saved one while [url] and [username] are unchanged.
     */
    fun setTurnServer(entry: TurnServerEntry): TurnSaveResult

    fun clearTurnServer()

    /**
     * Parent: saves the webhook URL. An internet host is saved only with [confirmedHost] equal to
     * the host the parent was warned about.
     */
    suspend fun saveWebhookOutput(url: String, confirmedHost: String? = null): SmartHomeSaveResult

    /** Parent: saves the MQTT broker, with the same confirmation rule as the webhook. */
    suspend fun saveMqttOutput(entry: MqttEntry, confirmedHost: String? = null): SmartHomeSaveResult

    /** Parent: turns an output off; its settings, pin and confirmation go. */
    fun clearSmartHomeOutput(target: SmartHomeTarget)

    /** Parent: one test event to every saved output, no retry; the results are shown. */
    suspend fun sendSmartHomeTestEvent(): List<SmartHomeTestOutcome>

    /**
     * Parent: pins [fingerprint] for [target] after the parent confirmed "Trust this certificate".
     */
    fun trustSmartHomeCertificate(target: SmartHomeTarget, fingerprint: String)

    // Parent
    fun setListen(mode: ListenMode)

    /** Parent: "+1 min" on the running Listen. */
    fun extendListen()

    fun requestTestAlert()

    /** Parent: the setting "Adapt start volume to surroundings", off by default. */
    fun setAdaptStartVolume(enabled: Boolean)

    /** Parent: the test alert sheet closed; what it said about the start volume is dropped. */
    fun closeTestSheet()

    /** Starts Quiet: 10 minutes, no Undo; the core owns the end and the breakthrough. */
    fun startPause()

    /** "+10 min": the core moves the end 10 minutes later, at most 30 minutes from now. */
    fun extendPause()

    /** The Quiet chip: ends Quiet at once. */
    fun endPause()

    fun acknowledgeAlarm()

    /** "I'm going to the baby": claim the running noise event (screen button and notification). */
    fun claimNoise()

    /** "I'm going to the child": starts a visit (alert screen, notification and state card). */
    fun goToTheChild()

    /** "I'm staying with the child" (held for 1 s, or armed and confirmed with a screen reader). */
    fun stayWithTheChild()

    /** "Yes, still with the child" at the question. */
    fun confirmStillWithTheChild()

    /** "No longer with the child": ends the state on both parent devices. */
    fun leaveTheChild()

    /** "Alerts on": this device alerts again although the other parent holds a state. */
    fun alertsOn()

    fun requestSilenceBaby()

    fun tryReconnectNow()

    /**
     * Parent: "Keep trying" on the prompt of a run that has not connected yet. The core restarts
     * its tone chain; the transport and the orange clock stay as they are.
     */
    fun keepTrying()

    fun dismissMissedEvents()

    /** Parent: OK on the "Connected again" card; it never goes away on its own. */
    fun dismissRestored()

    /**
     * Parent: "OK, stop here too" on the notice that the baby device stopped on purpose. The core
     * stops this device's monitoring only while the link is still `peer_stopped`; a stale tap after
     * the baby device started again changes nothing.
     */
    fun acknowledgePeerStopped()

    /** OK on the "places full" notice: it and its notification end, Home shows. */
    fun acknowledgePlacesFull()

    /** OK on the "removed" card: the saved pairing is gone, its notification ends, Home shows. */
    fun acknowledgeRemoved()

    /** A manager opened "Manage places" on an unlocked device: ask the baby unit for the list. */
    fun requestManagePlaces()

    /** The manager confirmed the removal of the place [id] of the last list. */
    fun removeParentDevice(id: Long)

    /** The manager tapped "Invite a parent device": the platform asks its lock fact first. */
    fun requestInvite()

    /** Cancel, a lock, or the invite screen leaving the front: the invite ends and is cleared. */
    fun cancelInvite()

    /** "Add" or "Not this device" for the joining device; "Add" only counts while unlocked. */
    fun confirmInvite(accept: Boolean)

    /** OK on "A parent device was removed" (parent monitor or baby kiosk): the notice ends. */
    fun acknowledgeRemovalNotice()

    /**
     * "Let another parent device join" (`baby-hub-five-parents`): a connected parent asks the baby
     * device, and the unlocked baby device asks its own core, to open the places for a rejoin
     * window. The core decides: it ignores a request while a window is open, past its limit or with
     * nothing waiting.
     */
    fun letAnotherParentJoin()

    // Baby
    fun setKioskLocked(locked: Boolean)

    fun dismissSilenceRestoredNotice()

    /**
     * The baby closes the quiet-send notice; it returns only when the core reports a leak again.
     */
    fun dismissQuietSend()

    // No default bodies: every implementation (controller, fakes, previews) states each method.
    /** Parent: "Keep Bluetooth" on the readiness warning, for the connected output only. */
    fun keepBluetooth()

    /** Parent answered "Did you hear and feel it?" after a test alert. */
    fun reportTestResult(heardAndFelt: Boolean)

    // Talk-back (`add-talk-back`).
    /** Parent: the talk button went down or up (a press without permission sends nothing). */
    fun setTalk(pressed: Boolean)

    /** Parent: the app left the foreground, the screen turned off or a call started. */
    fun interruptTalk()

    /** Parent: the answer of the system microphone permission dialog. */
    fun talkPermissionResult(granted: Boolean)

    fun dismissTalkPermission()

    fun dismissTalkCoach()

    /** Baby: "Play chime" in the settings, at the chosen level. */
    fun playTalkChimeSample()

    /** Baby: an adult opened the talk-back settings (ends the "may not be audible" warning). */
    fun talkSettingsOpened()

    // Connection alarm tone (`add-connection-alarm-tone`).
    /** Parent: what the picker plays now. */
    val alarmTonePlayback: StateFlow<AlarmTonePlayback>

    /**
     * Parent: the screen flash is lit now (`parent-alerts` "Screen flash option"). The platform
     * blinks it at 1 Hz while an alert runs; the UI draws a full-screen bright layer while true.
     */
    val flashLit: StateFlow<Boolean>

    /**
     * Whether night mode is on now (`ui-appearance` "Night mode"): the setting resolved against the
     * device clock, emitting again at every window boundary. A presentation value; the UI picks the
     * Ember scheme from it. A plain `Flow` because it has no web counterpart on the controller (the
     * web resolves it in its own platform layer).
     */
    val nightActive: Flow<Boolean>

    /** Parent: plays the soft tone and two alarm cycles of tone [id] at reduced volume. */
    fun previewAlarmTone(id: AlarmToneId)

    /** Parent: plays tone [id] at full alarm volume on the alarm stream for about 8 seconds. */
    fun testAlarmTone(id: AlarmToneId)

    /** Parent: ends a running preview or test. */
    fun stopAlarmTone()

    /**
     * Dev builds only (`spike-sound-classification`): the developer sound settings, or null when
     * this build has none (alpha and release builds).
     */
    val devSettings: DevSettings?

    /**
     * The name the system gives this phone, trimmed, or null when it has none. Only a suggestion
     * for "Name of this device": nothing is stored or sent until the user confirms it.
     */
    val systemDeviceNameSuggestion: String?
}

/** What the developer sound section shows. */
data class DevSettingsState(
    val classify: Boolean = false,
    val keepAudio: Boolean = false,
    /** False when the build ships no sound engine: Classify stays off and a note is shown. */
    val engineAvailable: Boolean = false,
    val entryCount: Int = 0,
    val snippetCount: Int = 0,
    /** True while an export folder exists (it is deleted 24 h after the export). */
    val exported: Boolean = false,
)

/** The developer sound switches and actions (dev builds only). */
interface DevSettings {
    val state: StateFlow<DevSettingsState>

    fun setClassify(on: Boolean)

    /** Ignored while Classify is off: audio is only kept together with the classifier. */
    fun setKeepAudio(on: Boolean)

    /** Writes the decrypted snippets and report.jsonl to the app's external files folder. */
    fun export()

    /** Deletes every stored report entry and snippet. */
    fun deleteAll()
}

/** The cap of saved connections of a device in [role]. */
fun AppState.connectionCap(role: Role): Int = connectionCaps[role].count
