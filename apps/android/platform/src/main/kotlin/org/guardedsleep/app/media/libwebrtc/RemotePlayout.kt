package org.guardedsleep.app.media.libwebrtc

import java.util.concurrent.CopyOnWriteArrayList
import org.guardedsleep.app.media.Pcm
import org.guardedsleep.app.media.RmsWindow
import org.guardedsleep.app.media.playbackGainFactor
import org.webrtc.AudioTrack
import org.webrtc.AudioTrackSink

/** The remote audio tracks of a run: their volume and the level measured on their PCM. */
internal class RemotePlayout {
    private val window = RmsWindow()
    private val tracks = CopyOnWriteArrayList<AudioTrack>()
    @Volatile private var gain = 1.0

    private val sink = AudioTrackSink { data, bitsPerSample, _, _, _, _ ->
        if (bitsPerSample == 16) {
            val (sum, n) = Pcm.sumSquares(data)
            window.add(sum, n)
        }
    }

    fun onTrack(t: AudioTrack) {
        t.setVolume(gain)
        t.addSink(sink)
        tracks += t
    }

    fun setGainPct(pct: Int) {
        gain = playbackGainFactor(pct)
        // A track of an attempt that ended is disposed with its peer: libwebrtc throws on it, which
        // would drop the rest of the runner batch (the alert's sound start). Forget such tracks.
        tracks.removeIf { t ->
            try {
                t.setVolume(gain)
                false
            } catch (_: IllegalStateException) {
                true
            }
        }
    }

    fun drainRms(): Double? = window.drain()

    fun clear() {
        tracks.forEach { it.removeSink(sink) }
        tracks.clear()
    }
}
