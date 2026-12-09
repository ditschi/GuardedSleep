package org.guardedsleep.app

import android.media.AudioManager
import org.guardedsleep.app.media.AudioRecordAmbientCapture
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** Which audio modes keep the ambient measurer from opening the microphone. */
class CallModeTest {
    @Test
    fun callAndCommunicationModesCountAsInCall() {
        assertTrue(AudioRecordAmbientCapture.isCallMode(AudioManager.MODE_IN_CALL))
        assertTrue(AudioRecordAmbientCapture.isCallMode(AudioManager.MODE_IN_COMMUNICATION))
        assertTrue(AudioRecordAmbientCapture.isCallMode(AudioManager.MODE_CALL_SCREENING))
    }

    @Test
    fun normalAndRingtoneModesAreNotInCall() {
        assertFalse(AudioRecordAmbientCapture.isCallMode(AudioManager.MODE_NORMAL))
        assertFalse(AudioRecordAmbientCapture.isCallMode(AudioManager.MODE_RINGTONE))
    }
}
