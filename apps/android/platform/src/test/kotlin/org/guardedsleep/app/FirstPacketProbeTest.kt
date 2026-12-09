package org.guardedsleep.app

import org.guardedsleep.app.media.libwebrtc.FirstPacketProbe
import org.junit.Assert.assertEquals
import org.junit.Test

class FirstPacketProbeTest {
    private var clock = 1_000L
    private var packets = 7L
    private val pending = ArrayDeque<() -> Unit>()
    private val afters = mutableListOf<Long>()
    private var polls = 0

    private fun probe(closed: () -> Boolean = { false }) =
        FirstPacketProbe(
            readPackets = { cb ->
                polls++
                cb(packets)
            },
            isClosed = closed,
            schedule = { _, task -> pending += task },
            now = { clock },
            onFirst = { afters += it },
        )

    private fun tick(ms: Long = 30L) {
        clock += ms
        pending.removeFirstOrNull()?.invoke()
    }

    @Test
    fun reportsTheDelayOfTheFirstGrowthAfterTheBaseline() {
        probe().start(gateAtMs = 1_000L)
        tick()
        packets = 9L
        tick()
        assertEquals(listOf(60L), afters)
    }

    @Test
    fun givesUpAfterTheWindow() {
        probe().start(gateAtMs = 1_000L)
        clock += FirstPacketProbe.WINDOW_MS + 1
        packets = 99L
        tick(0)
        assertEquals(emptyList<Long>(), afters)
        assertEquals(1, polls)
    }

    @Test
    fun aNewerOpeningReplacesARunningProbe() {
        val p = probe()
        p.start(gateAtMs = 1_000L)
        p.start(gateAtMs = 1_000L)
        packets = 8L
        tick()
        tick()
        assertEquals(listOf(60L), afters)
    }

    @Test
    fun aClosedPeerPollsNothing() {
        probe(closed = { true }).start(gateAtMs = 1_000L)
        assertEquals(0, polls)
    }
}
