package org.guardedsleep.app.link

import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import org.guardedsleep.app.alerts.AlertGain
import org.guardedsleep.app.alerts.AlertSink
import org.guardedsleep.app.alerts.FeedbackPlans
import org.guardedsleep.app.alerts.LinkSnapshot
import org.guardedsleep.app.alerts.NoiseKind
import org.guardedsleep.app.alerts.Notice
import org.guardedsleep.app.config.AlertPolicy
import org.guardedsleep.app.media.InboundAudioStats
import org.guardedsleep.app.silence.SilenceMapping
import org.guardedsleep.app.ui.model.AlertSettingUi
import org.guardedsleep.app.ui.model.LinkHint
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.LinkQuality
import org.guardedsleep.app.ui.model.LinkUi
import org.guardedsleep.app.ui.model.ListenMode
import org.guardedsleep.app.ui.model.MissedEventsUi
import org.guardedsleep.app.ui.model.NoisePause
import org.guardedsleep.app.ui.model.OutputUi
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.PauseUi
import org.guardedsleep.app.ui.model.ReadinessIssue
import org.guardedsleep.app.ui.model.SoundEventUi
import org.guardedsleep.app.ui.model.TalkPermission
import org.guardedsleep.app.ui.model.TalkUi
import org.guardedsleep.app.ui.model.TalkUnavailable
import uniffi.guardedsleep_core.DeviceStatus
import uniffi.guardedsleep_core.LinkEvent
import uniffi.guardedsleep_core.LinkStatus
import uniffi.guardedsleep_core.PlaybackResult
import uniffi.guardedsleep_core.TalkAudible
import uniffi.guardedsleep_core.TalkState
import uniffi.guardedsleep_core.TalkStatus
import uniffi.guardedsleep_core.Talker

/** Side effects of the parent model that are not alerts. */
interface ParentEffects {
    /** Playout of the received baby audio (Stop sound, snoozed noise). */
    fun muteRemote(muted: Boolean)

    /** Listen was switched off by the model (60 min limit, outage reset). */
    fun listenStopped()

    /** A probe event arrived: the user's alert chain has just been exercised. */
    fun testAlertArrived(wallMs: Long)

    /** The pause changed: its wall-clock end for the restart restore, null when it is over. */
    fun pauseChanged(untilWallMs: Long?)

    /** The warning tone of the alert sequence is due (index 0 at the start, then every step). */
    fun alertTone(index: Int) = Unit

    /**
     * The live audio of the alert starts or steps up: [pct] percent of the user's alert gain (the
     * core's step, mapped).
     */
    fun alertGain(pct: Int) = Unit

    /** The alert ended or was paused: the playback gain returns to the user's alert gain. */
    fun alertEnded() = Unit
}

/**
 * Maps the core's status and events onto [ParentMonitorState] (ADR-017 §7, alpha-ux-flows §3).
 * Touched by the core thread (events, ticks) and the UI thread (intents), hence synchronized.
 */
