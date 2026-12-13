package org.guardedsleep.app

import java.io.File
import org.guardedsleep.app.fixtures.PairingSlotsAt
import org.guardedsleep.app.fixtures.rolePairings
import org.guardedsleep.app.link.Run
import org.guardedsleep.app.link.RunSlot
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.Role
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertSame
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/** The run slot: one current run, swapped out once, and a stale run never empties it. */
class RunSlotTest {
    @get:Rule val tmp = TemporaryFolder()

    private fun run(id: Int, dir: File): Run {
        val pairings = rolePairings(PairingSlotsAt(dir, Role.PARENT))
        return Run(id, Role.PARENT, ConnectionId("1"), null, true, pairings)
    }

    @Test
    fun idsCount() {
        val slot = RunSlot()
        assertEquals(listOf(1, 2, 3), List(3) { slot.nextId() })
    }

    @Test
    fun swapOutReturnsTheRunOnce() {
        val slot = RunSlot()
        val r = run(1, tmp.newFolder())
        slot.set(r)
        assertSame(r, slot.swapOut())
        assertNull(slot.current)
        assertNull(slot.swapOut())
    }

    @Test
    fun takeIfCurrentOnlyTakesTheCurrentRun() {
        val slot = RunSlot()
        val old = run(1, tmp.newFolder())
        val now = run(2, tmp.newFolder())
        slot.set(now)
        assertFalse(slot.takeIfCurrent(old))
        assertSame(now, slot.current)
        assertTrue(slot.takeIfCurrent(now))
        assertNull(slot.current)
    }
}
