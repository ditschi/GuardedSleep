package org.guardedsleep.app.link

import java.util.concurrent.Executor
import java.util.concurrent.ExecutorService
import java.util.concurrent.Executors
import java.util.concurrent.RejectedExecutionException
import org.guardedsleep.app.pairing.RolePairings
import org.guardedsleep.app.pairing.StoredPairing
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.Role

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
        if (!userStart) return stored
        clear(role, slot)
        return stored.copy(connectedSinceStart = false)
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
