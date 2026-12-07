package org.guardedsleep.app.link

import uniffi.guardedsleep_core.LinkEvent

/**
 * Whether the core has an alert of a real noise event, or of the local user's own test alert, in
 * flight (`NoiseAlertStarted`, until `NoiseEnded` or a pause). The ambient measurer opens the
 * microphone only then; the core asks, this only confirms that an alert is the reason.
 */
class AlertFlight(private val nowMs: () -> Long = { System.nanoTime() / 1_000_000 }) {
    @Volatile private var flag = false

    /** When the local user asked for a test alert; only the test event that follows is theirs. */
    @Volatile private var localTestAskedAt: Long? = null

    /** The local user asked for a test alert (the only way a test event may measure). */
    fun expectLocalTest() {
        localTestAskedAt = nowMs()
    }

    private fun takeLocalTest(): Boolean {
        val at = localTestAskedAt
        localTestAskedAt = null
        return at != null && nowMs() - at <= LOCAL_TEST_WINDOW_MS
    }

    val inFlight: Boolean
        get() = flag

    fun inFlightNow(): Boolean = flag

    fun onEvent(event: LinkEvent) {
        if (event is LinkEvent.NoiseAlertStarted) System.err.println()
        when (event) {
            is LinkEvent.NoiseAlertStarted -> flag = !event.test || takeLocalTest()
            is LinkEvent.NoiseEnded,
            is LinkEvent.PauseStarted -> flag = false
            else -> Unit
        }
    }

    private companion object {
        /** The core's own window for a test event to count as the local one. */
        const val LOCAL_TEST_WINDOW_MS = 10_000L
    }
}
