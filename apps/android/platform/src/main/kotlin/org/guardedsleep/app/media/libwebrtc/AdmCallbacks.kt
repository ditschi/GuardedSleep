package org.guardedsleep.app.media.libwebrtc

import org.guardedsleep.app.diag.PocLog
import org.webrtc.audio.JavaAudioDeviceModule

// Callbacks of the audio device module; their parameters are fixed by libwebrtc's interfaces.

internal fun playoutStateCallback() =
    object : JavaAudioDeviceModule.AudioTrackStateCallback {
        override fun onWebRtcAudioTrackStart() {
            PocLog.event("talk_playout", "adm" to "started")
        }

        override fun onWebRtcAudioTrackStop() {
            PocLog.event("talk_playout", "adm" to "stopped")
        }
    }

internal fun playoutErrorCallback() =
    object : JavaAudioDeviceModule.AudioTrackErrorCallback {
        override fun onWebRtcAudioTrackInitError(errorMessage: String?) =
            logTrackError(errorMessage)

        override fun onWebRtcAudioTrackStartError(
            errorCode: JavaAudioDeviceModule.AudioTrackStartErrorCode?,
            errorMessage: String?,
        ) = logTrackError(errorMessage)

        override fun onWebRtcAudioTrackError(errorMessage: String?) = logTrackError(errorMessage)
    }

private fun logTrackError(message: String?) {
    PocLog.event("audio_track_error", "message" to message?.replace(' ', '_'))
}

/** A capture error of the parent's talk microphone ends the talk. */
internal fun talkMicErrorCallback(failed: () -> Unit) =
    object : JavaAudioDeviceModule.AudioRecordErrorCallback {
        override fun onWebRtcAudioRecordInitError(errorMessage: String?) = failed()

        override fun onWebRtcAudioRecordStartError(
            errorCode: JavaAudioDeviceModule.AudioRecordStartErrorCode?,
            errorMessage: String?,
        ) = failed()

        override fun onWebRtcAudioRecordError(errorMessage: String?) = failed()
    }
