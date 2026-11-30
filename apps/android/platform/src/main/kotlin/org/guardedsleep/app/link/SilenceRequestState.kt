package org.guardedsleep.app.link

import org.guardedsleep.app.ui.model.SilenceRequest

/** The parent's "silence the baby phone" request: pending until the peer reports quiet. */
internal class SilenceRequestState {
    var request = SilenceRequest.IDLE
        private set

    private var requestedAt = 0L
    private var doneAt = 0L

    fun reset() {
        request = SilenceRequest.IDLE
    }

    fun start(now: Long) {
        request = SilenceRequest.PENDING
        requestedAt = now
    }

    /** The peer's status says whether its quiet mode is active. */
    fun onPeerStatus(quietActive: Boolean?, now: Long) {
        if (request != SilenceRequest.PENDING || quietActive != true) return
        request = SilenceRequest.APPLIED
        doneAt = now
    }

    fun tick(now: Long) {
        when {
            request == SilenceRequest.PENDING && now - requestedAt >= TIMEOUT_MS -> {
                request = SilenceRequest.FAILED
                doneAt = now
            }
            request == SilenceRequest.APPLIED && now - doneAt >= APPLIED_VISIBLE_MS ->
                request = SilenceRequest.IDLE
        }
    }

    private companion object {
        const val TIMEOUT_MS = 10_000L
        const val APPLIED_VISIBLE_MS = 6_000L
    }
}
