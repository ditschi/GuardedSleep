package org.guardedsleep.app

import org.guardedsleep.app.link.ListenState
import org.guardedsleep.app.ui.model.ListenMode
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class ListenStateTest {
    private val effects = RecordingEffects()
    private val listen = ListenState(effects)

    @Test
    fun startsOff() {
        assertEquals(ListenMode.OFF, listen.mode)
        assertFalse(listen.listening)
        assertNull(listen.until)
    }

    @Test
    fun theCoresEndTurnsTheListenOnAndHasNoLimitOfItsOwn() {
        listen.endsAt(60_000u)
        assertTrue(listen.listening)
        assertEquals(60_000L, listen.until?.value)
        listen.endsAt(120_000u)
        assertEquals(120_000L, listen.until?.value)
    }

    @Test
    fun theCoreClosingTheListenStopsItOnlyWhenItRuns() {
        listen.onChanged(false)
        assertEquals(0, effects.listenStopped)
        listen.onChanged(true)
        assertEquals(ListenMode.ON, listen.mode)
        listen.onChanged(false)
        assertEquals(ListenMode.OFF, listen.mode)
        assertNull(listen.until)
        assertEquals(1, effects.listenStopped)
    }

    @Test
    fun theUsersStopClearsTheEnd() {
        listen.endsAt(60_000u)
        listen.set(ListenMode.OFF)
        assertNull(listen.until)
    }
}
