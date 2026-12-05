package org.guardedsleep.app.devsound

import java.util.concurrent.ArrayBlockingQueue
import java.util.concurrent.RejectedExecutionException
import java.util.concurrent.ThreadPoolExecutor
import java.util.concurrent.TimeUnit

/** Runs scoring and storing off the thread that collected the audio. */
interface Worker {
    /** False when the job was dropped because the queue is full. */
    fun submit(job: Runnable): Boolean

    fun close() = Unit
}

/** Tests: runs the job on the caller. */
object InlineWorker : Worker {
    override fun submit(job: Runnable): Boolean {
        job.run()
        return true
    }
}

/**
 * One background thread behind a queue of 2 that drops when full (D12): a slow scorer loses
 * periods, it never makes the caller wait.
 */
class QueueWorker(name: String) : Worker {
    private val pool =
        ThreadPoolExecutor(
            1,
            1,
            0L,
            TimeUnit.MILLISECONDS,
            ArrayBlockingQueue(QUEUE),
            { r ->
                Thread(r, name).apply {
                    isDaemon = true
                    priority = Thread.MIN_PRIORITY
                }
            },
        )

    override fun submit(job: Runnable): Boolean =
        try {
            pool.execute(job)
            true
        } catch (_: RejectedExecutionException) {
            false
        }

    override fun close() {
        pool.shutdownNow()
    }

    private companion object {
        const val QUEUE = 2
    }
}
