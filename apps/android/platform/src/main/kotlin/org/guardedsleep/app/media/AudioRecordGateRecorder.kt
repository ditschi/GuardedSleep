package org.guardedsleep.app.media

import android.annotation.SuppressLint
import android.content.Context
import android.content.pm.PackageManager
import android.media.AudioFormat
import android.media.AudioRecord
import androidx.core.content.ContextCompat

/**
 * The baby's own `AudioRecord` for the noise gate, run by [GateCaptureHandover] only while
 * libwebrtc's record is off. It feeds the same [CaptureTap] as the module's callback, in 10 ms
 * buffers, so the level window, injection mix and `mic_buffers` count stay one path. It never
 * encodes or sends anything; [AudioRecord] is allowed here because it is baby-only (see the guard
 * in `TalkPlayoutTest`).
 */
class AudioRecordGateRecorder(
    private val context: Context,
    private val source: Int,
    private val tap: CaptureTap,
) : GateRecorder {
    private var rec: AudioRecord? = null
    private var thread: Thread? = null
    @Volatile private var running = false

    @SuppressLint("MissingPermission") // Checked below.
    override fun start(): String? {
        if (
            ContextCompat.checkSelfPermission(context, "android.permission.RECORD_AUDIO") !=
                PackageManager.PERMISSION_GRANTED
        ) {
            return "permission"
        }
        for (rate in RATES) {
            val min =
                AudioRecord.getMinBufferSize(
                    rate,
                    AudioFormat.CHANNEL_IN_MONO,
                    AudioFormat.ENCODING_PCM_16BIT,
                )
            if (min <= 0) continue
            val frame = rate / 100 * 2
            val r =
                try {
                    AudioRecord(
                        source,
                        rate,
                        AudioFormat.CHANNEL_IN_MONO,
                        AudioFormat.ENCODING_PCM_16BIT,
                        maxOf(min, frame * 4),
                    )
                } catch (_: Exception) {
                    continue
                }
            if (r.state != AudioRecord.STATE_INITIALIZED) {
                r.release()
                continue
            }
            return begin(r, rate, frame)
        }
        return "init"
    }

    private fun begin(r: AudioRecord, rate: Int, frame: Int): String? {
        try {
            r.startRecording()
        } catch (_: IllegalStateException) {
            r.release()
            return "start"
        }
        if (r.recordingState != AudioRecord.RECORDSTATE_RECORDING) {
            r.release()
            return "start"
        }
        rec = r
        running = true
        val buf = java.nio.ByteBuffer.allocateDirect(frame)
        val format = PcmFormat(1, rate)
        thread =
            Thread({ readLoop(r, buf, format) }, "gs-gate-capture").apply {
                isDaemon = true
                start()
            }
        return null
    }

    private fun readLoop(r: AudioRecord, buf: java.nio.ByteBuffer, format: PcmFormat) {
        while (running) {
            buf.clear()
            val n = r.read(buf, buf.capacity())
            if (n < 0) break
            if (n > 0) tap.onBuffer(buf, format, n, System.nanoTime())
        }
    }

    override fun stop() {
        running = false
        val r = rec ?: return
        rec = null
        // Stopping unblocks the pending read; the join makes sure the microphone is free before the
        // libwebrtc record takes it.
        runCatching { r.stop() }
        thread?.let { runCatching { it.join(JOIN_MS) } }
        thread = null
        r.release()
    }

    private companion object {
        /** 48 kHz like the module; the lower rates only for devices that refuse it. */
        val RATES = intArrayOf(48_000, 16_000, 8_000)
        const val JOIN_MS = 1_000L
    }
}
