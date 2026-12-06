package org.guardedsleep.app

import org.guardedsleep.app.alerts.AlertGain
import org.guardedsleep.app.fixtures.RecordingSink
import org.guardedsleep.app.link.ParentModel
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.guardedsleep_core.AlertChannel
import uniffi.guardedsleep_core.LinkEvent

/**
 * The platform plays what the core decides: a warning tone, then the child's audio at the gain of
 * the core's step (`parent-alerts` "Alert sequence" and "Alert volume steps"). The tone and step
 * timing is the core's (`link/tests/alert_sequence.rs`); no platform timer decides it.
 */
class AlertSequenceTest {
    private val clock = FakeClock()
    private val effects = RecordingEffects()
    private val model = ParentModel(clock, RecordingSink(), effects) { 0.12 }

    private fun event(e: LinkEvent) = model.onEvent(e, clock.now)

    @Test
    fun theToneIsPlayedThenTheAudioStartsAtTheStepGain() {
        // spec: parent-alerts/tone-then-the-nursery
        event(LinkEvent.NoiseAlertStarted(1UL, false, false))
        model.onEvent(LinkEvent.NoiseAlert(0.4, false, false, 1UL, false), clock.now)
        event(LinkEvent.AlertChannelDue(1UL, AlertChannel.SOUND))
        event(LinkEvent.AlertToneDue(1UL, 0u))
        event(LinkEvent.AlertVolumeStep(1UL, 0u))
        assertEquals(
            listOf(
                "tone:0",
                "gain:${AlertGain.pctForStep(0)}",
            ),
            effects.alertPlayed,
        )
    }

    @Test
    fun theChildsAudioStaysSilentThroughTheToneAndStartsAtStepZero() {
        // spec: parent-alerts/tone-then-the-nursery
        model.onEvent(LinkEvent.NoiseAlert(0.4, false, false, 1UL, false), clock.now)
        event(LinkEvent.AlertToneDue(1UL, 0u))
        assertTrue("muted through the tone: ${effects.muted}", effects.muted.last())
        event(LinkEvent.AlertVolumeStep(1UL, 0u))
        assertEquals(false, effects.muted.last())
        assertEquals("tone:0", effects.alertPlayed.first())
    }

    @Test
    fun theGainReturnsToTheUsersGainWhenTheEventEnds() {
        model.onEvent(LinkEvent.NoiseAlert(0.4, false, false, 1UL, false), clock.now)
        event(LinkEvent.AlertVolumeStep(1UL, 3u))
        event(LinkEvent.NoiseEnded(1UL, 0UL, 120_000UL, false))
        assertEquals(listOf("gain:80", "ended"), effects.alertPlayed)
    }

    @Test
    fun everyStepRaisesTheGainAndRepeatsTheTone() {
        model.onEvent(LinkEvent.NoiseAlert(0.4, false, false, 1UL, false), clock.now)
        event(LinkEvent.AlertToneDue(1UL, 1u))
        event(LinkEvent.AlertVolumeStep(1UL, 1u))
        event(LinkEvent.AlertToneDue(1UL, 2u))
        event(LinkEvent.AlertVolumeStep(1UL, 2u))
        assertEquals(
            listOf(
                "tone:1",
                "gain:${AlertGain.pctForStep(1)}",
                "tone:2",
                "gain:${AlertGain.pctForStep(2)}",
            ),
            effects.alertPlayed,
        )
    }

    @Test
    fun theGainOfStepZeroIsAudibleAndEveryStepIsLouderUpToFull() {
        // spec: parent-alerts/never-silent-at-the-start-failure
        val gains = (0..4).map(AlertGain::pctForStep)
        assertTrue("step 0 is not silent: $gains", gains.first() > 0)
        assertEquals("every step is louder: $gains", gains.sorted().distinct(), gains)
        assertEquals("step 4 is the maximum: $gains", 100, gains.last())
    }
}
