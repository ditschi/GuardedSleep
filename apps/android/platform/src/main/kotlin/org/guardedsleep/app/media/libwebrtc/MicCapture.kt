package org.guardedsleep.app.media.libwebrtc

import android.content.Context
import org.guardedsleep.app.diag.PocLog
import org.guardedsleep.app.media.AudioRecordGateRecorder
import org.guardedsleep.app.media.CaptureTap
import org.guardedsleep.app.media.GateCaptureHandover
import org.guardedsleep.app.media.PcmFormat
import org.guardedsleep.app.media.PcmSink
import org.guardedsleep.app.media.RmsWindow
import org.guardedsleep.app.ui.model.Role
import org.webrtc.audio.JavaAudioDeviceModule
import uniffi.guardedsleep_core.LinkAction

/** The measured microphone level of a run: the record tap and, on the baby, the own gate reader. */
internal class MicCapture(context: Context, role: Role, sink: PcmSink?) {
    private val tap = CaptureTap(RmsWindow(), sink.takeIf { role == Role.BABY })

    // The baby's level must not depend on the send state: the module records only while a send
    // stream is active, so an own reader covers the time it does not (design §0, option B).
    private val gate: GateCaptureHandover? =
        if (role == Role.BABY) {
            GateCaptureHandover(AudioRecordGateRecorder(context, rawAudioSource(context), tap)) {
                PocLog.event("failed", "reason" to "gate_capture_$it")
            }
        } else null

    val recordCallback =
        JavaAudioDeviceModule.AudioBufferCallback {
            buffer,
            _,
            channels,
            rate,
            bytesRead,
            captureTimeNs ->
            tap.onBuffer(buffer, PcmFormat(channels, rate), bytesRead, captureTimeNs)
        }

    fun recordStateCallback() =
        object : JavaAudioDeviceModule.AudioRecordStateCallback {
            override fun onWebRtcAudioRecordStart() {
                gate?.onAdmStart()
            }

            override fun onWebRtcAudioRecordStop() {
                gate?.onAdmStop()
            }
        }

    fun begin() {
        gate?.begin()
    }

    fun startProbeTone(tone: LinkAction.ProbeTone) = tap.startProbeTone(tone)

    fun drainRms(): Double? = tap.drainRms()

    fun release() {
        gate?.release()
    }
}
