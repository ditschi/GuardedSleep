package org.guardedsleep.app

import org.guardedsleep.app.fixtures.RecordingSink
import org.guardedsleep.app.link.ParentModel
import org.guardedsleep.app.ui.model.AlertSettingUi
import org.guardedsleep.app.ui.model.ChannelPlanUi
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.guardedsleep_core.LinkEvent
import uniffi.guardedsleep_core.LinkState
import uniffi.guardedsleep_core.PauseEndReason

/**
 * The end of a pause is announced (`parent-alerts` "A pause that ends by itself is announced"): the
 * core says that and why the pause ended; the platform gives one short vibration and a contract
 * note for a few seconds, except after the parent's own tap, and never next to a starting alert.
 */
class PauseEndAnnouncementTest {
    private val clock = FakeClock()
    private val sink = RecordingSink()
    private val effects = RecordingEffects()
    private val model = ParentModel(clock, sink, effects) { 0.12 }

    private fun event(e: LinkEvent) = model.onEvent(e, clock.now)

    private fun connectAndPause() {
        model.onStatus(status(LinkState.CONNECTING), clock.now)
        clock.advance(500)
        model.onStatus(status(LinkState.CONNECTED), clock.now)
        event(LinkEvent.PauseStarted((clock.now.value + 600_000L).toULong(), null))
    }

    // spec: parent-alerts/a-pause-that-ends-by-itself-is-announced
    @Test
    fun aPauseEndingByTimeGivesOneBuzzAndANoteForTenSeconds() {
        connectAndPause()
        event(LinkEvent.PauseEnded(PauseEndReason.DURATION))
        model.onBatchEnd(clock.now)

        assertEquals("one short vibration", 1, sink.pulses)
        assertEquals(0, sink.vibrations)
        val until = model.state.value.pauseEndedNoteUntilWallMs
        assertNotNull(until)
        assertEquals(clock.wall + 10_000L, until)
        assertNull(model.state.value.pause)
    }

    // spec: parent-alerts/the-parent-s-own-end-is-not-announced
    @Test
    fun theParentsOwnTapGivesNeitherBuzzNorNote() {
        for (reason in listOf(PauseEndReason.MANUAL, PauseEndReason.UNDO)) {
            connectAndPause()
            event(LinkEvent.PauseEnded(reason))
            model.onBatchEnd(clock.now)
        }
        assertEquals(0, sink.pulses)
        assertNull(model.state.value.pauseEndedNoteUntilWallMs)
    }

    // spec: parent-alerts/a-pause-that-ends-by-itself-is-announced
    @Test
    fun anAlertStartingWithTheEndAddsNoBuzzAndNoNote() {
        connectAndPause()
        event(LinkEvent.PauseEnded(PauseEndReason.BREAKTHROUGH))
        event(LinkEvent.NoiseAlertStarted(2UL, true, false))
        model.onBatchEnd(clock.now)

        assertEquals(0, sink.pulses)
        assertNull(model.state.value.pauseEndedNoteUntilWallMs)
        assertTrue(model.state.value.noiseAlertActive)
    }

    // spec: parent-alerts/a-pause-that-ends-by-itself-is-announced
    @Test
    fun withVibrationOffTheNoteStillShowsButNothingBuzzes() {
        model.setAlertSetting(
            AlertSettingUi(ChannelPlanUi(on = false, delayMs = 0), ChannelPlanUi(true, 0))
        )
        connectAndPause()
        event(LinkEvent.PauseEnded(PauseEndReason.QUIET))
        model.onBatchEnd(clock.now)

        assertEquals(0, sink.pulses)
        assertNotNull(model.state.value.pauseEndedNoteUntilWallMs)
    }
}
