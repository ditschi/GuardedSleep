package org.guardedsleep.app.devsound

import android.media.AudioAttributes
import android.media.AudioFormat
import android.media.AudioTrack

/**
 * Plays one decoded snippet for the review screen (`sound-label-review`). The samples are in memory
 * only: no temp file, no share intent, no file-based player.
 */
interface PcmPlayer {
    /** Starts [pcm] at normal speed; [onDone] runs when it ended. False when it cannot start. */
    fun play(pcm: ShortArray, rateHz: Int, onDone: () -> Unit): Boolean

    /** Stops and releases a running playback; harmless when none runs. */
    fun stop()
}

/** An `AudioTrack` in `MODE_STATIC`: the whole snippet is written once, then played once. */
class AudioTrackPlayer : PcmPlayer {
    private var track: AudioTrack? = null

    @Synchronized
    override fun play(pcm: ShortArray, rateHz: Int, onDone: () -> Unit): Boolean {
        stop()
        if (pcm.isEmpty()) return false
        return try {
            val t =
                AudioTrack.Builder()
                    .setAudioAttributes(
                        AudioAttributes.Builder()
                            .setUsage(AudioAttributes.USAGE_MEDIA)
                            .setContentType(AudioAttributes.CONTENT_TYPE_SPEECH)
                            .build()
                    )
                    .setAudioFormat(
                        AudioFormat.Builder()
                            .setEncoding(AudioFormat.ENCODING_PCM_16BIT)
                            .setSampleRate(rateHz)
                            .setChannelMask(AudioFormat.CHANNEL_OUT_MONO)
                            .build()
                    )
                    .setTransferMode(AudioTrack.MODE_STATIC)
                    .setBufferSizeInBytes(pcm.size * 2)
                    .build()
            t.write(pcm, 0, pcm.size)
            t.setNotificationMarkerPosition(pcm.size)
            t.setPlaybackPositionUpdateListener(
                object : AudioTrack.OnPlaybackPositionUpdateListener {
                    override fun onMarkerReached(track: AudioTrack) {
                        release(track)
                        onDone()
                    }

                    override fun onPeriodicNotification(track: AudioTrack) = Unit
                }
            )
            track = t
            t.play()
            true
        } catch (_: Exception) {
            stop()
            false
        }
    }

    @Synchronized
    override fun stop() {
        track?.let { release(it) }
        track = null
    }

    private fun release(t: AudioTrack) {
        try {
            t.stop()
        } catch (_: IllegalStateException) {
            // Already stopped.
        }
        t.release()
    }
}
