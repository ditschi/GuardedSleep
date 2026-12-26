package org.guardedsleep.app.lan

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** The serial resolve queue against a system that answers late, never or with a failure. */
class ResolveQueueTest {
    private var now = 0L
    private val timers = ArrayList<Pair<Long, () -> Unit>>()
    private val started = ArrayList<String>()
    private val answers = ArrayList<ResolveAnswer>()
    private var stuck = 0
    private val queue =
        ResolveQueue<String>(
            FoundCaps(),
            { ms, run -> delayed(ms, run) },
            { stuck++ },
        ) { name, answer ->
            started.add(name)
            answers.add(answer)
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
    fun anUnansweredResolveIsGivenUpAndTheNextOneStarts() {
        queue.offer("silent")
        queue.offer("baby")
        advance(ResolveQueue.TIMEOUT_MS - 1)
        assertEquals(listOf("silent"), started)
        advance(1)
        assertEquals(listOf("silent", "baby"), started)
    }

    @Test
    fun aLateFailureNeitherFreesNorDelaysTheFollowingResolve() {
        listOf("a", "b", "c").forEach(queue::offer)
        advance(ResolveQueue.TIMEOUT_MS)
        answers[0].failed()
        assertEquals(listOf("a", "b"), started)
        assertTrue(answers[1].resolved())
        assertEquals(listOf("a", "b", "c"), started)
    }

    @Test
    fun aLateSuccessIsReportedOnceAndKeepsTheSlotOfTheFollowingResolve() {
        listOf("a", "b", "c").forEach(queue::offer)
        advance(ResolveQueue.TIMEOUT_MS)
        assertTrue(answers[0].resolved())
        assertFalse(answers[0].resolved())
        assertEquals(listOf("a", "b"), started)
        answers[1].resolved()
        answers[2].resolved()
        // "a" has answered, so its retry is dropped.
        assertEquals(listOf("a", "b", "c"), started)
    }

    @Test
    fun aRetryAfterALateSuccessReportsNothing() {
        queue.offer("a")
        advance(ResolveQueue.TIMEOUT_MS)
        queue.offer("b")
        assertTrue(answers[0].resolved())
        assertFalse(answers[1].resolved())
        assertEquals(listOf("a", "a", "b"), started)
        assertEquals(1, stuck)
    }

    // spec: offline-lan/unanswered-resolve
    @Test
    fun anUnansweredNameIsTriedABoundedNumberOfTimes() {
        queue.offer("a")
        advance(ResolveQueue.TIMEOUT_MS * 10)
        assertEquals(List(ResolveQueue.MAX_ATTEMPTS) { "a" }, started)
        assertTrue(timers.isEmpty())
    }

    @Test
    fun aFailedResolveIsRetriedAfterADelayAndThenDropped() {
        queue.offer("a")
        repeat(ResolveQueue.MAX_ATTEMPTS) {
            answers.last().failed()
            val before = started.size
            advance(ResolveQueue.RETRY_DELAY_MS - 1)
            assertEquals(before, started.size)
            advance(1)
        }
        assertEquals(List(ResolveQueue.MAX_ATTEMPTS) { "a" }, started)
        assertTrue(timers.isEmpty())
    }

    @Test
    fun aRefusedCallIsRetriedAfterADelayWithoutSpinning() {
        var calls = 0
        val busy =
            ResolveQueue<String>(FoundCaps(), { ms, run -> delayed(ms, run) }) { _, _ ->
                calls++
                error("already active")
            }
        busy.offer("a")
        assertEquals(1, calls)
        advance(ResolveQueue.RETRY_DELAY_MS * 10)
        assertEquals(ResolveQueue.MAX_ATTEMPTS, calls)
    }

    private fun delayed(ms: Long, run: () -> Unit): () -> Unit {
        val timer = now + ms to run
        timers.add(timer)
        return { timers.remove(timer) }
    }

    @Test
    fun clearCancelsTheTimersAndSilencesEarlierAnswers() {
        queue.offer("a")
        queue.offer("b")
        queue.clear()
        assertTrue(timers.isEmpty())
        assertFalse(answers[0].resolved())
        answers[0].failed()
        queue.offer("c")
        assertEquals(listOf("a", "c"), started)
    }

    @Test
    fun clearCancelsAPendingRetry() {
        queue.offer("a")
        answers[0].failed()
        queue.clear()
        assertTrue(timers.isEmpty())
    }
}
