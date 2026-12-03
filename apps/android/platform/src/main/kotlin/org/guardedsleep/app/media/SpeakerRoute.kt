package org.guardedsleep.app.media

/** The part of an `AudioDeviceInfo` the route choice needs, so the choice runs on the JVM. */
internal data class OutputDevice(val id: Int, val type: Int)

/** Which output the app's own alarm players ask for (`parent-alerts` "Alert output", task 6.8). */
internal object SpeakerRoute {
    /** The device to prefer while "Speaker only" is set; null clears the preference. */
    fun preferred(speakerOnly: Boolean, outputs: List<OutputDevice>): OutputDevice? = null
}
