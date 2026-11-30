package org.guardedsleep.app

import java.util.concurrent.Executors
import org.guardedsleep.app.fixtures.RecordingSink
import org.guardedsleep.app.link.ElapsedMs
import org.guardedsleep.app.link.LinkListener
import org.guardedsleep.app.link.LinkRunner
import org.guardedsleep.app.link.ParentModel
import org.guardedsleep.app.media.InboundAudioStats
import org.guardedsleep.app.pairing.PairingPayload
import org.guardedsleep.app.signaling.SignalingFactory
import org.junit.Assert.assertEquals
import org.junit.Test
import uniffi.guardedsleep_core.LinkAction
import uniffi.guardedsleep_core.LinkEvent
import uniffi.guardedsleep_core.LinkStatus
import uniffi.guardedsleep_core.Role
import uniffi.guardedsleep_core.defaultLinkConfig

/**
 * A core variant without a handler would be ignored silently (the handlers are tables, not an
 * exhaustive `when`), so these tests compare the handled variants with the ones the core defines.
 */
class DispatchCoverageTest {
    private fun <T : Any> variantsOf(base: Class<T>): Set<Class<out T>> =
        base.declaredClasses
            .filter { base.isAssignableFrom(it) && it != base }
            .map {
                @Suppress("UNCHECKED_CAST") (it as Class<out T>)
            }
            .toSet()

    @Test
    fun parentModelHandlesEveryCoreEvent() {
        val model = ParentModel(FakeClock(), RecordingSink(), RecordingEffects()) { 0.12 }
        assertEquals(variantsOf(LinkEvent::class.java), model.eventTable.handled)
    }

    @Test
    fun linkRunnerHandlesEveryCoreAction() {
        val executor = Executors.newSingleThreadScheduledExecutor()
        try {
            val psk = PairingPayload.b64(ByteArray(32) { 1 })
            val runner =
                LinkRunner(
                    config = defaultLinkConfig(Role.BABY, psk, ByteArray(32)),
                    signaling = SignalingFactory { _, _ -> error("never opened") },
                    mediaFactory = { error("never created") },
                    clock = FakeClock(),
                    executor = executor,
                    listener = SilentListener,
                    entropy = 0L,
                )
            assertEquals(variantsOf(LinkAction::class.java), runner.actionTable.handled)
        } finally {
            executor.shutdownNow()
        }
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
