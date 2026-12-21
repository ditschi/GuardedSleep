package org.guardedsleep.app.link

import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import org.guardedsleep.app.alerts.AlertGain
import org.guardedsleep.app.alerts.AlertSink
import org.guardedsleep.app.alerts.LinkSnapshot
import org.guardedsleep.app.alerts.Notice
import org.guardedsleep.app.media.InboundAudioStats
import org.guardedsleep.app.silence.SilenceMapping
import org.guardedsleep.app.ui.model.AlertSettingUi
import org.guardedsleep.app.ui.model.ChildModeUi
import org.guardedsleep.app.ui.model.LinkHint
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.ListenMode
import org.guardedsleep.app.ui.model.MissedEventsUi
import org.guardedsleep.app.ui.model.NoisePause
import org.guardedsleep.app.ui.model.OutputUi
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.ReadinessIssue
import org.guardedsleep.app.ui.model.StartVolumeUi
import org.guardedsleep.app.ui.model.TalkPermission
import org.guardedsleep.app.ui.model.TalkUi
import uniffi.guardedsleep_core.AlertMode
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
    private val rating = LinkRating()
    private val notes = LinkNotes()

    private val quiet = QuietState()

    /** Start of the baby room's current activity, from the heartbeat flag; null when not active. */
    private var roomActiveSinceWall: Long? = null
    private val pauseView = PauseView(clock, effects)
    private val pauseEnd = PauseEndNote()

    private val talk = TalkTracker()
    private val silenceRequest = SilenceRequestState(silenceWindowMs)

    private val listen = ListenState(effects)

    private val child: ChildStateTracker =
        ChildStateTracker(
            sink,
            clock,
            alertRunning = { events.claimable },
            connected = { phase == LinkPhase.CONNECTED },
            vibrationOn = { alertSetting?.vibration?.on != false },
        )

    private val room = RoomLevel()
    private val events: NoiseEventTracker =
        NoiseEventTracker(clock, sink, effects, NoiseNeighbours(quiet, child, talk, listen))
    private var monitoringSince: ElapsedMs? = null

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

    /** The two stop cards (places full, removed) and their notifications. */
    private val cards = StopCards(sink, chain)

    /** "Manage places" and the removal notice (`parent-manager-role`). */
    private val manage = ManageView(sink::removalNoticeNotification)

    /** "Invite a parent device" (`parent-invites-parent`); memory only. */
    private val invite = InviteView()

    /** The "Sensitivity" control (`parent-adjusts-sensitivity`). */
    private val sensitivity = SensitivityView()

    /** Asked at every publish; the controller sets the platform's lock port. Closed until then. */
    var inviteLock: () -> InviteLock = { InviteLock.UNKNOWN }

    /** The controller deletes the saved pairing when the baby device proved a removal. */
    var onRemovedByManager by cards::onRemovedByManager

    /** One handler per core event; a test compares the keys with the core's variants. */
    internal val eventTable =
        dispatch<LinkEvent, ElapsedMs> {
            on<LinkEvent.LinkLost> { e, _ -> sink.linkLost(e.downMs.toLong()) }
            on<LinkEvent.LinkRestored> { e, _ -> onRestored(e) }
            on<LinkEvent.SecurityWarning> { _, _ -> onSecurityWarning() }
            on<LinkEvent.PeerStopped> { _, _ -> sink.notice(Notice.PeerStopped) }
            on<LinkEvent.AlarmAcknowledged> { _, now -> publishLink(now) }
            on<LinkEvent.Hint> { e, _ -> onHint(e) }
            on<LinkEvent.NoiseAlert> { e, _ -> events.onNoise(e) }
            on<LinkEvent.NoiseEnded> { e, _ ->
                events.onNoiseEnded(e, phase == LinkPhase.CONNECTED)
            }
            on<LinkEvent.PeerHeartbeat> { e, now -> onHeartbeat(e, now) }
            on<LinkEvent.NoiseGateRequest> { e, _ -> sensitivity.onRequest(e.state) }
            on<LinkEvent.NoiseGateRequestTooSoon> { _, _ -> sensitivity.onTooSoon() }
            on<LinkEvent.NoiseGateUndo> { e, _ -> sensitivity.onUndo(e.available) }
            on<LinkEvent.GateControl> { e, _ -> sensitivity.onGateControl(e.allowed) }
            // The Listen and its end are the core's (core milliseconds); the platform follows.
            on<LinkEvent.ListenChanged> { e, _ ->
                val was = listen.listening
                listen.onChanged(e.enabled)
                onCoreListenMoved(was)
            }
            on<LinkEvent.ListenUntil> { e, _ ->
                val was = listen.listening
                listen.endsAt(e.untilMs)
                onCoreListenMoved(was)
            }
            // The core does not know the parent's alert setting: with vibration off nothing at all
            // happens, the display shows the running event (`parent-alerts`, re-report).
            on<LinkEvent.ShortVibration> { _, _ ->
                if (alertSetting?.vibration?.on != false) sink.pulseOnce()
            }
            on<LinkEvent.NoisePaused> { e, _ -> talk.noisePaused = e.paused }
            on<LinkEvent.QualityChanged> { e, _ -> rating.onQuality(e) }
            // The baby's own notice; nothing for the parent to show.
            on<LinkEvent.QuietSendLeak> { _, _ -> }
            on<LinkEvent.PeerStatus> { e, now -> onPeerStatus(e.status, now) }
            // The child state (`one-quiet-rule`): the core decides, the model only shows.
            on<LinkEvent.ChildStateResult> { e, _ -> child.onResult(e) }
            on<LinkEvent.OtherChildState> { e, _ -> child.onOther(e) }
            on<LinkEvent.OwnChildStateTime> { e, _ -> child.onOwnTime(e) }
            on<LinkEvent.ChildStateAsk> { _, _ -> child.onAsk() }
            on<LinkEvent.AskLoudChild> { e, _ -> child.onAskLoud(e) }
            on<LinkEvent.ChildStateEnded> { e, _ -> child.onEnded(e) }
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
            // Slice 8b names the saved connection from it (`manage-saved-connections`).
            onIgnored<LinkEvent.BabyConnected>()
            onIgnored<LinkEvent.MailboxesUpdated>()
            // The not-connected chain and the connection chime (`quiet-until-first-connection`):
            // the core decides when; the model only passes them on and keeps the prompt flag.
            on<LinkEvent.ChainTone> { e, _ ->
                if (!cards.showing) chain.onTone(e.tone == ChainToneKind.URGENT)
            }
            on<LinkEvent.ChainPrompt> { _, _ -> if (!cards.showing) chain.onPrompt() }
            // `baby-hub-five-parents`: the refusal replaces the chain with one notice. The core
            // stops the session itself and clears the resume state (`LinkAction.ClearResume`).
            on<LinkEvent.PlacesFull> { _, _ -> cards.placesFull() }
            // Baby-side only.
            onIgnored<LinkEvent.RefusedPlacesFull>()
            // `parent-manager-role`: the baby device proved it removed this device; one card and
            // one notification replace the chain. The controller deletes the pairing.
            on<LinkEvent.Removed> { _, _ -> cards.removed() }
            onIgnored<LinkEvent.RefusedRemoved>()
            // `parent-manager-role`: the manage screen shows the list and the answer.
            on<LinkEvent.ManagePlaces> { e, _ -> manage.onPlaces(e) }
            on<LinkEvent.ManageResult> { e, _ -> manage.onResult(e) }
            invite.handlers(this)
            on<LinkEvent.ConnectedChime> { _, _ -> chain.onChime() }
            onIgnored<LinkEvent.Failed>()
            on<LinkEvent.AlertChannelDue> { e, _ -> events.onChannelDue(e.channel) }
            // The core decides when; the platform only plays (no timer here).
            on<LinkEvent.AlertToneDue> { e, _ -> effects.alertTone(e.index.toInt()) }
            // The core decides when; the sink posts the notification again for a watch.
            on<LinkEvent.NotificationRealertDue> { _, _ -> sink.notificationRealert() }
            on<LinkEvent.AlertVolumeStep> { e, _ -> events.onVolumeStep(e.index.toInt()) }
            on<LinkEvent.PauseStarted> { e, now -> onPauseStarted(e, now) }
            on<LinkEvent.PauseChanged> { e, now -> onPauseChanged(e, now) }
            on<LinkEvent.PauseEnded> { e, _ ->
                pauseView.ended()
                pauseEnd.onEnded(e.reason)
            }
            on<LinkEvent.NoiseAlertStarted> { e, _ ->
                if (!e.test) pauseEnd.onAlertStarted()
                events.onEventStarted(e)
            }
            on<LinkEvent.StartVolumeTested> { e, _ -> setTestStartVolume(startVolumeUi(e.word)) }
            on<LinkEvent.SoftWindowOpened> { e, now ->
                pauseView.softOpened(wallOf(e.untilMs.toLong(), now))
            }
            // A pause closed the window: the banner and the stored end follow the core.
            on<LinkEvent.SoftWindowClosed> { _, _ -> pauseView.softClosed() }
        }

    /**
     * The start volume the local test alert chose, in words, for the test sheet only. Memory only:
     * no saved state, cleared when the sheet closes and when a run ends (`parent-alerts` "The
     * measurer holds nothing").
     */
    private var testStartVolume: StartVolumeUi? = null

    /** Runs [block] under the lock a caller holds and shows the result at once. */
    private inline fun change(block: () -> Unit) {
        block()
        publish(ElapsedMs(clock.elapsedMs()))
    }

    @Synchronized
    fun setTestStartVolume(word: StartVolumeUi?) = change {
        testStartVolume = word
    }

    @Synchronized
    fun reset() = change {
        testStartVolume = null
        phase = LinkPhase.IDLE
        last = null
        rating.clear()
        quiet.reset()
        roomActiveSinceWall = null
        everConnected = false
        peerAbsentSince = null
        chain.reset()
        cards.reset()
        manage.clear()
        invite.clear()
        sensitivity.reset()
        child.clear()
        events.reset()
        room.reset()
        listen.reset()
        monitoringSince = null
        peerStatus = null
        talk.reset()
        silenceRequest.reset()
        alertSetting = null
        riskyChipDismissed = false
        security = false
        hints = emptySet()
        notes.reset()
        lastSnapshot = null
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
    fun setAlertSetting(setting: AlertSettingUi) = change {
        alertSetting = setting
        // Every switch shows the chip again when the new setting is risky.
        riskyChipDismissed = false
    }

    /** The parent hides the risky chip for this run; memory only, cleared by the next start. */
    @Synchronized
    fun dismissRiskyChip() = change {
        riskyChipDismissed = true
    }

    @Synchronized
    fun setReadiness(issues: List<ReadinessIssue>, ownBatteryPct: Int? = null) = change {
        readiness = issues
        this.ownBatteryPct = ownBatteryPct
    }

    @Synchronized
    fun setOutput(output: OutputUi) = change {
        this.output = output
    }

    /**
     * Shows a pause that survived a restart until the core confirms it (`PauseStarted` after
     * `RestorePause`); an expired one is dropped.
     */
    @Synchronized
    fun showStoredPause(untilWallMs: Long?) = change {
        pauseView.showStored(untilWallMs)
    }

    /**
     * Shows the gentle-alert window that survived a restart (the core got it as
     * `RestoreSoftWindow`); null, an expired end or a window switched off clears it.
     */
    @Synchronized
    fun showStoredSoftWindow(untilWallMs: Long?) = change {
        pauseView.showStoredSoft(untilWallMs)
    }

    /** The pairing or the role is gone: no pause and no gentle-alert window to show. */
    @Synchronized
    fun clearPause() = change {
        pauseView.clear()
    }

    /** Core clock end to wall clock, from the instant [now] on the same clock. */
    private fun wallOf(coreMs: Long, now: ElapsedMs): Long = clock.wallMs() + (coreMs - now.value)

    private fun onPauseStarted(e: LinkEvent.PauseStarted, now: ElapsedMs) {
        events.onPauseStarted()
        pauseEnd.cancel()
        pauseView.started(wallOf(e.untilMs.toLong(), now))
    }

    private fun onPauseChanged(e: LinkEvent.PauseChanged, now: ElapsedMs) =
        pauseView.changed(wallOf(e.untilMs.toLong(), now))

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
        if (next == LinkPhase.STOPPED) room.stopped()
        publishLink(now)
        publish(now)
    }

    private fun onPhaseChange(prev: LinkPhase, next: LinkPhase, now: ElapsedMs, wall: Long) {
        val connected = LinkPhase.CONNECTED
        if (next == connected && prev != connected) {
            quiet.onConnected(prev, now, wall)
        } else if (next != connected && prev == connected) {
            quiet.onOutage()
            rating.clear()
            notes.clearPath()
        }
    }

    @Synchronized
    fun onEvent(event: LinkEvent, now: ElapsedMs) {
        notes.onEvent(event)
        eventTable.handle(event, now)
        publish(now)
    }

    /**
     * The runner handled every event of one core step: the announcement of a pause that ended waits
     * for this point, so an alert that starts in the same step wins.
     */
    @Synchronized
    fun onBatchEnd(now: ElapsedMs) {
        // Nothing vibrates when Quiet ends; only the note shows.
        if (!pauseEnd.flush(clock.wallMs())) return
        publish(now)
    }

    /** OK on the notice: it and its notification end; the controller returns to Home. */
    @Synchronized fun acknowledgePlacesFull() = publishIf(cards.acknowledgePlacesFull())

    /** Shows the removed card again after a restart (the marker says it was not acknowledged). */
    @Synchronized
    fun restoreRemoved() = cards.restoreRemoved().also { publish(ElapsedMs(clock.elapsedMs())) }

    /** OK on the removed card: it and its notification end; the controller returns to Home. */
    @Synchronized fun acknowledgeRemoved() = publishIf(cards.acknowledgeRemoved())

    private fun publishIf(changed: Boolean) {
        if (changed) publish(ElapsedMs(clock.elapsedMs()))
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
        room.onHeartbeat(e.rms, now)
        roomActiveSinceWall = if (e.active) roomActiveSinceWall ?: clock.wallMs() else null
    }

    @Synchronized
    fun onRemoteLevel(rms: Double, now: ElapsedMs) {
        room.onRemote(rms, now)
        if (rms >= threshold()) {
            events.loudReport()
        }
        publish(now)
    }

    @Synchronized
    fun onTalkMicLevel(rms: Double, now: ElapsedMs) {
        if (!talk.onMicLevel(rms, now)) return
        publish(now)
    }

    /** The ICE round-trip time of the live attempt, for the diagnostics line. */
    @Synchronized
    fun onRtt(ms: Long?) = change {
        rating.onRtt(ms)
        publishLink(ElapsedMs(clock.elapsedMs()))
    }

    /** The core rates the link from the loss the runner hands it; the model keeps only the path. */
    @Synchronized
    fun onInboundStats(stats: InboundAudioStats, now: ElapsedMs) {
        notes.onPath(stats.path)
        publishLink(now)
        publish(now)
    }

    @Synchronized
    fun onTick(now: ElapsedMs) {
        room.tick(now)
        quiet.endAwaitingIfDue(now)
        talk.tick(now)
        silenceRequest.tick(now)
        publish(now)
    }

    // ---- user intents ------------------------------------------------------------------------

    /** A Listen the core started plays at the user's own gain, like the parent's own tap. */
    private fun onCoreListenMoved(wasListening: Boolean) {
        if (!wasListening && listen.listening) effects.alertEnded()
        events.applyMute()
    }

    /** False when the request is ignored (not connected). */
    @Synchronized
    fun setListen(mode: ListenMode, now: ElapsedMs): Boolean {
        if (phase != LinkPhase.CONNECTED && mode != ListenMode.OFF) return false
        listen.set(mode)
        if (mode != ListenMode.OFF) {
            // Listen plays at the user's own gain, never at a step of the alert.
            effects.alertEnded()
        } else {
            events.soundStep?.let { effects.alertGain(AlertGain.pctForStep(it)) }
        }
        events.applyMute()
        publish(now)
        return true
    }

    /** The talk button went down: the last result is stale now. */
    @Synchronized
    fun talkPressed() = change {
        talk.pressed()
    }

    @Synchronized
    fun setTalkPermission(p: TalkPermission) = change {
        talk.permission = p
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
    fun dismissRestored() = change {
        quiet.restoredAfterMs = null
        quiet.missed = null
    }

    @Synchronized
    fun dismissMissed() = change {
        quiet.missed = null
    }

    // ---- internals ---------------------------------------------------------------------------

    /** False when no state may start now (the platform sends the start to the core only then). */
    @Synchronized
    fun childStarted(mode: ChildModeUi, now: ElapsedMs): Boolean {
        if (!child.canStart()) return false
        child.started(mode)
        publish(now)
        return true
    }

    /** "Yes, still here" while a state question waits. */
    @Synchronized
    fun childConfirmed(now: ElapsedMs): Boolean {
        if (child.own == null) return false
        child.confirmed()
        publish(now)
        return true
    }

    /** "No longer with the child". */
    @Synchronized
    fun childLeft(now: ElapsedMs): Boolean {
        if (child.own == null) return false
        child.left()
        publish(now)
        return true
    }

    /** "Alerts on" for the other device's state. */
    @Synchronized
    fun otherChildEnded(now: ElapsedMs): Boolean {
        if (child.other == null) return false
        child.alertsOn()
        publish(now)
        return true
    }

    private fun onTalkChanged(state: TalkState, now: ElapsedMs) {
        if (!talk.onChanged(state, now)) return
        // Detection was paused during the talk, so a quiet period restarts at its end
        // (`audio-monitoring` "After a talk"); a running noise event keeps its own state, and a
        // pending missed-sound report keeps quiet unearned ("Reconnected after the baby process
        // restarted").
        if (restartsQuietAfterTalk()) quiet.sinceWall = clock.wallMs()
    }

    private fun restartsQuietAfterTalk(): Boolean =
        phase == LinkPhase.CONNECTED && !events.active && quiet.awaitingMissedUntil == null

    private fun talkAvailability(now: ElapsedMs): TalkUi =
        if (talk.ui != TalkUi.Idle) talk.ui
        else TalkMapping.availability(phase == LinkPhase.CONNECTED, peerStatus, peerStatusAt, now)

    private fun noisePause(): NoisePause? =
        TalkMapping.noisePause(talk.noisePaused, talk.isActive(), peerStatus?.talker)

    private fun onPeerStatus(s: DeviceStatus, now: ElapsedMs) {
        peerStatus = s
        peerStatusAt = now
        silenceRequest.onPeerStatus(s.quietActive, now)
        child.syncOffer()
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
                level = LinkMapping.linkUi(s, rating.quality).level,
                acknowledged = s.acknowledgedUntil?.let { now < ElapsedMs(it.toLong()) } == true,
                causeHint = LinkMapping.causeHint(s.cause),
                wasConnected = everConnected,
                screenVibration = s.alertMode == AlertMode.SCREEN_VIBRATION,
            )
        if (snapshot != lastSnapshot) {
            lastSnapshot = snapshot
            sink.linkState(snapshot)
        }
    }

    /** The request is out; the screen waits for the baby unit's answer. */
    @Synchronized fun inviteRequested() = change { invite.requested() }

    /** The invite ended on this device (cancel, lock, decision): nothing of it stays. */
    @Synchronized fun inviteEnded() = change { invite.clear() }

    /** OK on the notice: the banner and its notification end. */
    @Synchronized fun acknowledgeRemovalNotice() = change { manage.acknowledge(peerStatus) }

    private fun staleHint(now: ElapsedMs): Boolean =
        peerAbsentSince?.let { now - it > STALE_PAIRING_MS } == true

    private fun publish(now: ElapsedMs) {
        val connected = phase == LinkPhase.CONNECTED
        val peerUi = SilenceMapping.peerStatus(peerStatus)
        val manageEntry = manage.entry(peerStatus, peerUi.isWebClient)
        _state.value =
            ParentMonitorState(
                link =
                    rating.applyTo(
                        notes.linkUi(
                            last,
                            rating.quality,
                            hints,
                            stalePairingHint = staleHint(now),
                        ),
                        connected,
                    ),
                peer = peerUi,
                // Hidden while this parent's own link is not connected.
                otherParent = LinkMapping.otherParent(peerStatus?.otherParent).takeIf { connected },
                sensitivity = sensitivity.ui(connected, peerStatus),
                babyThreshold = peerStatus?.noiseThreshold?.toFloat(),
                level = if (connected) room.meter(now) else 0f,
                levelKnown = room.known(now, talk.isActive()),
                quietSinceWallMs = quiet.sinceWall,
                roomActiveSinceWallMs = roomActiveSinceWall,
                noiseAlertActive = events.active,
                childGoOffered = child.goOffered(),
                childState = child.own,
                childQuestion = child.shownQuestion(loudAsked = last?.askLoudChild == true),
                childNote = child.note,
                otherChildState = child.other,
                otherChildEnd = child.otherEnd,
                alertSetting = alertSetting,
                connectionPrompt = chain.prompt,
                placesFull = cards.placesFull,
                removed = cards.removed,
                manageEntry = manageEntry,
                inviteEntry = invite.entry(manageEntry, connected, inviteLock()),
                invite = invite.invite,
                places = manage.places,
                removalNotice = manage.notice(peerStatus),
                riskyChipDismissed = riskyChipDismissed,
                listen = listen.mode,
                monitoringSinceElapsedMs = monitoringSince?.value,
                pause = pauseView.pause,
                softWindowUntilWallMs = pauseView.softUntilWall?.takeIf { it > clock.wallMs() },
                pauseEndedNoteUntilWallMs = pauseEnd.untilWall,
                pauseEndedByTap = pauseEnd.byTap,
                readiness = readiness,
                output = output,
                testStartVolume = testStartVolume,
                silenceRequest = silenceRequest.request,
                missed = quiet.missed,
                restoredAfterMs = quiet.restoredAfterMs,
                securityWarning = security,
                connectionPath = notes.path.takeIf { connected },
                noiseSinceWallMs = events.noiseSinceWallMs,
                lastSound = events.lastSound(),
                ownBatteryPct = ownBatteryPct,
                noiseIsTest = events.isTest,
                audioMuted = !events.audible(),
                talk = talkAvailability(now),
                talkEnd = talk.end,
                talkPermission = talk.permission,
                noisePause = noisePause(),
                talkUnconfirmed = talk.unconfirmed,
                talkAudibleUncertain = peerStatus?.talkAudible == TalkAudible.UNCERTAIN,
                talkMicSilent = talk.micSilent,
                listenUntilElapsedMs = listen.until?.value,
            )
    }

    private companion object {
        const val STALE_PAIRING_MS = 10 * 60_000L
    }
}
