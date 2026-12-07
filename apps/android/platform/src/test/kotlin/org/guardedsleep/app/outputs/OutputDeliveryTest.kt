package org.guardedsleep.app.outputs

import org.guardedsleep.app.fixtures.FakeOutputSender
import org.guardedsleep.app.fixtures.ManualScheduler
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** The bounded delivery queue of one output (design D6), on a virtual clock and a fake sender. */
class OutputDeliveryTest {
    private val clock = ManualScheduler()
    private val sender = FakeOutputSender(clock)
    private val delivery = OutputDelivery(sender, clock.executor(), clock)
    private val old = OutputDestination("http://192.168.1.20:8123/api/webhook/gs")
    private val new = OutputDestination("http://192.168.1.30:8123/api/webhook/gs")

    private fun pass(ms: Long) = clock.advanceBy(ms)

    // spec: alert-outputs/long-outage-fills-the-queue-failure
    @Test
    fun twoHundredEventsKeepOnlyTheFiftyNewestOfADownWebhook() {
        sender.outcome = SendOutcome.Failed(FailureReason.NotReachable)
        delivery.configure(old)
        // All 200 arise at one instant, as in a long night of steps while the webhook is down.
        repeat(200) { delivery.offer("e$it") }
        pass(60_000)
        val bodies = sender.tries.map { it.body }.toSet()
        assertEquals(
            "only the 50 newest events are ever tried",
            (150..199).map { "e$it" }.toSet(),
            bodies,
        )
    }

    // spec: alert-outputs/destination-edited-while-events-are-queued-failure
    @Test
    fun anEditDropsTheQueuedEventsAndOnlyLaterEventsGoToTheNewAddress() {
        sender.outcome = SendOutcome.Failed(FailureReason.NotReachable)
        delivery.configure(old)
        repeat(5) { delivery.offer("queued$it") }
        pass(5_000)
        assertEquals("the queue is live: each event is retried at 5 s", 10, sender.tries.size)
        delivery.configure(new)
        pass(60_000)
        assertEquals("the edit dropped the 5 events: no further try", 10, sender.tries.size)
        assertTrue(sender.tries.all { it.destination == old })
        delivery.offer("later")
        pass(1)
        val last = sender.tries.last()
        assertEquals("later", last.body)
        assertEquals(new, last.destination)
    }

    // spec: alert-outputs/destination-edited-while-events-are-queued-failure
    @Test
    fun stoppingMonitoringDropsTheQueueToo() {
        sender.outcome = SendOutcome.Failed(FailureReason.NotReachable)
        delivery.configure(old)
        delivery.offer("e")
        pass(5_000)
        assertEquals("the queue is live: the event is retried at 5 s", 2, sender.tries.size)
        delivery.stop()
        pass(60_000)
        assertEquals("no retry after stop", 2, sender.tries.size)
    }

    // spec: alert-outputs/test-event-reports-the-result
    @Test
    fun theTestEventReportsEachFailureClassAndTriesOnlyOnce() {
        delivery.configure(old)
        val classes =
            listOf(
                FailureReason.NotReachable,
                FailureReason.NotLocalNotEncrypted,
                FailureReason.CertificateError,
                FailureReason.Rejected(401),
            )
        for (reason in classes) {
            sender.outcome = SendOutcome.Failed(reason)
            assertEquals(SendOutcome.Failed(reason), delivery.sendTest())
        }
        sender.outcome = SendOutcome.Delivered
        assertEquals(SendOutcome.Delivered, delivery.sendTest())
        pass(60_000)
        assertEquals("one try each, no retry", 5, sender.tries.size)
    }
}
