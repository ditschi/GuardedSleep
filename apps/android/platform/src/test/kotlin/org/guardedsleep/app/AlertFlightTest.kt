package org.guardedsleep.app

import org.guardedsleep.app.link.AlertFlight
import org.guardedsleep.app.media.AmbientMeasurer
import org.guardedsleep.app.media.AmbientResult
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.guardedsleep_core.LinkEvent

/** The measurer's gate follows the core's events: a real alert opens it, nothing else does. */
class AlertFlightTest {
    @Test
    fun aTestEventFromTheBabyUnitNeverOpensTheGate() {
        // spec: parent-alerts/test-alert-from-outside-failure
        val f = AlertFlight()
        f.onEvent(LinkEvent.NoiseAlertStarted(1UL, false, true))
        assertFalse(f.inFlight)
        var opens = 0
        val m =
            AmbientMeasurer(
                {
                    opens++
                    null
                },
                { true },
                f::inFlightNow,
            )
        assertEquals(AmbientResult.Refused, m.measure(1_000))
        assertEquals(0, opens)
    }

    @Test
    fun aRealAlertOpensTheGateAndTheEndOrAPauseClosesIt() {
        val f = AlertFlight()
        f.onEvent(LinkEvent.NoiseAlertStarted(1UL, false, false))
        assertTrue(f.inFlight)
        f.onEvent(LinkEvent.NoiseEnded(1UL, 0UL, 90_000UL, true))
        assertFalse(f.inFlight)
    }
}
