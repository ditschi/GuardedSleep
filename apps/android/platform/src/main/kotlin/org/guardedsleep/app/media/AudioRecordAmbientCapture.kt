package org.guardedsleep.app.media

import android.annotation.SuppressLint
import android.content.Context
import android.content.pm.PackageManager
import android.media.AudioFormat
import android.media.AudioManager
import android.media.AudioRecord
import android.media.MediaRecorder
import androidx.core.content.ContextCompat

/**
 * The `AudioRecord` behind [AmbientMeasurer]: `UNPROCESSED` first, then `MIC`, 16 kHz mono. Opens
 * nothing without the microphone permission (the permission flow is `app`'s).
 */
class AudioRecordAmbientCapture private constructor(private val rec: AudioRecord) : AmbientCapture {
    override fun start(): Boolean {
        if (rec.state != AudioRecord.STATE_INITIALIZED) return false
        rec.startRecording()
        return rec.recordingState == AudioRecord.RECORDSTATE_RECORDING
    }

    override fun read(buf: ShortArray): Int = rec.read(buf, 0, buf.size)

    override fun close() {
        runCatching { rec.stop() }
        rec.release()
    }

    companion object {
        // In call, in communication, and the screening and redirect modes of newer API levels
        // (30 and 33); the constants are compile-time ints inlined into the set, so older devices
        // simply never report them (hence InlinedApi is safe here).
        @SuppressLint("InlinedApi")
        private val CALL_MODES =
            setOf(
                AudioManager.MODE_IN_CALL,
                AudioManager.MODE_IN_COMMUNICATION,
                AudioManager.MODE_CALL_SCREENING,
                AudioManager.MODE_CALL_REDIRECT,
                AudioManager.MODE_COMMUNICATION_REDIRECT,
            )

        internal fun isCallMode(mode: Int): Boolean = mode in CALL_MODES

        fun factory(context: Context) =
            object : AmbientCaptureFactory {
                override fun permitted() =
                    ContextCompat.checkSelfPermission(context, "android.permission.RECORD_AUDIO") ==
                        PackageManager.PERMISSION_GRANTED

                override fun inCall(): Boolean {
                    val mode =
                        (context.getSystemService(Context.AUDIO_SERVICE) as? AudioManager)?.mode
                    return mode != null && isCallMode(mode)
                }

                override fun open() =
                    if (!permitted()) null
                    else
                        open(MediaRecorder.AudioSource.UNPROCESSED)
                            ?: open(MediaRecorder.AudioSource.MIC)
            }

        @SuppressLint("MissingPermission") // Checked by the factory.
        private fun open(source: Int): AudioRecordAmbientCapture? {
            val min =
                AudioRecord.getMinBufferSize(
                    AmbientMeasurer.SAMPLE_RATE,
                    AudioFormat.CHANNEL_IN_MONO,
                    AudioFormat.ENCODING_PCM_16BIT,
                )
            if (min <= 0) return null
            return try {
                val rec =
                    AudioRecord(
                        source,
                        AmbientMeasurer.SAMPLE_RATE,
                        AudioFormat.CHANNEL_IN_MONO,
                        AudioFormat.ENCODING_PCM_16BIT,
                        maxOf(min, AmbientMeasurer.FRAME_SAMPLES * 2) * 2,
                    )
                if (rec.state == AudioRecord.STATE_INITIALIZED) {
                    AudioRecordAmbientCapture(rec)
                } else {
                    rec.release()
                    null
                }
            } catch (_: Exception) {
                null
            }
        }
    }
}
