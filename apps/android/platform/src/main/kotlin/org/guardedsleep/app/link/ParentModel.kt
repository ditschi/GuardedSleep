package org.guardedsleep.app.link

import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import org.guardedsleep.app.alerts.AlertSink
import org.guardedsleep.app.alerts.FeedbackPlans
import org.guardedsleep.app.alerts.LinkSnapshot
import org.guardedsleep.app.alerts.NoiseKind
import org.guardedsleep.app.alerts.Notice
import org.guardedsleep.app.config.AlertPolicy
import org.guardedsleep.app.media.InboundAudioStats
import org.guardedsleep.app.silence.SilenceMapping
import org.guardedsleep.app.ui.model.LinkHint
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.LinkQuality
import org.guardedsleep.app.ui.model.LinkUi
import org.guardedsleep.app.ui.model.ListenMode
import org.guardedsleep.app.ui.model.MissedEventsUi
import org.guardedsleep.app.ui.model.NoisePause
import org.guardedsleep.app.ui.model.ParentMonitorState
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

    fun snoozeEnded()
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
    private val snooze = SnoozeState()
    private val talk = TalkTracker()
    private val silenceRequest = SilenceRequestState()

    private val tracker = NoiseTracker()
    private var noiseSinceWall: Long? = null
    private var noiseLastWall: Long? = null
    /**
     * Elapsed time until which a test alert shows. A test is not a noise event: it never enters the
     * tracker, `lastSound` or the event times (`parent-alerts` "Test alert").
     */
    private var testUntilElapsed: Long? = null
    private var remoteLevel = 0.0
    private var remoteAt = Long.MIN_VALUE
    private var heartbeatRms = 0.0
    private var heartbeatAt = Long.MIN_VALUE
    private var lastLoudLevelAt = Long.MIN_VALUE

    /** The running event switched to sound after this many minutes (the core's escalation). */
    private var escalatedAfterMin: Int? = null
    /** "Stop sound" or "Stop vibration" was used since the last noise alert. */
    private var soundStopped = false

    private var listen = ListenMode.OFF
    private var monitoringSince: Long? = null
    private var listenSince = 0L

    private var peerStatus: DeviceStatus? = null
    private var peerStatusAt = 0L

    private var security = false
    private var hints: Set<LinkHint> = emptySet()
    private var readiness: List<ReadinessIssue> = emptyList()
    private var ownBatteryPct: Int? = null
    private var lastSnapshot: LinkSnapshot? = null
    private var everConnected = false
    private var peerAbsentSince: Long? = null

    private val eventHandlers = listOf(::onLinkEvent, ::onNoiseEvent, ::onPeerEvent, ::onTalkEvent)

    @Synchronized
    fun reset() {
        phase = LinkPhase.IDLE
        last = null
        quality = LinkQuality.UNKNOWN
        statsPrev = null
        quiet.reset()
        everConnected = false
        peerAbsentSince = null
        tracker.reset()
        noiseSinceWall = null
        noiseLastWall = null
        testUntilElapsed = null
        clearNoiseEventFlags()
        remoteLevel = 0.0
        heartbeatRms = 0.0
        heartbeatAt = Long.MIN_VALUE
        listen = ListenMode.OFF
        monitoringSince = null
        peerStatus = null
        talk.reset()
        silenceRequest.reset()
        security = false
        hints = emptySet()
        lastSnapshot = null
        publish(clock.elapsedMs())
    }

    /** The monitoring run starts now: the hero's "Monitoring for {duration}" counts from here. */
    @Synchronized
    fun runStarted(now: Long) {
        monitoringSince = now
        publish(now)
    }

    @Synchronized
    fun setReadiness(issues: List<ReadinessIssue>, ownBatteryPct: Int? = null) {
        readiness = issues
        this.ownBatteryPct = ownBatteryPct
        publish(clock.elapsedMs())
    }

    /**
     * Restores a snooze that survived a restart; [untilWallMs] is converted to the monotonic clock.
     */
    @Synchronized
    fun restoreSnooze(untilWallMs: Long?) {
        val now = clock.elapsedMs()
        snooze.restore(untilWallMs, now, clock.wallMs())
        publish(now)
    }

    /** Monotonic end of the active snooze, for `set_snooze`. */
    @Synchronized fun snoozeUntilElapsedMs(): Long? = snooze.untilElapsed

    @Synchronized
    fun snooze(minutes: Int): Long {
        val now = clock.elapsedMs()
        val untilWall = snooze.start(minutes, now, clock.wallMs())
        publish(now)
        return untilWall
    }

    @Synchronized
    fun cancelSnooze() {
        snooze.cancel()
        publish(clock.elapsedMs())
    }

    // ---- link ------------------------------------------------------------------------------

    @Synchronized
    fun onStatus(status: LinkStatus, now: Long) {
        val prev = phase
        val next = LinkMapping.phase(status.state)
        last = status
        phase = next
        if (next == LinkPhase.CONNECTED) everConnected = true
        peerAbsentSince = if (status.cause == "peer_absent") peerAbsentSince ?: now else null
        onPhaseChange(prev, next, now, clock.wallMs())
        if (next != LinkPhase.CONNECTED) quiet.sinceWall = null
        if (next == LinkPhase.STOPPED) remoteLevel = 0.0
        publishLink(now)
        publish(now)
    }

    private fun onPhaseChange(prev: LinkPhase, next: LinkPhase, now: Long, wall: Long) {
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
    fun onEvent(event: LinkEvent, now: Long) {
        eventHandlers.any { it(event, now) }
        publish(now)
    }

    /** Link health events; true when [event] was one of them. */
    private fun onLinkEvent(event: LinkEvent, now: Long): Boolean {
        when (event) {
            is LinkEvent.LinkLost -> sink.linkLost(event.downMs.toLong())
            is LinkEvent.LinkRestored -> {
                quiet.restoredAfterMs = event.downMs.toLong()
                sink.notice(Notice.LinkRestored(event.downMs.toLong()))
            }
            is LinkEvent.SecurityWarning -> {
                security = true
                sink.notice(Notice.SecurityWarning)
            }
            LinkEvent.PeerStopped -> sink.notice(Notice.PeerStopped)
            is LinkEvent.AlarmAcknowledged -> publishLink(now)
            is LinkEvent.Hint ->
                LinkMapping.linkHint(event.key)?.let { hint ->
                    hints = if (event.active) hints + hint else hints - hint
                }
            else -> return false
        }
        return true
    }

    /** Noise, escalation and listen events; true when [event] was one of them. */
    private fun onNoiseEvent(event: LinkEvent, now: Long): Boolean {
        when (event) {
            is LinkEvent.NoiseAlert -> onNoise(event, now)
            is LinkEvent.NoiseEscalated -> onEscalated(event.afterMs.toLong())
            is LinkEvent.PeerHeartbeat -> {
                heartbeatRms = event.rms ?: 0.0
                heartbeatAt = now
            }
            is LinkEvent.ListenChanged -> onListenChanged(event.enabled, now)
            is LinkEvent.NoisePaused -> talk.noisePaused = event.paused
            else -> return false
        }
        return true
    }

    /** What the baby device reports about itself; true when [event] was one of them. */
    private fun onPeerEvent(event: LinkEvent, now: Long): Boolean {
        when (event) {
            is LinkEvent.PeerStatus -> onPeerStatus(event.status, now)
            is LinkEvent.LowBattery ->
                sink.notice(Notice.LowBattery(event.pct.toInt(), event.critical))
            LinkEvent.ChargerUnplugged -> sink.notice(Notice.ChargerUnplugged)
            is LinkEvent.MissedEvents -> onMissed(event)
            else -> return false
        }
        return true
    }

    /**
     * Talk events; true when [event] was one of them. The remaining events are baby-side only
     * (`TalkActive`), a gate echo (the parent learns the real threshold from `peer_status`) or
     * persisted by the controller (`ParentPinned`, `MailboxesUpdated`), and show nothing here.
     */
    private fun onTalkEvent(event: LinkEvent, now: Long): Boolean {
        when (event) {
            is LinkEvent.TalkChanged -> onTalkChanged(event.state, now)
            is LinkEvent.TalkPlayback ->
                talk.unconfirmed = event.result == PlaybackResult.UNCONFIRMED
            else -> return false
        }
        return true
    }

    /** The core starts a 10 s listen after a talk; its end arrives as `false`. */
    private fun onListenChanged(enabled: Boolean, now: Long) {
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
    fun onRemoteLevel(rms: Double, now: Long) {
        remoteLevel = maxOf(rms, remoteLevel * DECAY)
        remoteAt = now
        tracker.onLevel(now, rms, threshold())
        if (rms >= threshold()) {
            lastLoudLevelAt = now
            if (tracker.active) noiseLastWall = clock.wallMs()
        }
        publish(now)
    }

    @Synchronized
    fun onTalkMicLevel(rms: Double, now: Long) {
        talk.onMicLevel(rms, now)
        publish(now)
    }

    @Synchronized
    fun onInboundStats(stats: InboundAudioStats, now: Long) {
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
    fun onTick(now: Long) {
        if (now - remoteAt > STALE_AUDIO_MS) remoteLevel *= DECAY
        endNoiseEventIfQuiet(now)
        endTestIfDue(now)
        quiet.endAwaitingIfDue(now)
        talk.tick(now)
        endListenAtLimit(now)
        silenceRequest.tick(now)
        endSnoozeIfDue(now)
        publish(now)
    }

    private fun endNoiseEventIfQuiet(now: Long) {
        if (!tracker.tick(now)) return
        val wall = clock.wallMs()
        quiet.sinceWall =
            if (phase == LinkPhase.CONNECTED) wall - (now - tracker.lastLoudElapsedMs) else null
        clearNoiseEventFlags()
        sink.noiseEnded()
    }

    private fun endTestIfDue(now: Long) {
        val until = testUntilElapsed ?: return
        if (now < until) return
        testUntilElapsed = null
        // A real event that started meanwhile owns the notification and the haptics.
        if (!tracker.active) sink.noiseEnded()
    }

    private fun endListenAtLimit(now: Long) {
        if (listen != ListenMode.ON || now - listenSince < AlertPolicy.LISTEN_MAX_MS) return
        listen = ListenMode.OFF
        effects.listenStopped()
    }

    private fun endSnoozeIfDue(now: Long) {
        if (!snooze.endIfDue(now)) return
        effects.snoozeEnded()
        // Noise that is still going at the end of the snooze alerts immediately.
        if (!tracker.active || now - lastLoudLevelAt >= STILL_LOUD_MS) return
        // A new event: the core restarts its count too, so a past escalation is over.
        escalatedAfterMin = null
        applyNoisePlayout(NoiseKind.NEW, snoozed = false)
        sink.noiseAlert(NoiseKind.NEW, probe = false, snoozed = false, discreet = sinkDiscreet())
    }

    // ---- user intents ------------------------------------------------------------------------

    /** False when the request is ignored (not connected). */
    @Synchronized
    fun setListen(mode: ListenMode, now: Long): Boolean {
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
        if (!tracker.active || soundStopped) return false
        return !snooze.isActive(clock.elapsedMs())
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
        publish(clock.elapsedMs())
    }

    @Synchronized
    fun setTalkPermission(p: TalkPermission) {
        talk.permission = p
        publish(clock.elapsedMs())
    }

    /** True while a request or a talk runs (the platform interrupts only then). */
    @Synchronized fun talkActive(): Boolean = talk.isActive()

    @Synchronized
    fun requestSilence(now: Long) {
        silenceRequest.start(now)
        publish(now)
    }

    /** OK on the "Connected again" card: the card and its sound result go together. */
    @Synchronized
    fun dismissRestored() {
        quiet.restoredAfterMs = null
        quiet.missed = null
        publish(clock.elapsedMs())
    }

    @Synchronized
    fun dismissMissed() {
        quiet.missed = null
        publish(clock.elapsedMs())
    }

    // ---- internals ---------------------------------------------------------------------------

    /**
     * A test alert (the baby injected a digital probe): the same notification channel, full-screen
     * path and audio route as a real alert, but no sound event, so the monitor never says "Sound
     * detected" for it and a real alert during the test still raises as usual.
     */
    private fun onTest(e: LinkEvent.NoiseAlert, now: Long) {
        testUntilElapsed = now + TEST_ALERT_MS
        effects.testAlertArrived(clock.wallMs())
        val kind = if (tracker.active) NoiseKind.CONTINUE else NoiseKind.NEW
        val plays = FeedbackPlans.forNoise(kind, e.snoozed, discreet()).playAudio
        effects.muteRemote(!plays && listen == ListenMode.OFF)
        sink.noiseAlert(kind, true, e.snoozed, discreet())
    }

    private fun onNoise(e: LinkEvent.NoiseAlert, now: Long) {
        if (e.probe) return onTest(e, now)
        val wall = clock.wallMs()
        val kind = tracker.onAlert(now)
        lastLoudLevelAt = now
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
        effects.muteRemote(!playsAudio(kind, snoozed) && listen == ListenMode.OFF)
    }

    private fun clearNoiseEventFlags() {
        escalatedAfterMin = null
        soundStopped = false
    }

    /** The core's escalation timer fired: the audio plays as in the sound style. */
    private fun onEscalated(afterMs: Long) {
        // The core's event and the platform's can differ at the edges: only a running event of
        // this unit switches.
        if (!tracker.active) return
        escalatedAfterMin = (afterMs / 60_000L).toInt().coerceAtLeast(1)
        effects.muteRemote(false)
    }

    private fun onTalkChanged(state: TalkState, now: Long) {
        if (!talk.onChanged(state, now)) return
        // Detection was paused during the talk, so a quiet period restarts at its end
        // (`audio-monitoring` "After a talk"); a running noise event keeps its own state, and a
        // pending missed-sound report keeps quiet unearned ("Reconnected after the baby process
        // restarted").
        if (restartsQuietAfterTalk()) quiet.sinceWall = clock.wallMs()
    }

    private fun restartsQuietAfterTalk(): Boolean {
        if (phase != LinkPhase.CONNECTED || tracker.active) return false
        return quiet.awaitingMissedUntil == null
    }

    /** What the baby device's status says about talking, while no talk runs. */
    private fun talkAvailability(now: Long): TalkUi {
        if (talk.ui != TalkUi.Idle) return talk.ui
        if (phase != LinkPhase.CONNECTED) return TalkUi.Unavailable(TalkUnavailable.NOT_CONNECTED)
        val s = peerStatus ?: return TalkUi.Idle
        val retry = s.talkRetryInMs?.toLong()?.takeIf { it > 0 }?.let { peerStatusAt + it }
        return when {
            s.talk == TalkStatus.OFF -> TalkUi.Unavailable(TalkUnavailable.OFF)
            s.talk == TalkStatus.UNSUPPORTED -> TalkUi.Unavailable(TalkUnavailable.UNSUPPORTED)
            s.talk == TalkStatus.MUTED -> TalkUi.Unavailable(TalkUnavailable.MUTED)
            s.talker == Talker.OTHER -> TalkUi.Unavailable(TalkUnavailable.OTHER_TALKING)
            retry != null && retry > now -> TalkUi.Unavailable(TalkUnavailable.COOLDOWN, retry)
            else -> TalkUi.Idle
        }
    }

    private fun noisePause(): NoisePause? {
        if (!talk.noisePaused) return null
        return if (talk.isActive() || peerStatus?.talker == Talker.YOU) NoisePause.YOU
        else NoisePause.OTHER
    }

    private fun onPeerStatus(s: DeviceStatus, now: Long) {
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

    private fun publishLink(now: Long) {
        val s = last ?: return
        val snapshot =
            LinkSnapshot(
                phase = phase,
                level = LinkMapping.linkUi(s, quality).level,
                acknowledged = s.acknowledgedUntil?.let { now < it.toLong() } == true,
                causeHint = LinkMapping.causeHint(s.cause),
                wasConnected = everConnected,
            )
        if (snapshot != lastSnapshot) {
            lastSnapshot = snapshot
            sink.linkState(snapshot)
        }
    }

    private fun staleHint(now: Long): Boolean =
        peerAbsentSince?.let { now - it > STALE_PAIRING_MS } == true

    private fun meter(now: Long): Float {
        val hb = if (now - heartbeatAt < HEARTBEAT_VISIBLE_MS) heartbeatRms else 0.0
        return maxOf(remoteLevel, hb).coerceIn(0.0, 1.0).toFloat()
    }

    private fun publish(now: Long) {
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
                noiseAlertActive = tracker.active,
                listen = listen,
                monitoringSinceElapsedMs = monitoringSince,
                snoozedUntilWallMs = snooze.untilWall,
                readiness = readiness,
                silenceRequest = silenceRequest.request,
                missed = quiet.missed,
                restoredAfterMs = quiet.restoredAfterMs,
                securityWarning = security,
                noiseSinceWallMs = if (tracker.active) noiseSinceWall else null,
                lastSound =
                    noiseSinceWall?.let {
                        SoundEventUi(it, ((noiseLastWall ?: it) - it).coerceAtLeast(0))
                    },
                ownBatteryPct = ownBatteryPct,
                noiseIsTest = testUntilElapsed != null && !tracker.active,
                noiseEscalatedAfterMin = escalatedAfterMin.takeIf { tracker.active },
                talk = talkAvailability(now),
                talkEnd = talk.end,
                talkPermission = talk.permission,
                noisePause = noisePause(),
                talkUnconfirmed = talk.unconfirmed,
                talkAudibleUncertain = peerStatus?.talkAudible == TalkAudible.UNCERTAIN,
                talkMicSilent = talk.micSilent,
                afterTalkListenUntilElapsedMs = talk.afterListenUntil,
            )
    }

    private companion object {
        const val TEST_ALERT_MS = 30_000L
        const val DECAY = 0.85
        const val STALE_PAIRING_MS = 10 * 60_000L
        const val STALE_AUDIO_MS = 400L
        const val HEARTBEAT_VISIBLE_MS = 12_000L
        const val STILL_LOUD_MS = 3_000L
    }
}
