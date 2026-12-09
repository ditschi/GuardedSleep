package org.guardedsleep.app.media.libwebrtc

import android.content.Context
import android.media.AudioAttributes
import android.media.AudioManager
import java.util.concurrent.CopyOnWriteArrayList
import org.guardedsleep.app.diag.PocLog
import org.guardedsleep.app.media.AlarmVolume
import org.guardedsleep.app.media.AndroidStreamVolume
import org.guardedsleep.app.media.AttemptListener
import org.guardedsleep.app.media.AttemptPort
import org.guardedsleep.app.media.AudioRecordGateRecorder
import org.guardedsleep.app.media.CaptureTap
import org.guardedsleep.app.media.ChimePlayer
import org.guardedsleep.app.media.GateCaptureHandover
import org.guardedsleep.app.media.IceConfig
import org.guardedsleep.app.media.IceServerEntry
import org.guardedsleep.app.media.MediaEngine
import org.guardedsleep.app.media.Pcm
import org.guardedsleep.app.media.PcmFormat
import org.guardedsleep.app.media.PcmSink
import org.guardedsleep.app.media.PrefsVolumeMemory
import org.guardedsleep.app.media.RmsWindow
import org.guardedsleep.app.media.playbackGainFactor
import org.guardedsleep.app.ui.model.Role
import org.webrtc.AudioSource
import org.webrtc.AudioTrack
import org.webrtc.AudioTrackSink
import org.webrtc.MediaConstraints
import org.webrtc.PeerConnection
import org.webrtc.PeerConnectionFactory
import org.webrtc.audio.JavaAudioDeviceModule
import uniffi.guardedsleep_core.LinkAction

/**
 * libwebrtc for one monitoring run: one factory and audio device module, one send track (baby).
 * Playout goes to the alarm stream so the parent's alarm volume and DND-alarm rules apply.
 *
 * The record callback sees the PCM that is about to be encoded: it (a) measures the microphone
 * level for the core, (b) mixes the debug cry injection before measuring so injection exercises the
 * real path.
 */
