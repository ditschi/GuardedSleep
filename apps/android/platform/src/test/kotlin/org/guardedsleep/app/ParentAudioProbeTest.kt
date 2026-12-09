package org.guardedsleep.app

import org.guardedsleep.app.link.ParentAudioProbe
import org.junit.Assert.assertEquals
import org.junit.Test

class ParentAudioProbeTest {
    private var reads = 0
    private val read: ((Long?) -> Unit) -> Unit = { cb ->
        reads++
        cb(reads.toLong())
    }
    private val probe = ParentAudioProbe(emit = {})

    private fun tickAt(ms: Long) = probe.poll(read, ms, post = { it() })

    @Test
    fun readsTheStatsAtMostEvery250MsOnTheAudioTick() {
        // 100 ms audio ticks over one second: a full getStats each tick would starve the
        // stats path the parent's DTLS fingerprint report waits on.
        for (t in 0L..1_000L step 100L) tickAt(t)
        assertEquals(4, reads) // 0, 300, 600, 900
    }

    @Test
    fun noSecondReadStartsWhileOneIsRunning() {
        probe.poll({ _ -> reads++ }, 0L, post = { it() }) // never answers
        tickAt(1_000L)
        assertEquals(1, reads)
    }
}
