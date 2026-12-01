package org.guardedsleep.app.fixtures

import java.util.PriorityQueue
import java.util.concurrent.AbstractExecutorService
import java.util.concurrent.Callable
import java.util.concurrent.Delayed
import java.util.concurrent.RejectedExecutionException
import java.util.concurrent.ScheduledExecutorService
import java.util.concurrent.ScheduledFuture
import java.util.concurrent.TimeUnit
import org.guardedsleep.app.link.Clock

/**
 * Virtual time for the journey tests: one queue and one clock for everything that would otherwise
 * run on a thread or sleep (the core, the relay fake, the TURN and device-check writers). Nothing
 * runs until the test thread calls [advanceBy] or [runUntilIdle], so a run is deterministic and a
 * 60 s link loss costs no wall time.
 *
 * [executor] hands out one [ScheduledExecutorService] view per owner (each `LinkRunner` shuts its
 * own down at teardown without touching the others); all views share this queue and clock.
 * Exceptions thrown by a task are collected and rethrown as an [AssertionError] when the step ends
 * (a thread pool would only print them).
 */
class ManualScheduler(startElapsedMs: Long = 1_000, startWallMs: Long = 1_700_000_000_000) : Clock {
    private var nowMs = startElapsedMs
    private val wallOffsetMs = startWallMs - startElapsedMs
    private var seq = 0L
    private val queue = PriorityQueue<Job>(compareBy<Job>({ it.dueMs }, { it.seq }))
    private val failures = mutableListOf<Throwable>()

    override fun elapsedMs() = nowMs

    override fun wallMs() = nowMs + wallOffsetMs

    /** A fresh executor view; shutting it down cancels its periodic jobs only. */
    fun executor(): ScheduledExecutorService = View()

    /** Runs [block] at the current time, after the tasks already due. */
    fun post(block: () -> Unit) {
        enqueue(Timing(0), null, Task(runnable = block))
    }

    /** Runs everything due now (and whatever it adds for now), not the future. */
    fun runUntilIdle() {
        drain(nowMs)
        rethrow()
    }

    /** Moves time forward by [ms], running every job in due order on the way. */
    fun advanceBy(ms: Long) {
        require(ms >= 0)
        val target = nowMs + ms
        drain(target)
        nowMs = target
        rethrow()
    }

    /** Steps by [stepMs] until [cond] holds, at most [timeoutMs] of virtual time. */
    fun runUntil(what: String, timeoutMs: Long = 15_000, stepMs: Long = 25, cond: () -> Boolean) {
        runUntilIdle()
        var waited = 0L
        while (!cond()) {
            if (waited >= timeoutMs) throw AssertionError("timeout waiting for $what")
            advanceBy(stepMs)
            waited += stepMs
        }
    }

    private fun drain(untilMs: Long) {
        var guard = 0
        while (true) {
            val job = queue.peek() ?: break
            if (job.dueMs > untilMs) break
            queue.poll()
            if (job.cancelled) continue
            if (job.dueMs > nowMs) nowMs = job.dueMs
            check(++guard < MAX_JOBS_PER_STEP) { "runaway task loop in the scheduler" }
            try {
                job.run()
            } catch (t: Throwable) {
                failures += t
            }
            val period = job.periodMs
            if (period != null && repeats(job)) {
                job.dueMs = nowMs + period
                job.seq = seq++
                queue.add(job)
            }
        }
    }

    private fun repeats(job: Job): Boolean = !job.cancelled && !job.owner.isShutdown()

    private fun rethrow() {
        if (failures.isEmpty()) return
        val first = failures.first()
        failures.clear()
        throw AssertionError("a scheduled task failed: $first", first)
    }

    /** When a job first runs and, for a periodic one, how often it repeats. */
    private class Timing(val delayMs: Long, val periodMs: Long? = null)

    /** What a job runs: a callable (its value is the result) or a plain block. */
    private class Task(val callable: Callable<Any?>? = null, val runnable: (() -> Unit)? = null)

    private fun enqueue(timing: Timing, owner: View?, task: Task): Job {
        val job =
            Job(
                nowMs + timing.delayMs.coerceAtLeast(0),
                seq++,
                timing.periodMs,
                owner ?: View(),
                task,
            )
        queue.add(job)
        return job
    }

    private inner class Job(
        var dueMs: Long,
        var seq: Long,
        val periodMs: Long?,
        val owner: View,
        private val task: Task,
    ) : ScheduledFuture<Any?> {
        @Volatile var cancelled = false
        private var done = false
        private var result: Any? = null

        fun run() {
            result = task.callable?.call() ?: task.runnable?.invoke()
            if (periodMs == null) done = true
        }

        override fun getDelay(unit: TimeUnit) = unit.convert(dueMs - nowMs, TimeUnit.MILLISECONDS)

        override fun compareTo(other: Delayed) =
            getDelay(TimeUnit.MILLISECONDS).compareTo(other.getDelay(TimeUnit.MILLISECONDS))

        override fun cancel(mayInterruptIfRunning: Boolean): Boolean {
            val was = cancelled || done
            cancelled = true
            return !was
        }

        override fun isCancelled() = cancelled

        override fun isDone() = cancelled || done

        // Nothing blocks on a result in the tests: a value exists once the job ran.
        override fun get(): Any? {
            check(done) { "the job has not run; advance the scheduler" }
            return result
        }

        override fun get(timeout: Long, unit: TimeUnit) = get()
    }

    private inner class View : AbstractExecutorService(), ScheduledExecutorService {
        @Volatile private var down = false

        private fun reject() {
            if (down) throw RejectedExecutionException("executor view is shut down")
        }

        override fun execute(command: Runnable) {
            reject()
            enqueue(Timing(0), this, Task(runnable = { command.run() }))
        }

        override fun schedule(command: Runnable, delay: Long, unit: TimeUnit): ScheduledFuture<*> {
            reject()
            return enqueue(Timing(unit.toMillis(delay)), this, Task(runnable = { command.run() }))
        }

        override fun <V : Any?> schedule(
            callable: Callable<V>,
            delay: Long,
            unit: TimeUnit,
        ): ScheduledFuture<V> {
            reject()
            @Suppress("UNCHECKED_CAST")
            return enqueue(Timing(unit.toMillis(delay)), this, Task(callable as Callable<Any?>))
                as ScheduledFuture<V>
        }

        override fun scheduleAtFixedRate(
            command: Runnable,
            initialDelay: Long,
            period: Long,
            unit: TimeUnit,
        ): ScheduledFuture<*> = scheduleWithFixedDelay(command, initialDelay, period, unit)

        override fun scheduleWithFixedDelay(
            command: Runnable,
            initialDelay: Long,
            delay: Long,
            unit: TimeUnit,
        ): ScheduledFuture<*> {
            reject()
            return enqueue(
                Timing(unit.toMillis(initialDelay), unit.toMillis(delay)),
                this,
                Task(runnable = { command.run() }),
            )
        }

        override fun shutdown() {
            down = true
        }

        override fun shutdownNow(): MutableList<Runnable> {
            down = true
            queue.filter { it.owner === this }.forEach { it.cancel(false) }
            return mutableListOf()
        }

        override fun isShutdown() = down

        override fun isTerminated() = down && queue.none { it.owner === this && !it.isDone }

        override fun awaitTermination(timeout: Long, unit: TimeUnit) = isTerminated
    }

    private companion object {
        const val MAX_JOBS_PER_STEP = 1_000_000
    }
}
