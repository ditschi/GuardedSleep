package org.guardedsleep.app.media

import org.guardedsleep.app.ui.model.ConnectionPath
import uniffi.guardedsleep_core.IceCandidate
import uniffi.guardedsleep_core.LinkAction

/**
 * Callbacks of one peer connection. Called on WebRTC threads; the receiver must hop to its
 * executor.
 */
interface AttemptListener {
    fun onLocalDescription(type: String, sdp: String)

    fun onLocalIce(candidate: IceCandidate)

    fun onDataOpen()

    fun onDataMessage(text: String)

    fun onDataClosed()

    /**
     * Lowercase `RTCPeerConnectionState`: new, connecting, connected, disconnected, failed, closed.
     */
    fun onConnectionState(state: String)

    /** SHA-256 fingerprint of the remote DTLS certificate (colon-separated hex), once connected. */
    fun onDtlsFingerprint(fingerprint: String)

    /** A muted sender kept sending (`kbps`); the core tells the baby (`quiet-link-no-rtp` 2.2). */
    fun onQuietSendLeak(rate: Kbps) {}

    /** An unmuted sender sent nothing a second after the resume. */
    fun onAudioResumeFailed() {}
}

data class InboundAudioStats(
    val packetsReceived: Long,
    val packetsLost: Long,
    /** The selected candidate pair's type, when the stats report one. */
    val path: ConnectionPath? = null,
)

/** Baby: the talk receiver's inbound counters and decoded level (stats; no audio sink). */
data class TalkReceiverStats(
    val packetsReceived: Long,
    val audioLevel: Double,
    /** Decoded samples and the share libwebrtc made up for lost packets (diagnostics). */
    val totalSamplesReceived: Long = 0L,
    val concealedSamples: Long = 0L,
)

/** Parent: the talk sender's outbound counters and the level of its source (diagnostics). */
data class TalkSendStats(val packetsSent: Long, val audioLevel: Double?)

/** One RTCPeerConnection + DataChannel lifetime (an "attempt" of the core). */
interface AttemptPort {
    fun createOffer()

    fun setRemoteDescription(type: String, sdp: String)

    /** Runs after the remote description is applied, even if requested earlier. */
    fun createAnswer()

    fun addRemoteIce(candidate: IceCandidate)

    fun sendData(text: String): Boolean

    /**
     * Baby with several parent links: puts the microphone track on this attempt's monitoring sender
     * or takes it off (`set_mic { link }`). Without a hub the one track is gated instead
     * ([ownsTrack]). Either way the result is checked: a muted sender that still sends is reported
     * to the listener as a quiet-send leak, an unmuted one that sends nothing as a failed resume.
     */
    fun setSending(enabled: Boolean, ownsTrack: Boolean = false) {}

    /**
     * Cumulative figures of the selected ICE candidate pair for the core's quality rating (both
     * roles); null while none is selected. The callback may run on any thread.
     */
    fun iceStats(callback: (IceCounters?) -> Unit) = callback(null)

    /** Parent, gate evidence: inbound audio packets so far; null without a receiver. */
    fun inboundPackets(callback: (Long?) -> Unit) = callback(null)

    /** Parent: inbound audio counters; null when no audio receiver exists yet. */
    fun inboundAudioStats(callback: (InboundAudioStats?) -> Unit)

    /**
     * Parent: attach the talk microphone to the talk sender (`true`) or detach and dispose it
     * (`false`). False when there is no talk sender or no capture could be opened.
     */
    fun setTalkMic(attached: Boolean): Boolean = false

    /**
     * Parent: level 0..1 of the microphone feeding the talk sender, from the connection's stats (no
     * sink on the track); null while no track is attached.
     */
    fun talkMicLevel(callback: (Double?) -> Unit) = callback(null)

    /** Parent: outbound packets of the talk sender and the source level; null without a track. */
    fun talkSendStats(callback: (TalkSendStats?) -> Unit) = callback(null)

