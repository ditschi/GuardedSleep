package org.guardedsleep.app.link

import java.util.concurrent.RejectedExecutionException
import java.util.concurrent.ScheduledExecutorService
import java.util.concurrent.ScheduledFuture
import java.util.concurrent.TimeUnit
import org.guardedsleep.app.config.AppDefaults
import org.guardedsleep.app.config.TalkPolicy
import org.guardedsleep.app.diag.PocLog
import org.guardedsleep.app.media.AttemptListener
import org.guardedsleep.app.media.AttemptPort
import org.guardedsleep.app.media.IceServerEntry
import org.guardedsleep.app.media.InboundAudioStats
import org.guardedsleep.app.media.InjectedAudio
import org.guardedsleep.app.media.MediaEngine
import org.guardedsleep.app.media.TalkPlayout
import org.guardedsleep.app.media.TalkSpeaker
import org.guardedsleep.app.signaling.SignalingFactory
import org.guardedsleep.app.signaling.SignalingListener
import org.guardedsleep.app.signaling.SignalingTransport
import uniffi.guardedsleep_core.CoreBabyHub
import uniffi.guardedsleep_core.CoreLink
import uniffi.guardedsleep_core.DeviceStatus
import uniffi.guardedsleep_core.HubAction
import uniffi.guardedsleep_core.HubConfig
import uniffi.guardedsleep_core.HubEvent
import uniffi.guardedsleep_core.HubInput
import uniffi.guardedsleep_core.IceCandidate
import uniffi.guardedsleep_core.IceServer
import uniffi.guardedsleep_core.LinkAction
import uniffi.guardedsleep_core.LinkConfig
import uniffi.guardedsleep_core.LinkEvent
import uniffi.guardedsleep_core.LinkInput
import uniffi.guardedsleep_core.LinkState
import uniffi.guardedsleep_core.LinkStatus
import uniffi.guardedsleep_core.Role
import uniffi.guardedsleep_core.TalkState

/** Called on the `gs-core` thread. */
interface LinkListener {
    /** [link] is the position of the pairing in a hub run; always 0 on a single link. */
    fun onStatus(link: Int, status: LinkStatus, nowMs: Long)

    fun onEvent(link: Int, event: LinkEvent, nowMs: Long)

    /** Baby hub: the hub's own events (connected count, releases, resume flags). */
    fun onHubEvent(event: HubEvent, nowMs: Long) {}

    fun onTick(nowMs: Long)

    /** Baby: microphone level for the meter, ~10 Hz. */
    fun onMicLevel(rms: Double, nowMs: Long)

    /** Parent: level of the received audio, ~10 Hz while audio flows. */
    fun onRemoteLevel(rms: Double, nowMs: Long)

    /** Parent: level of its own microphone while a talk has it attached, ~2 Hz. */
    fun onTalkMicLevel(rms: Double, nowMs: Long)

    /** Parent: inbound audio counters every few seconds. */
    fun onInboundStats(stats: InboundAudioStats, nowMs: Long)

    /** The run is fully torn down. */
    fun onTornDown()
}

/** What a [LinkRunner] drives: one plain link, or the baby hub over up to 2 parent pairings. */
sealed interface RunnerCore {
    class Single(val config: LinkConfig) : RunnerCore

    /** Baby monitoring: one core [CoreBabyHub] for all saved parent pairings. */
    class Hub(val config: HubConfig) : RunnerCore
}

/**
 * Executes one run of the Rust core ([CoreLink] or [CoreBabyHub]) on a single thread: every core
 * call and every action runs on [executor], so the core needs no locking. All WebRTC and OkHttp
 * callbacks hop onto it. The runner contains no decisions; it only translates between the core's
 * actions and the platform ports. With a hub every pairing has its own lane (mailbox sockets and
 * attempts); the core tags every action with the lane's number, and which link is released, trusted
 * or opened is the hub's decision alone.
 */
