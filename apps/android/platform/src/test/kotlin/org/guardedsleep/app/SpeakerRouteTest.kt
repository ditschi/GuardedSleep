package org.guardedsleep.app

import android.media.AudioDeviceInfo
import org.guardedsleep.app.media.OutputDevice
import org.guardedsleep.app.media.SpeakerRoute
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

/** The preferred output of the alarm players while "Speaker only" is set (design 7). */
class SpeakerRouteTest {
    private val speaker = OutputDevice(7, AudioDeviceInfo.TYPE_BUILTIN_SPEAKER)
    private val headset = OutputDevice(3, AudioDeviceInfo.TYPE_WIRED_HEADSET)
    private val a2dp = OutputDevice(4, AudioDeviceInfo.TYPE_BLUETOOTH_A2DP)

    @Test
    fun speakerOnlyPrefersTheBuiltInSpeaker() {
        // spec: parent-alerts/alert-tones-on-the-speaker-with-headphones-connected
        assertEquals(speaker, SpeakerRoute.preferred(true, listOf(headset, speaker, a2dp)))
    }

    @Test
    fun speakerOnlyWithoutABuiltInSpeakerSetsNoPreference() {
        assertNull(SpeakerRoute.preferred(true, listOf(headset, a2dp)))
    }

    @Test
    fun theSystemDefaultClearsThePreference() {
        assertNull(SpeakerRoute.preferred(false, listOf(headset, speaker)))
    }
}
