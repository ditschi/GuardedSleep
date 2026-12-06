package org.guardedsleep.app

import org.guardedsleep.app.alerts.EscalationPolicy
import org.guardedsleep.app.alerts.FeedbackPlans
import org.guardedsleep.app.alerts.NoiseKind
import org.guardedsleep.app.fixtures.RecordingSink
import org.guardedsleep.app.link.ParentModel
import org.guardedsleep.app.ui.model.AlertStyle
import org.guardedsleep.app.ui.model.DiscreetEscalation
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.ListenMode
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.guardedsleep_core.LinkEvent
import uniffi.guardedsleep_core.LinkState
import uniffi.guardedsleep_core.PauseEndReason

/**
 * Alert style "Discreet": noise vibrates and shows, but plays no audio until the parent listens.
 */
class DiscreetAlertTest {
    private val clock = FakeClock()
    private val sink = RecordingSink()
    private val effects = RecordingEffects()
    private var discreet = true
    private val model = ParentModel(clock, sink, effects, discreet = { discreet }) { 0.12 }

    private fun connect() {
        model.onStatus(status(LinkState.CONNECTING), clock.now)
        clock.advance(500)
        model.onStatus(status(LinkState.CONNECTED), clock.now)
    }

    private fun startPause() =
        model.onEvent(
            LinkEvent.PauseStarted(
                untilMs = (clock.now.value + 600_000L).toULong(),
                undoUntilMs = null,
            ),
            clock.now,
        )

    private fun noise(
        snoozed: Boolean = false,
        probe: Boolean = false,
        continued: Boolean = false,
    ) = model.onEvent(LinkEvent.NoiseAlert(0.4, probe, snoozed, 1UL, continued), clock.now)

    @Test
    fun planKeepsVibrationAndScreenButWithholdsAudio() {
        val sound = FeedbackPlans.forNoise(NoiseKind.NEW, snoozed = false, discreet = false)
        val quiet = FeedbackPlans.forNoise(NoiseKind.NEW, snoozed = false, discreet = true)
        assertTrue(sound.playAudio)
        assertFalse(quiet.playAudio)
        assertEquals(sound.copy(playAudio = false), quiet)
        val cont = FeedbackPlans.forNoise(NoiseKind.CONTINUE, snoozed = false, discreet = true)
        assertTrue(cont.notify && cont.shortHaptic && !cont.fullScreen && !cont.playAudio)
        // Snooze still silences everything, in either style.
        assertFalse(FeedbackPlans.forNoise(NoiseKind.NEW, snoozed = true, discreet = true).notify)
        assertFalse(FeedbackPlans.forNoise(NoiseKind.NEW, snoozed = true).playAudio)
    }

    @Test
    fun discreetNoiseAlertsButPlaysNothingUntilListen() {
        connect()
        noise()
        assertEquals(NoiseKind.NEW, sink.noise.last().first)
        assertEquals(false, sink.noise.last().third)
        assertTrue(model.state.value.noiseAlertActive)
        assertEquals(true, effects.muted.last())

        assertTrue(model.setListen(ListenMode.ON, clock.now))
        assertEquals(false, effects.muted.last())
        // A continuing event while listening stays audible.
        clock.advance(10_000)
        noise(continued = true)
        assertEquals(false, effects.muted.last())
        // Ending Listen during the running event mutes again.
        assertTrue(model.setListen(ListenMode.OFF, clock.now))
        assertEquals(true, effects.muted.last())
    }

    @Test
    fun soundStyleStillPlaysAudio() {
        discreet = false
        connect()
        noise()
        // The audio waits for the warning tone; the core's first volume step starts it.
        assertEquals(true, effects.muted.last())
        model.onEvent(LinkEvent.AlertVolumeStep(1UL, 0u), clock.now)
        assertEquals(false, effects.muted.last())
        assertTrue(model.setListen(ListenMode.ON, clock.now))
        assertTrue(model.setListen(ListenMode.OFF, clock.now))
        assertEquals(false, effects.muted.last())
    }

    @Test
    fun switchingToDiscreetMutesARunningEventUnlessListening() {
        discreet = false
        connect()
        noise()
        discreet = true
        model.onAlertStyleChanged()
        assertEquals(true, effects.muted.last())
        assertTrue(model.setListen(ListenMode.ON, clock.now))
        model.onAlertStyleChanged()
        assertEquals(false, effects.muted.last())
    }

    @Test
    fun pauseEndingDuringNoiseAlertsFullyButStaysSilentWhenDiscreet() {
        connect()
        startPause()
        noise(snoozed = true)
        assertEquals(true, effects.muted.last())
        // The core ends the pause; the platform only renders it.
        model.onEvent(LinkEvent.PauseEnded(PauseEndReason.DURATION), clock.now)
        noise()
        assertEquals(null, effects.pauses.last())
        assertEquals(NoiseKind.NEW, sink.noise.last().first)
        assertEquals(false, sink.noise.last().third)
        assertEquals(true, effects.muted.last())
    }

    @Test
    fun testAlertRunsTheActiveStyle() {
        connect()
        model.onEvent(LinkEvent.NoiseAlertStarted(1UL, false, true), clock.now)
        noise(probe = true)
        assertEquals(1, effects.tests)
        assertTrue(sink.noise.last().second)
        assertTrue(model.state.value.noiseIsTest)
        assertEquals(true, effects.muted.last())
    }

