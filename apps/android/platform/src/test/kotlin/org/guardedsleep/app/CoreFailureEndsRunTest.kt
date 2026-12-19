package org.guardedsleep.app

import org.guardedsleep.app.fixtures.FakeMedia
import org.guardedsleep.app.fixtures.FakeNet
import org.guardedsleep.app.fixtures.FakeTransport
import org.guardedsleep.app.fixtures.ManualScheduler
import org.guardedsleep.app.link.ElapsedMs
import org.guardedsleep.app.link.HubSeat
import org.guardedsleep.app.link.LinkCore
import org.guardedsleep.app.link.LinkListener
import org.guardedsleep.app.link.LinkRunner
import org.guardedsleep.app.media.InboundAudioStats
import org.guardedsleep.app.pairing.PairingPayload
import org.guardedsleep.app.signaling.SignalingFactory
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.guardedsleep_core.LinkAction
import uniffi.guardedsleep_core.LinkEvent
import uniffi.guardedsleep_core.LinkInput
import uniffi.guardedsleep_core.LinkState
import uniffi.guardedsleep_core.LinkStatus
import uniffi.guardedsleep_core.Role
import uniffi.guardedsleep_core.defaultLinkConfig

/**
 * An unexpected exception from the core, or from a posted runner task, ends the run and tells the
 * user (`link-supervision` "A failing core ends the run loudly"): the core's state after it is
 * unknown, so the run never goes on silently with the UI still saying it monitors.
 */
class CoreFailureEndsRunTest {
    private class Recording : LinkListener {
        val statuses = mutableListOf<LinkStatus>()
        var tornDown = false

        override fun onStatus(status: LinkStatus, at: ElapsedMs) {
            statuses += status
        }

        override fun onEvent(event: LinkEvent, at: ElapsedMs) = Unit

        override fun onTick(at: ElapsedMs) = Unit

        override fun onMicLevel(rms: Double, at: ElapsedMs) = Unit

        override fun onRemoteLevel(rms: Double, at: ElapsedMs) = Unit

        override fun onTalkMicLevel(rms: Double, at: ElapsedMs) = Unit

        override fun onInboundStats(stats: InboundAudioStats, at: ElapsedMs) = Unit

        override fun onTornDown() {
            tornDown = true
        }
    }

    private class ThrowingCore : LinkCore {
        var closed = false

        override fun handle(nowMs: ULong, input: LinkInput): List<LinkAction> =
            throw IllegalStateException("core broke")

        override fun close() {
            closed = true
        }
    }

    private val scheduler = ManualScheduler()
    private val net = FakeNet(scheduler)
    private val listener = Recording()
    private val core = ThrowingCore()

    private fun runner(role: Role, seatCore: LinkCore = core) =
        LinkRunner(
            config =
                defaultLinkConfig(role, PairingPayload.b64(ByteArray(32) { 1 }), ByteArray(32)),
            signaling = SignalingFactory { _, l -> FakeTransport(net, l) },
            mediaFactory = { FakeMedia(net, baby = role == Role.BABY) },
            clock = scheduler,
            executor = scheduler.executor(),
            listener = listener,
            entropy = 0L,
            seat = HubSeat(seatCore, primary = true, link = 0),
        )

    private fun assertFailedAndEnded() {
        assertEquals(LinkState.FAILED_NEEDS_USER, listener.statuses.last().state)
        assertTrue("the run is torn down", listener.tornDown)
        assertTrue("the core is closed", core.closed)
    }

    // spec: link-supervision/a-core-exception-ends-the-run-as-a-failure
    @Test
    fun aCoreExceptionOnTheParentEndsTheRunAsAFailure() {
        runner(Role.PARENT).start()
        scheduler.runUntilIdle()
        assertFailedAndEnded()
    }

    @Test
    fun aCoreExceptionOnTheBabyEndsTheRunAsAFailure() {
        runner(Role.BABY).start()
        scheduler.runUntilIdle()
        assertFailedAndEnded()
    }

    // spec: link-supervision/a-runner-task-exception-ends-the-run-as-a-failure
    @Test
    fun aThrowingPostedTaskEndsTheRunAsAFailure() {
        val quiet =
            object : LinkCore {
                override fun handle(nowMs: ULong, input: LinkInput) = emptyList<LinkAction>()

                override fun close() = Unit
            }
        val r = runner(Role.PARENT, quiet)
        r.start()
        scheduler.runUntilIdle()
        assertTrue("a healthy start does not fail", listener.statuses.isEmpty())
        r.later(0) { throw IllegalStateException("task broke") }
        scheduler.runUntilIdle()
        assertEquals(LinkState.FAILED_NEEDS_USER, listener.statuses.last().state)
        assertTrue(listener.tornDown)
    }
}
