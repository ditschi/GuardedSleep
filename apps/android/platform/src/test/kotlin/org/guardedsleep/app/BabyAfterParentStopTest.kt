package org.guardedsleep.app

import org.guardedsleep.app.ui.model.LinkPhase
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** `link-supervision` "Baby waits after a parent stop" (task 6.10). */
class BabyAfterParentStopTest : LinkHarness() {
    @Test
    fun peerStoppedKeepsCaptureRunningAndStartsNoStopTimer() {
        val (baby, _) = pairedThenParentStopped()
        scheduler.advanceBy(30 * 60_000L) // far beyond any grace or absence timer
        val b = baby.controller
        assertTrue("the baby still monitors", b.app.value.monitoring)
        assertEquals(LinkPhase.PEER_STOPPED, b.baby.value.link.phase)
        val babyMedia = net.medias.filter { it.baby }
        assertTrue("a baby media engine ran", babyMedia.isNotEmpty())
        assertFalse(
            "the microphone was never switched off: ${babyMedia.map { it.mic }}",
            babyMedia.any { false in it.mic },
        )
    }

    @Test
    fun aParentRestartAfterADeliberateStopConnectsWithoutBabyInput() {
        val (baby, parent) = pairedThenParentStopped()
        scheduler.advanceBy(10 * 60_000L)
        parent.controller.startMonitoring()
        await("both connected again") {
            parent.controller.parent.value.link.phase == LinkPhase.CONNECTED &&
                baby.controller.baby.value.link.phase == LinkPhase.CONNECTED
        }
    }
}
