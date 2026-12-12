package org.guardedsleep.app.link

import java.util.concurrent.Executor
import java.util.concurrent.RejectedExecutionException
import org.guardedsleep.app.diag.PocLog
import org.guardedsleep.app.pairing.LastUsedDay

/**
 * Records the local day of a verified session in the sealed pairing record (`pairing` "Last used
 * day"): on the first verified link of a run and again when the local date changes while it stays
 * verified. Writes go through `PairingStore.update` on [io], never on the core thread, only when
 * the stored day differs; a failure is logged with a fixed reason, swallowed and retried later.
 */
internal class LastUsedKeeper(
    private val io: Executor,
    private val clock: Clock,
    /** Local zone offset at an instant (the platform's; the same seam as the night mode). */
    private val localOffsetMs: (Long) -> Long,
) {
    fun today(): Int = clock.wallMs().let { LastUsedDay.of(it, localOffsetMs(it)) }

    /** Called from the core thread; cheap when nothing is due. */
    fun touch(r: Run) {
        if (r.tombstoneSlot != null) return // no pairing record of its own
        if (!canWrite(r)) return
        val day = today()
        if (r.lastUsedWritten == day) return
        val now = clock.elapsedMs()
        r.lastUsedFailedAtMs?.let { if (now - it < RETRY_MS) return }
        r.lastUsedWriting = true
        try {
            io.execute {
                try {
                    write(r, day, now)
                } finally {
                    r.lastUsedWriting = false
                }
            }
        } catch (_: RejectedExecutionException) {
            r.lastUsedWriting = false
        }
    }

    private fun canWrite(r: Run) = r.verified && r.pending == null && !r.lastUsedWriting

    private fun write(r: Run, day: Int, at: Long) {
        val ok = runCatching {
            val stored = r.store.load()
            when {
                stored == null -> false
                stored.lastUsedDay == day -> true
                else -> r.store.update { it.copy(lastUsedDay = day) }
            }
        }
            .getOrDefault(false)
        if (ok) {
            r.lastUsedWritten = day
            r.lastUsedFailedAtMs = null
        } else {
            r.lastUsedFailedAtMs = at
            PocLog.event("last_used_write_failed")
        }
    }

    private companion object {
        const val RETRY_MS = 60_000L
    }
}