    @Test
    fun connectionLevelsAreTheSameInBothStyles() {
        // The style never reaches the link feedback plan: level 3 stays an audible alarm.
        val l3 = FeedbackPlans.forLink(LinkPhase.RECONNECTING, 3, acknowledged = false)
        assertTrue(l3.continuousAlarm && l3.fullScreen)
        model.onStatus(status(LinkState.RECONNECTING, level = 3), clock.now)
        assertEquals(3, sink.snapshots.last().level)
        assertEquals(LinkPhase.RECONNECTING, sink.snapshots.last().phase)
        assertEquals(0, effects.muted.size)
    }

    @Test
    fun noiseEndsAfterTheQuietRuleInDiscreet() {
        connect()
        noise()
        clock.advance(120_000)
        model.onEvent(LinkEvent.NoiseEnded(1UL, 0UL, 120_000UL, false), clock.now)
        assertFalse(model.state.value.noiseAlertActive)
        assertEquals(1, sink.ended)
    }

    @Test
    fun theDelayReachesTheCoreOnlyWhileDiscreetAndNotOff() {
        val ms = 60_000L
        assertEquals(
            ms,
            EscalationPolicy.delayMs(AlertStyle.DISCREET, DiscreetEscalation.ONE_MINUTE),
        )
        assertEquals(
            2 * ms,
            EscalationPolicy.delayMs(AlertStyle.DISCREET, DiscreetEscalation.TWO_MINUTES),
        )
        assertEquals(
            5 * ms,
            EscalationPolicy.delayMs(AlertStyle.DISCREET, DiscreetEscalation.FIVE_MINUTES),
        )
        assertEquals(null, EscalationPolicy.delayMs(AlertStyle.DISCREET, DiscreetEscalation.OFF))
        for (e in DiscreetEscalation.values()) assertEquals(
            null,
            EscalationPolicy.delayMs(AlertStyle.SOUND, e),
        )
        assertEquals(
            DiscreetEscalation.TWO_MINUTES,
            org.guardedsleep.app.ui.model.SettingsState().discreetEscalation,
        )
    }

    @Test
    fun theCoresEscalationUnmutesAndIsShownUntilTheEventEnds() {
        connect()
        noise()
        assertEquals(true, effects.muted.last())
        assertEquals(null, model.state.value.noiseEscalatedAfterMin)
        model.onEvent(LinkEvent.NoiseEscalated(120_000UL), clock.now)
        assertEquals(false, effects.muted.last())
        assertEquals(2, model.state.value.noiseEscalatedAfterMin)
        // Further noise of the same event stays audible.
        clock.advance(10_000)
        noise(continued = true)
        assertEquals(false, effects.muted.last())
        // After the quiet rule a new event is discreet again.
        clock.advance(120_000)
        model.onEvent(LinkEvent.NoiseEnded(1UL, 0UL, 120_000UL, false), clock.now)
        assertEquals(null, model.state.value.noiseEscalatedAfterMin)
        noise()
        assertEquals(true, effects.muted.last())
    }

    @Test
    fun backToSoundDuringAnEventUnmutesUnlessSnoozedOrStopped() {
        connect()
        noise()
        discreet = false
        model.onAlertStyleChanged()
        assertEquals(false, effects.muted.last())

        // Stop sound was used: switching must not undo it.
        discreet = true
        model.onAlertStyleChanged()
        model.stopAlertSound()
        discreet = false
        val before = effects.muted.size
        model.onAlertStyleChanged()
        assertEquals(before, effects.muted.size)
        assertEquals(true, effects.muted.last())
    }

    @Test
    fun backToSoundWhileSnoozedStaysMuted() {
        connect()
        noise()
        startPause()
        discreet = false
        val before = effects.muted.size
        model.onAlertStyleChanged()
        assertEquals(before, effects.muted.size)
    }

    @Test
    fun theSinkLearnsTheStyleForTheNotificationAction() {
        connect()
        noise()
        assertEquals(true, sink.noiseDiscreet.last())
        discreet = false
        clock.advance(10_000)
        noise()
        assertEquals(false, sink.noiseDiscreet.last())
    }

    @Test
    fun endingListenDoesNotRemuteAnEscalatedEvent() {
        connect()
        noise()
        model.setListen(ListenMode.ON, clock.now)
        model.onEvent(LinkEvent.NoiseEscalated(120_000UL), clock.now)
        val before = effects.muted.size
        model.setListen(ListenMode.OFF, clock.now)
        assertEquals(before, effects.muted.size)
        assertEquals(false, effects.muted.last())
    }

    @Test
    fun afterEscalationTheSinkGetsTheSoundPlan() {
        connect()
        noise()
        assertEquals(true, sink.noiseDiscreet.last())
        model.onEvent(LinkEvent.NoiseEscalated(120_000UL), clock.now)
        clock.advance(10_000)
        noise(continued = true)
        assertEquals(false, sink.noiseDiscreet.last())
    }

    @Test
    fun escalationOutsideARunningEventIsIgnored() {
        connect()
        model.onEvent(LinkEvent.NoiseEscalated(120_000UL), clock.now)
        assertEquals(null, model.state.value.noiseEscalatedAfterMin)
        assertEquals(0, effects.muted.size)
    }
}
