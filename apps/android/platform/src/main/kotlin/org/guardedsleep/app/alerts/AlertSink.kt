package org.guardedsleep.app.alerts

import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import org.guardedsleep.app.ui.model.AlarmToneId
import org.guardedsleep.app.ui.model.AlarmTonePlayback
import org.guardedsleep.app.ui.model.CauseHint
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.OtherChildStateUi

enum class NoiseKind {
    /** Full alert: notification and full-screen (the channels start from the core's events). */
    NEW,

    /** Same event continues within 2 minutes: the notification is refreshed, no full-screen. */
    CONTINUE,
}

/** One-shot parent notices (alpha-ux-flows §4.13): none repeats, none loops. */
sealed interface Notice {
    data object PeerStopped : Notice

    data class LinkRestored(val downMs: Long) : Notice

    data class LowBattery(val pct: Int, val critical: Boolean) : Notice

    data object ChargerUnplugged : Notice

    data object SecurityWarning : Notice

    /** [count] is null unless the baby's summary was complete. */
    data class MissedEvents(val count: Int?, val downMs: Long) : Notice

    /** A noise event ended with no Pause and no Listen; [startedWallMs] is when it began. */
    data class MissedAlert(val startedWallMs: Long) : Notice
}

/** What the alert layer needs to know about the link to drive levels 1-3. */
data class LinkSnapshot(
    val phase: LinkPhase,
    val level: Int,
    /** "I'm checking": sound and vibration are muted while true. */
    val acknowledged: Boolean,
    val causeHint: CauseHint?,
    /** The link had verified before; a terminal failure then still alarms (defence in depth). */
    val wasConnected: Boolean = false,
    /**
     * The core chose vibration and screen without a tone (`alert_mode`, while this parent holds a
     * child state): levels 2 and 3 then never play a tone.
     */
    val screenVibration: Boolean = false,
)

/**
 * Everything the parent model can ask the platform to do with the user's attention. The Android
 * implementation is [AlertController]; JVM tests record the calls.
 */
interface AlertSink {
    fun linkState(snapshot: LinkSnapshot)

    /** `LinkLost`: escalation reached level 2 (once per outage). */
    fun linkLost(downMs: Long)

    /** The alert for the screen and the notification; the haptics start with [vibrate]. */
    fun noiseAlert(kind: NoiseKind, probe: Boolean)

    /** The event ended or was paused: every channel, the screen and the wake lock end. */
    fun noiseEnded()

    /** The core's warning tone of the alert sequence is due (the first one and every step). */
    fun warningTone() {}

    /** One short vibration, apart from the noise haptics and not silenced by anything. */
    fun pulseOnce() {}

    /**
     * The core's notification re-alert is due (`NotificationRealertDue`, at the alert start and
     * every 20 s, at most 5 per event): the notification is posted again with alerting so a paired
     * watch buzzes (`add-watch-and-assistive-alerts` D0).
     */
    fun notificationRealert()

    /**
     * The core started the vibration channel of the running alert (`AlertChannelDue(vibration)`);
     * nothing else starts the haptics (`rework-noise-alerting` 5.6).
     */
    fun vibrate()

    /**
     * The other parent device holds a child state (`true`) or no longer does (`false`): the lock
     * screen notice says "The other parent is with the child" and never a name; [name] only fills
     * the unlocked version. Silent, never a sound.
     */
    /** The other parent device's state, or null when it ends. */
    fun otherChild(state: OtherChildStateUi?) {}

    /**
     * "I'm going to the child" is offered (or not) on the alert notification (`one-quiet-rule`).
     */
    fun childGoOffered(offered: Boolean) {}

    fun notice(notice: Notice)

    /**
     * Parent: the foreground service is missing while monitoring is on; plays the level 2 feedback
     * until restored.
     */
    fun backgroundProtection(lost: Boolean)

    /** Monitoring ended: cancel every loop and notification. */
    fun clear()

    // The not-connected chain and the connection chime (`quiet-until-first-connection`); the core
    // decides every moment, the sink only plays and shows. Defaults keep other sinks compiling.
    /**
     * A soft or urgent chain tone is due; the sink decides the output (urgent adds one short
     * vibration).
     */
    fun chainTone(urgent: Boolean) {}

    /** The 5-minute prompt: a heads-up notification with its two actions (no full-screen). */
    fun chainPrompt() {}

    /** The positive tone on a connection (soft output, no vibration, no Do Not Disturb bypass). */
    fun connectedChime() {}

    /** The persistent "Not monitoring: no connection to the baby device" notification. */
    fun notConnectedNotification(shown: Boolean) {}

    /**
     * The one "places full" notification of a refused parent (`baby-hub-five-parents`): the soft
     * stage-1 tone once, a normal channel, kept until [shown] is false (OK on the notice).
     */
    fun placesFullNotification(shown: Boolean) {}

    /**
     * The one "removed" notification of a parent device a manager removed (`parent-manager-role`):
     * the soft stage-1 tone once, a normal channel, private on the lock screen, kept until [shown]
     * is false (OK on the card). The text names no device.
     */
    fun removedNotification(shown: Boolean) {}

    /**
     * The one quiet notification of "A parent device was removed" on another parent device
     * (`parent-manager-role`): normal channel, private on the lock screen, the text names no
     * device, kept until [shown] is false (OK on the banner).
     */
    fun removalNoticeNotification(shown: Boolean) {}

    // Connection alarm tone (`add-connection-alarm-tone`); defaults keep other sinks compiling.
    /** What the tone picker plays now (a preview or the full-volume test). */
    val alarmTonePlayback: StateFlow<AlarmTonePlayback>
        get() = IDLE_PLAYBACK

    /** The stored tone changed: a running alarm switches to it at its next cycle. */
    fun alarmToneChanged() {}

    /** Preview of the tone with this stored id, at reduced volume. */
    fun previewAlarmTone(id: AlarmToneId) {}

    /** Test of the tone with this stored id, at full alarm volume. */
    fun testAlarmTone(id: AlarmToneId) {}

    fun stopAlarmTone() {}

    /** The screen flash is lit now; the UI draws the bright layer while true. */
    val flashLit: StateFlow<Boolean>
        get() = DARK_FLASH
}

private val IDLE_PLAYBACK: StateFlow<AlarmTonePlayback> =
    MutableStateFlow<AlarmTonePlayback>(AlarmTonePlayback.Idle)

private val DARK_FLASH: StateFlow<Boolean> = MutableStateFlow(false)
