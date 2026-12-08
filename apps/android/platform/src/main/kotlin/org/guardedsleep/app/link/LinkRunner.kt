package org.guardedsleep.app.link

import java.util.concurrent.Executor
import java.util.concurrent.RejectedExecutionException
import java.util.concurrent.ScheduledExecutorService
import java.util.concurrent.ScheduledFuture
import java.util.concurrent.TimeUnit
import kotlin.time.Duration.Companion.milliseconds
import org.guardedsleep.app.config.AppDefaults
import org.guardedsleep.app.config.TalkPolicy
import org.guardedsleep.app.diag.PocLog
import org.guardedsleep.app.media.AmbientMeasurer
import org.guardedsleep.app.media.AmbientResult
import org.guardedsleep.app.media.AttemptId
import org.guardedsleep.app.media.AttemptListener
import org.guardedsleep.app.media.AttemptPort
import org.guardedsleep.app.media.IceCounters
import org.guardedsleep.app.media.IceServerEntry
import org.guardedsleep.app.media.InboundAudioStats
import org.guardedsleep.app.media.InjectedAudio
import org.guardedsleep.app.media.MediaEngine
import org.guardedsleep.app.media.TalkLease
import org.guardedsleep.app.media.TalkPlayout
import org.guardedsleep.app.media.TalkSpeaker
import org.guardedsleep.app.outputs.OutputSink
import org.guardedsleep.app.signaling.SignalingFactory
import org.guardedsleep.app.signaling.SignalingFrame
import org.guardedsleep.app.signaling.SignalingListener
import org.guardedsleep.app.signaling.SignalingTransport
import org.guardedsleep.app.signaling.SignalingUrl
import uniffi.guardedsleep_core.CoreLink
import uniffi.guardedsleep_core.DeviceStatus
import uniffi.guardedsleep_core.IceCandidate
import uniffi.guardedsleep_core.IceServer
import uniffi.guardedsleep_core.LinkAction
import uniffi.guardedsleep_core.LinkConfig
import uniffi.guardedsleep_core.LinkEvent
import uniffi.guardedsleep_core.LinkInput
import uniffi.guardedsleep_core.LinkStatus
import uniffi.guardedsleep_core.NetworkType
import uniffi.guardedsleep_core.Role
import uniffi.guardedsleep_core.renderOutputJson

/** Called on the `gs-core` thread. */
interface LinkListener {
    fun onStatus(status: LinkStatus, at: ElapsedMs)

    fun onEvent(event: LinkEvent, at: ElapsedMs)

    fun onTick(at: ElapsedMs)

    /** Baby: microphone level for the meter, ~10 Hz. */
    fun onMicLevel(rms: Double, at: ElapsedMs)

    /** Parent: level of the received audio, ~10 Hz while audio flows. */
    fun onRemoteLevel(rms: Double, at: ElapsedMs)

    /** Parent: level of its own microphone while a talk has it attached, ~2 Hz. */
    fun onTalkMicLevel(rms: Double, at: ElapsedMs)

    /** Parent: inbound audio counters every few seconds. */
    fun onInboundStats(stats: InboundAudioStats, at: ElapsedMs)

    /** Both roles: the ICE round-trip time of the live attempt, every few seconds. */
    fun onRtt(ms: Long?) {}

    /** The run is fully torn down. */
    fun onTornDown()
}

/**
 * Executes one monitoring run of the Rust core ([CoreLink]) on a single thread: every core call and
 * every action runs on [executor], so the core needs no locking. All WebRTC and OkHttp callbacks
 * hop onto it. The runner contains no decisions; it only translates between the core's actions and
 * the platform ports.
 */
