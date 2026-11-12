package org.guardedsleep.app

import org.guardedsleep.app.media.SendTrackGate
import org.guardedsleep.app.media.SendTrackPort
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** One audio track per attempt (`multi-parent-pairings`, "Audio per parent link"). */
class SendTrackGateTest {
    private class FakeTrack : SendTrackPort {
        val calls = mutableListOf<Boolean>()

        override fun setEnabled(enabled: Boolean) {
            calls += enabled
        }
    }

    @Test
    fun aNewAttemptsTrackStartsDisabled() {
        val track = FakeTrack()
        val gate = SendTrackGate(track)
        assertEquals(listOf(false), track.calls)
        assertFalse(gate.enabled)
    }

    @Test
    fun onlyAnExplicitOpenEnablesTheTrack() {
        val track = FakeTrack()
        val gate = SendTrackGate(track)
        gate.set(true)
        assertTrue(gate.enabled)
        gate.set(false)
        assertEquals(listOf(false, true, false), track.calls)
    }

    @Test
    fun theGatesOfTwoAttemptsAreIndependent() {
        val a = FakeTrack()
        val b = FakeTrack()
        val gateA = SendTrackGate(a)
        val gateB = SendTrackGate(b)
        gateA.set(true)
        assertTrue(gateA.enabled)
        assertFalse(gateB.enabled)
        assertEquals(listOf(false), b.calls)
    }
}
