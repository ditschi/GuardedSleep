package org.guardedsleep.app.media.libwebrtc

import android.content.Context
import org.guardedsleep.app.diag.PocLog
import org.guardedsleep.app.media.AlarmVolume
import org.guardedsleep.app.media.AttemptListener
import org.guardedsleep.app.media.AttemptPort
import org.guardedsleep.app.media.IceConfig
import org.guardedsleep.app.media.IceServerEntry
import org.guardedsleep.app.media.MediaEngine
import org.guardedsleep.app.media.PcmSink
import org.guardedsleep.app.ui.model.Role
import org.webrtc.AudioSource
import org.webrtc.AudioTrack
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
    private val remote = RemotePlayout()
    // Muted until the parent model asks for sound (one mute state, `rework-noise-alerting`).
    @Volatile private var speakerMuted = true
    @Volatile private var ducked = false
    @Volatile private var talkMicFailed: () -> Unit = {}
    private val talkOut = TalkOutput(context, role)
    private val adm: JavaAudioDeviceModule
    private val factory: PeerConnectionFactory
    private val talkMic: TalkMicTrack
    private var source: AudioSource? = null
    private var track: AudioTrack? = null

    private val mic = MicCapture(appContext, role, sink)

    init {
        ensureInitialized(appContext)
        val builder =
            JavaAudioDeviceModule.builder(appContext)
                .setAudioAttributes(alarmAudioAttributes())
                .setAudioTrackStateCallback(playoutStateCallback())
                .setAudioTrackErrorCallback(playoutErrorCallback())
        if (role == Role.BABY) {
            builder.rawCapture(appContext)
            builder.setAudioBufferCallback(mic.recordCallback)
            builder.setAudioRecordStateCallback(mic.recordStateCallback())
        } else {
            // The parent's capture is the talk microphone: voice processing on (design §4), and
            // no record callback, so nothing can read the PCM.
            builder
                .setUseHardwareAcousticEchoCanceler(true)
                .setUseHardwareNoiseSuppressor(true)
                .setAudioRecordErrorCallback(talkMicErrorCallback { talkMicFailed() })
        }
        adm = builder.createAudioDeviceModule()
        // The baby never plays audio (ADR-018 §3): belt and braces on top of the sendonly SDP.
        if (role == Role.BABY) adm.setSpeakerMute(true)
        mic.begin()
        factory =
            PeerConnectionFactory.builder().setAudioDeviceModule(adm).createPeerConnectionFactory()
        talkMic = TalkMicTrack(factory)
        if (role == Role.BABY) {
            val raw = rawSourceConstraints()
            val src = factory.createAudioSource(raw)
            source = src
            track = factory.createAudioTrack("gs-audio", src).apply { setEnabled(false) }
        }
    }

    override fun createAttempt(
        offerer: Boolean,
        listener: AttemptListener,
        iceServers: List<IceServerEntry>,
    ): AttemptPort =
        LibWebRtcAttemptPeer(
            factory,
            rtcConfiguration(ice, iceServers),
            track,
            offerer,
            listener,
            remote::onTrack,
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

    override fun playTalkChime(gain: Double, onDone: () -> Unit) = talkOut.playChime(gain, onDone)

    override fun stopTalkChime() = talkOut.stopChime()

    override fun talkVolume(): AlarmVolume? = talkOut.volume

    override val rawCapture: Boolean = role == Role.BABY

    override fun setMicEnabled(enabled: Boolean) {
        track?.setEnabled(enabled)
    }

    override fun startProbeTone(tone: LinkAction.ProbeTone) = mic.startProbeTone(tone)

    override fun setPlaybackMuted(muted: Boolean) {
        speakerMuted = muted
        if (role == Role.PARENT) adm.setSpeakerMute(muted || ducked)
    }

    override fun setPlaybackGainPct(pct: Int) = remote.setGainPct(pct)

    override fun setSpeakerOnly(speakerOnly: Boolean) {
        // Deliberately empty: the ADM has no preferred output device in this SDK and
        // `isSpeakerphoneOn` does not move alarm-usage playback. `SpeakerRoute` is fed from the
        // settings in `AppGraph`, the only writer.
    }

    override fun drainMicRms(): Double? = mic.drainRms()

    override fun drainRemoteRms(): Double? = remote.drainRms()

    override fun release() {
        talkOut.stopChime()
        mic.release()
        runCatching {
            remote.clear()
            talkMic.dispose()
            track?.dispose()
            source?.dispose()
            factory.dispose()
            adm.release()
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
