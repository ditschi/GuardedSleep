package org.guardedsleep.app.link

import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import org.guardedsleep.app.alerts.AlertGain
import org.guardedsleep.app.alerts.AlertSink
import org.guardedsleep.app.alerts.LinkSnapshot
import org.guardedsleep.app.alerts.NoiseKind
import org.guardedsleep.app.alerts.Notice
import org.guardedsleep.app.config.AlertPolicy
import org.guardedsleep.app.media.InboundAudioStats
import org.guardedsleep.app.silence.SilenceMapping
import org.guardedsleep.app.ui.model.AlertSettingUi
import org.guardedsleep.app.ui.model.ClaimResultUi
import org.guardedsleep.app.ui.model.ClaimedElsewhereUi
import org.guardedsleep.app.ui.model.LinkHint
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.LinkQuality
import org.guardedsleep.app.ui.model.LinkUi
import org.guardedsleep.app.ui.model.ListenMode
import org.guardedsleep.app.ui.model.MissedEventsUi
import org.guardedsleep.app.ui.model.NoisePause
import org.guardedsleep.app.ui.model.OtherParentUi
import org.guardedsleep.app.ui.model.OutputUi
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.PauseUi
import org.guardedsleep.app.ui.model.ReadinessIssue
import org.guardedsleep.app.ui.model.SoundEventUi
import org.guardedsleep.app.ui.model.StartVolumeUi
import org.guardedsleep.app.ui.model.TalkPermission
import org.guardedsleep.app.ui.model.TalkUi
import uniffi.guardedsleep_core.AlertChannel
import uniffi.guardedsleep_core.ChainToneKind
import uniffi.guardedsleep_core.DeviceStatus
import uniffi.guardedsleep_core.LinkEvent
import uniffi.guardedsleep_core.LinkStatus
import uniffi.guardedsleep_core.PlaybackResult
import uniffi.guardedsleep_core.TalkAudible
import uniffi.guardedsleep_core.TalkState
import uniffi.guardedsleep_core.silenceRequestWindowMs

/**
 * Maps the core's status and events onto [ParentMonitorState] (ADR-017 §7, alpha-ux-flows §3).
 * Touched by the core thread (events, ticks) and the UI thread (intents), hence synchronized.
 */
