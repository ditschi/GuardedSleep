package org.guardedsleep.app.link

import java.util.concurrent.Executor
import java.util.concurrent.ExecutorService
import java.util.concurrent.Executors
import java.util.concurrent.RejectedExecutionException
import org.guardedsleep.app.media.AmbientMeasurer
import org.guardedsleep.app.media.AmbientResult

/**
 * Runs the room measurement (about a second) off the core thread. The frames go from the measurer
 * to [measure]'s callback and nowhere else: no log, no tap, no field.
 */
internal class AmbientWorker(
    private val measurer: AmbientMeasurer,
    /** Where the measurement runs; tests run it inline. */
    private val executor: (() -> Executor)?,
) {
    private var worker: Executor? = null

    /** Call on the core thread; [deliver] runs on the measuring thread with the answer. */
    fun measure(windowMs: Long, deliver: (AmbientResult) -> Unit) {
        val w = worker ?: newWorker().also { worker = it }
        try {
            w.execute {
                deliver(
                    runCatching { measurer.measure(windowMs) }
                        .getOrDefault(AmbientResult.Unavailable)
                )
            }
        } catch (_: RejectedExecutionException) {
            // Torn down meanwhile.
        }
    }

    fun close() {
        (worker as? ExecutorService)?.shutdownNow()
    }

    private fun newWorker(): Executor =
        executor?.invoke()
            ?: Executors.newSingleThreadExecutor { r ->
                Thread(r, "gs-ambient").apply { isDaemon = true }
            }
}
