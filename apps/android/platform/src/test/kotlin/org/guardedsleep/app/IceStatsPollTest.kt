package org.guardedsleep.app

import org.junit.Assert.assertEquals
import org.junit.Test

/**
 * The runner asks the attempt for ICE statistics every 5 s on both roles (`quiet-link-no-rtp` 2.4).
 */
class IceStatsPollTest : LinkHarness() {
    @Test
    fun bothRolesPollEveryFiveSeconds() {
        pair()
        val before = net.iceStatsPolls.get()
        scheduler.advanceBy(10_000)
        // Two attempts (baby and parent), two polls each.
        assertEquals(4, net.iceStatsPolls.get() - before)
    }
}