    /** Baby: enable or disable the talk receiver's track (disabled before any frame by default). */
    fun setTalkReceiverEnabled(enabled: Boolean) {}

    /** Baby: gain of the talk receiver's track (`AudioTrack.setVolume`). */
    fun setTalkReceiverGain(gain: Double) {}

    /** Baby: counters and level of the talk receiver; null while no receiver exists. */
    fun talkReceiverStats(callback: (TalkReceiverStats?) -> Unit) = callback(null)

    fun close()
}

/** Microphone/playout side of a link: one factory and audio device module per monitoring run. */
interface MediaEngine {
    /**
     * [iceServers] is the core's list for this attempt (`CreateAttempt.ice_servers`), used as is;
     * the engine adds only the user-entered TURN of its [IceConfig].
     */
    fun createAttempt(
        offerer: Boolean,
        listener: AttemptListener,
        iceServers: List<IceServerEntry>,
    ): AttemptPort

    /** Baby: gate the outgoing track (the core opens it for noise and listen). */
    fun setMicEnabled(enabled: Boolean)

    /**
     * Baby: write the core's probe tone (`hz`, `ms`, `rms`) into the captured audio, never to a
     * speaker. The level the gate sees is measured before the tone is mixed in.
     */
    fun startProbeTone(tone: LinkAction.ProbeTone)

    /** True when the baby microphone is captured without voice processing (design §2). */
    val rawCapture: Boolean
        get() = false

    /**
     * Parent: playout muted (the model's single mute state) without stopping decode or the meter.
     */
    fun setPlaybackMuted(muted: Boolean)

    /** Parent: alert gain in percent (25..150). */
    fun setPlaybackGainPct(pct: Int)

    fun setSpeakerOnly(speakerOnly: Boolean)

    /** Logs the output device the playback is routed to (diagnostics; where the API allows). */
    fun logTalkRoute() {}

    /** Parent: mute only the baby's audio while the talk button is held (half duplex). */
    fun setPlaybackDucked(ducked: Boolean) {}

    /** Parent: open the capture locally at the press (not yet attached to the sender). */
    fun prepareTalkCapture() {}

    /** Parent: called when the microphone fails while a talk may run. */
    fun setTalkMicFailureListener(listener: () -> Unit) {}

    /** Baby: the ADM speaker; the engine starts muted and the lease opens it. */
    fun setTalkSpeakerMuted(muted: Boolean) {}

    /** Baby: plays the generated chime on its own alarm-stream track. */
    fun playTalkChime(gain: Double, onDone: () -> Unit) = onDone()

    fun stopTalkChime() {}

    /** Baby: the alarm stream volume control; null when the engine cannot play a talk. */
    fun talkVolume(): AlarmVolume? = null

    /** RMS of the microphone since the previous call; null when no audio was recorded (baby). */
    fun drainMicRms(): Double?

    /** RMS of the received baby audio since the previous call; null when none (parent). */
    fun drainRemoteRms(): Double?

    fun release()
}

/**
 * One ICE server entry of an attempt, exactly as the core handed it over. The credential is
 * short-lived, never logged and never persisted.
 */
data class IceServerEntry(
    val urls: List<String>,
    val username: String? = null,
    val credential: String? = null,
) {
    override fun toString(): String =
        "IceServerEntry(urls=$urls, userSet=${username != null}, credential=<redacted>)"
}

/** Engine-wide ICE settings: the user-entered TURN server and the debug relay-only gate. */
data class IceConfig(
    val turnUrl: String? = null,
    val turnUser: String? = null,
    val turnCredential: String? = null,
    /** Debug gate only: the emulators reach each other through TURN. */
    val relayOnly: Boolean = false,
) {
    // The TURN password must never reach logs through string templates.
    override fun toString(): String =
        "IceConfig(relayOnly=$relayOnly, turnUrlSet=${turnUrl != null}, " +
            "turnUserSet=${turnUser != null}, turnCredential=<redacted>)"
}
