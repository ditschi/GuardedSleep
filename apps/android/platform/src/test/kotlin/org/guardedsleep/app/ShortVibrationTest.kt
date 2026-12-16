package org.guardedsleep.app

import org.guardedsleep.app.fixtures.RecordingSink
import org.guardedsleep.app.link.ParentModel
import org.guardedsleep.app.ui.model.AlertSettingUi
import org.guardedsleep.app.ui.model.ChannelPlanUi
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.guardedsleep_core.LinkEvent
import uniffi.guardedsleep_core.LinkState

/**
 * A re-report of a running noise event (`alarm-on-intermittent-crying`, `parent-alerts` "Short
 * vibration in the running event"): the core emits `ShortVibration`, the platform gives exactly one
 * short vibration and starts nothing else. When it is calm is the core's decision, not tested here.
 */
class ShortVibrationTest {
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

    // spec: parent-alerts/short-vibration-in-the-running-event
    @Test
    fun aReReportGivesOneShortVibrationAndNothingElse() {
        connect()
        event(LinkEvent.NoiseAlertStarted(1UL, false, false))
        event(LinkEvent.NoiseAlert(0.4, false, 1UL, false))
        val alertsBefore = sink.fullNoiseAlerts
        val activeBefore = model.state.value.noiseAlertActive
        clock.advance(30_000)

        event(LinkEvent.ShortVibration(1UL))

        assertEquals("one short vibration", 1, sink.pulses)
        assertEquals("no channel vibration", 0, sink.vibrations)
        assertEquals("no warning tone", 0, sink.warningTones)
        assertEquals("no new full-screen alert", alertsBefore, sink.fullNoiseAlerts)
        assertEquals("no tone or audio", emptyList<String>(), effects.alertPlayed)
        assertTrue("audible: ${effects.muted}", effects.muted.none { !it })
        assertTrue(model.state.value.audioMuted)
        assertEquals(activeBefore, model.state.value.noiseAlertActive)
    }

    // spec: parent-alerts/short-vibration-in-the-running-event
    @Test
    fun withVibrationOffAReReportDoesNothingAtAll() {
        connect()
        model.setAlertSetting(
            AlertSettingUi(ChannelPlanUi(on = false, delayMs = 0), ChannelPlanUi(true, 0))
        )
        event(LinkEvent.NoiseAlertStarted(1UL, false, false))
        event(LinkEvent.NoiseAlert(0.4, false, 1UL, false))

        event(LinkEvent.ShortVibration(1UL))

        assertEquals(0, sink.pulses)
        assertEquals(0, sink.vibrations)
        assertEquals(emptyList<String>(), effects.alertPlayed)
    }
}