class LibWebRtcMediaEngine(
    context: Context,
    private val role: Role,
    private val ice: IceConfig,
    /** Dev builds only: observes the baby's measured microphone PCM (never changes it). */
    sink: PcmSink? = null,
) : MediaEngine {
    private val appContext = context.applicationContext
    private val micWindow = RmsWindow()
    private val remoteWindow = RmsWindow()
    private val remoteTracks = CopyOnWriteArrayList<AudioTrack>()
    @Volatile private var gain = 1.0
    // Muted until the parent model asks for sound (one mute state, `rework-noise-alerting`).
    @Volatile private var speakerMuted = true
    @Volatile private var ducked = false
    @Volatile private var talkMicFailed: () -> Unit = {}
    private val chime = ChimePlayer()
    private val talkVolume: AlarmVolume? =
        if (role == Role.BABY) AlarmVolume(AndroidStreamVolume(context), PrefsVolumeMemory(context))
        else null
    private val adm: JavaAudioDeviceModule
    private val factory: PeerConnectionFactory
    private val talkMic: TalkMicTrack
    private var source: AudioSource? = null
    private var track: AudioTrack? = null

    private val remoteSink = AudioTrackSink { data, bitsPerSample, _, _, _, _ ->
        if (bitsPerSample == 16) {
            val (sum, n) = Pcm.sumSquares(data)
            remoteWindow.add(sum, n)
        }
    }

    private val captureTap = CaptureTap(micWindow, sink.takeIf { role == Role.BABY })

    // The baby's level must not depend on the send state: the module records only while a send
    // stream is active, so an own reader covers the time it does not (design §0, option B).
    private val gate: GateCaptureHandover? =
        if (role == Role.BABY) {
            GateCaptureHandover(AudioRecordGateRecorder(appContext, rawSource(), captureTap)) {
                PocLog.event("failed", "reason" to "gate_capture_$it")
            }
        } else null

    private val recordCallback =
        JavaAudioDeviceModule.AudioBufferCallback {
            buffer,
            _,
            channels,
            rate,
            bytesRead,
            captureTimeNs ->
            captureTap.onBuffer(buffer, PcmFormat(channels, rate), bytesRead, captureTimeNs)
        }

    init {
        ensureInitialized(appContext)
        val attributes =
            AudioAttributes.Builder()
                .setUsage(AudioAttributes.USAGE_ALARM)
                .setContentType(AudioAttributes.CONTENT_TYPE_SPEECH)
                .build()
        val builder =
            JavaAudioDeviceModule.builder(appContext)
                .setAudioAttributes(attributes)
                .setAudioTrackStateCallback(
                    object : JavaAudioDeviceModule.AudioTrackStateCallback {
                        override fun onWebRtcAudioTrackStart() {
                            PocLog.event("talk_playout", "adm" to "started")
                        }

                        override fun onWebRtcAudioTrackStop() {
                            PocLog.event("talk_playout", "adm" to "stopped")
                        }
                    }
                )
                .setAudioTrackErrorCallback(
                    object : JavaAudioDeviceModule.AudioTrackErrorCallback {
                        override fun onWebRtcAudioTrackInitError(errorMessage: String?) =
                            trackError(errorMessage)

                        override fun onWebRtcAudioTrackStartError(
                            errorCode: JavaAudioDeviceModule.AudioTrackStartErrorCode?,
                            errorMessage: String?,
                        ) = trackError(errorMessage)

                        override fun onWebRtcAudioTrackError(errorMessage: String?) =
                            trackError(errorMessage)
                    }
                )
        if (role == Role.BABY) applyRawCapture(builder)
        if (role == Role.BABY) builder.setAudioBufferCallback(recordCallback)
        if (role == Role.BABY) builder.setAudioRecordStateCallback(gateHandoverCallback())
        else {
            // The parent's capture is the talk microphone: voice processing on (design §4), and
            // no record callback, so nothing can read the PCM. A capture error ends the talk.
            builder
                .setUseHardwareAcousticEchoCanceler(true)
                .setUseHardwareNoiseSuppressor(true)
                .setAudioRecordErrorCallback(
                    object : JavaAudioDeviceModule.AudioRecordErrorCallback {
                        override fun onWebRtcAudioRecordInitError(errorMessage: String?) =
                            talkMicFailed()

                        override fun onWebRtcAudioRecordStartError(
                            errorCode: JavaAudioDeviceModule.AudioRecordStartErrorCode?,
                            errorMessage: String?,
                        ) = talkMicFailed()

                        override fun onWebRtcAudioRecordError(errorMessage: String?) =
                            talkMicFailed()
                    }
                )
        }
        adm = builder.createAudioDeviceModule()
        // The baby never plays audio (ADR-018 §3): belt and braces on top of the sendonly SDP.
        if (role == Role.BABY) adm.setSpeakerMute(true)
        gate?.begin()
        factory =
            PeerConnectionFactory.builder().setAudioDeviceModule(adm).createPeerConnectionFactory()
        talkMic = TalkMicTrack(factory)
        if (role == Role.BABY) {
            // The software processors are the `goog*` audio constraints of libwebrtc's audio
            // source: off here, so nothing shapes the room sound before it is encoded.
            val raw =
                MediaConstraints().apply {
                    for (k in RawCapture.PROCESSING_CONSTRAINTS) {
                        mandatory.add(MediaConstraints.KeyValuePair(k, "false"))
                    }
                }
            val src = factory.createAudioSource(raw)
            source = src
            track = factory.createAudioTrack("gs-audio", src).apply { setEnabled(false) }
        }
    }

    /**
     * Raw room sound (design §2): no voice-call source and no hardware AEC/NS, so the parent hears
     * the room as it is and the noise gate sees honest levels. API:
     * `JavaAudioDeviceModule.Builder.setAudioSource` / `setUseHardware*` in webrtc-sdk 150.7871.01,
     * https://github.com/webrtc-sdk/webrtc (sdk/android/api/org/webrtc/audio/
     * JavaAudioDeviceModule.java).
     */
    private fun applyRawCapture(builder: JavaAudioDeviceModule.Builder) {
        builder
            .setAudioSource(rawSource())
            .setUseHardwareAcousticEchoCanceler(false)
            .setUseHardwareNoiseSuppressor(false)
    }

    private fun rawSource(): Int =
        RawCapture.audioSource(
            appContext
                .getSystemService(AudioManager::class.java)
                ?.getProperty(AudioManager.PROPERTY_SUPPORT_AUDIO_SOURCE_UNPROCESSED)
        )

    private fun gateHandoverCallback() =
        object : JavaAudioDeviceModule.AudioRecordStateCallback {
            override fun onWebRtcAudioRecordStart() {
                gate?.onAdmStart()
            }

            override fun onWebRtcAudioRecordStop() {
                gate?.onAdmStop()
            }
        }

    override fun createAttempt(
        offerer: Boolean,
        listener: AttemptListener,
        iceServers: List<IceServerEntry>,
    ): AttemptPort =
        LibWebRtcAttemptPeer(
            factory,
            rtcConfig(iceServers),
            track,
            offerer,
            listener,
            ::onRemoteAudio,
            if (role == Role.PARENT) talkCapture else null,
        )

    /** Opened at the press (warm) or at the attach, disposed on every detach. */
    private val talkCapture =
        object : TalkCapture {
            override fun open(): AudioTrack? = talkMic.open()

            override fun close() = talkMic.dispose()
        }

    override fun prepareTalkCapture() {
        talkMic.prepare()
    }

    override fun setTalkMicFailureListener(listener: () -> Unit) {
        talkMicFailed = listener
    }

    override fun setPlaybackDucked(ducked: Boolean) {
        this.ducked = ducked
        if (role == Role.PARENT) adm.setSpeakerMute(speakerMuted || ducked)
    }

    override fun setTalkSpeakerMuted(muted: Boolean) {
        if (role == Role.BABY) {
            adm.setSpeakerMute(muted)
            PocLog.event("talk_playout", "speaker_muted" to muted)
        }
    }

    override fun logTalkRoute() = logAlarmPlaybackRoute(appContext)

    override fun playTalkChime(gain: Double, onDone: () -> Unit) = chime.play(gain, onDone)

    override fun stopTalkChime() = chime.stop()

    override fun talkVolume(): AlarmVolume? = talkVolume

    override val rawCapture: Boolean = role == Role.BABY

    override fun setMicEnabled(enabled: Boolean) {
        track?.setEnabled(enabled)
    }

    override fun startProbeTone(tone: LinkAction.ProbeTone) = captureTap.startProbeTone(tone)

    override fun setPlaybackMuted(muted: Boolean) {
        speakerMuted = muted
        if (role == Role.PARENT) adm.setSpeakerMute(muted || ducked)
    }

    override fun setPlaybackGainPct(pct: Int) {
        gain = playbackGainFactor(pct)
        // A track of an attempt that ended is disposed with its peer: libwebrtc throws on it, which
        // would drop the rest of the runner batch (the alert's sound start). Forget such tracks.
        remoteTracks.removeIf { t ->
            try {
                t.setVolume(gain)
                false
            } catch (_: IllegalStateException) {
                true
            }
        }
    }

    override fun setSpeakerOnly(speakerOnly: Boolean) {
        // Deliberately empty: the ADM has no preferred output device in this SDK and
        // `isSpeakerphoneOn` does not move alarm-usage playback. `SpeakerRoute` is fed from the
        // settings in `AppGraph`, the only writer.
    }

    override fun drainMicRms(): Double? = captureTap.drainRms()

    override fun drainRemoteRms(): Double? = remoteWindow.drain()

    override fun release() {
        chime.stop()
        gate?.release()
        runCatching {
            remoteTracks.forEach { it.removeSink(remoteSink) }
            remoteTracks.clear()
            talkMic.dispose()
            track?.dispose()
            source?.dispose()
            factory.dispose()
            adm.release()
        }
    }

    private fun onRemoteAudio(t: AudioTrack) {
        t.setVolume(gain)
        t.addSink(remoteSink)
        remoteTracks += t
    }

    private fun trackError(message: String?) {
        PocLog.event("audio_track_error", "message" to message?.replace(' ', '_'))
    }

    private fun rtcConfig(attemptServers: List<IceServerEntry>): PeerConnection.RTCConfiguration =
        PeerConnection.RTCConfiguration(iceServers(attemptServers)).apply {
            sdpSemantics = PeerConnection.SdpSemantics.UNIFIED_PLAN
            continualGatheringPolicy = PeerConnection.ContinualGatheringPolicy.GATHER_CONTINUALLY
            iceTransportsType =
                if (ice.relayOnly) PeerConnection.IceTransportsType.RELAY
                else PeerConnection.IceTransportsType.ALL
        }

    private fun iceServers(attemptServers: List<IceServerEntry>): List<PeerConnection.IceServer> =
        buildList {
            // The core's list, unchanged: URLs, user name and credential as it computed them.
            attemptServers.forEach { e ->
                val b = PeerConnection.IceServer.builder(e.urls)
                e.username?.let(b::setUsername)
                e.credential?.let(b::setPassword)
                add(b.createIceServer())
            }
            ice.turnUrl?.let { url ->
                add(
                    PeerConnection.IceServer.builder(url)
                        .setUsername(ice.turnUser ?: "")
                        .setPassword(ice.turnCredential ?: "")
                        .createIceServer()
                )
            }
        }

    private companion object {
        @Volatile private var initialized = false

        fun ensureInitialized(context: Context) {
            if (initialized) return
            synchronized(this) {
                if (initialized) return
                PeerConnectionFactory.initialize(
                    PeerConnectionFactory.InitializationOptions.builder(context)
                        .createInitializationOptions()
                )
                initialized = true
            }
        }
    }
}
