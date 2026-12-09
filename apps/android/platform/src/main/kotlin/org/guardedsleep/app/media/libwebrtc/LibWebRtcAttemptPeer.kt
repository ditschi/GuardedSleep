package org.guardedsleep.app.media.libwebrtc

import java.nio.ByteBuffer
import java.util.concurrent.Executors
import java.util.concurrent.ScheduledExecutorService
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicBoolean
import org.guardedsleep.app.diag.PocLog
import org.guardedsleep.app.media.AttemptListener
import org.guardedsleep.app.media.AttemptPort
import org.guardedsleep.app.media.IceCounters
import org.guardedsleep.app.media.IceStatsParser
import org.guardedsleep.app.media.InboundAudioStats
import org.guardedsleep.app.media.Kbps
import org.guardedsleep.app.media.RawStat
import org.guardedsleep.app.media.SendCounters
import org.guardedsleep.app.media.SendGate
import org.guardedsleep.app.media.SendPort
import org.guardedsleep.app.media.SendReport
import org.guardedsleep.app.media.StatEntry
import org.guardedsleep.app.media.TalkReceiverStats
import org.guardedsleep.app.media.TalkSendControl
import org.guardedsleep.app.media.TalkSendPort
import org.guardedsleep.app.media.TalkSendStats
import org.guardedsleep.app.media.connectionPathOf
import org.guardedsleep.app.platform.BuildConfig
import org.webrtc.AudioTrack
import org.webrtc.DataChannel
import org.webrtc.MediaConstraints
import org.webrtc.MediaStream
import org.webrtc.MediaStreamTrack
import org.webrtc.PeerConnection
import org.webrtc.PeerConnectionFactory
import org.webrtc.RTCStatsReport
import org.webrtc.RtpReceiver
import org.webrtc.RtpSender
import org.webrtc.RtpTransceiver
import org.webrtc.SdpObserver
import org.webrtc.SessionDescription
import uniffi.guardedsleep_core.IceCandidate as CoreIce

/** The parent's talk microphone: opened on attach, disposed on detach (never kept idle). */
internal interface TalkCapture {
    fun open(): AudioTrack?

    fun close()
}

/**
 * One PeerConnection + DataChannel for one core attempt handle. The baby sends a `sendonly`
 * monitoring m-line and offers a `recvonly` talk line (the core refuses anything else) and creates
 * the "guardedsleep" channel; the parent receives the first and may send on the second only while
 * it talks.
 */
