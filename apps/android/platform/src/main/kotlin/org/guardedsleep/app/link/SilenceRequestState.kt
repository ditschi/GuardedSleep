package org.guardedsleep.app.link

import org.guardedsleep.app.ui.model.SilenceRequest

/** The parent's "silence the baby phone" request: pending until the peer reports quiet. */
internal class SilenceRequestState(
    /** How long a request waits for the quiet answer: the core's window, never a local number. */
    private val windowMs: Long
) {
    var request = SilenceRequest.IDLE
        private set

    private var requestedAt = ElapsedMs.ZERO
    private var doneAt = ElapsedMs.ZERO

    fun reset() {
        request = SilenceRequest.IDLE
    }

    fun start(now: ElapsedMs) {
        request = SilenceRequest.PENDING
        requestedAt = now
    }

    /** The peer's status says whether its quiet mode is active. */
    fun onPeerStatus(quietActive: Boolean?, now: ElapsedMs) {
        if (request != SilenceRequest.PENDING || quietActive != true) return
        request = SilenceRequest.APPLIED
        doneAt = now
    }

    fun tick(now: ElapsedMs) {
        when {
            request == SilenceRequest.PENDING && now - requestedAt >= windowMs -> {
                request = SilenceRequest.FAILED
                doneAt = now
            }
            request == SilenceRequest.APPLIED && now - doneAt >= APPLIED_VISIBLE_MS ->
                request = SilenceRequest.IDLE
        }
    }

    private companion object {
        const val APPLIED_VISIBLE_MS = 6_000L
    }
}
