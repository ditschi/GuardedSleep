package org.guardedsleep.app.media

import android.media.AudioDeviceInfo
import android.media.AudioManager
import android.media.AudioTrack

/** The part of an `AudioDeviceInfo` the route choice needs, so the choice runs on the JVM. */
internal data class OutputDevice(val id: Int, val type: Int)

/**
 * The output the app's own alarm players ask for (`parent-alerts` "Alert output", design 7 of
 * `alpha-field-test-feedback`). "Speaker only" prefers the built-in speaker with
 * `AudioTrack.setPreferredDevice`; `setSpeakerphoneOn` does not move `USAGE_ALARM` playback.
 * https://developer.android.com/reference/android/media/AudioTrack#setPreferredDevice(android.media.AudioDeviceInfo)
 * The libwebrtc audio device module has no preferred output device (only an input one in
 * 150.7871.01), so the room sound follows system routing.
 */
object SpeakerRoute {
    @Volatile private var speakerOnly = false
    @Volatile private var audio: AudioManager? = null

    /** The device to prefer while "Speaker only" is set; null clears the preference. */
    internal fun preferred(speakerOnly: Boolean, outputs: List<OutputDevice>): OutputDevice? =
        outputs
            .firstOrNull { it.type == AudioDeviceInfo.TYPE_BUILTIN_SPEAKER }
            .takeIf {
                speakerOnly
            }

    /** The system service the choice reads the output list from. */
    fun install(audioManager: AudioManager?) {
        audio = audioManager
    }

    fun setSpeakerOnly(value: Boolean) {
        speakerOnly = value
    }

    /** Sets or clears the preferred device of [track] for the current setting. */
    internal fun apply(track: AudioTrack) {
        val devices = audio?.getDevices(AudioManager.GET_DEVICES_OUTPUTS).orEmpty()
        val choice = preferred(speakerOnly, devices.map { OutputDevice(it.id, it.type) })
        runCatching { track.preferredDevice = choice?.let { c -> devices.first { it.id == c.id } } }
    }
}