class ParentModel(
    private val clock: Clock,
    private val sink: AlertSink,
    private val effects: ParentEffects,
    /** The discreet alert style is on: noise alerts play no audio until the parent listens. */
    private val discreet: () -> Boolean = { false },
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
    private val talk = TalkTracker()
    private val silenceRequest = SilenceRequestState()

    /** A noise event runs: set by every non-probe alert, cleared by the core's `NoiseEnded`. */
    private var eventActive = false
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
    private var heartbeatRms = 0.0
    private var heartbeatAt = ElapsedMs.NEVER

    /** The running event switched to sound after this many minutes (the core's escalation). */
    private var escalatedAfterMin: Int? = null
    /** "Stop sound" or "Stop vibration" was used since the last noise alert. */
    private var soundStopped = false

    private var listen = ListenMode.OFF
    private var monitoringSince: ElapsedMs? = null
    private var listenSince = ElapsedMs.ZERO

    private var peerStatus: DeviceStatus? = null
    private var peerStatusAt = ElapsedMs.ZERO

    private var alertSetting: AlertSettingUi? = null
    private var security = false
    private var hints: Set<LinkHint> = emptySet()
    private var readiness: List<ReadinessIssue> = emptyList()
    private var output = OutputUi()
    private var ownBatteryPct: Int? = null
    private var lastSnapshot: LinkSnapshot? = null
    private var everConnected = false
    private var peerAbsentSince: ElapsedMs? = null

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
            on<LinkEvent.NoiseEscalated> { e, _ -> onEscalated(e.afterMs.toLong()) }
            on<LinkEvent.NoiseEnded> { e, _ -> onNoiseEnded(e) }
            on<LinkEvent.PeerHeartbeat> { e, now -> onHeartbeat(e, now) }
            on<LinkEvent.ListenChanged> { e, now -> onListenChanged(e.enabled, now) }
            on<LinkEvent.NoisePaused> { e, _ -> talk.noisePaused = e.paused }
            on<LinkEvent.PeerStatus> { e, now -> onPeerStatus(e.status, now) }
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
            onIgnored<LinkEvent.Failed>()
            // The haptics still follow the feedback plan of `sink.noiseAlert`; the per-channel
            // start is wired when the old style code goes (5.6).
            onIgnored<LinkEvent.AlertChannelDue>()
            // The core decides when; the platform only plays (no timer here).
            on<LinkEvent.AlertToneDue> { e, _ -> effects.alertTone(e.index.toInt()) }
            on<LinkEvent.AlertVolumeStep> { e, _ -> onVolumeStep(e.index.toInt()) }
            on<LinkEvent.PauseStarted> { e, now -> onPauseStarted(e, now) }
            on<LinkEvent.PauseChanged> { e, now -> onPauseChanged(e, now) }
            on<LinkEvent.PauseEnded> { _, _ -> onPauseEnded() }
            on<LinkEvent.NoiseAlertStarted> { e, _ -> onEventStarted(e) }
            onIgnored<LinkEvent.SoftWindowOpened>()
        }

    @Synchronized
    fun reset() {
        phase = LinkPhase.IDLE
        last = null
        quality = LinkQuality.UNKNOWN
        statsPrev = null
        quiet.reset()
        roomActiveSinceWall = null
        everConnected = false
        peerAbsentSince = null
        eventActive = false
        noiseSinceWall = null
        noiseLastWall = null
        missedStartWall = null
        testEventId = null
        clearNoiseEventFlags()
        remoteLevel = 0.0
        heartbeatRms = 0.0
        heartbeatAt = ElapsedMs.NEVER
        listen = ListenMode.OFF
        monitoringSince = null
        peerStatus = null
        talk.reset()
        silenceRequest.reset()
        alertSetting = null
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

    /**
     * The setting this run handed to the core (reset with the run, so a quick switch is not kept).
     */
    @Synchronized
    fun setAlertSetting(setting: AlertSettingUi) {
        alertSetting = setting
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
    fun showStoredPause(untilWallMs: Long?) {
        pause = untilWallMs?.takeIf { it > clock.wallMs() }?.let { PauseUi(untilWallMs = it) }
        publish(ElapsedMs(clock.elapsedMs()))
    }

    /** The pairing or the role is gone: no pause to show. */
    @Synchronized
    fun clearPause() {
        pause = null
        publish(ElapsedMs(clock.elapsedMs()))
    }

    /** Core clock end to wall clock, from the instant [now] on the same clock. */
    private fun wallOf(coreMs: Long, now: ElapsedMs): Long = clock.wallMs() + (coreMs - now.value)

    /** The child's audio starts at step 0, right after the tone, and steps up from there. */
    private fun onVolumeStep(index: Int) {
        if (!alertRuns() || soundStopped) return
        effects.alertGain(AlertGain.pctForStep(index))
        effects.muteRemote(false)
    }

    /** A real event or the core's test event plays its alert. */
    private fun alertRuns(): Boolean = eventActive || testEventId != null

    private fun onPauseStarted(e: LinkEvent.PauseStarted, now: ElapsedMs) {
        effects.alertEnded()
        // The core stops the channels on a pause: the haptics, the screen and the wake lock end.
        sink.stopNoiseSound()
        val until = wallOf(e.untilMs.toLong(), now)
        pause =
            PauseUi(
                untilWallMs = until,
                undoUntilWallMs = e.undoUntilMs?.let { wallOf(it.toLong(), now) },
                noiseSeen = pause?.noiseSeen == true,
            )
        effects.pauseChanged(until)
    }

    private fun onPauseChanged(e: LinkEvent.PauseChanged, now: ElapsedMs) {
        val until = wallOf(e.untilMs.toLong(), now)
        pause = pause?.copy(untilWallMs = until) ?: PauseUi(untilWallMs = until)
        effects.pauseChanged(until)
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
        heartbeatRms = e.rms ?: 0.0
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
            effects.muteRemote(false)
        } else if (!enabled && talk.afterListenUntil != null) {
            talk.afterListenUntil = null
            if (listen == ListenMode.OFF) applyNoisePlayout(NoiseKind.CONTINUE, true)
        }
    }

    @Synchronized
    fun onRemoteLevel(rms: Double, now: ElapsedMs) {
        remoteLevel = maxOf(rms, remoteLevel * DECAY)
        remoteAt = now
        if (rms >= threshold()) {
            if (eventActive) noiseLastWall = clock.wallMs()
            // Display only: the core decides what a loud report means for the pause.
            pause?.takeIf { !it.noiseSeen }?.let { pause = it.copy(noiseSeen = true) }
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
        val quietForMs = e.endedMs.toLong() - e.lastLoudMs.toLong()
        quiet.sinceWall = if (phase == LinkPhase.CONNECTED) clock.wallMs() - quietForMs else null
        clearNoiseEventFlags()
        effects.alertEnded()
        sink.noiseEnded()
        // The core decides what a reaction is (`reacted`); no alert started means nothing to miss.
        missedStartWall?.takeIf { !e.reacted }?.let { sink.notice(Notice.MissedAlert(it)) }
        missedStartWall = null
    }

    /** The test ended (by itself or by a reaction): no event, no quiet time and no missed alert. */
    private fun onTestEnded() {
        testEventId = null
        effects.alertEnded()
        sink.noiseEnded()
    }

    private fun onEventStarted(e: LinkEvent.NoiseAlertStarted) {
        if (e.test) {
            testEventId = e.eventId
            return
        }
        missedStartWall = clock.wallMs()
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
        if (mode != ListenMode.OFF) talk.afterListenUntil = null
        if (mode != ListenMode.OFF) effects.muteRemote(false)
        // Discreet: ending Listen must not let a running event's audio leak back in.
        else if (discreet() && escalatedAfterMin == null) effects.muteRemote(true)
        publish(now)
        return true
    }

    /** The alert style changed: switching to discreet silences playout at once unless listening. */
    @Synchronized
    fun onAlertStyleChanged() {
        if (discreet()) {
            if (listen == ListenMode.OFF && escalatedAfterMin == null) effects.muteRemote(true)
        } else if (playsBackToSound()) {
            // Back to sound during a running event: the audio starts at once.
            effects.muteRemote(false)
        }
    }

    private fun playsBackToSound(): Boolean {
        if (!eventActive || soundStopped) return false
        return pause == null
    }

    @Synchronized
    fun stopAlertSound() {
        soundStopped = true
        effects.muteRemote(true)
        sink.stopNoiseSound()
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
        val plays = FeedbackPlans.forNoise(kind, e.snoozed, discreet()).playAudio
        effects.muteRemote(!plays && listen == ListenMode.OFF)
        sink.noiseAlert(kind, true, e.snoozed, discreet())
    }

    private fun onNoise(e: LinkEvent.NoiseAlert) {
        if (e.probe) return onTest(e)
        val wall = clock.wallMs()
        val kind = if (e.continued) NoiseKind.CONTINUE else NoiseKind.NEW
        eventActive = true
        if (kind == NoiseKind.NEW || noiseSinceWall == null) {
            noiseSinceWall = wall
        }
        if (kind == NoiseKind.NEW) escalatedAfterMin = null
        soundStopped = false
        noiseLastWall = wall
        quiet.sinceWall = null
        // Snoozed or discreet noise stays visual: the baby still streams, but nothing plays until
        // the parent listens.
        applyNoisePlayout(kind, e.snoozed)
        sink.noiseAlert(kind, e.probe, e.snoozed, sinkDiscreet())
    }

    /** Discreet and not yet switched to sound by the core's escalation. */
    private fun sinkDiscreet(): Boolean = discreet() && escalatedAfterMin == null

    private fun playsAudio(kind: NoiseKind, snoozed: Boolean): Boolean =
        FeedbackPlans.forNoise(kind, snoozed, sinkDiscreet()).playAudio

    /** Mutes the received audio unless the plan plays it or the parent is listening. */
    private fun applyNoisePlayout(kind: NoiseKind, snoozed: Boolean) {
        // A new alert keeps the child's audio silent through the warning tone: the core's first
        // volume step unmutes it (`parent-alerts` "Alert sequence"). A continued event has no tone
        // and resumes at the step it had reached.
        val waitsForTone = kind == NoiseKind.NEW && playsAudio(kind, snoozed)
        effects.muteRemote((waitsForTone || !playsAudio(kind, snoozed)) && listen == ListenMode.OFF)
    }

    private fun clearNoiseEventFlags() {
        escalatedAfterMin = null
        soundStopped = false
    }

    /** The core's escalation timer fired: the audio plays as in the sound style. */
    private fun onEscalated(afterMs: Long) {
        // Ignores an escalation that arrives after NoiseEnded.
        if (!eventActive) return
        escalatedAfterMin = (afterMs / 60_000L).toInt().coerceAtLeast(1)
        effects.muteRemote(false)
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

    /** What the baby device's status says about talking, while no talk runs. */
    private fun talkAvailability(now: ElapsedMs): TalkUi {
        if (talk.ui != TalkUi.Idle) return talk.ui
        if (phase != LinkPhase.CONNECTED) return TalkUi.Unavailable(TalkUnavailable.NOT_CONNECTED)
        val s = peerStatus ?: return TalkUi.Idle
        val retry = s.talkRetryInMs?.toLong()?.takeIf { it > 0 }?.let { peerStatusAt + it }
        return when {
            s.talk == TalkStatus.OFF -> TalkUi.Unavailable(TalkUnavailable.OFF)
            s.talk == TalkStatus.UNSUPPORTED -> TalkUi.Unavailable(TalkUnavailable.UNSUPPORTED)
            s.talk == TalkStatus.MUTED -> TalkUi.Unavailable(TalkUnavailable.MUTED)
            s.talker == Talker.OTHER -> TalkUi.Unavailable(TalkUnavailable.OTHER_TALKING)
            retry != null && now < retry ->
                TalkUi.Unavailable(TalkUnavailable.COOLDOWN, retry.value)
            else -> TalkUi.Idle
        }
    }

    private fun noisePause(): NoisePause? {
        if (!talk.noisePaused) return null
        return if (talk.isActive() || peerStatus?.talker == Talker.YOU) NoisePause.YOU
        else NoisePause.OTHER
    }

    private fun onPeerStatus(s: DeviceStatus, now: ElapsedMs) {
        peerStatus = s
        peerStatusAt = now
        silenceRequest.onPeerStatus(s.quietActive, now)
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
        val hb = if (now - heartbeatAt < HEARTBEAT_VISIBLE_MS) heartbeatRms else 0.0
        return maxOf(remoteLevel, hb).coerceIn(0.0, 1.0).toFloat()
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
                babyThreshold = peerStatus?.noiseThreshold?.toFloat(),
                level = if (connected) meter(now) else 0f,
                quietSinceWallMs = quiet.sinceWall,
                roomActiveSinceWallMs = roomActiveSinceWall,
                noiseAlertActive = eventActive,
                alertSetting = alertSetting,
                listen = listen,
                monitoringSinceElapsedMs = monitoringSince?.value,
                pause = pause,
                readiness = readiness,
                output = output,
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
                noiseEscalatedAfterMin = escalatedAfterMin.takeIf { eventActive },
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
