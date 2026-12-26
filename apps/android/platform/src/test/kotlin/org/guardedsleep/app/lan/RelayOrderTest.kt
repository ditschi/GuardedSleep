package org.guardedsleep.app.lan

import java.util.concurrent.CopyOnWriteArrayList
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.guardedsleep_core.LanRelayEffect

/**
 * The listener's threads reach one relay: what one call answers is delivered before the next call,
 * or a joiner could be left with an outdated `members` list.
 */
class RelayOrderTest {
    private val delivered = CopyOnWriteArrayList<String>()

    @Test
    fun aCallFromAnotherThreadWaitsForTheEffectsBeforeIt() {
        val delivering = CountDownLatch(1)
        val release = CountDownLatch(1)
        val order = RelayOrder { effect ->
            if (textOf(effect) == "join") {
                delivering.countDown()
                release.await(WAIT_S, TimeUnit.SECONDS)
            }
            delivered += textOf(effect)
        }
        val first = Thread { order.run { listOf(send("join")) } }.apply { start() }
        assertTrue(delivering.await(WAIT_S, TimeUnit.SECONDS))
        val second = Thread { order.run { listOf(send("leave")) } }.apply { start() }
        // Long enough for a second call that does not wait to get through.
        second.join(OVERTAKE_MS)
        release.countDown()
        first.join()
        second.join()
        assertEquals(listOf("join", "leave"), delivered.toList())
    }

    /** A connection the relay closes leaves at once, from inside the delivery. */
    @Test
    fun aCallFromInsideADeliveryComesAfterTheEffectsBeforeIt() {
        lateinit var order: RelayOrder
        order = RelayOrder { effect ->
            if (textOf(effect) == "close") order.run { listOf(send("members without it")) }
            delivered += textOf(effect)
        }
        order.run { listOf(send("close"), send("members with it")) }
        assertEquals(listOf("close", "members with it", "members without it"), delivered.toList())
    }

    private fun send(text: String) = LanRelayEffect.Send(1UL, text)

    private fun textOf(effect: LanRelayEffect) = (effect as LanRelayEffect.Send).text

    private companion object {
        const val WAIT_S = 3L
        const val OVERTAKE_MS = 500L
    }
}
