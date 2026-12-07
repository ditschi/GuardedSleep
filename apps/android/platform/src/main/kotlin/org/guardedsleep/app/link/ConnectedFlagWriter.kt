package org.guardedsleep.app.link

import java.util.concurrent.Executor
import java.util.concurrent.RejectedExecutionException

/**
 * Writes the core's connected-since-start flag (`LinkAction.PersistConnected`) on [io], never on
 * the core thread. One attempt per call; the runner owns the retry schedule ([RETRY_DELAYS_MS]), so
 * the whole write stays within [GIVE_UP_AFTER_MS] (`quiet-until-first-connection` design 1).
 */
class ConnectedFlagWriter(private val io: Executor, private val write: () -> Boolean) {
    /** Runs [write] once; [onResult] gets true when it is durable. Called on [io]'s thread. */
    fun attempt(onResult: (Boolean) -> Unit) {
        try {
            io.execute { onResult(runCatching(write).getOrDefault(false)) }
        } catch (_: RejectedExecutionException) {
            onResult(false)
        }
    }

    companion object {
        /** Waits before the second and the third try (3 tries in all). */
        val RETRY_DELAYS_MS = longArrayOf(1_000L, 3_000L)

        /**
         * The writer gives up (log line, "Connected" still shown) after this long at the latest.
         */
        const val GIVE_UP_AFTER_MS = 10_000L
    }
}
