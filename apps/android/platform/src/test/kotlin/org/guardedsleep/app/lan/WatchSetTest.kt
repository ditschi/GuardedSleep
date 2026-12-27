package org.guardedsleep.app.lan

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** The registrations of API 34, which report a failure and otherwise listen until they answer. */
class WatchSetTest {
    private var now = 0L
    private val timers = ArrayList<Pair<Long, () -> Unit>>()
    private val registered = ArrayList<WatchEvents>()
    private val unregistered = ArrayList<Int>()
    private var throwing = false
    private val watches =
        WatchSet<String>({ ms, run ->
            val timer = now + ms to run
            timers.add(timer)
            val cancel: () -> Unit = { timers.remove(timer) }
            cancel
        }) { _, events ->
            registered.add(events)
            if (throwing) error("too many listeners")
            val number = registered.size
            val unregister: () -> Unit = { unregistered.add(number) }
            unregister
        }

    private fun advance(ms: Long) {
        val end = now + ms
        while (true) {
            val due = timers.filter { it.first <= end }.minByOrNull { it.first } ?: break
            timers.remove(due)
            now = due.first
            due.second()
        }
        now = end
    }

    // spec: offline-lan/unanswered-resolve
    @Test
    fun aRegistrationListensWithoutATimeoutAndReportsWhenItAnswers() {
        watches.watch("silent")
        watches.watch("baby")
        assertEquals(2, registered.size)
        assertTrue(timers.isEmpty())
        advance(3_600_000)
        assertTrue(registered[0].answered())
        assertEquals(listOf(1), unregistered)
        assertFalse(registered[0].answered())
    }

    @Test
    fun aFailedRegistrationIsRetriedAfterADelayABoundedNumberOfTimes() {
        watches.watch("a")
        repeat(ResolveQueue.MAX_ATTEMPTS) {
            registered.last().failed()
            val before = registered.size
            advance(ResolveQueue.RETRY_DELAY_MS - 1)
            assertEquals(before, registered.size)
            advance(1)
        }
        assertEquals(ResolveQueue.MAX_ATTEMPTS, registered.size)
        assertTrue(timers.isEmpty())
    }

    @Test
    fun aRegistrationThatThrowsIsRetriedTheSameWay() {
        throwing = true
        watches.watch("a")
        advance(ResolveQueue.RETRY_DELAY_MS * 10)
        assertEquals(ResolveQueue.MAX_ATTEMPTS, registered.size)
    }

    @Test
    fun aStaleFailureDoesNotRetryTwice() {
        watches.watch("a")
        registered[0].failed()
        registered[0].failed()
        advance(ResolveQueue.RETRY_DELAY_MS)
        registered[0].failed()
        advance(ResolveQueue.RETRY_DELAY_MS * 10)
        assertEquals(2, registered.size)
    }

    @Test
    fun clearUnregistersCancelsTheRetryAndSilencesEarlierAnswers() {
        watches.watch("listening")
        watches.watch("failing")
        registered[1].failed()
        watches.clear()
        assertEquals(listOf(1), unregistered)
        assertTrue(timers.isEmpty())
        assertFalse(registered[0].answered())
        registered[0].failed()
        advance(ResolveQueue.RETRY_DELAY_MS * 10)
        assertEquals(2, registered.size)
    }
}
