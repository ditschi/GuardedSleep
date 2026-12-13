package org.guardedsleep.app

import org.guardedsleep.app.fixtures.FakeNet
import org.guardedsleep.app.fixtures.ManualScheduler
import org.junit.Assert.assertEquals
import org.junit.Test

/** The engine side of the one mute state (`rework-noise-alerting` 5.6, field defects D and E). */
class EngineMuteTest {
    private val scheduler = ManualScheduler()
    private val net = FakeNet(scheduler)

    private fun parentRunner() = parentRunner(scheduler, net)

    @Test
    fun theEngineStartsMuted() {
        val runner = parentRunner()
        runner.start()
        scheduler.runUntilIdle()
        val engine = net.medias.single()
        runner.abort()
        scheduler.runUntilIdle()
        assertEquals("the first mute call is the start state", true, engine.muteCalls.firstOrNull())
    }

    @Test
    fun aMuteSetBeforeMediaExistsIsAppliedOnCreation() {
        val runner = parentRunner()
        runner.media { it.setPlaybackMuted(false) }
        runner.media { it.setPlaybackGainPct(55) }
        runner.start()
        scheduler.runUntilIdle()
        val engine = net.medias.single()
        runner.abort()
        scheduler.runUntilIdle()
        assertEquals(false, engine.muteCalls.lastOrNull())
        assertEquals(listOf(false to 55), net.gainCalls.toList())
    }
}
