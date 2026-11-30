package org.guardedsleep.app.readiness

import android.annotation.SuppressLint
import android.media.AudioFormat
import android.media.AudioRecord
import android.media.MediaRecorder
import kotlin.math.sqrt
import kotlin.time.Duration

/** Measures the room's steady microphone level (RMS 0..1) for the baby device check. */
internal object MicLevelSampler {
    private const val SAMPLE_RATE = 16_000

    /** The first 300 ms are warm-up; the level counts the rest. */
    private const val WARM_UP_SAMPLES = SAMPLE_RATE * 3 / 10

    /**
     * RMS over [ms] of audio, or null when the microphone cannot be read. [cancelled] stops at once
     * (a run that starts meanwhile needs the microphone). Needs the RECORD_AUDIO permission, which
     * the caller checks.
     */
    fun sampleRms(duration: Duration, cancelled: () -> Boolean): Double? {
        val rec = open() ?: return null
        try {
            if (!start(rec)) return null
            return readRms(rec, duration, cancelled)
        } catch (_: Exception) {
            return null
        } finally {
            runCatching { rec.stop() }
            rec.release()
        }
    }

    @SuppressLint("MissingPermission") // The caller checked the permission.
    private fun open(): AudioRecord? {
        val minBuf =
            AudioRecord.getMinBufferSize(
                SAMPLE_RATE,
                AudioFormat.CHANNEL_IN_MONO,
                AudioFormat.ENCODING_PCM_16BIT,
            )
        if (minBuf <= 0) return null
        return try {
            AudioRecord(
                MediaRecorder.AudioSource.MIC,
                SAMPLE_RATE,
                AudioFormat.CHANNEL_IN_MONO,
                AudioFormat.ENCODING_PCM_16BIT,
                minBuf * 2,
            )
        } catch (_: Exception) {
            null
        }
    }

    private fun start(rec: AudioRecord): Boolean {
        if (rec.state != AudioRecord.STATE_INITIALIZED) return false
        rec.startRecording()
        return rec.recordingState == AudioRecord.RECORDSTATE_RECORDING
    }

    private fun readRms(rec: AudioRecord, duration: Duration, cancelled: () -> Boolean): Double? {
        val buf = ShortArray(SAMPLE_RATE / 10)
        val total = (SAMPLE_RATE * duration.inWholeMilliseconds / 1000).toInt() + WARM_UP_SAMPLES
        var read = 0
        var counted = 0L
        var sumSq = 0.0
        while (read < total) {
            if (cancelled()) return null
            val n = rec.read(buf, 0, buf.size)
            if (n <= 0) return null
            for (i in maxOf(0, WARM_UP_SAMPLES - read) until n) {
                val v = buf[i] / 32768.0
                sumSq += v * v
                counted++
            }
            read += n
        }
        return if (counted == 0L) null else sqrt(sumSq / counted)
    }
}
