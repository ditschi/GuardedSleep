package org.guardedsleep.app.media

import android.media.AudioAttributes
import android.media.AudioFormat
import android.media.AudioTrack

/**
 * The one-shot mono track on the alarm stream that tones and chimes play from, routed per
 * [SpeakerRoute].
 */
internal object AlarmAudioTrack {
    /** The usage of the soft output: the notification volume, never the alarm stream. */
    const val QUIET_USAGE = AudioAttributes.USAGE_NOTIFICATION

    /**
     * A static-mode track for [sampleCount] 16-bit samples at [rate] Hz; the caller writes them.
     */
    fun staticMono(sampleCount: Int, rate: Int): AudioTrack =
        build(sampleCount, rate).also(SpeakerRoute::apply)

    private fun build(sampleCount: Int, rate: Int): AudioTrack =
        AudioTrack.Builder()
            .setAudioAttributes(
                AudioAttributes.Builder()
                    .setUsage(AudioAttributes.USAGE_ALARM)
                    .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION)
                    .build()
            )
            .setAudioFormat(
                AudioFormat.Builder()
                    .setEncoding(AudioFormat.ENCODING_PCM_16BIT)
                    .setSampleRate(rate)
                    .setChannelMask(AudioFormat.CHANNEL_OUT_MONO)
                    .build()
            )
            .setBufferSizeInBytes(sampleCount * 2)
            .setTransferMode(AudioTrack.MODE_STATIC)
            .build()
}
