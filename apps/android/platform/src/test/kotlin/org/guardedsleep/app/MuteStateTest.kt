package org.guardedsleep.app

import org.guardedsleep.app.fixtures.RecordingSink
import org.guardedsleep.app.link.ParentModel
import org.guardedsleep.app.ui.model.ListenMode
import org.junit.Assert.assertEquals
import org.junit.Test
import uniffi.guardedsleep_core.AlertChannel
import uniffi.guardedsleep_core.LinkEvent
import uniffi.guardedsleep_core.LinkState

/**
 * One derived mute state (`rework-noise-alerting` 5.6): audible only while the sound channel of the
 * running event has started or Listen is on. These are the field defects A to C; D and E (the
 * engine side) are in [EngineMuteTest].
 */
class MuteStateTest {
    private val clock = FakeClock()
    private val effects = RecordingEffects()
    private val model = ParentModel(clock, RecordingSink(), effects) { 0.12 }

    private fun event(e: LinkEvent) = model.onEvent(e, clock.now)

    private fun connect() {
        model.onStatus(status(LinkState.CONNECTING), clock.now)
        clock.advance(500)
        model.onStatus(status(LinkState.CONNECTED), clock.now)
    }

    private fun startEvent() {
        event(LinkEvent.NoiseAlertStarted(1UL, false, false))
        event(LinkEvent.NoiseAlert(0.4, false, 1UL, false))
    }

    private fun startSound() {
        event(LinkEvent.AlertChannelDue(1UL, AlertChannel.SOUND))
        event(LinkEvent.AlertToneDue(1UL, 0u))
        event(LinkEvent.AlertVolumeStep(1UL, 0u))
    }

    private fun pause() = event(LinkEvent.PauseStarted((clock.now.value + 600_000L).toULong()))

    @Test
    fun aNewLoudReportDoesNotUnmuteAfterPause() {
        connect()
        startEvent()
        startSound()
        pause()
        event(LinkEvent.NoiseAlert(0.4, false, 1UL, true))
        assertEquals(true, effects.muted.last())
        assertEquals(true, model.state.value.audioMuted)
    }

    @Test
    fun listenOffMutesWhenNoSoundChannelHasStarted() {
        connect()
        startEvent()
        event(LinkEvent.AlertChannelDue(1UL, AlertChannel.VIBRATION))
        assertEquals(true, model.setListen(ListenMode.ON, clock.now))
        assertEquals(false, effects.muted.last())
        assertEquals(true, model.setListen(ListenMode.OFF, clock.now))
        assertEquals(true, effects.muted.last())
        assertEquals(true, model.state.value.audioMuted)
    }

    private fun listenOnThenOff() {
        model.setListen(ListenMode.ON, clock.now)
        model.setListen(ListenMode.OFF, clock.now)
    }

    @Test
    fun listenOffMutesWithoutAnyEvent() {
        connect()
        listenOnThenOff()
        assertEquals(true, effects.muted.last())
        assertEquals(true, model.state.value.audioMuted)
    }

    @Test
    fun listenOffReturnsToTheStepLevelWhileTheSoundChannelRuns() {
        connect()
        startEvent()
        startSound()
        listenOnThenOff()
        assertEquals(false, effects.muted.last())
        assertEquals(false, model.state.value.audioMuted)
    }

    @Test
    fun theUiMuteFlagEqualsTheEngineMute() {
        connect()
        val engine = { effects.muted.lastOrNull() ?: true }
        val steps: List<Pair<String, () -> Unit>> =
            listOf(
                "start" to { startEvent() },
                "vibration" to { event(LinkEvent.AlertChannelDue(1UL, AlertChannel.VIBRATION)) },
                "sound" to { startSound() },
                "listen on" to { model.setListen(ListenMode.ON, clock.now) },
                "listen off" to { model.setListen(ListenMode.OFF, clock.now) },
                "pause" to { pause() },
                "listen on, paused" to { model.setListen(ListenMode.ON, clock.now) },
                "listen off, paused" to { model.setListen(ListenMode.OFF, clock.now) },
                "report" to { event(LinkEvent.NoiseAlert(0.4, false, 1UL, true)) },
                "ended" to { event(LinkEvent.NoiseEnded(1UL, 0UL, 90_000UL, true)) },
            )
        for ((name, step) in steps) {
            step()
            assertEquals("after $name", engine(), model.state.value.audioMuted)
        }
    }

    // spec: audio-monitoring/forgotten-open-microphone
    @Test
    fun aListenTheCoreStartsPlaysAtTheUsersGainNotAtAnAlertStep() {
        connect()
        startEvent()
        startSound()
        val before = effects.alertPlayed.size
        event(LinkEvent.ListenChanged(true))
        assertEquals(listOf("ended"), effects.alertPlayed.drop(before))
    }

    @Test
    fun aResetWhileClaimedElsewhereLeavesTheEngineStateUnknown() {
        connect()
        startEvent()
        startSound()
        event(LinkEvent.NoiseClaimedElsewhere(1UL, 5_000UL))
        assertEquals(true, effects.muted.last())
        model.reset()
        val told = effects.muted.size
        // After a reset nothing was told to the engine yet: the next mute state always reaches it.
        event(LinkEvent.ListenChanged(false))
        assertEquals(told + 1, effects.muted.size)
        assertEquals(true, effects.muted.last())
    }
}
