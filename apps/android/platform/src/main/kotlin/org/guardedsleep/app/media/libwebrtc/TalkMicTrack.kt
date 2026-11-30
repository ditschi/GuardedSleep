package org.guardedsleep.app.media.libwebrtc

import org.webrtc.AudioSource
import org.webrtc.AudioTrack
import org.webrtc.MediaConstraints
import org.webrtc.PeerConnectionFactory

/** The parent's talk microphone: opened at the press (warm) or the attach, disposed on detach. */
internal class TalkMicTrack(private val factory: PeerConnectionFactory) {
    private var source: AudioSource? = null
    private var track: AudioTrack? = null

    @Synchronized
    fun open(): AudioTrack? {
        track?.let {
            it.setEnabled(true)
            return it
        }
        return runCatching {
            val src = factory.createAudioSource(voiceProcessing())
            val t = factory.createAudioTrack("gs-talk", src)
            source = src
            track = t
            t
        }
            .getOrNull()
    }

    /** Created but not attached: nothing is sent and the track is disabled until the attach. */
    fun prepare() {
        open()?.setEnabled(false)
    }

    @Synchronized
    fun dispose() {
        runCatching {
            track?.setEnabled(false)
            track?.dispose()
            source?.dispose()
        }
        track = null
        source = null
    }

    /** Voice processing on: echo cancellation, noise suppression, auto gain. */
    private fun voiceProcessing() =
        MediaConstraints().apply {
            for (k in
                listOf("googEchoCancellation", "googNoiseSuppression", "googAutoGainControl")) {
                mandatory.add(MediaConstraints.KeyValuePair(k, "true"))
            }
        }
}
