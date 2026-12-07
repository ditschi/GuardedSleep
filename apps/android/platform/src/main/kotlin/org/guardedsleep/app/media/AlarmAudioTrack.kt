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
        build(sampleCount, rate, AudioAttributes.USAGE_ALARM).also(SpeakerRoute::apply)

    /** The same on the soft output ([QUIET_USAGE]); the speaker route is the system's. */
    fun quietMono(sampleCount: Int, rate: Int): AudioTrack = build(sampleCount, rate, QUIET_USAGE)

    private fun build(sampleCount: Int, rate: Int, usage: Int): AudioTrack =
        AudioTrack.Builder()
            .setAudioAttributes(sonificationAttributes(usage))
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

/** The attributes of every alarm-side sound and vibration; only the [usage] differs. */
internal fun sonificationAttributes(usage: Int): AudioAttributes =
    AudioAttributes.Builder()
        .setUsage(usage)
        .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION)
        .build()