class ParentModel(
    private val clock: Clock,
    private val sink: AlertSink,
    private val effects: ParentEffects,
    /** The silence request window; the core owns the number. */
    silenceWindowMs: Long = silenceRequestWindowMs().toLong(),
    private val threshold: () -> Double,
) {
    private val _state = MutableStateFlow(ParentMonitorState())
    val state: StateFlow<ParentMonitorState> = _state

    private var phase = LinkPhase.IDLE
    private var last: LinkStatus? = null
    private var quality = LinkQuality.UNKNOWN
    private var statsPrev: InboundAudioStats? = null

    private val quiet = QuietState()

    /** Start of the baby room's current activity, from the heartbeat flag; null when not active. */
    private var roomActiveSinceWall: Long? = null
    private var pause: PauseUi? = null

    /** The wall-clock end of the open gentle-alert window; the core decides when one opens. */
    private var softUntilWall: Long? = null
    private val talk = TalkTracker()
    private val silenceRequest = SilenceRequestState(silenceWindowMs)

    /** A noise event runs: set by every non-probe alert, cleared by the core's `NoiseEnded`. */
    private var eventActive = false

    /** This parent sent the claim for the running event: no second tap, and its answer shows. */
    private var claimSent = false
    private var claimResult: ClaimResultUi? = null

    /** The other parent device claimed the running event (`NoiseClaimedElsewhere`). */
    private var claimedElsewhere: ClaimedElsewhereUi? = null
    private var claimedEventId: ULong? = null
    private var claimOfferedToSink = false

    /**
     * The event the core started an alert for (`NoiseAlertStarted`, not a test). Only reports of
     * this event raise the alert; the core emits no start during a pause, so a report then is
     * display only.
     */
    private var raisedEventId: ULong? = null

    /**
     * The start already raised the alert; the first report of that event must not raise it twice.
     */
    private var startRaised = false
    private var noiseSinceWall: Long? = null
    private var noiseLastWall: Long? = null

    /** When the core started an alert of the running event; the missed alert notice carries it. */
    private var missedStartWall: Long? = null

    /**
     * The compressed test event the core runs (`NoiseAlertStarted.test`). A test is not a noise
     * event for the monitor: it never enters the event flag, `lastSound`, the event times or the
     * missed alert (`parent-alerts` "Test alert"); the core decides its length and end.
     */
    private var testEventId: ULong? = null
    private var remoteLevel = 0.0
    private var remoteAt = ElapsedMs.NEVER
    /** The level of the last heartbeat; null when it carried none or none arrived this run. */
    private var heartbeatRms: Double? = null
    private var heartbeatAt = ElapsedMs.NEVER

    /**
     * The step the sound channel of the running, unreacted event has reached; null before its first
     * volume step and after a pause, the end of the event or the reaction.
     */
    private var soundStep: Int? = null

    /** What the engine was last told, so a tick does not repeat it; null after a reset. */
    private var appliedMuted: Boolean? = null

    private var listen = ListenMode.OFF
    private var monitoringSince: ElapsedMs? = null
    private var listenSince = ElapsedMs.ZERO

    private var peerStatus: DeviceStatus? = null
    private var peerStatusAt = ElapsedMs.ZERO

    private var alertSetting: AlertSettingUi? = null
    private var riskyChipDismissed = false
    private var security = false
    private var hints: Set<LinkHint> = emptySet()
    private var readiness: List<ReadinessIssue> = emptyList()
    private var output = OutputUi()
    private var ownBatteryPct: Int? = null
    private var lastSnapshot: LinkSnapshot? = null
    private var everConnected = false
    private var peerAbsentSince: ElapsedMs? = null

    private val chain = NotConnectedChain(sink)

    /** One handler per core event; a test compares the keys with the core's variants. */
    internal val eventTable =
        dispatch<LinkEvent, ElapsedMs> {
            on<LinkEvent.LinkLost> { e, _ -> sink.linkLost(e.downMs.toLong()) }
            on<LinkEvent.LinkRestored> { e, _ -> onRestored(e) }
            on<LinkEvent.SecurityWarning> { _, _ -> onSecurityWarning() }
            on<LinkEvent.PeerStopped> { _, _ -> sink.notice(Notice.PeerStopped) }
            on<LinkEvent.AlarmAcknowledged> { _, now -> publishLink(now) }
            on<LinkEvent.Hint> { e, _ -> onHint(e) }
            on<LinkEvent.NoiseAlert> { e, _ -> onNoise(e) }
            on<LinkEvent.NoiseEnded> { e, _ -> onNoiseEnded(e) }
            on<LinkEvent.PeerHeartbeat> { e, now -> onHeartbeat(e, now) }
            on<LinkEvent.ListenChanged> { e, now -> onListenChanged(e.enabled, now) }
            on<LinkEvent.NoisePaused> { e, _ -> talk.noisePaused = e.paused }
            on<LinkEvent.PeerStatus> { e, now -> onPeerStatus(e.status, now) }
            on<LinkEvent.NoiseClaimResult> { e, _ -> onClaimResult(e) }
            on<LinkEvent.NoiseClaimedElsewhere> { e, _ -> onClaimedElsewhere(e) }
            on<LinkEvent.NoiseClaimEnded> { e, _ -> onClaimEnded(e) }
            on<LinkEvent.LowBattery> { e, _ ->
                sink.notice(Notice.LowBattery(e.pct.toInt(), e.critical))
            }
            on<LinkEvent.ChargerUnplugged> { _, _ -> sink.notice(Notice.ChargerUnplugged) }
            on<LinkEvent.MissedEvents> { e, _ -> onMissed(e) }
            on<LinkEvent.TalkChanged> { e, now -> onTalkChanged(e.state, now) }
            on<LinkEvent.TalkPlayback> { e, _ ->
                talk.unconfirmed = e.result == PlaybackResult.UNCONFIRMED
            }
            // Shown nowhere on the parent: baby-side only (`TalkActive`), a gate echo (the parent
            // learns the real threshold from `peer_status`), persisted by the controller
            // (`ParentPinned`, `ParentConnected`, `MailboxesUpdated`) or carried by the status.
            onIgnored<LinkEvent.TalkActive>()
            onIgnored<LinkEvent.NoiseGateChanged>()
            onIgnored<LinkEvent.NoiseAlertSent>()
            onIgnored<LinkEvent.Status>()
            onIgnored<LinkEvent.ParentPinned>()
            onIgnored<LinkEvent.ParentConnected>()
            onIgnored<LinkEvent.MailboxesUpdated>()
            // The not-connected chain and the connection chime (`quiet-until-first-connection`):
            // the core decides when; the model only passes them on and keeps the prompt flag.
            on<LinkEvent.ChainTone> { e, _ -> chain.onTone(e.tone == ChainToneKind.URGENT) }
            on<LinkEvent.ChainPrompt> { _, _ -> chain.onPrompt() }
            on<LinkEvent.ConnectedChime> { _, _ -> chain.onChime() }
            onIgnored<LinkEvent.Failed>()
            on<LinkEvent.AlertChannelDue> { e, _ -> onChannelDue(e.channel) }
            // The core decides when; the platform only plays (no timer here).
            on<LinkEvent.AlertToneDue> { e, _ -> effects.alertTone(e.index.toInt()) }
            on<LinkEvent.AlertVolumeStep> { e, _ -> onVolumeStep(e.index.toInt()) }
            on<LinkEvent.PauseStarted> { e, now -> onPauseStarted(e, now) }
            on<LinkEvent.PauseChanged> { e, now -> onPauseChanged(e, now) }
            on<LinkEvent.PauseEnded> { _, _ -> onPauseEnded() }
            on<LinkEvent.NoiseAlertStarted> { e, _ -> onEventStarted(e) }
            on<LinkEvent.StartVolumeTested> { e, _ -> setTestStartVolume(startVolumeUi(e.word)) }
            on<LinkEvent.SoftWindowOpened> { e, now ->
                val until = wallOf(e.untilMs.toLong(), now)
                softUntilWall = until
                effects.softWindowOpened(until)
            }
        }

    /**
     * The start volume the local test alert chose, in words, for the test sheet only. Memory only:
     * no saved state, cleared when the sheet closes and when a run ends (`parent-alerts` "The
     * measurer holds nothing").
     */
    private var testStartVolume: StartVolumeUi? = null

    @Synchronized
    fun setTestStartVolume(word: StartVolumeUi?) {
        testStartVolume = word
        publish(ElapsedMs(clock.elapsedMs()))
    }

    @Synchronized
    fun reset() {
        testStartVolume = null
        phase = LinkPhase.IDLE
        last = null
        quality = LinkQuality.UNKNOWN
        statsPrev = null
        quiet.reset()
        roomActiveSinceWall = null
        everConnected = false
        peerAbsentSince = null
        chain.reset()
        eventActive = false
        clearClaim()
        raisedEventId = null
        startRaised = false
        noiseSinceWall = null
        noiseLastWall = null
        missedStartWall = null
        testEventId = null
        soundStep = null
        appliedMuted = null
        remoteLevel = 0.0
        heartbeatRms = null
        heartbeatAt = ElapsedMs.NEVER
        listen = ListenMode.OFF
        monitoringSince = null
        peerStatus = null
        talk.reset()
        silenceRequest.reset()
        alertSetting = null
        riskyChipDismissed = false
        security = false
        hints = emptySet()
        lastSnapshot = null
        publish(ElapsedMs(clock.elapsedMs()))
    }

    /** The monitoring run starts now: the hero's "Monitoring for {duration}" counts from here. */
    @Synchronized
    fun runStarted(now: ElapsedMs) {
        monitoringSince = now
        publish(now)
    }

    /** "Keep trying": closes the question; the core restarts the chain. */
    @Synchronized
    fun keepTrying() {
        if (chain.keepTrying()) publish(ElapsedMs(clock.elapsedMs()))
    }

    /**
     * The setting this run handed to the core (reset with the run, so a quick switch is not kept).
     */
    @Synchronized
    fun setAlertSetting(setting: AlertSettingUi) {
        alertSetting = setting
        // Every switch shows the chip again when the new setting is risky.
        riskyChipDismissed = false
        publish(ElapsedMs(clock.elapsedMs()))
    }

    /** The parent hides the risky chip for this run; memory only, cleared by the next start. */
    @Synchronized
    fun dismissRiskyChip() {
        riskyChipDismissed = true
        publish(ElapsedMs(clock.elapsedMs()))
    }

    @Synchronized
    fun setReadiness(issues: List<ReadinessIssue>, ownBatteryPct: Int? = null) {
        readiness = issues
        this.ownBatteryPct = ownBatteryPct
        publish(ElapsedMs(clock.elapsedMs()))
    }

    @Synchronized
    fun setOutput(output: OutputUi) {
        this.output = output
        publish(ElapsedMs(clock.elapsedMs()))
    }

    /**
     * Shows a pause that survived a restart until the core confirms it (`PauseStarted` after
     * `RestorePause`); an expired one is dropped.
     */
    @Synchronized
    fun showStoredPause(untilWallMs: Long?, noiseSeen: Boolean = false) {
        pause =
            untilWallMs
                ?.takeIf { it > clock.wallMs() }
                ?.let {
                    PauseUi(untilWallMs = it, noiseSeen = noiseSeen)
                }
        publish(ElapsedMs(clock.elapsedMs()))
    }

    /**
     * Shows the gentle-alert window that survived a restart (the core got it as
     * `RestoreSoftWindow`); null, an expired end or a window switched off clears it.
     */
    @Synchronized
    fun showStoredSoftWindow(untilWallMs: Long?) {
        softUntilWall = untilWallMs?.takeIf { it > clock.wallMs() }
        publish(ElapsedMs(clock.elapsedMs()))
    }

    /** The pairing or the role is gone: no pause and no gentle-alert window to show. */
    @Synchronized
    fun clearPause() {
        pause = null
        softUntilWall = null
        publish(ElapsedMs(clock.elapsedMs()))
    }

    /** Core clock end to wall clock, from the instant [now] on the same clock. */
    private fun wallOf(coreMs: Long, now: ElapsedMs): Long = clock.wallMs() + (coreMs - now.value)

    /** Only the core starts a channel: the haptics here, the sound by its tone and steps. */
    private fun onChannelDue(channel: AlertChannel) {
        when (channel) {
            AlertChannel.VIBRATION -> sink.vibrate()
            // The warning tone and the first volume step follow as events of their own.
            AlertChannel.SOUND -> Unit
        }
    }

    /** The child's audio starts at step 0, right after the tone, and steps up from there. */
    private fun onVolumeStep(index: Int) {
        if (!alertRuns()) return
        soundStep = index
        // While listening the gain is the user's own; Listen off returns to this step.
        if (listen == ListenMode.OFF) effects.alertGain(AlertGain.pctForStep(index))
        applyMute()
    }

    /**
     * The one mute state: audible while the sound channel of the running event has started or the
     * parent listens (also the core's 10 s listen after a talk). A loud report never changes it.
     */
    private fun audible(): Boolean =
        (soundStep != null && claimedElsewhere == null) ||
            listen != ListenMode.OFF ||
            talk.afterListenUntil != null

    private fun applyMute() {
        val muted = !audible()
        if (muted == appliedMuted) return
        appliedMuted = muted
        effects.muteRemote(muted)
    }

    /** A real event or the core's test event plays its alert. */
    private fun alertRuns(): Boolean = eventActive || testEventId != null

    private fun onPauseStarted(e: LinkEvent.PauseStarted, now: ElapsedMs) {
        // The core stops every channel on a pause: sound, haptics, screen and wake lock end.
        soundStep = null
        // A pause ends every alert; noise at its end comes back as a new `NoiseAlertStarted`.
        raisedEventId = null
        startRaised = false
        effects.alertEnded()
        sink.noiseEnded()
        applyMute()
        val until = wallOf(e.untilMs.toLong(), now)
        pause =
            PauseUi(
                untilWallMs = until,
                undoUntilWallMs = e.undoUntilMs?.let { wallOf(it.toLong(), now) },
                noiseSeen = pause?.noiseSeen == true,
            )
        effects.pauseChanged(until, pause?.noiseSeen == true)
    }

    private fun onPauseChanged(e: LinkEvent.PauseChanged, now: ElapsedMs) {
        val until = wallOf(e.untilMs.toLong(), now)
        pause = pause?.copy(untilWallMs = until) ?: PauseUi(untilWallMs = until)
        effects.pauseChanged(until, pause?.noiseSeen == true)
    }

    /** Loud noise during the pause is stored with it, so a restart shows it again. */
    private fun markNoiseSeen(p: PauseUi) {
        pause = p.copy(noiseSeen = true)
        effects.pauseChanged(p.untilWallMs, true)
    }

    private fun onPauseEnded() {
        pause = null
        effects.pauseChanged(null)
    }

    // ---- link ------------------------------------------------------------------------------

    @Synchronized
    fun onStatus(status: LinkStatus, now: ElapsedMs) {
        val prev = phase
        val next = LinkMapping.phase(status.state)
        last = status
        phase = next
        if (next == LinkPhase.CONNECTED) everConnected = true
        peerAbsentSince = if (status.cause == "peer_absent") peerAbsentSince ?: now else null
        onPhaseChange(prev, next, now, clock.wallMs())
        if (next != LinkPhase.CONNECTED) {
            quiet.sinceWall = null
            roomActiveSinceWall = null
        }
        if (next == LinkPhase.STOPPED) remoteLevel = 0.0
        publishLink(now)
        publish(now)
    }

    private fun onPhaseChange(prev: LinkPhase, next: LinkPhase, now: ElapsedMs, wall: Long) {
        val connected = LinkPhase.CONNECTED
        if (next == connected && prev != connected) {
            statsPrev = null
            quiet.onConnected(prev, now, wall)
        } else if (next != connected && prev == connected) {
            quiet.onOutage()
            quality = LinkQuality.UNKNOWN
        }
    }

    @Synchronized
    fun onEvent(event: LinkEvent, now: ElapsedMs) {
        eventTable.handle(event, now)
        publish(now)
    }

    private fun onRestored(e: LinkEvent.LinkRestored) {
        quiet.restoredAfterMs = e.downMs.toLong()
        sink.notice(Notice.LinkRestored(e.downMs.toLong()))
    }

    private fun onSecurityWarning() {
        security = true
        sink.notice(Notice.SecurityWarning)
    }

    private fun onHint(e: LinkEvent.Hint) {
        val hint = LinkMapping.linkHint(e.key) ?: return
        hints = if (e.active) hints + hint else hints - hint
    }

    private fun onHeartbeat(e: LinkEvent.PeerHeartbeat, now: ElapsedMs) {
        heartbeatRms = e.rms
        heartbeatAt = now
        roomActiveSinceWall = if (e.active) roomActiveSinceWall ?: clock.wallMs() else null
    }

    /** The core starts a 10 s listen after a talk; its end arrives as `false`. */
    private fun onListenChanged(enabled: Boolean, now: ElapsedMs) {
        if (!enabled && listen != ListenMode.OFF) {
            listen = ListenMode.OFF
            effects.listenStopped()
        }
        if (enabled && listen == ListenMode.OFF) {
            talk.afterListenUntil = now + AlertPolicy.TALK_AFTER_LISTEN_MS
        } else if (!enabled && talk.afterListenUntil != null) {
            talk.afterListenUntil = null
        }
        applyMute()
    }

    @Synchronized
    fun onRemoteLevel(rms: Double, now: ElapsedMs) {
        remoteLevel = maxOf(rms, remoteLevel * DECAY)
        remoteAt = now
        if (rms >= threshold()) {
            if (eventActive) noiseLastWall = clock.wallMs()
            // Display only: the core decides what a loud report means for the pause.
            pause?.takeIf { !it.noiseSeen }?.let { markNoiseSeen(it) }
        }
        publish(now)
    }

    @Synchronized
    fun onTalkMicLevel(rms: Double, now: ElapsedMs) {
        if (!talk.onMicLevel(rms, now)) return
        publish(now)
    }

    @Synchronized
    fun onInboundStats(stats: InboundAudioStats, now: ElapsedMs) {
        val prev = statsPrev
        statsPrev = stats
        if (prev != null) {
            LinkMapping.quality(
                    stats.packetsReceived - prev.packetsReceived,
                    stats.packetsLost - prev.packetsLost,
                )
                ?.let { quality = it }
        }
        publishLink(now)
        publish(now)
    }

    @Synchronized
    fun onTick(now: ElapsedMs) {
        if (now - remoteAt > STALE_AUDIO_MS) remoteLevel *= DECAY
        quiet.endAwaitingIfDue(now)
        talk.tick(now)
        endListenAtLimit(now)
        silenceRequest.tick(now)
        publish(now)
    }

    /** The core ended the event: quiet counts from its last loud report, on the core's clock. */
    private fun onNoiseEnded(e: LinkEvent.NoiseEnded) {
        if (e.eventId == testEventId) return onTestEnded()
        eventActive = false
        clearClaim()
        raisedEventId = null
        startRaised = false
        soundStep = null
        val quietForMs = e.endedMs.toLong() - e.lastLoudMs.toLong()
        quiet.sinceWall = if (phase == LinkPhase.CONNECTED) clock.wallMs() - quietForMs else null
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

    private fun onEventStarted(e: LinkEvent.NoiseAlertStarted) {
        if (e.test) {
            testEventId = e.eventId
            return
        }
        missedStartWall = clock.wallMs()
        raisedEventId = e.eventId
        startRaised = true
        // A soft start after a pause end has no NoiseAlert yet (no rms): raise it as a new, real
        // alert.
        eventActive = true
        if (noiseSinceWall == null) noiseSinceWall = clock.wallMs()
        noiseLastWall = clock.wallMs()
        quiet.sinceWall = null
        applyMute()
        syncClaimOffer()
        sink.noiseAlert(NoiseKind.NEW, false)
    }

    private fun endListenAtLimit(now: ElapsedMs) {
        if (listen != ListenMode.ON || now - listenSince < AlertPolicy.LISTEN_MAX_MS) return
        listen = ListenMode.OFF
        effects.listenStopped()
    }

    // ---- user intents ------------------------------------------------------------------------

    /** False when the request is ignored (not connected). */
    @Synchronized
    fun setListen(mode: ListenMode, now: ElapsedMs): Boolean {
        if (phase != LinkPhase.CONNECTED && mode != ListenMode.OFF) return false
        if (mode == ListenMode.ON && listen != ListenMode.ON) listenSince = now
        listen = mode
        if (mode != ListenMode.OFF) {
            talk.afterListenUntil = null
            // Listen plays at the user's own gain, never at a step of the alert.
            effects.alertEnded()
        } else {
            soundStep?.let { effects.alertGain(AlertGain.pctForStep(it)) }
        }
        applyMute()
        publish(now)
        return true
    }

    /** The talk button went down: the last result is stale now. */
    @Synchronized
    fun talkPressed() {
        talk.pressed()
        publish(ElapsedMs(clock.elapsedMs()))
    }

    @Synchronized
    fun setTalkPermission(p: TalkPermission) {
        talk.permission = p
        publish(ElapsedMs(clock.elapsedMs()))
    }

    /** True while a request or a talk runs (the platform interrupts only then). */
    @Synchronized fun talkActive(): Boolean = talk.isActive()

    @Synchronized
    fun requestSilence(now: ElapsedMs) {
        silenceRequest.start(now)
        publish(now)
    }

    /** OK on the "Connected again" card: the card and its sound result go together. */
    @Synchronized
    fun dismissRestored() {
        quiet.restoredAfterMs = null
        quiet.missed = null
        publish(ElapsedMs(clock.elapsedMs()))
    }

    @Synchronized
    fun dismissMissed() {
        quiet.missed = null
        publish(ElapsedMs(clock.elapsedMs()))
    }

    // ---- internals ---------------------------------------------------------------------------

    /**
     * A test alert (the baby injected a digital probe): the same notification channel, full-screen
     * path and audio route as a real alert, but no sound event, so the monitor never says "Sound
     * detected" for it and a real alert during the test still raises as usual.
     */
    private fun onTest(e: LinkEvent.NoiseAlert) {
        effects.testAlertArrived(clock.wallMs())
        val kind = if (eventActive) NoiseKind.CONTINUE else NoiseKind.NEW
        applyMute()
        sink.noiseAlert(kind, true)
    }

    /** The screen and the notification; the haptics and the sound start from the core's events. */
    private fun onNoise(e: LinkEvent.NoiseAlert) {
        if (e.probe) return onTest(e)
        val wall = clock.wallMs()
        val kind = if (e.continued) NoiseKind.CONTINUE else NoiseKind.NEW
        eventActive = true
        if (kind == NoiseKind.NEW || noiseSinceWall == null) {
            noiseSinceWall = wall
        }
        noiseLastWall = wall
        quiet.sinceWall = null
        applyMute()
        // Only an event the core started raises; a report without a start (a pause) is display
        // only.
        if (e.eventId == raisedEventId) {
            syncClaimOffer()
            if (startRaised) startRaised = false else sink.noiseAlert(kind, e.probe)
        }
    }

    /**
     * The claim is offered for a real, running alert while the other parent device is connected and
     * none was sent; the core checks the same again (`claim_offered`). `multi-parent-pairings` 7.3.
     */
    private fun claimOffered(): Boolean =
        eventActive &&
            testEventId == null &&
            !claimSent &&
            phase == LinkPhase.CONNECTED &&
            LinkMapping.otherParent(peerStatus?.otherParent) == OtherParentUi.CONNECTED

    /** The notification learns of the offer before it is built or when it changes. */
    private fun syncClaimOffer() {
        val offered = claimOffered()
        if (offered == claimOfferedToSink) return
        claimOfferedToSink = offered
        sink.claimOffered(offered)
    }

    /** False when nothing is offered (no second tap, no claim without an alert). */
    @Synchronized
    fun claimSent(now: ElapsedMs): Boolean {
        if (!claimOffered()) return false
        claimSent = true
        claimResult = null
        syncClaimOffer()
        publish(now)
        return true
    }

    private fun onClaimResult(e: LinkEvent.NoiseClaimResult) {
        if (e.eventId != raisedEventId) return
        claimResult = if (e.delivered) ClaimResultUi.DELIVERED else ClaimResultUi.NOT_DELIVERED
    }

    /**
     * The other parent device is going to the baby: this phone goes quiet, its screen says so and
     * Listen stays. The claimer's name does not travel in v1, so the line names the device. The
     * core's `sinceMs` counts on the hub clock, which this phone cannot map to its wall clock; the
     * time shown is when the claim arrived here.
     */
    private fun onClaimedElsewhere(e: LinkEvent.NoiseClaimedElsewhere) {
        if (e.eventId != raisedEventId) return
        claimedEventId = e.eventId
        claimedElsewhere = ClaimedElsewhereUi(sinceWallMs = clock.wallMs())
        applyMute()
        sink.claimedElsewhere(true)
    }

    /** The claim ended (claimer gone or expired) while the event runs: the alert resumes. */
    private fun onClaimEnded(e: LinkEvent.NoiseClaimEnded) {
        if (e.eventId != claimedEventId) return
        endClaimedElsewhere()
    }

    private fun endClaimedElsewhere() {
        if (claimedElsewhere == null) return
        claimedElsewhere = null
        claimedEventId = null
        applyMute()
        sink.claimedElsewhere(false)
    }

    /** Claim state belongs to one event: the end of the event clears all of it. */
    private fun clearClaim() {
        claimSent = false
        claimResult = null
        endClaimedElsewhere()
        syncClaimOffer()
    }

    private fun onTalkChanged(state: TalkState, now: ElapsedMs) {
        if (!talk.onChanged(state, now)) return
        // Detection was paused during the talk, so a quiet period restarts at its end
        // (`audio-monitoring` "After a talk"); a running noise event keeps its own state, and a
        // pending missed-sound report keeps quiet unearned ("Reconnected after the baby process
        // restarted").
        if (restartsQuietAfterTalk()) quiet.sinceWall = clock.wallMs()
    }

    private fun restartsQuietAfterTalk(): Boolean {
        if (phase != LinkPhase.CONNECTED || eventActive) return false
        return quiet.awaitingMissedUntil == null
    }

    private fun talkAvailability(now: ElapsedMs): TalkUi =
        if (talk.ui != TalkUi.Idle) talk.ui
        else TalkMapping.availability(phase == LinkPhase.CONNECTED, peerStatus, peerStatusAt, now)

    private fun noisePause(): NoisePause? =
        TalkMapping.noisePause(talk.noisePaused, talk.isActive(), peerStatus?.talker)

    private fun onPeerStatus(s: DeviceStatus, now: ElapsedMs) {
        peerStatus = s
        peerStatusAt = now
        silenceRequest.onPeerStatus(s.quietActive, now)
        syncClaimOffer()
    }

    private fun onMissed(e: LinkEvent.MissedEvents) {
        val count = e.count.toInt()
        val shown = if (e.complete) count else null
        quiet.onMissed(MissedEventsUi(e.downMs.toLong(), shown, e.complete))
        sink.notice(Notice.MissedEvents(shown, e.downMs.toLong()))
    }

    private fun publishLink(now: ElapsedMs) {
        val s = last ?: return
        val snapshot =
            LinkSnapshot(
                phase = phase,
                level = LinkMapping.linkUi(s, quality).level,
                acknowledged = s.acknowledgedUntil?.let { now < ElapsedMs(it.toLong()) } == true,
                causeHint = LinkMapping.causeHint(s.cause),
                wasConnected = everConnected,
            )
        if (snapshot != lastSnapshot) {
            lastSnapshot = snapshot
            sink.linkState(snapshot)
        }
    }

    private fun staleHint(now: ElapsedMs): Boolean =
        peerAbsentSince?.let { now - it > STALE_PAIRING_MS } == true

    private fun meter(now: ElapsedMs): Float {
        val hb = if (heartbeatFresh(now)) heartbeatRms ?: 0.0 else 0.0
        return maxOf(remoteLevel, hb).coerceIn(0.0, 1.0).toFloat()
    }

    /** Whether [at] is within [ms] of [now]; NEVER never is (its difference would overflow). */
    private fun within(at: ElapsedMs, now: ElapsedMs, ms: Long, inclusive: Boolean): Boolean {
        if (at == ElapsedMs.NEVER) return false
        return if (inclusive) now - at <= ms else now - at < ms
    }

    private fun heartbeatFresh(now: ElapsedMs) =
        within(heartbeatAt, now, HEARTBEAT_VISIBLE_MS, inclusive = false)

    /**
     * False when nothing says what the room sounds like: no heartbeat with a level in the last 12 s
     * and no audio streaming. The parent's own talk keeps it known (the baby sends no level during
     * the noise pause). `audio-monitoring` "The parent shows an unknown level".
     */
    private fun levelKnown(now: ElapsedMs): Boolean {
        val streaming = within(remoteAt, now, STALE_AUDIO_MS, inclusive = true)
        val beat = heartbeatRms != null && heartbeatFresh(now)
        return talk.isActive() || streaming || beat
    }

    private fun publish(now: ElapsedMs) {
        val connected = phase == LinkPhase.CONNECTED
        val s = last
        _state.value =
            ParentMonitorState(
                link =
                    if (s == null) LinkUi(hints = hints)
                    else
                        LinkMapping.linkUi(s, quality, hints)
                            .copy(stalePairingHint = staleHint(now)),
                peer = SilenceMapping.peerStatus(peerStatus),
                // Hidden while this parent's own link is not connected.
                otherParent = LinkMapping.otherParent(peerStatus?.otherParent).takeIf { connected },
                babyThreshold = peerStatus?.noiseThreshold?.toFloat(),
                level = if (connected) meter(now) else 0f,
                levelKnown = levelKnown(now),
                quietSinceWallMs = quiet.sinceWall,
                roomActiveSinceWallMs = roomActiveSinceWall,
                noiseAlertActive = eventActive,
                claimOffered = claimOffered(),
                claimResult = claimResult,
                claimedElsewhere = claimedElsewhere,
                alertSetting = alertSetting,
                connectionPrompt = chain.prompt,
                riskyChipDismissed = riskyChipDismissed,
                listen = listen,
                monitoringSinceElapsedMs = monitoringSince?.value,
                pause = pause,
                softWindowUntilWallMs = softUntilWall?.takeIf { it > clock.wallMs() },
                readiness = readiness,
                output = output,
                testStartVolume = testStartVolume,
                silenceRequest = silenceRequest.request,
                missed = quiet.missed,
                restoredAfterMs = quiet.restoredAfterMs,
                securityWarning = security,
                noiseSinceWallMs = if (eventActive) noiseSinceWall else null,
                lastSound =
                    noiseSinceWall?.let {
                        SoundEventUi(it, ((noiseLastWall ?: it) - it).coerceAtLeast(0))
                    },
                ownBatteryPct = ownBatteryPct,
                noiseIsTest = testEventId != null && !eventActive,
                audioMuted = !audible(),
                talk = talkAvailability(now),
                talkEnd = talk.end,
                talkPermission = talk.permission,
                noisePause = noisePause(),
                talkUnconfirmed = talk.unconfirmed,
                talkAudibleUncertain = peerStatus?.talkAudible == TalkAudible.UNCERTAIN,
                talkMicSilent = talk.micSilent,
                afterTalkListenUntilElapsedMs = talk.afterListenUntil?.value,
            )
    }

    private companion object {
        const val DECAY = 0.85
        const val STALE_PAIRING_MS = 10 * 60_000L
        const val STALE_AUDIO_MS = 400L
        const val HEARTBEAT_VISIBLE_MS = 12_000L
    }
}
