package org.guardedsleep.app

import org.guardedsleep.app.config.AlertPolicy
import org.guardedsleep.app.link.ElapsedMs
import org.guardedsleep.app.link.ListenState
import org.guardedsleep.app.ui.model.ListenMode
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class ListenStateTest {
    private val effects = RecordingEffects()
    private val listen = ListenState(effects)

    @Test
    fun startsOff() {
        assertEquals(ListenMode.OFF, listen.mode)
        assertFalse(listen.listening)
    }

    @Test
    fun listenOnEndsAtTheCoreLimitAndTellsTheEngine() {
        listen.set(ListenMode.ON, ElapsedMs(1_000))
        assertTrue(listen.listening)
        listen.endAtLimit(ElapsedMs(1_000 + AlertPolicy.LISTEN_MAX_MS - 1))
        assertEquals(ListenMode.ON, listen.mode)
        listen.endAtLimit(ElapsedMs(1_000 + AlertPolicy.LISTEN_MAX_MS))
        assertEquals(ListenMode.OFF, listen.mode)
        assertEquals(1, effects.listenStopped)
    }

    @Test
    fun theCoreClosingTheListenStopsItOnlyWhenItRuns() {
        listen.onChanged(false)
        assertEquals(0, effects.listenStopped)
        listen.set(ListenMode.ON, ElapsedMs(0))
        listen.onChanged(true)
        assertEquals(ListenMode.ON, listen.mode)
        listen.onChanged(false)
        assertEquals(ListenMode.OFF, listen.mode)
        assertEquals(1, effects.listenStopped)
    }
}
