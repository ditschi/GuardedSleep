package org.guardedsleep.app

import org.guardedsleep.app.fixtures.FakeMedia
import org.guardedsleep.app.fixtures.FakeNet
import org.guardedsleep.app.fixtures.FakeTransport
import org.guardedsleep.app.fixtures.ManualScheduler
import org.guardedsleep.app.link.ElapsedMs
import org.guardedsleep.app.link.LinkListener
import org.guardedsleep.app.link.LinkRunner
import org.guardedsleep.app.media.InboundAudioStats
import org.guardedsleep.app.pairing.PairingPayload
import org.guardedsleep.app.signaling.SignalingFactory
import org.junit.Assert.assertEquals
import org.junit.Test
import uniffi.guardedsleep_core.LinkEvent
import uniffi.guardedsleep_core.LinkStatus
import uniffi.guardedsleep_core.Role
import uniffi.guardedsleep_core.defaultLinkConfig

/** The engine side of the one mute state (`rework-noise-alerting` 5.6, field defects D and E). */
class EngineMuteTest {
    private val scheduler = ManualScheduler()
    private val net = FakeNet(scheduler)

    private fun parentRunner(): LinkRunner =
        LinkRunner(
            config =
                defaultLinkConfig(
                    Role.PARENT,
                    PairingPayload.b64(ByteArray(32) { 1 }),
                    ByteArray(32),
                ),
            signaling = SignalingFactory { _, l -> FakeTransport(net, l) },
            mediaFactory = { FakeMedia(net, baby = false) },
            clock = scheduler,
            executor = scheduler.executor(),
            listener = SilentListener,
            entropy = 0L,
        )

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

    private object SilentListener : LinkListener {
        override fun onStatus(status: LinkStatus, at: ElapsedMs) = Unit

        override fun onEvent(event: LinkEvent, at: ElapsedMs) = Unit

        override fun onTick(at: ElapsedMs) = Unit

        override fun onMicLevel(rms: Double, at: ElapsedMs) = Unit

        override fun onRemoteLevel(rms: Double, at: ElapsedMs) = Unit

        override fun onTalkMicLevel(rms: Double, at: ElapsedMs) = Unit

        override fun onInboundStats(stats: InboundAudioStats, at: ElapsedMs) = Unit

        override fun onTornDown() = Unit
    }
}