class LinkRunner(
    private val core: RunnerCore,
    private val signaling: SignalingFactory,
    private val mediaFactory: () -> MediaEngine,
    private val clock: Clock,
    private val executor: ScheduledExecutorService,
    private val listener: LinkListener,
    /** Baby: current phone state; null on the parent. */
    private val deviceStatus: (() -> DeviceStatus)? = null,
    /** Baby: switch the phone to silent, return the fresh state. */
    private val applyQuiet: (() -> DeviceStatus)? = null,
    private val entropy: Long,
) {
    private lateinit var engine: CoreEngine
    private var media: MediaEngine? = null

    /** One socket per mailbox id, opened and closed only on the core's actions. */
    private class MailboxSocket(val gen: Int, val transport: SignalingTransport)

    /** Mailbox ids and attempt handles are local to one link: one lane per pairing. */
    private class Lane {
        val mailboxes = HashMap<UInt, MailboxSocket>()
        val attempts = HashMap<UInt, AttemptPort>()
        var liveAttempt: UInt? = null
        var lastState: LinkState? = null
        var lastShape: Triple<LinkState, UByte, String?>? = null
    }

    private val laneCount =
        when (core) {
            is RunnerCore.Single -> 1
            is RunnerCore.Hub -> core.config.links.size
        }
    private val lanes = List(laneCount) { Lane() }
    private var mailboxGen = 0
    private val tasks = mutableListOf<ScheduledFuture<*>>()
    private var started = false
    private var closing = false
    private var tornDown = false
    @Volatile private var coreThread: Thread? = null
    private var lastSentStatus: DeviceStatus? = null
    private var lastSentStatusAt = 0L
    private var lastWallMs = -1L
    /** Parent: the attempt whose talk sender carries the microphone, for the level poll. */
    private var talkMicAttempt: UInt? = null
    private var lastTalkMicPollAt = 0L
    private var lastTalkRtpLogAt = 0L
    private var lastWallElapsedMs = 0L

    private val isBaby =
        when (core) {
            is RunnerCore.Single -> core.config.role == Role.BABY
            is RunnerCore.Hub -> true
        }

    /** Baby: the lease on the loudspeaker; null while the engine cannot play a talk. */
    private var playout: TalkPlayout? = null
    private var leasedAttempt: Long? = null
    private var outsidePollAt = 0L

    private fun lane0() = lanes[0]

    /** Builds the core and the media engine, opens signaling and starts the timers. */
    fun start() = post {
        // One run per runner: a second start would hand the core the same (wiped) seed.
        if (started) return@post
        started = true
        engine =
            try {
                CoreEngine.create(core)
            } catch (e: Exception) {
                PocLog.event("failed", "reason" to "core_config_${e.javaClass.simpleName}")
                teardown()
                return@post
            }
        media = mediaFactory()
        media?.let { setUpTalk(it) }
        PocLog.event("session_start", "role" to if (isBaby) "baby" else "parent")
        dispatch(LinkInput.Start(entropy.toULong()))
        reportWallClock()
        every(AppDefaults.TICK_MS) {
            val now = clock.elapsedMs()
            dispatch(LinkInput.Tick)
            reportWallClock()
            listener.onTick(now)
        }
        every(AppDefaults.AUDIO_LEVEL_MS) { sampleAudio() }
        if (isBaby) every(AppDefaults.DEVICE_STATUS_CHECK_MS) { sendDeviceStatus(force = false) }
        else every(STATS_MS) { pollStats() }
    }

    /**
     * The wall clock in Unix seconds, for the `here` message and the clock comparison with the peer
     * (never liveness): sent at start, every 60 s, and when a tick sees the clock jump (more than 2
     * s off the elapsed monotonic time since the last report), which covers a changed device time
     * or time zone.
     */
    private fun reportWallClock() {
        val wallMs = System.currentTimeMillis()
        val elapsed = clock.elapsedMs()
        val sinceMs = elapsed - lastWallElapsedMs
        if (lastWallMs >= 0) {
            val jumpMs = kotlin.math.abs(wallMs - lastWallMs - sinceMs)
            if (sinceMs < WALL_CLOCK_EVERY_MS && jumpMs <= WALL_CLOCK_JUMP_MS) return
        }
        lastWallMs = wallMs
        lastWallElapsedMs = elapsed
        dispatch(LinkInput.WallClock((wallMs / 1000).toULong()))
    }

    /** Announces a deliberate stop to the peer, then tears everything down after a short flush. */
    fun stop() = post {
        if (closing || tornDown) return@post
        closing = true
        dispatch(LinkInput.Stop)
        schedule(FLUSH_MS + 200) { teardown() }
    }

    /**
     * Retires a run whose job moves to another one (the pairing link hands over to the baby hub).
     * Called from a listener callback, so it runs at once on the core thread and the new run starts
     * only after it returned: every send track is switched off first, the old mailboxes are closed
     * (the new run can take the room) and the timers stop, so the old core reaches out no more. The
     * connection lives on briefly so the last messages leave. The peer is not told anything.
     */
    fun handOver() = onCoreThread {
        if (closing || tornDown) return@onCoreThread
        closing = true
        for (l in lanes) l.attempts.values.forEach { it.setSendEnabled(false) }
        for (l in lanes) {
            l.mailboxes.values.forEach { it.transport.close() }
            l.mailboxes.clear()
        }
        tasks.forEach { it.cancel(false) }
        tasks.clear()
        schedule(FLUSH_MS + 200) { teardown() }
    }

    /** Immediate teardown without telling the peer (process shutdown paths). */
    fun abort() = post { teardown() }

    /**
     * [link] is the pairing's position in a hub run (inputs of one pairing, like its talk switch).
     */
    fun input(input: LinkInput, link: Int = 0) = post {
        if (closing) return@post
        // Warm capture: the talk microphone is created at the press, attached only at the grant.
        if (input is LinkInput.SetTalk && input.pressed) media?.prepareTalkCapture()
        dispatch(input, link)
    }

    /** Baby hub: an adult on the unlocked baby unit asks released parent links to come back. */
    fun reopenJoin() = post {
        if (!closing) dispatchHub(HubInput.ReopenJoin)
    }

    /** Talk-back wiring of one engine: the parent's mic failures, the baby's lease. */
    private fun setUpTalk(m: MediaEngine) {
        if (!isBaby) {
            m.setTalkMicFailureListener { post { dispatch(LinkInput.TalkMicFailed) } }
            return
        }
        val volume = m.talkVolume()
        if (volume == null) {
            dispatch(LinkInput.SetTalkMuted(true))
            return
        }
        val speaker =
            object : TalkSpeaker {
                override fun setReceiverEnabled(attempt: Long, enabled: Boolean) {
                    // Exactly one attempt's receiver of one link is ever enabled; every other
                    // receiver, of this and of the other parent links, stays disabled.
                    for ((i, lane) in lanes.withIndex()) for ((h, p) in lane.attempts) p
                        .setTalkReceiverEnabled(enabled && AttemptKey.of(i, h) == attempt)
                    leasedAttempt = if (enabled) attempt else null
                }

                override fun setReceiverGain(attempt: Long, gain: Double) {
                    attemptOf(attempt)?.setTalkReceiverGain(gain)
                }

                override fun setSpeakerMuted(muted: Boolean) = m.setTalkSpeakerMuted(muted)

                override fun playChime(gain: Double, onDone: () -> Unit) =
                    m.playTalkChime(gain, onDone)

                override fun stopChime() = m.stopTalkChime()
            }
        playout =
            TalkPlayout(
                speaker,
                volume,
                onChimeDone = { a ->
                    post {
                        dispatch(LinkInput.TalkChimeDone(AttemptKey.attempt(a)), AttemptKey.lane(a))
                    }
                },
                onMuted = { muted -> dispatch(LinkInput.SetTalkMuted(muted)) },
                onOutsideGrant = { a ->
                    dispatch(
                        LinkInput.TalkRtpOutsideGrant(AttemptKey.attempt(a)),
                        AttemptKey.lane(a),
                    )
                },
            )
        playout?.start()
        // Raw capture is `quiet-link-no-rtp`'s task and not built: the playback check says unknown.
        dispatch(LinkInput.SetRawCapture(false))
    }

    fun media(action: (MediaEngine) -> Unit) = post { media?.let(action) }

    /**
     * Runs a task on the core thread (used by the controller for model changes that need ordering).
     */
    fun run(task: () -> Unit) = post(task)

    private fun sampleAudio() {
        val m = media ?: return
        val now = clock.elapsedMs()
        if (isBaby) samplePlayout(now)
        if (isBaby) {
            val rms = m.drainMicRms() ?: InjectedAudio.level()
            if (rms != null) {
                listener.onMicLevel(rms, now)
                dispatch(LinkInput.AudioLevel(rms))
            }
        } else {
            m.drainRemoteRms()?.let { listener.onRemoteLevel(it, now) }
            pollTalkMic(now)
        }
    }

    /** Parent: the level of the open talk microphone, for the "isn't picking up sound" hint. */
    private fun pollTalkMic(now: Long) {
        val attempt = talkMicAttempt ?: return
        if (now - lastTalkMicPollAt < TALK_MIC_POLL_MS) return
        lastTalkMicPollAt = now
        lane0().attempts[attempt]?.talkMicLevel { level ->
            if (level != null) post { listener.onTalkMicLevel(level, clock.elapsedMs()) }
        }
    }

    /** Lease expiry, the level control and the outside-a-grant check of the talk line. */
    private fun samplePlayout(now: Long) {
        val p = playout ?: return
        p.tick(now)
        val leased = leasedAttempt
        if (leased != null) {
            attemptOf(leased)?.talkReceiverStats { s ->
                if (s != null)
                    post {
                        p.onTalkLevel(s.audioLevel, clock.elapsedMs())
                        dispatch(LinkInput.TalkLevel(s.audioLevel))
                        pocTalkRtp(s.packetsReceived, true)
                    }
            }
        } else if (now - outsidePollAt >= TalkPolicy.OUTSIDE_POLL_MS) {
            outsidePollAt = now
            for ((i, lane) in lanes.withIndex()) {
                val h = lane.liveAttempt ?: continue
                lane.attempts[h]?.talkReceiverStats { s ->
                    if (s != null)
                        post {
                            p.onTalkPackets(
                                AttemptKey.of(i, h),
                                s.packetsReceived,
                                clock.elapsedMs(),
                            )
                            pocTalkRtp(s.packetsReceived, false)
                        }
                }
            }
        }
    }

    private fun sendDeviceStatus(force: Boolean) {
        val read = deviceStatus ?: return
        val now = clock.elapsedMs()
        val status = runCatching(read).getOrNull() ?: return
        val changed = status.rounded() != lastSentStatus?.rounded()
        if (force || changed || now - lastSentStatusAt >= AppDefaults.DEVICE_STATUS_RESEND_MS) {
            lastSentStatus = status
            lastSentStatusAt = now
            dispatch(LinkInput.DeviceStatus(status))
        }
    }

    private fun pollStats() {
        val attempt = lane0().liveAttempt?.let { lane0().attempts[it] } ?: return
        attempt.inboundAudioStats { stats ->
            if (stats != null) post { listener.onInboundStats(stats, clock.elapsedMs()) }
        }
    }

    private fun dispatch(input: LinkInput, lane: Int = 0) =
        run(now = clock.elapsedMs()) { engine.handle(it.toULong(), lane, input) }

    private fun dispatchHub(input: HubInput) =
        run(now = clock.elapsedMs()) { engine.handleHub(it.toULong(), input) }

    private fun run(now: Long, call: (Long) -> List<Out>) {
        if (tornDown) return
        val out =
            try {
                call(now)
            } catch (e: Exception) {
                PocLog.event("failed", "reason" to "core_${e.javaClass.simpleName}")
                return
            }
        try {
            for (o in out) execute(o, now)
        } catch (e: PinNotPersisted) {
            // The secret is not durable, so nothing after the event may run (the message that
            // carries it follows in this very batch). The core repeats the event on its next
            // resend.
            PocLog.event("failed", "reason" to "pin_not_persisted")
        }
    }

    private fun execute(out: Out, now: Long) {
        when (out) {
            is Out.Act -> execute(out.action, out.lane, now)
            // The track of this link's live attempt only; every new attempt starts disabled.
            is Out.Mic ->
                lanes[out.lane]
                    .liveAttempt
                    ?.let { lanes[out.lane].attempts[it] }
                    ?.setSendEnabled(out.enabled)
            is Out.Hub -> {
                val e = out.event
                if (e is HubEvent.LinkReleased)
                    PocLog.event(
                        "link_released",
                        "link" to e.link.toInt(),
                        "reason" to e.reason.name.lowercase(),
                    )
                listener.onHubEvent(e, now)
            }
        }
    }

    private fun execute(action: LinkAction, lane: Int, now: Long) {
        val l = lanes[lane]
        when (action) {
            is LinkAction.OpenMailbox -> openMailbox(lane, action.id, action.url)
            is LinkAction.CloseMailbox -> closeMailbox(lane, action.id)
            is LinkAction.MailboxSend -> l.mailboxes[action.id]?.transport?.send(action.frame)
            is LinkAction.CreateAttempt ->
                createAttempt(lane, action.attempt, action.offerer, action.iceServers)
            is LinkAction.CloseAttempt -> closeAttempt(lane, action.attempt)
            is LinkAction.CreateOffer -> l.attempts[action.attempt]?.createOffer()
            is LinkAction.SetRemoteDescription ->
                l.attempts[action.attempt]?.setRemoteDescription(action.sdpType, action.sdp)
            is LinkAction.CreateAnswer -> l.attempts[action.attempt]?.createAnswer()
            is LinkAction.AddIceCandidate ->
                l.attempts[action.attempt]?.addRemoteIce(action.candidate)
            is LinkAction.SendData -> l.attempts[action.attempt]?.sendData(action.text)
            // The plain link has one parent: its live attempt's own track.
            is LinkAction.SetMicEnabled ->
                l.liveAttempt?.let { l.attempts[it] }?.setSendEnabled(action.enabled)
            LinkAction.ApplyQuiet -> applyQuietNow()
            is LinkAction.SendProbeTone -> media?.startProbeTone(action.durationMs.toLong())
            is LinkAction.SetTalkMic -> setTalkMic(action.attempt, action.enabled)
            is LinkAction.SetPlaybackDucked -> media?.setPlaybackDucked(action.ducked)
            is LinkAction.PlayTalkChime ->
                playout?.playChime(AttemptKey.of(lane, action.attempt), action.level)
                    ?: post { dispatch(LinkInput.TalkChimeDone(action.attempt), lane) }
            is LinkAction.SetTalkPlayback ->
                if (action.enabled) {
                    playout?.open(
                        AttemptKey.of(lane, action.attempt),
                        action.level,
                        action.fadeInMs.toLong(),
                        action.untilMs.toLong(),
                        now,
                    )
                } else {
                    playout?.close(now)
                }
            is LinkAction.Emit -> emit(lane, action.event, now)
        }
    }

    /** Parent: attach or detach the microphone; the answer is a separate input, never inline. */
    private fun setTalkMic(attempt: UInt, enabled: Boolean) {
        val ok = lane0().attempts[attempt]?.setTalkMic(enabled) ?: false
        talkMicAttempt = if (enabled && ok) attempt else null
        if (!enabled) return
        post { dispatch(if (ok) LinkInput.TalkMicAttached else LinkInput.TalkMicFailed) }
    }

    private fun emit(lane: Int, event: LinkEvent, now: Long) {
        val l = lanes[lane]
        when (event) {
            is LinkEvent.Status -> {
                val s = event.status
                val shape = Triple(s.state, s.level, s.cause)
                if (shape != l.lastShape) {
                    PocLog.event(
                        "state",
                        "state" to s.state.name.lowercase(),
                        "level" to s.level,
                        "cause" to s.cause,
                    )
                    if (s.state == LinkState.CONNECTED && l.lastState != LinkState.CONNECTED)
                        PocLog.event("pairing_verified")
                    if (s.state == LinkState.FAILED_NEEDS_USER && l.lastState != s.state) {
                        PocLog.event("failed", "reason" to (s.key ?: "failed_needs_user"))
                    }
                    l.lastShape = shape
                    l.lastState = s.state
                }
                listener.onStatus(lane, s, now)
            }
            is LinkEvent.NoiseAlert ->
                if (!event.snoozed)
                    PocLog.event(
                        "alert",
                        "kind" to "noise",
                        "rms" to event.rms,
                        "probe" to event.probe,
                    )
            is LinkEvent.TalkChanged -> pocTalk(event.state)
            is LinkEvent.SecurityWarning -> PocLog.event("security_warning", "key" to event.key)
            // The baby never alarms: a baby-side loss of a recovering or released link is state,
            // not an alert (`multi-parent-pairings` design, "As built").
            is LinkEvent.LinkLost ->
                if (!isBaby) PocLog.event("alert", "kind" to "link_lost", "down_ms" to event.downMs)
            is LinkEvent.LinkRestored -> PocLog.event("link_restored", "down_ms" to event.downMs)
            is LinkEvent.Failed -> PocLog.event("failed", "reason" to event.reason)
            else -> Unit
        }
        if (event !is LinkEvent.Status) {
            try {
                listener.onEvent(lane, event, now)
            } catch (e: Exception) {
                if (event is LinkEvent.ParentPinned) throw PinNotPersisted() else throw e
            }
        }
    }

    /** Gate evidence for the baby: the talk receiver's packet counter, about once a second. */
    private fun pocTalkRtp(packets: Long, leased: Boolean) {
        val now = clock.elapsedMs()
        if (now - lastTalkRtpLogAt < TalkPolicy.OUTSIDE_POLL_MS - 100) return
        lastTalkRtpLogAt = now
        PocLog.event("talk_rtp", "packets" to packets, "leased" to leased)
    }

    /** Gate evidence for the parent's talk: state names only, never audio or names. */
    private fun pocTalk(state: TalkState) {
        when (state) {
            TalkState.Requesting -> PocLog.event("talk", "state" to "requesting")
            is TalkState.Talking -> PocLog.event("talk", "state" to "talking")
            is TalkState.Ended -> PocLog.event("talk", "state" to "ended", "reason" to state.reason)
            is TalkState.Denied -> PocLog.event("talk", "state" to "denied")
        }
    }

    /** The parent secret could not be stored; the exception carries no secret. */
    private class PinNotPersisted : RuntimeException("parent secret not persisted")

    /**
     * Opens exactly the address the core named for mailbox [id]. A failed open comes back as
     * `MailboxClosed`, never as a retry.
     */
    private fun openMailbox(lane: Int, id: UInt, url: String) {
        closeMailbox(lane, id)
        val gen = ++mailboxGen
        val transport =
            signaling.create(
                url,
                object : SignalingListener {
                    override fun onOpened() = post {
                        if (isCurrent(lane, id, gen)) dispatch(LinkInput.MailboxOpened(id), lane)
                    }

                    override fun onMessage(text: String) = post {
                        // A frame over the cap is dropped here (a public relay is untrusted); the
                        // core caps too.
                        if (isCurrent(lane, id, gen) && text.length <= MAX_FRAME_CHARS) {
                            dispatch(LinkInput.MailboxFrame(id, text), lane)
                        }
                    }

                    override fun onClosed() = post {
                        if (isCurrent(lane, id, gen))
                            dispatch(LinkInput.MailboxClosed(id, "closed"), lane)
                    }
                },
            )
        lanes[lane].mailboxes[id] = MailboxSocket(gen, transport)
        transport.open()
    }

    /** Late callbacks of a closed or replaced socket carry an old generation and are dropped. */
    private fun isCurrent(lane: Int, id: UInt, gen: Int) = lanes[lane].mailboxes[id]?.gen == gen

    private fun closeMailbox(lane: Int, id: UInt) {
        lanes[lane].mailboxes.remove(id)?.transport?.close()
    }

    private fun createAttempt(
        lane: Int,
        handle: UInt,
        offerer: Boolean,
        iceServers: List<IceServer>,
    ) {
        val m = media ?: return
        val l =
            object : AttemptListener {
                override fun onLocalDescription(type: String, sdp: String) =
                    forAttempt(lane, handle) {
                        dispatch(LinkInput.AttemptLocalDescription(handle, type, sdp), lane)
                    }

                override fun onLocalIce(candidate: IceCandidate) =
                    forAttempt(lane, handle) {
                        dispatch(LinkInput.AttemptLocalIce(handle, candidate), lane)
                    }

                override fun onDataOpen() =
                    forAttempt(lane, handle) { dispatch(LinkInput.AttemptDataOpen(handle), lane) }

                override fun onDataMessage(text: String) =
                    forAttempt(lane, handle) {
                        dispatch(LinkInput.AttemptDataMessage(handle, text), lane)
                    }

                override fun onDataClosed() =
                    forAttempt(lane, handle) { dispatch(LinkInput.AttemptDataClosed(handle), lane) }

                override fun onDtlsFingerprint(fingerprint: String) =
                    forAttempt(lane, handle) {
                        dispatch(LinkInput.AttemptDtlsFingerprint(handle, fingerprint), lane)
                    }

                override fun onConnectionState(state: String) =
                    forAttempt(lane, handle) {
                        dispatch(LinkInput.AttemptPcState(handle, state), lane)
                    }
            }
        lanes[lane].attempts[handle] =
            try {
                m.createAttempt(
                    offerer,
                    l,
                    iceServers.map { IceServerEntry(it.urls, it.username, it.credential) },
                )
            } catch (e: Exception) {
                PocLog.event("failed", "reason" to "create_attempt_${e.javaClass.simpleName}")
                // The core sees a failed attempt and schedules the next one.
                post { dispatch(LinkInput.AttemptPcState(handle, "failed"), lane) }
                return
            }
        lanes[lane].liveAttempt = handle
    }

    private fun closeAttempt(lane: Int, handle: UInt) {
        val l = lanes[lane]
        val peer = l.attempts[handle] ?: return
        // The track goes quiet now: a deferred close (a stop notice leaves first) or a late
        // `set_mic` of this link (its live attempt is gone below) must not leave audio flowing.
        peer.setSendEnabled(false)
        val key = AttemptKey.of(lane, handle)
        if (l.liveAttempt == handle) l.liveAttempt = null
        if (leasedAttempt == key) playout?.close(clock.elapsedMs())
        playout?.attemptClosed(key)
        if (closing) {
            // A stop_notice was just written to the DataChannel; let it leave before the close.
            schedule(FLUSH_MS) {
                l.attempts.remove(handle)
                peer.close()
            }
        } else {
            l.attempts.remove(handle)
            peer.close()
        }
    }

    /** The attempt a talk-playback key names (lane and handle). */
    private fun attemptOf(key: Long): AttemptPort? =
        lanes.getOrNull(AttemptKey.lane(key))?.attempts?.get(AttemptKey.attempt(key))

    private fun applyQuietNow() {
        val apply = applyQuiet ?: return
        val state = runCatching(apply).getOrNull() ?: return
        lastSentStatus = state
        lastSentStatusAt = clock.elapsedMs()
        dispatch(LinkInput.QuietApplied(state))
    }

    private fun forAttempt(lane: Int, handle: UInt, block: () -> Unit) = post {
        if (lanes[lane].attempts.containsKey(handle) && !tornDown) block()
    }

    private fun teardown() {
        if (tornDown) return
        tornDown = true
        tasks.forEach { it.cancel(false) }
        tasks.clear()
        for (l in lanes) {
            l.mailboxes.values.forEach { it.transport.close() }
            l.mailboxes.clear()
        }
        runCatching { playout?.close(clock.elapsedMs()) }
        playout = null
        for (l in lanes) {
            l.attempts.values.forEach { runCatching { it.close() } }
            l.attempts.clear()
        }
        runCatching { media?.release() }
        media = null
        runCatching { if (this::engine.isInitialized) engine.close() }
        listener.onTornDown()
        executor.shutdown()
    }

    /** Runs [task] now when called on the core thread (a listener callback), else posts it. */
    private fun onCoreThread(task: () -> Unit) {
        if (coreThread === Thread.currentThread()) task() else post(task)
    }

    private fun post(task: () -> Unit) {
        try {
            executor.execute {
                coreThread = Thread.currentThread()
                try {
                    task()
                } catch (e: Exception) {
                    PocLog.event("failed", "reason" to "runner_${e.javaClass.simpleName}")
                }
            }
        } catch (_: RejectedExecutionException) {
            // Already shut down: late callbacks are dropped.
        }
    }

    private fun schedule(delayMs: Long, task: () -> Unit) {
        try {
            executor.schedule({ post(task) }, delayMs, TimeUnit.MILLISECONDS)
        } catch (_: RejectedExecutionException) {}
    }

    private fun every(periodMs: Long, task: () -> Unit) {
        tasks +=
            executor.scheduleWithFixedDelay(
                { post(task) },
                periodMs,
                periodMs,
                TimeUnit.MILLISECONDS,
            )
    }

    private fun DeviceStatus.rounded() =
        copy(batteryPct = batteryPct?.let { (it.toInt() / 5 * 5).toUByte() })

    /** What the core asked for, with the lane it belongs to. */
    private sealed interface Out {
        data class Act(val lane: Int, val action: LinkAction) : Out

        data class Mic(val lane: Int, val enabled: Boolean) : Out

        data class Hub(val event: HubEvent) : Out
    }

    /** One plain [CoreLink], or the [CoreBabyHub], behind one call shape. */
    private interface CoreEngine {
        fun handle(nowMs: ULong, lane: Int, input: LinkInput): List<Out>

        fun handleHub(nowMs: ULong, input: HubInput): List<Out>

        fun close()

        companion object {
            fun create(core: RunnerCore): CoreEngine =
                when (core) {
                    is RunnerCore.Single -> SingleEngine(core.config)
                    is RunnerCore.Hub -> HubEngine(core.config)
                }
        }
    }

    private class SingleEngine(config: LinkConfig) : CoreEngine {
        private val link =
            try {
                CoreLink(config)
            } finally {
                // The core copied the seed and the parent secret; wipe ours.
                config.seed.fill(0)
                config.pinnedParent?.bytes?.fill(0)
            }

        override fun handle(nowMs: ULong, lane: Int, input: LinkInput) =
            link.handle(nowMs, input).map { Out.Act(0, it) }

        override fun handleHub(nowMs: ULong, input: HubInput): List<Out> = emptyList()

        override fun close() = link.close()
    }

    private class HubEngine(config: HubConfig) : CoreEngine {
        private val hub =
            try {
                CoreBabyHub(config)
            } finally {
                config.links.forEach {
                    it.seed.fill(0)
                    it.pinnedParent?.bytes?.fill(0)
                }
            }

        // The core decides which inputs are hub-wide and which belong to the link.
        override fun handle(nowMs: ULong, lane: Int, input: LinkInput) =
            hub.handleLink(nowMs, lane.toUByte(), input).map(::out)

        override fun handleHub(nowMs: ULong, input: HubInput): List<Out> =
            hub.handle(nowMs, input).map(::out)

        private fun out(a: HubAction): Out =
            when (a) {
                is HubAction.Link -> Out.Act(a.link.toInt(), a.action)
                is HubAction.SetMic -> Out.Mic(a.link.toInt(), a.enabled)
                is HubAction.Emit -> Out.Hub(a.event)
            }

        override fun close() = hub.close()
    }

    private companion object {
        const val FLUSH_MS = 300L
        const val STATS_MS = 5_000L
        const val TALK_MIC_POLL_MS = 500L

        /** The longest mailbox frame passed on to the core (`signaling-mailboxes`: 64 KiB). */
        const val MAX_FRAME_CHARS = 64 * 1024

        /** The wall clock is reported this often (the core needs minute resolution). */
        const val WALL_CLOCK_EVERY_MS = 60_000L

        /** A wall clock this far off the monotonic time since the last report is a time change. */
        const val WALL_CLOCK_JUMP_MS = 2_000L
    }
}
