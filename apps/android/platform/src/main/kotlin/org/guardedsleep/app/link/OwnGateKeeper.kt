package org.guardedsleep.app.link

import java.util.concurrent.Executor
import java.util.concurrent.RejectedExecutionException
import org.guardedsleep.app.diag.PocLog
import org.guardedsleep.app.pairing.StoredOwnGate

/**
 * Writes the gate values a parent set for its own link into that pairing's sealed record
 * (`parent-adjusts-sensitivity` D7): [DEBOUNCE_MS] after the last change, and at once when the run
 * ends. A kill inside the pause loses the write, and the old stored values stay in use. Writes go
 * through `PairingStore.update` on [io], never on the core thread; a record that is gone (the
 * parent was forgotten) is not written again.
 */
internal class OwnGateKeeper(private val io: Executor) {
    /** A parent's own link changed its values; called on the core thread. */
    fun changed(r: Run, gate: StoredOwnGate) = want(r, gate)

    /** "Reset all parents": the values of [r]'s pairing are deleted now. */
    fun cleared(r: Run) {
        want(r, null)
        flush(r)
    }

    /** Writes what is waiting, at once. */
    fun flush(r: Run) {
        val (dirty, gate) =
            synchronized(r) {
                r.ownGateStamp++
                (r.ownGateDirty to r.ownGateWanted).also { r.ownGateDirty = false }
            }
        if (dirty) write(r, gate)
    }

    private fun want(r: Run, gate: StoredOwnGate?) {
        val stamp =
            synchronized(r) {
                r.ownGateWanted = gate
                r.ownGateDirty = true
                ++r.ownGateStamp
            }
        r.runner.later(DEBOUNCE_MS) {
            if (synchronized(r) { r.ownGateStamp == stamp }) flush(r)
        }
    }

    private fun write(r: Run, gate: StoredOwnGate?) {
        if (r.tombstoneSlot != null) return
        try {
            io.execute {
                runCatching {
                    r.store.update { if (it.ownGate == gate) null else it.copy(ownGate = gate) }
                }
                    .onFailure { PocLog.event("own_gate_write_failed") }
            }
        } catch (_: RejectedExecutionException) {
            PocLog.event("own_gate_write_failed")
        }
    }

    private companion object {
        /** The pause after the last change before the record is written (design D7). */
        const val DEBOUNCE_MS = 2_000L
    }
}
