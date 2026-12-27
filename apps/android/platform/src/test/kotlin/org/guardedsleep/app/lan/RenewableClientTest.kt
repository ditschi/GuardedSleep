package org.guardedsleep.app.lan

import java.util.concurrent.Executor
import java.util.concurrent.RejectedExecutionException
import org.junit.Assert.assertEquals
import org.junit.Test

/** The resolve queue against Android 10, where a hung resolve blocks its client for ever. */
class RenewableClientTest {
    /** A resolve of a "silent" name is never answered; later ones are refused as busy. */
    private inner class Android10Client {
        private var hung = false

        fun answerLate(answer: ResolveAnswer) {
            hung = false
            answer.resolved()
        }

        fun resolve(name: String, answer: ResolveAnswer) {
            asked.add(this)
            when {
                hung -> answer.failed(ResolveFailure.BUSY)
                name.startsWith("silent") -> {
                    hung = true
                    silent.add(answer)
                }
                answer.resolved() -> found.add(name)
            }
        }
    }

    private var created = 0
    private val asked = ArrayList<Android10Client>()
    private val silent = ArrayList<ResolveAnswer>()
    private val found = ArrayList<String>()
    private val timers = ArrayList<() -> Unit>()
    private val clients =
        RenewableClient(Android10Client(), Executor { it.run() }) {
            created++
            Android10Client()
        }
    private val queue =
        ResolveQueue<String>(
            FoundCaps(),
            { _, run ->
                timers.add(run)
                val cancel: () -> Unit = { timers.remove(run) }
                cancel
            },
            clients::renew,
        ) { name, answer ->
            clients.current.resolve(name, answer)
        }

    private fun runTimers() {
        while (timers.isNotEmpty()) timers.removeAt(0)()
    }

    // spec: offline-lan/unanswered-resolve
    @Test
    fun aSecondListenerIsStillFoundAfterAHungResolve() {
        queue.offer("silent")
        queue.offer("baby")
        runTimers()
        assertEquals(listOf("baby"), found)
    }

    @Test
    fun aNewBrowseDuringAHungResolveFindsTheListener() {
        queue.offer("silent")
        queue.clear()
        queue.offer("baby")
        runTimers()
        assertEquals(listOf("baby"), found)
        assertEquals(1, created)
    }

    @Test
    fun theClientsAreRenewedAtMostTheCappedNumberOfTimes() {
        repeat(RenewableClient.MAX_RENEWALS) { queue.offer("silent $it") }
        runTimers()
        queue.clear()
        queue.offer("silent again")
        runTimers()
        assertEquals(RenewableClient.MAX_RENEWALS, created)
        // At the cap the retries go on, with the known clients only.
        assertEquals(RenewableClient.MAX_RENEWALS + 1, asked.distinct().size)
    }

    @Test
    fun atTheCapTheKnownClientsAreGoneRoundAndNoNewOneIsMade() {
        var made = 0
        val numbered = RenewableClient(0, Executor { it.run() }) { ++made }
        repeat(RenewableClient.MAX_RENEWALS) { numbered.renew {} }
        val next =
            List(3) {
                numbered.renew {}
                numbered.current
            }
        assertEquals(listOf(0, 1, 2), next)
        assertEquals(RenewableClient.MAX_RENEWALS, made)
    }

    // Guard: only a late answer frees a client, and the round robin at the cap finds it again.
    @Test
    fun atTheCapAClientFreedByALateAnswerIsUsedAgain() {
        repeat(RenewableClient.MAX_RENEWALS + 1) { queue.offer("silent $it") }
        runTimers()
        val first = asked.first()
        first.answerLate(silent.first())
        queue.clear()
        queue.offer("baby")
        runTimers()
        assertEquals(listOf("baby"), found.filter { it == "baby" })
    }

    @Test
    fun theNewClientIsBuiltByTheExecutorAndOnlyOnceAtATime() {
        val jobs = ArrayList<Runnable>()
        var made = 0
        var done = 0
        val numbered = RenewableClient(0, Executor { jobs.add(it) }) { ++made }
        numbered.renew { done++ }
        numbered.renew { done++ }
        assertEquals(0, made)
        assertEquals(0, numbered.current)
        assertEquals(1, jobs.size)
        jobs.single().run()
        assertEquals(1, numbered.current)
        assertEquals(2, done)
    }

    @Test
    fun aBuildThatFailsKeepsTheOldClient() {
        var done = 0
        val failing = RenewableClient(0, Executor { it.run() }) { error("no service") }
        failing.renew { done++ }
        failing.renew { done++ }
        assertEquals(0, failing.current)
        assertEquals(2, done)
    }

    @Test
    fun aBuildThatCannotBeStartedDoesNotStopLaterOnes() {
        var broken = true
        var done = 0
        val builder = Executor {
            if (broken) throw RejectedExecutionException("no thread")
            it.run()
        }
        val client = RenewableClient(0, builder) { 1 }
        client.renew { done++ }
        assertEquals(0, client.current)
        assertEquals(1, done)
        broken = false
        client.renew { done++ }
        assertEquals(1, client.current)
        assertEquals(2, done)
    }

    @Test
    fun aLateFailureOfAGivenUpResolveRenewsNothing() {
        queue.offer("silent")
        runTimers()
        val before = created
        silent.first().failed(ResolveFailure.BUSY)
        assertEquals(before, created)
    }
}
