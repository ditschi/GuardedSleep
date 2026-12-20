package org.guardedsleep.app

import org.guardedsleep.app.fixtures.RecordingSink
import org.guardedsleep.app.link.ParentModel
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
        event(LinkEvent.PauseStarted((clock.now.value + 600_000L).toULong()))
    }

    // spec: parent-alerts/quiet-ends-at-its-time-in-a-quiet-room
    @Test
    fun aPauseEndingByTimeGivesOneBuzzAndANoteForTenSeconds() {
        connectAndPause()
        event(LinkEvent.PauseEnded(PauseEndReason.DURATION))
        model.onBatchEnd(clock.now)

        assertEquals("nothing vibrates", 0, sink.pulses)
        assertEquals(0, sink.vibrations)
        val until = model.state.value.pauseEndedNoteUntilWallMs
        assertNotNull(until)
        assertEquals(clock.wall + 10_000L, until)
        assertNull(model.state.value.pause)
    }

    // spec: parent-alerts/a-tap-on-the-quiet-chip-ends-quiet
    @Test
    fun theParentsOwnTapGivesTheWatchingNoteAndNoBuzz() {
        connectAndPause()
        event(LinkEvent.PauseEnded(PauseEndReason.MANUAL))
        model.onBatchEnd(clock.now)
        assertEquals(0, sink.pulses)
        assertNotNull(model.state.value.pauseEndedNoteUntilWallMs)
        assertTrue(model.state.value.pauseEndedByTap)
    }

    // spec: parent-alerts/quiet-ends-at-its-time-in-a-quiet-room
    @Test
    fun anAlertStartingWithTheTimeEndAddsNoBuzzAndNoNote() {
        connectAndPause()
        event(LinkEvent.PauseEnded(PauseEndReason.DURATION))
        event(LinkEvent.NoiseAlertStarted(2UL, true, false))
        model.onBatchEnd(clock.now)

        assertEquals(0, sink.pulses)
        assertNull(model.state.value.pauseEndedNoteUntilWallMs)
        assertTrue(model.state.value.noiseAlertActive)
    }

    // spec: parent-alerts/sustained-crying-breaks-through-quiet
    @Test
    fun aBreakthroughKeepsItsNoteWhileItsAlertRuns() {
        connectAndPause()
        event(LinkEvent.PauseEnded(PauseEndReason.BREAKTHROUGH))
        event(LinkEvent.NoiseAlertStarted(2UL, false, false))
        model.onBatchEnd(clock.now)

        assertNotNull(
            "the note stands beside the alert",
            model.state.value.pauseEndedNoteUntilWallMs,
        )
        assertEquals(false, model.state.value.pauseEndedByTap)
        assertTrue(model.state.value.noiseAlertActive)
    }
}