class LinkRunner(
    private val config: LinkConfig,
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
    /** Writes the connected-since-start flag; null (previews, some tests) stores nothing. */
    private val connectedFlag: ConnectedFlagWriter? = null,
    /** Sees every input the platform hands to the core (tests assert what the core was told). */
    private val inputTap: (LinkInput) -> Unit = {},
    /** Parent: the room measurer for the start volume; null where none exists. */
    private val ambient: AmbientMeasurer? = null,
    private val flight: AlertFlight = AlertFlight(),
    /** Where the measurement runs (about a second); tests run it inline. */
    private val ambientExecutor: (() -> Executor)? = null,
    /** Baby with several parent pairings: this runner's seat under the shared core hub. */
    private val seat: HubSeat? = null,
    /** Parent: the user's own outputs; null when none is configured (baby, tests). */
    private val outputs: OutputSink? = null,
    /** The default network's kind for the ICE statistics; unknown where nothing tells. */
    private val network: () -> NetworkType? = { null },
) {
    private lateinit var link: LinkCore
    private var media: MediaEngine? = null

    /** Media requests that came before the engine exists; applied in order on its creation. */
    private val pendingMedia = mutableListOf<(MediaEngine) -> Unit>()

    /** One socket per mailbox id, opened and closed only on the core's actions. */
    private class MailboxSocket(val gen: Int, val transport: SignalingTransport)

    private val mailboxes = HashMap<MailboxId, MailboxSocket>()
    private var mailboxGen = 0
    private val attempts = HashMap<AttemptId, AttemptPort>()
    private var liveAttempt: AttemptId? = null

    /** The last mic gate the core asked for; a new attempt starts in it. */
    private var micOn = false
    private val tasks = mutableListOf<ScheduledFuture<*>>()
    private var started = false
    private var closing = false
    private var tornDown = false

    /**
     * True from `PersistConnected` until the flag is written (or given up): the core emits it
     * before the `connected` state, and "Connected" shows only after the write (design 1). Later
     * events wait in [heldEvents], in order.
     */
    private var persistingFlag = false
    private val heldEvents = mutableListOf<Pair<LinkEvent, ElapsedMs>>()
    private val gateLog = LinkGateLog()
    private val audioProbe = ParentAudioProbe()
    private var lastSentStatus: DeviceStatus? = null
    private var lastSentStatusAt = ElapsedMs.ZERO
    private var lastWallMs = -1L
    /** Parent: the attempt whose talk sender carries the microphone, for the level poll. */
    private var talkMicAttempt: AttemptId? = null
    private var lastTalkMicPollAt = ElapsedMs.ZERO
    private var lastWallElapsed = ElapsedMs.ZERO

    private val isBaby = config.role == Role.BABY

    // Fresh per attempt (see createAttempt): deltas never span two connections.
    private var iceSampler = IceStatsSampler(network)
    private var lossSampler = RtpLossSampler()

    /** True for the runner that carries what exists once per phone (always, without a hub). */
    private val primary = seat?.primary ?: true

    /** Baby: the lease on the loudspeaker; null while the engine cannot play a talk. */
    private var playout: TalkPlayout? = null
    private var leasedAttempt: AttemptId? = null
    private var outsidePollAt = ElapsedMs.ZERO

    /** Builds the core and the media engine, opens signaling and starts the timers. */
    fun start() = post {
        // One run per runner: a second start would hand the core the same (wiped) seed.
        if (started) return@post
        started = true
        if (!openCore()) return@post
        media = mediaFactory()
        media?.let {
            // Silent until the model asks for sound (one mute state); then what it asked for early.
            it.setPlaybackMuted(true)
            pendingMedia.forEach { action -> action(it) }
            pendingMedia.clear()
            setUpTalk(it)
            // One microphone for every link: the hub gates it per link (`SetMicEnabled`).
            if (seat != null && primary) it.setMicEnabled(true)
        }
        PocLog.event("session_start", "role" to config.role.name.lowercase())
        if (primary) startShared()
        every(AppDefaults.AUDIO_LEVEL_MS) { sampleAudio() }
        when {
            isBaby && primary ->
                every(AppDefaults.DEVICE_STATUS_CHECK_MS) { sendDeviceStatus(false) }
        }
        every(STATS_MS) { pollStats() }
    }

    /** The core of this link: the hub's seat, or a core of its own. False when it was refused. */
    private fun openCore(): Boolean {
        link =
            seat?.core
                ?: try {
                    SingleLinkCore(CoreLink(config))
                } catch (e: Exception) {
                    PocLog.event("failed", "reason" to "core_config_${e.javaClass.simpleName}")
                    teardown()
                    return false
                } finally {
                    // The core copied the seed and the parent secret; wipe ours.
                    config.seed.fill(0)
                    config.pinnedParent?.bytes?.fill(0)
                }
        return true
    }

    /** What a phone has once (the hub fans it out): start, clock and the ticks. */
    private fun startShared() {
        dispatch(LinkInput.Start(entropy.toULong()))
        reportWallClock()
        every(AppDefaults.TICK_MS) {
            val now = clock.elapsedMs()
            dispatch(LinkInput.Tick)
            reportWallClock()
            listener.onTick(ElapsedMs(now))
        }
    }

    /** An action the hub produced for this link from a neighbour's input. */
    fun deliver(action: LinkAction) = post {
        if (!tornDown) execute(action, ElapsedMs(clock.elapsedMs()))
    }

    /**
     * The wall clock in Unix seconds, for the `here` message and the clock comparison with the peer
     * (never liveness): sent at start, every 60 s, and when a tick sees the clock jump (more than 2
     * s off the elapsed monotonic time since the last report), which covers a changed device time
     * or time zone.
     */
    private fun reportWallClock() {
        val wallMs = clock.wallMs()
        val elapsed = ElapsedMs(clock.elapsedMs())
        val sinceMs = elapsed - lastWallElapsed
        if (lastWallMs >= 0) {
            val jumpMs = kotlin.math.abs(wallMs - lastWallMs - sinceMs)
            if (sinceMs < WALL_CLOCK_EVERY_MS && jumpMs <= WALL_CLOCK_JUMP_MS) return
        }
        lastWallMs = wallMs
        lastWallElapsed = elapsed
        dispatch(LinkInput.WallClock((wallMs / 1000).toULong()))
    }

    /** Announces a deliberate stop to the peer, then tears everything down after a short flush. */
    fun stop() = post {
        if (closing || tornDown) return@post
        closing = true
        dispatch(LinkInput.Stop)
        schedule(FLUSH_MS + 200) { teardown() }
    }

    /** Immediate teardown without telling the peer (process shutdown paths). */
    fun abort() = post { teardown() }

    /**
     * The local user's test alert: the gate lets the measurer open for the test event that comes
     * back, and only for it (`parent-alerts` "Local user only for the test alert measurement").
     */
    fun requestLocalTest() {
        flight.expectLocalTest()
        input(LinkInput.RequestProbe)
    }

    fun input(input: LinkInput) = post {
        if (closing) return@post
        inputTap(input)
        // Warm capture: the talk microphone is created at the press, attached only at the grant.
        if (input is LinkInput.SetTalk && input.pressed) media?.prepareTalkCapture()
        dispatch(input)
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
                override fun setReceiverEnabled(attempt: AttemptId, enabled: Boolean) {
                    // Exactly one attempt's receiver is ever enabled; all others stay disabled.
                    for ((h, p) in attempts) p.setTalkReceiverEnabled(enabled && h == attempt)
                    leasedAttempt = if (enabled) attempt else null
                }

                override fun setReceiverGain(attempt: AttemptId, gain: Double) {
                    attempts[attempt]?.setTalkReceiverGain(gain)
                }

                override fun setSpeakerMuted(muted: Boolean) = m.setTalkSpeakerMuted(muted)

                override fun playChime(gain: Double, onDone: () -> Unit) =
                    m.playTalkChime(gain, onDone)

                override fun stopChime() = m.stopTalkChime()

                override fun logRoute() = m.logTalkRoute()
            }
        playout =
            TalkPlayout(
                speaker,
                volume,
                onChimeDone = { a -> post { dispatch(LinkInput.TalkChimeDone(a.raw)) } },
                onMuted = { muted -> dispatch(LinkInput.SetTalkMuted(muted)) },
                onOutsideGrant = { a -> dispatch(LinkInput.TalkRtpOutsideGrant(a.raw)) },
            )
        playout?.start()
        dispatch(LinkInput.SetRawCapture(m.rawCapture))
    }

    fun media(action: (MediaEngine) -> Unit) = post {
        val engine = media
        if (engine != null) action(engine) else if (!tornDown) pendingMedia += action
    }

    /**
     * Runs a task on the core thread (used by the controller for model changes that need ordering).
     */
    fun run(task: () -> Unit) = post(task)

    private fun sampleAudio() {
        val m = media ?: return
        val now = ElapsedMs(clock.elapsedMs())
        if (isBaby) samplePlayout(now)
        if (isBaby && primary) {
            val rms = m.drainMicRms() ?: InjectedAudio.level()
            if (rms != null) {
                listener.onMicLevel(rms, now)
                dispatch(LinkInput.AudioLevel(rms))
            }
        } else if (!isBaby) {
            val remote = m.drainRemoteRms()?.also { listener.onRemoteLevel(it, now) }
            audioProbe.tick(remote, liveAttempt?.let { attempts[it] }, now, ::post)
            pollTalkMic(now)
        }
    }

    /** Parent: the level of the open talk microphone, for the "isn't picking up sound" hint. */
    private fun pollTalkMic(now: ElapsedMs) {
        val attempt = talkMicAttempt ?: return
        if (now - lastTalkMicPollAt < TALK_MIC_POLL_MS) return
        lastTalkMicPollAt = now
        attempts[attempt]?.talkMicLevel { level ->
            if (level != null) post { listener.onTalkMicLevel(level, ElapsedMs(clock.elapsedMs())) }
        }
        gateLog.pollTalkOut(now, attempts[attempt])
    }

    /** Lease expiry, the level control and the outside-a-grant check of the talk line. */
    private fun samplePlayout(now: ElapsedMs) {
        val p = playout ?: return
        p.tick(now)
        val leased = leasedAttempt
        if (leased != null) {
            attempts[leased]?.talkReceiverStats { s ->
                if (s != null)
                    post {
                        // The cap and the core's playback check see the level before our gain.
                        p.onTalkLevel(s.audioLevel, ElapsedMs(clock.elapsedMs()))?.let {
                            dispatch(LinkInput.TalkLevel(it))
                        }
                        gateLog.talkRtp(ElapsedMs(clock.elapsedMs()), s, true)
                    }
            }
        } else if (now - outsidePollAt >= TalkPolicy.OUTSIDE_POLL_MS) {
            outsidePollAt = now
            val h = liveAttempt ?: return
            attempts[h]?.talkReceiverStats { s ->
                if (s != null)
                    post {
                        p.onTalkPackets(
                            h,
                            s.packetsReceived,
                            ElapsedMs(clock.elapsedMs()),
                        )
                        gateLog.talkRtp(ElapsedMs(clock.elapsedMs()), s, false)
                    }
            }
        }
    }

    private fun sendDeviceStatus(force: Boolean) {
        val read = deviceStatus ?: return
        val now = ElapsedMs(clock.elapsedMs())
        val status = runCatching(read).getOrNull() ?: return
        if (shouldSendStatus(force, status, now)) {
            lastSentStatus = status
            lastSentStatusAt = now
            dispatch(LinkInput.DeviceStatus(status))
        }
    }

    private fun shouldSendStatus(force: Boolean, status: DeviceStatus, now: ElapsedMs): Boolean {
        if (force) return true
        if (status.rounded() != lastSentStatus?.rounded()) return true
        return now - lastSentStatusAt >= AppDefaults.DEVICE_STATUS_RESEND_MS
    }

    /** Both roles hand the core the ICE statistics; the parent adds the inbound loss. */
    private fun pollStats() {
        val id = liveAttempt ?: return
        val attempt = attempts[id] ?: return
        attempt.iceStats { counters ->
            if (counters != null) post { onIceCounters(id, counters) }
        }
        if (isBaby) return
        attempt.inboundAudioStats { stats ->
            if (stats != null) post { onInbound(id, stats) }
        }
    }

    private fun onIceCounters(id: AttemptId, counters: IceCounters) {
        if (liveAttempt != id || tornDown) return
        listener.onRtt(counters.rttMs)
        iceSampler.sample(counters, id.raw)?.let { dispatch(LinkInput.IceStats(id.raw, it)) }
    }

    private fun onInbound(id: AttemptId, stats: InboundAudioStats) {
        if (liveAttempt != id || tornDown) return
        val now = ElapsedMs(clock.elapsedMs())
        listener.onInboundStats(stats, now)
        lossSampler.sample(stats.packetsReceived, stats.packetsLost)?.let {
            dispatch(LinkInput.RtpLoss(it))
        }
    }

    private fun dispatch(input: LinkInput) {
        if (tornDown) return
        val now = ElapsedMs(clock.elapsedMs())
        val actions =
            try {
                link.handle(now.value.toULong(), input)
            } catch (e: Exception) {
                PocLog.event("failed", "reason" to "core_${e.javaClass.simpleName}")
                return
            }
        try {
            for (a in actions) execute(a, now)
        } catch (e: PinNotPersisted) {
            // The secret is not durable, so nothing after the event may run (the message that
            // carries it follows in this very batch). The core repeats the event on its next
            // resend.
            PocLog.event("failed", "reason" to "pin_not_persisted")
        }
    }

    /** One handler per core action; a test compares the keys with the core's variants. */
    internal val actionTable =
        dispatch<LinkAction, ElapsedMs> {
            on<LinkAction.OpenMailbox> { a, _ -> openMailbox(MailboxId(a.id), SignalingUrl(a.url)) }
            on<LinkAction.CloseMailbox> { a, _ -> closeMailbox(MailboxId(a.id)) }
            on<LinkAction.MailboxSend> { a, _ ->
                mailboxes[MailboxId(a.id)]?.transport?.send(SignalingFrame(a.frame))
            }
            on<LinkAction.CreateAttempt> { a, _ ->
                createAttempt(AttemptId(a.attempt), a.offerer, a.iceServers)
            }
            on<LinkAction.CloseAttempt> { a, _ -> closeAttempt(AttemptId(a.attempt)) }
            on<LinkAction.CreateOffer> { a, _ -> attempts[AttemptId(a.attempt)]?.createOffer() }
            on<LinkAction.SetRemoteDescription> { a, _ ->
                attempts[AttemptId(a.attempt)]?.setRemoteDescription(a.sdpType, a.sdp)
            }
            on<LinkAction.CreateAnswer> { a, _ -> attempts[AttemptId(a.attempt)]?.createAnswer() }
            on<LinkAction.AddIceCandidate> { a, _ ->
                attempts[AttemptId(a.attempt)]?.addRemoteIce(a.candidate)
            }
            on<LinkAction.SendData> { a, _ -> attempts[AttemptId(a.attempt)]?.sendData(a.text) }
            on<LinkAction.SetMicEnabled> { a, _ -> setMic(a.enabled) }
            on<LinkAction.ProbeTone> { a, _ -> media?.startProbeTone(a) }
            on<LinkAction.ApplyQuiet> { _, _ -> applyQuietNow() }
            on<LinkAction.MeasureAmbient> { a, _ -> measureAmbient(a.windowMs.toLong()) }
            on<LinkAction.SetTalkMic> { a, _ -> setTalkMic(AttemptId(a.attempt), a.enabled) }
            on<LinkAction.SetPlaybackDucked> { a, _ -> media?.setPlaybackDucked(a.ducked) }
            on<LinkAction.PlayTalkChime> { a, _ ->
                playout?.playChime(AttemptId(a.attempt), a.level)
                    ?: post { dispatch(LinkInput.TalkChimeDone(a.attempt)) }
            }
            on<LinkAction.SetTalkPlayback> { a, now -> setTalkPlayback(a, now) }
            // Only the status waits: ParentPinned and the other events must stay in the order
            // the core gave them (persist before send), and they show nothing.
            on<LinkAction.Emit> { a, now ->
                if (persistingFlag && a.event is LinkEvent.Status) heldEvents += a.event to now
                else emit(a.event, now)
            }
            on<LinkAction.PersistConnected> { _, _ -> persistConnectedFlag() }
            // After the alert effects of the same input (the core orders them); never awaited.
            on<LinkAction.Output> { a, _ ->
                outputs?.offer(renderOutputJson(a.event, clock.wallMs().toULong()))
            }
        }

    /** Starts the write; the held events are released when it finished or gave up. */
    private fun persistConnectedFlag() {
        val writer = connectedFlag ?: return
        if (persistingFlag) return
        persistingFlag = true
        tryPersistFlag(writer, 1)
    }

    private fun tryPersistFlag(writer: ConnectedFlagWriter, tryNo: Int) {
        writer.attempt { ok ->
            post {
                val delays = ConnectedFlagWriter.RETRY_DELAYS_MS
                when {
                    ok -> releaseHeldEvents()
                    tryNo > delays.size -> {
                        // Fixed text: no run, device or pairing data (guardrail 6).
                        PocLog.event("persist_connected_failed")
                        releaseHeldEvents()
                    }
                    else -> schedule(delays[tryNo - 1]) { tryPersistFlag(writer, tryNo + 1) }
                }
            }
        }
    }

    private fun releaseHeldEvents() {
        persistingFlag = false
        if (tornDown) return
        val held = heldEvents.toList()
        heldEvents.clear()
        for ((event, at) in held) emit(event, at)
    }

    private fun execute(action: LinkAction, now: ElapsedMs) {
        actionTable.handle(action, now)
    }

    private fun setTalkPlayback(action: LinkAction.SetTalkPlayback, now: ElapsedMs) {
        val p = playout ?: return
        if (!action.enabled) return p.close(now)
        p.open(
            TalkLease(
                AttemptId(action.attempt),
                action.level,
                action.fadeInMs.toLong().milliseconds,
                ElapsedMs(action.untilMs.toLong()),
            ),
            now,
        )
    }

    /** Parent: attach or detach the microphone; the answer is a separate input, never inline. */
    private fun setTalkMic(attempt: AttemptId, enabled: Boolean) {
        val ok = attempts[attempt]?.setTalkMic(enabled) ?: false
        talkMicAttempt = if (enabled && ok) attempt else null
        if (!enabled) return
        post { dispatch(if (ok) LinkInput.TalkMicAttached else LinkInput.TalkMicFailed) }
    }

    private fun emit(event: LinkEvent, now: ElapsedMs) {
        if (event is LinkEvent.Status) {
            gateLog.status(event.status)
            listener.onStatus(event.status, now)
            return
        }
        flight.onEvent(event)
        LinkLog.event(event)
        if (event is LinkEvent.LinkRestored) outputs?.linkRestored()
        try {
            listener.onEvent(event, now)
        } catch (e: Exception) {
            if (event is LinkEvent.ParentPinned) throw PinNotPersisted() else throw e
        }
    }

    /** The parent secret could not be stored; the exception carries no secret. */
    private class PinNotPersisted : RuntimeException("parent secret not persisted")

    /**
     * Opens exactly the address the core named for mailbox [id]. A failed open comes back as
     * `MailboxClosed`, never as a retry.
     */
    private fun openMailbox(mailbox: MailboxId, url: SignalingUrl) {
        val id = mailbox.raw
        closeMailbox(mailbox)
        val gen = ++mailboxGen
        val transport =
            signaling.create(
                url,
                object : SignalingListener {
                    override fun onOpened() = post {
                        if (isCurrent(mailbox, gen)) dispatch(LinkInput.MailboxOpened(id))
                    }

                    override fun onMessage(frame: SignalingFrame) = post {
                        // A frame over the cap is dropped here (a public relay is untrusted); the
                        // core caps too.
                        if (isCurrent(mailbox, gen) && frame.text.length <= MAX_FRAME_CHARS) {
                            dispatch(LinkInput.MailboxFrame(id, frame.text))
                        }
                    }

                    override fun onClosed() = post {
                        if (isCurrent(mailbox, gen)) dispatch(LinkInput.MailboxClosed(id, "closed"))
                    }
                },
            )
        mailboxes[mailbox] = MailboxSocket(gen, transport)
        transport.open()
    }

    /** Late callbacks of a closed or replaced socket carry an old generation and are dropped. */
    private fun isCurrent(mailbox: MailboxId, gen: Int) = mailboxes[mailbox]?.gen == gen

    private fun closeMailbox(mailbox: MailboxId) {
        mailboxes.remove(mailbox)?.transport?.close()
    }

    private fun createAttempt(attempt: AttemptId, offerer: Boolean, iceServers: List<IceServer>) {
        val handle = attempt.raw
        val m = media ?: return
        val l =
            object : AttemptListener {
                override fun onLocalDescription(type: String, sdp: String) =
                    forAttempt(attempt) {
                        dispatch(LinkInput.AttemptLocalDescription(handle, type, sdp))
                    }

                override fun onLocalIce(candidate: IceCandidate) =
                    forAttempt(attempt) { dispatch(LinkInput.AttemptLocalIce(handle, candidate)) }

                override fun onDataOpen() =
                    forAttempt(attempt) { dispatch(LinkInput.AttemptDataOpen(handle)) }

                override fun onDataMessage(text: String) =
                    forAttempt(attempt) { dispatch(LinkInput.AttemptDataMessage(handle, text)) }

                override fun onDataClosed() =
                    forAttempt(attempt) { dispatch(LinkInput.AttemptDataClosed(handle)) }

                override fun onDtlsFingerprint(fingerprint: String) =
                    forAttempt(attempt) {
                        dispatch(LinkInput.AttemptDtlsFingerprint(handle, fingerprint))
                    }

                override fun onConnectionState(state: String) =
                    forAttempt(attempt) { dispatch(LinkInput.AttemptPcState(handle, state)) }

                override fun onQuietSendLeak(kbps: Int) =
                    forAttempt(attempt) { dispatch(LinkInput.QuietSendLeak(kbps.toUInt())) }

                override fun onAudioResumeFailed() =
                    forAttempt(attempt) { dispatch(LinkInput.AudioResumeFailed) }
            }
        attempts[attempt] =
            try {
                m.createAttempt(
                    offerer,
                    l,
                    iceServers.map { IceServerEntry(it.urls, it.username, it.credential) },
                )
            } catch (e: Exception) {
                PocLog.event("failed", "reason" to "create_attempt_${e.javaClass.simpleName}")
                // The core sees a failed attempt and schedules the next one.
                post { dispatch(LinkInput.AttemptPcState(handle, "failed")) }
                return
            }
        liveAttempt = attempt
        iceSampler = IceStatsSampler(network)
        lossSampler = RtpLossSampler()
        // A new attempt starts with its audio off under a hub (it opens once the link is trusted);
        // without one it follows the one microphone gate.
        attempts[attempt]?.setSending(if (seat != null) false else micOn, ownsTrack = seat == null)
    }

    /** Without a hub the one track is the gate; under a hub it is this link's sender. */
    private fun setMic(enabled: Boolean) {
        micOn = enabled
        if (seat == null) media?.setMicEnabled(enabled)
        liveAttempt?.let { attempts[it] }?.setSending(enabled, ownsTrack = seat == null)
    }

    private fun closeAttempt(attempt: AttemptId) {
        val peer = attempts[attempt] ?: return
        if (liveAttempt == attempt) liveAttempt = null
        if (leasedAttempt == attempt) playout?.close(ElapsedMs(clock.elapsedMs()))
        playout?.attemptClosed(attempt)
        if (closing) {
            // A stop_notice was just written to the DataChannel; let it leave before the close.
            schedule(FLUSH_MS) {
                attempts.remove(attempt)
                peer.close()
            }
        } else {
            attempts.remove(attempt)
            peer.close()
        }
    }

    private fun applyQuietNow() {
        val apply = applyQuiet ?: return
        val state = runCatching(apply).getOrNull() ?: return
        lastSentStatus = state
        lastSentStatusAt = ElapsedMs(clock.elapsedMs())
        dispatch(LinkInput.QuietApplied(state))
    }

    private fun forAttempt(attempt: AttemptId, block: () -> Unit) = post {
        if (attempts.containsKey(attempt) && !tornDown) block()
    }

    /** Measures off the core thread and hands the answer back on it. */
    private fun measureAmbient(windowMs: Long) {
        // Gate evidence (debug builds): event names and the outcome kind, never a frame value.
        PocLog.event("ambient_request")
        val w = ambientWorker
        if (w == null) {
            logAmbientAnswer(AmbientResult.Dropped)
            return
        }
        // After this batch: the alert event of the same step must have opened the flight first.
        post {
            w.measure(windowMs) { result ->
                post {
                    logAmbientAnswer(result)
                    when (result) {
                        is AmbientResult.Frames ->
                            dispatch(LinkInput.AmbientFrames(result.values.toList()))
                        AmbientResult.Unavailable -> dispatch(LinkInput.AmbientUnavailable)
                        AmbientResult.Dropped,
                        AmbientResult.Refused -> Unit
                    }
                }
            }
        }
    }

    private fun logAmbientAnswer(result: AmbientResult) =
        PocLog.event("ambient_answer", "outcome" to outcomeName(result))

    private fun outcomeName(result: AmbientResult): String =
        when (result) {
            is AmbientResult.Frames -> "frames"
            AmbientResult.Unavailable -> "unavailable"
            AmbientResult.Dropped,
            AmbientResult.Refused -> "dropped"
        }

    private val ambientWorker = ambient?.let { AmbientWorker(it, ambientExecutor) }

    private fun teardown() {
        if (tornDown) return
        tornDown = true
        ambientWorker?.close()
        tasks.forEach { it.cancel(false) }
        tasks.clear()
        mailboxes.values.forEach { it.transport.close() }
        mailboxes.clear()
        runCatching { playout?.close(ElapsedMs(clock.elapsedMs())) }
        playout = null
        attempts.values.forEach { runCatching { it.close() } }
        attempts.clear()
        // The media engine and the thread are shared under a hub: the primary, torn down last, ends
        // them.
        if (primary) runCatching { media?.release() }
        media = null
        runCatching { link.close() }
        listener.onTornDown()
        if (primary) executor.shutdown()
    }

    private fun post(task: () -> Unit) {
        try {
            executor.execute {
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
