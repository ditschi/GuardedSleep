package org.guardedsleep.app.link

import org.guardedsleep.app.alerts.AlertGain
import org.guardedsleep.app.alerts.AlertSink
import org.guardedsleep.app.alerts.NoiseKind
import org.guardedsleep.app.alerts.Notice
import org.guardedsleep.app.ui.model.SoundEventUi
import uniffi.guardedsleep_core.AlertChannel
import uniffi.guardedsleep_core.LinkEvent

/** What the tracker reads of the model's other parts to decide what is audible. */
internal class NoiseNeighbours(
    val quiet: QuietState,
    val claim: ClaimTracker,
    val talk: TalkTracker,
    val listen: ListenState,
)

/**
 * The noise event of the running alert and the one derived mute state of the received audio: what
 * the core's alert events say, what the screen and the notification show for it, and when the
 * engine is told to play. The core decides every start, step and end; nothing here has a timer. Not
 * thread-safe: the [ParentModel] calls it under its lock.
 */
internal class NoiseEventTracker(
    private val clock: Clock,
    private val sink: AlertSink,
    private val effects: ParentEffects,
    private val near: NoiseNeighbours,
) {
    /** A noise event runs: set by every non-probe alert, cleared by the core's `NoiseEnded`. */
    var active = false
        private set

    /**
     * The event the core started an alert for (`NoiseAlertStarted`, not a test). Only reports of
     * this event raise the alert; the core emits no start during a pause, so a report then is
     * display only.
     */
    var raisedEventId: ULong? = null
        private set

    /**
     * The compressed test event the core runs (`NoiseAlertStarted.test`). A test is not a noise
     * event for the monitor: it never enters the event flag, `lastSound`, the event times or the
     * missed alert (`parent-alerts` "Test alert"); the core decides its length and end.
     */
    private var testEventId: ULong? = null

    /**
     * The step the sound channel of the running, unreacted event has reached; null before its first
     * volume step and after a pause, the end of the event or the reaction.
     */
    var soundStep: Int? = null
        private set

    /**
     * The start already raised the alert; the first report of that event must not raise it twice.
     */
    private var startRaised = false
    private var sinceWall: Long? = null
    private var lastWall: Long? = null

    /** When the core started an alert of the running event; the missed alert notice carries it. */
    private var missedStartWall: Long? = null

    /** What the engine was last told, so a tick does not repeat it; null after a reset. */
    private var appliedMuted: Boolean? = null

    /** A real event runs and no test does: another parent device may claim it. */
    val claimable: Boolean
        get() = active && testEventId == null

    /** The test alert shows as a noise alert on the screen only while no real event runs. */
    val isTest: Boolean
        get() = testEventId != null && !active

    val noiseSinceWallMs: Long?
        get() = if (active) sinceWall else null

    /** The last sound of the monitor: when it began and how long it lasted. */
    fun lastSound(): SoundEventUi? = sinceWall?.let {
        SoundEventUi(it, ((lastWall ?: it) - it).coerceAtLeast(0))
    }

    /** A loud report during the event moves its last-loud time. */
    fun loudReport() {
        if (active) lastWall = clock.wallMs()
    }

    /**
     * The one mute state: audible while the sound channel of the running event has started or the
     * parent listens (also the core's 60 s listen after a talk). A loud report never changes it.
     */
    fun audible(): Boolean =
        (soundStep != null && near.claim.elsewhere == null) ||
            near.listen.listening ||
            near.talk.afterListenUntil != null

    fun applyMute() {
        val muted = !audible()
        if (muted == appliedMuted) return
        appliedMuted = muted
        effects.muteRemote(muted)
    }

    /** Only the core starts a channel: the haptics here, the sound by its tone and steps. */
    fun onChannelDue(channel: AlertChannel) {
        when (channel) {
            AlertChannel.VIBRATION -> sink.vibrate()
            // The warning tone and the first volume step follow as events of their own.
            AlertChannel.SOUND -> Unit
        }
    }

    /** The child's audio starts at step 0, right after the tone, and steps up from there. */
    fun onVolumeStep(index: Int) {
        if (!(active || testEventId != null)) return
        soundStep = index
        // While listening the gain is the user's own; Listen off returns to this step.
        if (!near.listen.listening) effects.alertGain(AlertGain.pctForStep(index))
        applyMute()
    }

    /** A pause ends every alert; noise at its end comes back as a new `NoiseAlertStarted`. */
    fun onPauseStarted() {
        // The core stops every channel on a pause: sound, haptics, screen and wake lock end.
        soundStep = null
        raisedEventId = null
        startRaised = false
        effects.alertEnded()
        sink.noiseEnded()
        applyMute()
    }

    fun onEventStarted(e: LinkEvent.NoiseAlertStarted) {
        if (e.test) {
            testEventId = e.eventId
            return
        }
        missedStartWall = clock.wallMs()
        raisedEventId = e.eventId
        startRaised = true
        // A soft start after a pause end has no NoiseAlert yet (no rms): raise it as a new, real
        // alert.
        active = true
        if (sinceWall == null) sinceWall = clock.wallMs()
        lastWall = clock.wallMs()
        near.quiet.sinceWall = null
        applyMute()
        near.claim.sync()
        sink.noiseAlert(NoiseKind.NEW, false)
    }

    /** The screen and the notification; the haptics and the sound start from the core's events. */
    fun onNoise(e: LinkEvent.NoiseAlert) {
        if (e.probe) return onTest()
        val wall = clock.wallMs()
        val kind = if (e.continued) NoiseKind.CONTINUE else NoiseKind.NEW
        active = true
        if (kind == NoiseKind.NEW || sinceWall == null) sinceWall = wall
        lastWall = wall
        near.quiet.sinceWall = null
        applyMute()
        // Only an event the core started raises; a report without a start (a pause) is display
        // only.
        if (e.eventId == raisedEventId) {
            near.claim.sync()
            if (startRaised) startRaised = false else sink.noiseAlert(kind, e.probe)
        }
    }

    /**
     * A test alert (the baby injected a digital probe): the same notification channel, full-screen
     * path and audio route as a real alert, but no sound event, so the monitor never says "Sound
     * detected" for it and a real alert during the test still raises as usual.
     */
    private fun onTest() {
        effects.testAlertArrived(clock.wallMs())
        val kind = if (active) NoiseKind.CONTINUE else NoiseKind.NEW
        applyMute()
        sink.noiseAlert(kind, true)
    }

    /** The core ended the event: quiet counts from its last loud report, on the core's clock. */
    fun onNoiseEnded(e: LinkEvent.NoiseEnded, connected: Boolean) {
        if (e.eventId == testEventId) return onTestEnded()
        active = false
        near.claim.clear()
        raisedEventId = null
        startRaised = false
        soundStep = null
        val quietForMs = e.endedMs.toLong() - e.lastLoudMs.toLong()
        near.quiet.sinceWall = if (connected) clock.wallMs() - quietForMs else null
        effects.alertEnded()
        applyMute()
        sink.noiseEnded()
        // The core decides what a reaction is (`reacted`); no alert started means nothing to miss.
        missedStartWall?.takeIf { !e.reacted }?.let { sink.notice(Notice.MissedAlert(it)) }
        missedStartWall = null
    }

    /** The test ended (by itself or by a reaction): no event, no quiet time and no missed alert. */
    private fun onTestEnded() {
        testEventId = null
        soundStep = null
        effects.alertEnded()
        applyMute()
        sink.noiseEnded()
    }

    fun reset() {
        active = false
        raisedEventId = null
        startRaised = false
        sinceWall = null
        lastWall = null
        missedStartWall = null
        testEventId = null
        soundStep = null
        appliedMuted = null
    }
}
