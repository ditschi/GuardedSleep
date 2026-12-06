package org.guardedsleep.app.link

import java.util.concurrent.Executor
import java.util.concurrent.ExecutorService
import java.util.concurrent.Executors
import java.util.concurrent.RejectedExecutionException
import org.guardedsleep.app.pairing.RolePairings
import org.guardedsleep.app.pairing.StoredPairing
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.Role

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

/** Where the flag lives: the sealed pairing record of the run's slot, written only on [io]. */
internal class ConnectedFlagKeeper(
    private val io: Executor,
    private val pairings: RolePairings,
    private val currentRun: () -> Run?,
) {
    companion object {
        /** One daemon thread: writes and clears of the flag run in order. */
        fun newIo(): ExecutorService = Executors.newSingleThreadExecutor { r ->
            Thread(r, "gs-persist-io").apply { isDaemon = true }
        }
    }

    /**
     * The write behind `PersistConnected`: true when the flag is durable or has nothing to hold.
     */
    fun writerFor(r: Run) =
        ConnectedFlagWriter(io) {
            if (currentRun() !== r) return@ConnectedFlagWriter true
            r.pending?.connected = true
            val stored = r.store.load()
            when {
                stored == null -> r.pending != null
                stored.connectedSinceStart -> true
                else -> r.store.update { it.copy(connectedSinceStart = true) }
            }
        }

    /**
     * Set by a user start, consumed by the run it starts: that run begins without the flag, while a
     * resume after a restart (service, process) passes the stored one.
     */
    @Volatile private var userStartPending = false

    fun userStarts(runExists: Boolean) {
        if (!runExists) userStartPending = true
    }

    /** The record the run starts from: a user start drops the flag (also the stored one). */
    fun resumed(role: Role, slot: ConnectionId, stored: StoredPairing): StoredPairing {
        val userStart = userStartPending
        userStartPending = false
        if (userStart) clear(role, slot)
        return if (userStart) stored.copy(connectedSinceStart = false) else stored
    }

    /** A user stop ends the "connected since start" state: the next start is quiet. */
    fun userStops(ended: Pair<Role, ConnectionId>?) {
        userStartPending = false
        if (ended != null) clear(ended.first, ended.second)
    }

    private fun clear(role: Role, slot: ConnectionId) {
        val store = pairings.store(role, slot)
        try {
            io.execute {
                runCatching {
                    store.update {
                        if (it.connectedSinceStart) it.copy(connectedSinceStart = false) else null
                    }
                }
            }
        } catch (_: RejectedExecutionException) {}
    }
}
