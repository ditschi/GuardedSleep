package org.guardedsleep.app

import org.guardedsleep.app.alerts.Notice
import org.guardedsleep.app.fixtures.RecordingSink
import org.guardedsleep.app.link.ParentModel
import org.guardedsleep.app.ui.model.AlertSettingUi
import org.guardedsleep.app.ui.model.ChannelPlanUi
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.guardedsleep_core.AlertChannel
import uniffi.guardedsleep_core.LinkEvent
import uniffi.guardedsleep_core.LinkState

/**
 * The test alert with the active setting (`rework-noise-alerting` 5.5, `parent-alerts` "Test
 * alert"): the core runs it as an ordinary, compressed event (`link/tests/test_alert.rs`); the
 * platform vibrates and shows it, plays nothing the setting excludes, and leaves no "missed alert"
 * behind.
 */
class CompressedTestAlertTest {
    private val clock = FakeClock()
    private val sink = RecordingSink()
    private val effects = RecordingEffects()
    private val vibrateOnly = AlertSettingUi(ChannelPlanUi(true, 0), ChannelPlanUi(false, 0))
    private val model = ParentModel(clock, sink, effects, discreet = { true }) { 0.12 }

    private fun event(e: LinkEvent) = model.onEvent(e, clock.now)

    private fun connect() {
        model.onStatus(status(LinkState.CONNECTING), clock.now)
        clock.advance(500)
        model.onStatus(status(LinkState.CONNECTED), clock.now)
    }

    /** What the core now emits for a test: an event start, the labelled alert, the channels. */
    private fun startTest() {
        event(LinkEvent.NoiseAlertStarted(1UL, false, true))
        event(LinkEvent.NoiseAlert(0.4, true, false, 1UL, false))
        event(LinkEvent.AlertChannelDue(1UL, AlertChannel.VIBRATION))
    }

    // spec: parent-alerts/test-with-vibrate-only
    @Test
    fun aTestInVibrateOnlyShowsTheAlertAndPlaysNeitherToneNorAudio() {
        model.setAlertSetting(vibrateOnly)
        connect()
        startTest()
        assertEquals(true, sink.noise.last().second)
        assertEquals(true, effects.muted.last())
        assertEquals(emptyList<String>(), effects.alertPlayed)
        assertEquals(1, effects.tests)
        assertTrue(model.state.value.noiseIsTest)
    }

    // spec: parent-alerts/test-before-going-to-bed
    @Test
    fun aTestThatEndsUnreactedLeavesNoMissedAlert() {
        connect()
        startTest()
        clock.advance(25_000)
        event(LinkEvent.NoiseEnded(1UL, 0UL, clock.elapsed.toULong(), false))
        assertEquals(emptyList<Notice>(), sink.notices)
    }
}
