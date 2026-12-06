package org.guardedsleep.app

import org.guardedsleep.app.alerts.AlertGain
import org.guardedsleep.app.fixtures.RecordingSink
import org.guardedsleep.app.link.ParentModel
import org.guardedsleep.app.ui.model.ListenMode
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.guardedsleep_core.AlertChannel
import uniffi.guardedsleep_core.LinkEvent
import uniffi.guardedsleep_core.LinkState
import uniffi.guardedsleep_core.PauseEndReason

/**
 * The platform starts a channel only when the core says so (`rework-noise-alerting` 5.6, `parent-
 * alerts` "Alert presets", "Listen acknowledges a noise event", "Listen during a pause"): the
 * vibration on `AlertChannelDue(vibration)`, the tone and the audio on the sound channel's events.
 * The core's own timing is covered in `link/tests/alert_sequence.rs`; each test feeds the event
 * sequence the core emits for the setting.
 */
class AlertChannelsTest {
    private val clock = FakeClock()
    private val sink = RecordingSink()
    private val effects = RecordingEffects()
    private val model = ParentModel(clock, sink, effects) { 0.12 }

    private fun event(e: LinkEvent) = model.onEvent(e, clock.now)

    private fun connect() {
        model.onStatus(status(LinkState.CONNECTING), clock.now)
        clock.advance(500)
        model.onStatus(status(LinkState.CONNECTED), clock.now)
    }

    /** What the core emits when a real event starts: the event, then the alert for the screen. */
    private fun startEvent() {
        event(LinkEvent.NoiseAlertStarted(1UL, false, false))
        event(LinkEvent.NoiseAlert(0.4, false, false, 1UL, false))
    }

    private fun startSound() {
        event(LinkEvent.AlertChannelDue(1UL, AlertChannel.SOUND))
        event(LinkEvent.AlertToneDue(1UL, 0u))
        event(LinkEvent.AlertVolumeStep(1UL, 0u))
    }

    private fun neverAudible() = assertTrue("audible: ${effects.muted}", effects.muted.none { !it })

    // spec: parent-alerts/vibrate-first-sound-after-1-minute
    @Test
    fun vibrationStartsAtOnceAndNothingPlaysBeforeTheSoundChannel() {
        connect()
        startEvent()
        assertEquals("the alert alone does not vibrate", 0, sink.vibrations)
        event(LinkEvent.AlertChannelDue(1UL, AlertChannel.VIBRATION))
        assertEquals(1, sink.vibrations)
        clock.advance(59_000)
        event(LinkEvent.NoiseAlert(0.4, false, false, 1UL, true))
        assertEquals(emptyList<String>(), effects.alertPlayed)
        neverAudible()
        assertTrue(model.state.value.audioMuted)

        clock.advance(1_000)
        startSound()
        assertEquals(
            listOf("tone:0", "gain:${AlertGain.pctForStep(0)}"),
            effects.alertPlayed,
        )
        assertEquals(false, effects.muted.last())
        assertFalse(model.state.value.audioMuted)
        assertEquals("the sound channel does not vibrate again", 1, sink.vibrations)
    }

    // spec: parent-alerts/vibrate-only
    @Test
    fun vibrateOnlyVibratesOnceAndNeverPlaysAnything() {
        connect()
        startEvent()
        event(LinkEvent.AlertChannelDue(1UL, AlertChannel.VIBRATION))
        repeat(10) {
            clock.advance(30_000)
            event(LinkEvent.NoiseAlert(0.4, false, false, 1UL, true))
        }
        assertEquals(1, sink.vibrations)
        assertEquals(emptyList<String>(), effects.alertPlayed)
        neverAudible()
        assertTrue(model.state.value.audioMuted)
    }

    // spec: parent-alerts/screen-only
    @Test
    fun screenOnlyShowsTheAlertButNeitherVibratesNorPlays() {
        connect()
        startEvent()
        repeat(10) {
            clock.advance(30_000)
            event(LinkEvent.NoiseAlert(0.4, false, false, 1UL, true))
        }
        assertTrue(model.state.value.noiseAlertActive)
        assertEquals(0, sink.vibrations)
        assertEquals(emptyList<String>(), effects.alertPlayed)
        neverAudible()
        assertTrue(model.state.value.audioMuted)
    }

    // spec: parent-alerts/listen-before-the-delayed-sound
    @Test
    fun listenBeforeTheDelayedSoundPlaysAtTheListenLevelAndNoTone() {
        connect()
        startEvent()
        event(LinkEvent.AlertChannelDue(1UL, AlertChannel.VIBRATION))
        clock.advance(30_000)
        assertTrue(model.setListen(ListenMode.ON, clock.now))
        assertEquals(false, effects.muted.last())
        assertFalse(model.state.value.audioMuted)
        // Listen level, not a step: the gain is the user's own, so nothing of a step is played.
        assertEquals("ended", effects.alertPlayed.last())
        // The core starts nothing after Listen: at 60 s no channel, no tone, no step arrives.
        clock.advance(30_000)
        event(LinkEvent.NoiseAlert(0.4, false, false, 1UL, true))
        assertEquals(listOf("ended"), effects.alertPlayed)
        assertEquals(false, effects.muted.last())
    }

    // spec: parent-alerts/listening-while-paused
    @Test
    fun listenWhilePausedIsAudibleAtTheListenLevelAndKeepsThePause() {
        connect()
        event(LinkEvent.PauseStarted((clock.now.value + 600_000L).toULong(), null))
        assertTrue(model.state.value.audioMuted)
        clock.advance(120_000)
        assertTrue(model.setListen(ListenMode.ON, clock.now))
        assertEquals(false, effects.muted.last())
        assertFalse(model.state.value.audioMuted)
        assertNotNull(model.state.value.pause)
    }

    @Test
    fun aPauseMutesTheRunningSound() {
        connect()
        startEvent()
        startSound()
        event(LinkEvent.AlertVolumeStep(1UL, 2u))
        assertEquals(false, effects.muted.last())
        event(LinkEvent.PauseStarted((clock.now.value + 600_000L).toULong(), null))
        assertEquals(true, effects.muted.last())
        assertTrue(model.state.value.audioMuted)
    }

    @Test
    fun theEndOfTheEventMutesTheSound() {
        connect()
        startEvent()
        startSound()
        event(LinkEvent.NoiseEnded(1UL, 0UL, 90_000UL, true))
        assertEquals(true, effects.muted.last())
        assertTrue(model.state.value.audioMuted)
    }

    @Test
    fun aPauseThatEndsInQuietLeavesTheAudioMuted() {
        connect()
        event(LinkEvent.PauseStarted((clock.now.value + 600_000L).toULong(), null))
        event(LinkEvent.PauseEnded(PauseEndReason.QUIET))
        assertTrue(model.state.value.audioMuted)
        assertTrue("audible: ${effects.muted}", effects.muted.none { !it })
    }
}
