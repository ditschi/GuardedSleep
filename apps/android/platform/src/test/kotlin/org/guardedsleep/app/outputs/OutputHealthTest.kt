package org.guardedsleep.app.outputs

import org.guardedsleep.app.fixtures.FakeOutputSender
import org.guardedsleep.app.fixtures.ManualScheduler
import org.guardedsleep.app.ui.model.ReadinessIssue
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

/** What failed deliveries leave behind for the Smart home screen and the readiness list. */
class OutputHealthTest {
    private val clock = ManualScheduler()
    private val sender = FakeOutputSender(clock)
    private val health = OutputHealth()
    private val delivery = OutputDelivery(sender, clock.executor(), clock, health = health)
    private val destination = OutputDestination("http://192.168.1.20:8123/api/webhook/gs")

    private fun giveUp() {
        sender.outcome = SendOutcome.Failed(FailureReason.NotReachable)
        delivery.configure(destination)
        delivery.offer("e")
        clock.advanceBy(60_000)
    }

    @Test
    fun anEventGivenUpAfterThreeTriesIsRememberedAtTheThirdTry() {
        giveUp()
        assertEquals(3, sender.tries.size)
        assertEquals(clock.wallMs() - 60_000 + 15_000, health.lastFailureWallMs)
    }

    @Test
    fun aFailingTestEventDoesNotSetTheHint() {
        sender.outcome = SendOutcome.Failed(FailureReason.NotReachable)
        delivery.configure(destination)
        delivery.sendTest()
        assertNull(health.lastFailureWallMs)
    }

    @Test
    fun aDeliveredTryClearsIt() {
        giveUp()
        sender.outcome = SendOutcome.Delivered
        delivery.offer("later")
        clock.advanceBy(1)
        assertNull(health.lastFailureWallMs)
    }

    @Test
    fun aDeliveredTestEventClearsIt() {
        giveUp()
        sender.outcome = SendOutcome.Delivered
        delivery.sendTest()
        assertNull(health.lastFailureWallMs)
    }

    @Test
    fun aNewDestinationStartsClean() {
        giveUp()
        delivery.configure(OutputDestination("http://192.168.1.30:8123/api/webhook/gs"))
        assertNull(health.lastFailureWallMs)
    }

    @Test
    fun oneOutputDeliveringDoesNotClearTheOthersFailure() {
        health.failed("webhook", 100)
        health.failed("mqtt", 200)
        health.delivered("mqtt")
        assertEquals(100L, health.lastFailureWallMs)
    }

    @Test
    fun theEarliestFailureOfAnOutputIsKept() {
        health.failed("webhook", 100)
        health.failed("webhook", 300)
        assertEquals(100L, health.lastFailureWallMs)
    }

    @Test
    fun theListenerHearsOnlyRealChanges() {
        var heard = 0
        health.onChange { heard++ }
        health.delivered("webhook")
        health.failed("webhook", 1)
        health.failed("webhook", 2)
        health.delivered("webhook")
        assertEquals(2, heard)
    }

    @Test
    fun theReadinessListEndsWithTheFailedOutputHint() {
        val base = { listOf(ReadinessIssue.NEVER_TESTED) }
        val readiness = OutputHealthReadiness({ base() }, health)
        assertEquals(listOf(ReadinessIssue.NEVER_TESTED), readiness.check())
        health.failed("webhook", 1)
        assertEquals(
            listOf(ReadinessIssue.NEVER_TESTED, ReadinessIssue.OUTPUT_DELIVERY_FAILED),
            readiness.check(),
        )
    }
}