internal class LibWebRtcAttemptPeer(
    factory: PeerConnectionFactory,
    rtcConfig: PeerConnection.RTCConfiguration,
    private val sendTrack: AudioTrack?,
    private val offerer: Boolean,
    private val listener: AttemptListener,
    private val onRemoteAudio: (AudioTrack) -> Unit,
    /** Parent: opens and closes the talk microphone track; null on the baby. */
    private val talkCapture: TalkCapture? = null,
) : AttemptPort {
    private val lock = Any()
    private val closed = AtomicBoolean(false)
    private val pendingRemoteIce = mutableListOf<org.webrtc.IceCandidate>()
    private var remoteSet = false
    private var answerRequested = false
    private var dataOpenSent = false
    private val fingerprintSent = AtomicBoolean(false)

    /**
     * True once the connection reached `connected`: libwebrtc caches the certificate stats of a
     * transport, and a getStats before the DTLS handshake freezes that cache without the remote
     * certificate, so the fingerprint never shows and the parent never verifies (PR 233, AC-1/14).
     */
    @Volatile private var dtlsUp = false

    private val statsOpen: Boolean
        get() = dtlsUp && !closed.get()

    @Volatile private var channel: DataChannel? = null
    @Volatile private var hasAudioReceiver = false

    /** Baby: the talk line's receiver track, disabled from creation (design §7). */
    @Volatile private var talkReceiver: AudioTrack? = null

    /** Baby: the monitoring line's sender, gated per link under a hub. */
    @Volatile private var monitorSender: RtpSender? = null

    /** Parent: the talk line's transceiver, found by order once the offer is applied. */
    @Volatile private var talkTransceiver: RtpTransceiver? = null

    /** Parent: keeps that line inactive and trackless outside a talk. */
    @Volatile private var talkSend: TalkSendControl<AudioTrack>? = null
    @Volatile private var talkMicAttached = false

    private val observer =
        object : PeerConnection.Observer {
            override fun onSignalingChange(state: PeerConnection.SignalingState) = Unit

            override fun onIceConnectionChange(state: PeerConnection.IceConnectionState) = Unit

            override fun onIceConnectionReceivingChange(receiving: Boolean) = Unit

            override fun onIceGatheringChange(state: PeerConnection.IceGatheringState) = Unit

            override fun onIceCandidate(c: org.webrtc.IceCandidate) {
                if (!closed.get())
                    listener.onLocalIce(CoreIce(c.sdp, c.sdpMid, c.sdpMLineIndex.toUInt()))
            }

            override fun onIceCandidatesRemoved(candidates: Array<out org.webrtc.IceCandidate>) =
                Unit

            override fun onAddStream(stream: MediaStream) = Unit

            override fun onRemoveStream(stream: MediaStream) = Unit

            override fun onDataChannel(dc: DataChannel) = attachChannel(dc)

            override fun onRenegotiationNeeded() = Unit

            override fun onAddTrack(receiver: RtpReceiver, streams: Array<out MediaStream>) {
                val audio = receiver.track() as? AudioTrack ?: return
                if (sendTrack != null) {
                    // Baby: the only inbound track is the talk line; no frame may play until a
                    // lease enables it.
                    audio.setEnabled(false)
                    talkReceiver = audio
                    hasAudioReceiver = true
                } else if (receiver !== talkTransceiver?.receiver) {
                    hasAudioReceiver = true
                    onRemoteAudio(audio)
                }
            }

            override fun onTrack(transceiver: RtpTransceiver) = Unit

            override fun onConnectionChange(newState: PeerConnection.PeerConnectionState) {
                if (closed.get()) return
                PocLog.event("pc_state", "state" to newState.name.lowercase())
                listener.onConnectionState(newState.name.lowercase())
                if (newState == PeerConnection.PeerConnectionState.CONNECTED) {
                    dtlsUp = true
                    reportFingerprint(tries = FP_TRIES)
                    // Belt and braces: the line must be idle when the media starts to flow.
                    if (!talkMicAttached) idleTalkLine(report = true)
                    gate?.senderNegotiated()
                }
            }
        }

    private val pc: PeerConnection =
        requireNotNull(factory.createPeerConnection(rtcConfig, observer)) {
            "createPeerConnection failed"
        }

    init {
        if (sendTrack != null) {
            monitorSender =
                pc.addTransceiver(
                        sendTrack,
                        RtpTransceiver.RtpTransceiverInit(
                            RtpTransceiver.RtpTransceiverDirection.SEND_ONLY,
                            listOf("gs-stream"),
                        ),
                    )
                    .sender
        }
        if (sendTrack != null) {
            // The talk line: monitoring stays first, `sendonly`; this one only receives.
            val talk =
                pc.addTransceiver(
                    MediaStreamTrack.MediaType.MEDIA_TYPE_AUDIO,
                    RtpTransceiver.RtpTransceiverInit(
                        RtpTransceiver.RtpTransceiverDirection.RECV_ONLY
                    ),
                )
            (talk.receiver.track() as? AudioTrack)?.let {
                it.setEnabled(false)
                talkReceiver = it
            }
        }
        if (offerer) {
            attachChannel(
                pc.createDataChannel("guardedsleep", DataChannel.Init().apply { ordered = true })
            )
        }
    }

    override fun createOffer() {
        pc.createOffer(
            object : SdpAdapter("createOffer") {
                override fun onCreateSuccess(desc: SessionDescription) = setLocal(desc)
            },
            MediaConstraints(),
        )
    }

    override fun createAnswer() {
        synchronized(lock) {
            if (!remoteSet) {
                answerRequested = true
                return
            }
        }
        pc.createAnswer(
            object : SdpAdapter("createAnswer") {
                override fun onCreateSuccess(desc: SessionDescription) = setLocal(desc)
            },
            MediaConstraints(),
        )
    }

    override fun setRemoteDescription(type: String, sdp: String) {
        val desc = SessionDescription(SessionDescription.Type.fromCanonicalForm(type), sdp)
        pc.setRemoteDescription(
            object : SdpAdapter("setRemote") {
                override fun onSetSuccess() {
                    val (queued, answer) =
                        synchronized(lock) {
                            remoteSet = true
                            val q = pendingRemoteIce.toList()
                            pendingRemoteIce.clear()
                            q to answerRequested.also { answerRequested = false }
                        }
                    if (closed.get()) return
                    if (talkCapture != null) prepareTalkLine()
                    queued.forEach { pc.addIceCandidate(it) }
                    if (answer) createAnswer()
                }
            },
            desc,
        )
    }

    /**
     * Parent: the offer carries the monitoring line first and the talk line second. The talk
     * transceiver answers `sendonly` (it carries no track outside a talk); the direction must be
     * set before `createAnswer`.
     */
    private fun prepareTalkLine() {
        val audio =
            pc.transceivers.filter {
                it.mediaType == MediaStreamTrack.MediaType.MEDIA_TYPE_AUDIO
            }
        val talk = audio.getOrNull(1) ?: return
        talk.direction = RtpTransceiver.RtpTransceiverDirection.SEND_ONLY
        talkTransceiver = talk
        val sender = talk.sender
        talkSend =
            TalkSendControl(
                object : TalkSendPort<AudioTrack> {
                    override fun setTrack(track: AudioTrack?) = sender.setTrack(track, false)

                    override fun setActive(active: Boolean): Boolean {
                        val params = sender.parameters
                        val encoding = params.encodings.firstOrNull() ?: return false
                        encoding.active = active
                        return sender.setParameters(params)
                    }
                }
            )
        idleTalkLine()
    }

    /**
     * A negotiated `sendonly` line streams from the connect on (and starts the recording) unless
     * its encoding is inactive: the line is idle until a talk attaches the microphone.
     */
    private fun idleTalkLine(report: Boolean = false) {
        val ok = talkSend?.idle() ?: return
        // Before the local description is set the sender has no encodings and refuses the
        // parameters; the call after SetLocalDescription is the one that must work (the call
        // from prepareTalkLine is best effort).
        if (!ok && report) PocLog.event("talk_idle_failed")
    }

    /** Own thread for the gate: its checks wait seconds, and the WebRTC threads must not. */
    private val gateExecutor: ScheduledExecutorService by lazy {
        Executors.newSingleThreadScheduledExecutor { r -> Thread(r, "gs-send-gate") }
    }

    @Volatile private var gate: SendGate? = null
    @Volatile private var sendingWanted = false

    override fun setSending(enabled: Boolean, ownsTrack: Boolean) {
        if (monitorSender == null || closed.get()) return
        val g =
            gate
                ?: synchronized(lock) {
                    gate
                        ?: SendGate(MonitorSendPort(), gateExecutor, GateReport(), ownsTrack).also {
                            gate = it
                        }
                }
        // Gate evidence: scripts/poc/capture-detached.sh needs to know when the sender was
        // detached.
        sendingWanted = enabled
        PocLog.event("send_gate", "sending" to enabled)
        if (enabled && BuildConfig.DEBUG) firstOut.start(System.currentTimeMillis())
        g.setSending(enabled)
    }

    /** The monitoring sender as [SendGate] drives it. */
    private inner class MonitorSendPort : SendPort {
        override fun setTrack(attached: Boolean): Boolean {
            val sender = monitorSender ?: return false
            if (closed.get()) return false
            // Track first on the way up, off first on the way down (as `TalkSendControl`).
            if (attached) sender.setTrack(sendTrack, false)
            runCatching { setEncodingActive(sender, attached) }
            if (!attached) sender.setTrack(null, false)
            return true
        }

        override fun setTrackEnabled(enabled: Boolean) {
            if (!closed.get()) sendTrack?.setEnabled(enabled)
        }

        override fun counters(callback: (SendCounters?) -> Unit) {
            if (!statsOpen || monitorSender == null) return callback(null)
            pc.getStats { report ->
                val out = outboundAudio(report)
                callback(
                    SendCounters(
                        out?.members?.get("packetsSent").asLongOrZero(),
                        out?.members?.get("bytesSent").asLongOrZero(),
                    )
                )
            }
        }
    }

    private inner class GateReport : SendReport {
        override fun quietSendLeak(rate: Kbps) = listener.onQuietSendLeak(rate)

        override fun audioResumeFailed() = listener.onAudioResumeFailed()
    }

    override fun inboundPackets(callback: (Long?) -> Unit) {
        if (!statsOpen || !hasAudioReceiver) return callback(null)
        pc.getStats { report ->
            callback(inboundAudio(report)?.members?.get("packetsReceived").asLong())
        }
    }

    override fun iceStats(callback: (IceCounters?) -> Unit) {
        if (!statsOpen) return callback(null)
        pc.getStats { report ->
            if (monitorSender != null) logRtpOut(report)
            callback(
                IceStatsParser.parse(
                    report.statsMap.values.map { RawStat(it.id, it.type, it.members) }
                )
            )
        }
    }

    private fun setEncodingActive(sender: RtpSender, active: Boolean) {
        val params = sender.parameters
        val encoding = params.encodings.firstOrNull() ?: return
        encoding.active = active
        sender.setParameters(params)
    }

    override fun setTalkMic(attached: Boolean): Boolean {
        val capture = talkCapture ?: return false
        val send = talkSend ?: return false
        if (closed.get()) return false
        return if (attached) {
            val track = capture.open() ?: return false
            send.attach(track).also {
                talkMicAttached = it
                if (!it) capture.close()
            }
        } else {
            talkMicAttached = false
            val ok = send.detach()
            capture.close()
            ok
        }
    }

    override fun setTalkReceiverEnabled(enabled: Boolean) {
        talkReceiver?.setEnabled(enabled)
    }

    override fun setTalkReceiverGain(gain: Double) {
        talkReceiver?.setVolume(gain)
    }

    override fun talkMicLevel(callback: (Double?) -> Unit) {
        if (!statsOpen || talkTransceiver?.sender?.track() == null) return callback(null)
        pc.getStats { report ->
            val source =
                report.statsMap.values.firstOrNull {
                    it.type == "media-source" && it.members["kind"] == "audio"
                }
            callback((source?.members?.get("audioLevel") as? Number)?.toDouble())
        }
    }

    override fun talkSendStats(callback: (TalkSendStats?) -> Unit) {
        if (!statsOpen || talkTransceiver?.sender?.track() == null) return callback(null)
        pc.getStats { report ->
            val out = outboundAudio(report)
            val source =
                report.statsMap.values.firstOrNull {
                    it.type == "media-source" && it.members["kind"] == "audio"
                }
            callback(
                out?.let {
                    TalkSendStats(
                        it.members["packetsSent"].asLongOrZero(),
                        (source?.members?.get("audioLevel") as? Number)?.toDouble(),
                    )
                }
            )
        }
    }

    override fun talkReceiverStats(callback: (TalkReceiverStats?) -> Unit) {
        if (!statsOpen || talkReceiver == null) return callback(null)
        pc.getStats { report ->
            val audio = inboundAudio(report)
            callback(
                audio?.let {
                    TalkReceiverStats(
                        it.members["packetsReceived"].asLongOrZero(),
                        (it.members["audioLevel"] as? Number)?.toDouble() ?: 0.0,
                        it.members["totalSamplesReceived"].asLongOrZero(),
                        it.members["concealedSamples"].asLongOrZero(),
                    )
                }
            )
        }
    }

    override fun addRemoteIce(candidate: CoreIce) {
        val ice =
            org.webrtc.IceCandidate(
                candidate.sdpMid ?: "0",
                candidate.sdpMLineIndex?.toInt() ?: 0,
                candidate.candidate,
            )
        synchronized(lock) {
            if (!remoteSet) {
                pendingRemoteIce += ice
                return
            }
        }
        if (!closed.get()) pc.addIceCandidate(ice)
    }

    override fun sendData(text: String): Boolean {
        val dc = channel ?: return false
        if (closed.get() || dc.state() != DataChannel.State.OPEN) return false
        return dc.send(DataChannel.Buffer(ByteBuffer.wrap(text.toByteArray(Charsets.UTF_8)), false))
    }

    override fun inboundAudioStats(callback: (InboundAudioStats?) -> Unit) {
        if (!statsOpen || !hasAudioReceiver) return callback(null)
        pc.getStats { report ->
            val audio = inboundAudio(report)
            if (talkCapture != null) logTalkSender(report)
            callback(
                audio?.let {
                    InboundAudioStats(
                        it.members["packetsReceived"].asLongOrZero(),
                        it.members["packetsLost"].asLongOrZero(),
                        connectionPathOf(
                            report.statsMap.mapValues { (_, v) -> StatEntry(v.type, v.members) }
                        ),
                    )
                }
            )
        }
    }

    /** Gate evidence (debug builds): the baby's cumulative audio packets sent, a count only. */
    // `sending` repeats the gate state every 5 s: the one `send_gate` line is long gone from a busy
    // logcat ring by the time scripts/poc/capture-detached.sh reads it.
    private fun logRtpOut(report: org.webrtc.RTCStatsReport) =
        PocLog.event(
            "rtp_out",
            "packets_sent" to outboundAudioPackets(report),
            "sending" to sendingWanted,
        )

    /** After each gate opening: when does the first audio packet leave (`rtp_first_out`)? */
    private val firstOut =
        FirstPacketProbe(
            readPackets = { cb -> pc.getStats { cb(outboundAudioPackets(it)) } },
            isClosed = { closed.get() },
            schedule = { delayMs, task ->
                runCatching { probeExecutor.schedule(task, delayMs, TimeUnit.MILLISECONDS) }
            },
            now = System::currentTimeMillis,
            onFirst = { after -> PocLog.event("rtp_first_out", "after_ms" to after) },
        )

    /** Gate evidence (debug builds): does the parent's talk sender send outside a talk? */
    private fun logTalkSender(report: org.webrtc.RTCStatsReport) {
        val out = report.statsMap.values.filter { it.type == "outbound-rtp" }
        PocLog.event(
            "talk_out",
            "streams" to out.size,
            "packets_sent" to out.sumOf { it.members["packetsSent"].asLongOrZero() },
            "sender_track" to (talkTransceiver?.sender?.track() != null),
            "direction" to talkTransceiver?.currentDirection,
            "active" to talkTransceiver?.sender?.parameters?.encodings?.firstOrNull()?.active,
        )
    }

    override fun close() {
        if (!closed.compareAndSet(false, true)) return
        if (gate != null) gateExecutor.shutdownNow()
        if (dataOpenSent && !fingerprintSent.get()) PocLog.event("dtls_fp_missing_at_close")
        runCatching { if (talkCapture != null) setTalkMicClosed() }
        runCatching {
            channel?.let {
                it.unregisterObserver()
                it.close()
                it.dispose()
            }
            pc.close()
            pc.dispose()
        }
    }

    /**
     * Reads the remote DTLS certificate fingerprint from the stats; the core cannot verify without
     * it.
     */
    private fun reportFingerprint(tries: Int) {
        if (closed.get() || fingerprintSent.get()) return
        pc.getStats { report ->
            val fp = remoteSha256Fingerprint(report)
            when {
                fp != null -> {
                    PocLog.event("dtls_fp", "tries" to FP_TRIES - tries + 1)
                    sendFingerprint(fp)
                }
                tries > 1 ->
                    retry.schedule(
                        { reportFingerprint(tries - 1) },
                        FP_RETRY_MS,
                        java.util.concurrent.TimeUnit.MILLISECONDS,
                    )
                !closed.get() -> PocLog.event("failed", "reason" to "fingerprint_unreported")
            }
        }
    }

    private fun sendFingerprint(fp: String) {
        if (fingerprintSent.compareAndSet(false, true) && !closed.get()) {
            listener.onDtlsFingerprint(fp)
        }
    }

    /** The remote certificate's SHA-256 fingerprint, once the transport stats name it. */
    private fun remoteSha256Fingerprint(report: RTCStatsReport): String? {
        val stats = report.statsMap
        val certId =
            stats.values.firstNotNullOfOrNull { s ->
                if (s.type == "transport") s.members["remoteCertificateId"] as? String else null
            }
        val cert = certId?.let { stats[it] } ?: return null
        val algo = (cert.members["fingerprintAlgorithm"] as? String)?.lowercase()
        return (cert.members["fingerprint"] as? String)?.takeIf { algo == "sha-256" }
    }

    private fun setTalkMicClosed() {
        talkMicAttached = false
        talkSend?.detach()
        talkCapture?.close()
    }

    private fun setLocal(desc: SessionDescription) {
        pc.setLocalDescription(
            object : SdpAdapter("setLocal") {
                override fun onSetSuccess() {
                    if (closed.get()) return
                    // The sender has its ssrc and encoding only after SetLocalDescription; this is
                    // the first point where the line can be made idle, and it precedes the
                    // transport becoming writable (which starts the send stream and the recording).
                    if (!talkMicAttached) idleTalkLine(report = true)
                    gate?.senderNegotiated()
                    val local = pc.localDescription ?: desc
                    listener.onLocalDescription(local.type.canonicalForm(), local.description)
                }
            },
            desc,
        )
    }

    private fun attachChannel(dc: DataChannel) {
        channel = dc
        dc.registerObserver(
            object : DataChannel.Observer {
                override fun onBufferedAmountChange(previousAmount: Long) = Unit

                override fun onStateChange() {
                    when (dc.state()) {
                        DataChannel.State.OPEN -> signalOpen()
                        DataChannel.State.CLOSED -> if (!closed.get()) listener.onDataClosed()
                        else -> Unit
                    }
                }

                override fun onMessage(buffer: DataChannel.Buffer) {
                    if (buffer.binary || closed.get()) return
                    val bytes = ByteArray(buffer.data.remaining())
                    buffer.data.get(bytes)
                    listener.onDataMessage(String(bytes, Charsets.UTF_8))
                }
            }
        )
        if (dc.state() == DataChannel.State.OPEN) signalOpen()
    }

    private fun signalOpen() {
        val first = synchronized(lock) { !dataOpenSent.also { dataOpenSent = true } }
        if (first && !closed.get()) {
            PocLog.event("data_open")
            listener.onDataOpen()
        }
    }

    private abstract inner class SdpAdapter(private val op: String) : SdpObserver {
        override fun onCreateSuccess(desc: SessionDescription) = Unit

        override fun onSetSuccess() = Unit

        override fun onCreateFailure(error: String?) = fail(error)

        override fun onSetFailure(error: String?) = fail(error)

        private fun fail(error: String?) {
            PocLog.event("sdp_failure", "op" to op, "error" to error?.replace(' ', '_'))
            if (!closed.get()) listener.onConnectionState("failed")
        }
    }

    private companion object {
        /**
         * About the core's 20 s attempt timeout: an attempt without the certificate never verifies,
         * so keep asking for as long as the attempt can live.
         */
        const val FP_TRIES = 60
        const val FP_RETRY_MS = 300L
        /** Debug gate probe: fine polling must not wait behind the send gate's own checks. */
        val probeExecutor: ScheduledExecutorService =
            Executors.newSingleThreadScheduledExecutor { r ->
                Thread(r, "gs-first-out").apply { isDaemon = true }
            }
        val retry: java.util.concurrent.ScheduledExecutorService =
            java.util.concurrent.Executors.newSingleThreadScheduledExecutor { r ->
                Thread(r, "gs-fp").apply { isDaemon = true }
            }
    }
}
