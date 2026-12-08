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

/** The runner asks the attempt for ICE statistics every 5 s on both roles (`quiet-link-no-rtp` 2.4). */
class IceStatsPollTest {
    private val scheduler = ManualScheduler()
    private val net = FakeNet(scheduler)

    private fun run(role: Role, baby: Boolean): LinkRunner =
        LinkRunner(
            config = defaultLinkConfig(role, PairingPayload.b64(ByteArray(32) { 1 }), ByteArray(32)),
            signaling = SignalingFactory { _, l -> FakeTransport(net, l) },
            mediaFactory = { FakeMedia(net, baby = baby) },
            clock = scheduler,
            executor = scheduler.executor(),
            listener = Silent,
            entropy = 0L,
        )

    @Test
    fun theParentPollsEveryFiveSeconds() {
        val runner = run(Role.PARENT, baby = false)
        runner.start()
        scheduler.advanceBy(11_000)
        assertEquals(2, net.iceStatsPolls)
        runner.abort()
        scheduler.runUntilIdle()
    }

    @Test
    fun theBabyPollsEveryFiveSecondsToo() {
        val runner = run(Role.BABY, baby = true)
        runner.start()
        scheduler.advanceBy(11_000)
        assertEquals(2, net.iceStatsPolls)
        runner.abort()
        scheduler.runUntilIdle()
    }

    private object Silent : LinkListener {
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
