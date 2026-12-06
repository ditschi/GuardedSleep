package org.guardedsleep.app.link

import uniffi.guardedsleep_core.LinkEvent

/**
 * Whether the core has an alert of a real noise event in flight (`NoiseAlertStarted`, not a test,
 * until `NoiseEnded` or a pause). The ambient measurer opens the microphone only then; the core
 * asks, this only confirms that an alert is the reason.
 */
class AlertFlight {
    @Volatile private var flag = false

    val inFlight: Boolean
        get() = flag

    fun inFlightNow(): Boolean = flag

    fun onEvent(event: LinkEvent) {
        when (event) {
            is LinkEvent.NoiseAlertStarted -> flag = !event.test
            is LinkEvent.NoiseEnded,
            is LinkEvent.PauseStarted -> flag = false
            else -> Unit
        }
    }
}
