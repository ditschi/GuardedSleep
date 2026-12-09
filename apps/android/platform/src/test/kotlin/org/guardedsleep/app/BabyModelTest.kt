package org.guardedsleep.app

import org.guardedsleep.app.link.BabyModel
import org.guardedsleep.app.link.ElapsedMs
import org.guardedsleep.app.link.OwnBattery
import org.guardedsleep.app.ui.model.LinkHint
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.ParentDevicesUi
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.guardedsleep_core.HubStatus
import uniffi.guardedsleep_core.LinkEvent
import uniffi.guardedsleep_core.LinkState

class BabyModelTest {
    private val clock = FakeClock()
    private val model = BabyModel(clock)

    private fun hub(connected: Int, total: Int) =
        HubStatus(connected.toUByte(), total.toUByte(), emptyList())

    @Test
    fun aForgottenRunsLaterStatusDoesNotUndoTheTrustedSeatsOfTheHub() {
        model.onParentDevices(hub(connected = 1, total = 2))
        model.onStatus(status(LinkState.RECONNECTING), clock.now)
        assertEquals(LinkPhase.CONNECTED, model.state.value.link.phase)
        // The hub's next report is what the screen follows: no trusted seat left.
        model.onParentDevices(hub(connected = 0, total = 2))
        assertEquals(LinkPhase.RECONNECTING, model.state.value.link.phase)
    }

    @Test
    fun theBabyCountsItsTwoPlacesNotTheSavedParents() {
        model.onParentDevices(hub(connected = 1, total = 5))
        assertEquals(ParentDevicesUi(1, 2), model.state.value.parentDevices)
    }

    @Test
    fun theParentsListenIntentReachesTheBabyScreenAndIsReset() {
        assertFalse(model.state.value.parentListening)
        model.onEvent(LinkEvent.ListenChanged(true), clock.now)
        assertTrue(model.state.value.parentListening)
        model.onEvent(LinkEvent.ListenChanged(false), clock.now)
        assertFalse(model.state.value.parentListening)
    }

    @Test
    fun theParentsNameShowsOnlyWhileConnected() {
        model.onEvent(LinkEvent.ParentConnected("Pixel 8"), clock.now)
        assertNull(model.state.value.parentName)
        model.onStatus(status(LinkState.CONNECTED), clock.now)
        assertEquals("Pixel 8", model.state.value.parentName)
        model.onStatus(status(LinkState.RECONNECTING), clock.now)
        assertNull(model.state.value.parentName)
        model.reset()
        model.onStatus(status(LinkState.CONNECTED), clock.now)
        assertNull(model.state.value.parentName)
    }

    @Test
    fun theFirstContactStartsOnceAndResetsWithTheRun() {
        assertNull(model.state.value.firstContactElapsedMs)
        model.onEvent(LinkEvent.ParentConnected("Pixel 8"), ElapsedMs(5_000))
        model.onEvent(LinkEvent.ParentConnected("Pixel 8"), ElapsedMs(9_000))
        assertEquals(5_000L, model.state.value.firstContactElapsedMs)
        model.reset()
        assertNull(model.state.value.firstContactElapsedMs)
    }

    @Test
    fun theOwnBatteryAndTheChargerSeenFollowThePlatformReadings() {
        assertNull(model.state.value.ownBatteryPct)
        assertFalse(model.state.value.chargerSeen)
        // Unplugged from the start: no charger was seen, so an unplug is not news.
        model.onOwnBattery(OwnBattery(64, false))
        assertEquals(64, model.state.value.ownBatteryPct)
        assertFalse(model.state.value.ownPlugged)
        assertFalse(model.state.value.chargerSeen)
        model.onOwnBattery(OwnBattery(65, true))
        assertTrue(model.state.value.ownPlugged)
        assertTrue(model.state.value.chargerSeen)
        // Pulled out: the charger stays seen, so the kiosk can say it is no longer charging.
        model.onOwnBattery(OwnBattery(64, false))
        assertFalse(model.state.value.ownPlugged)
        assertTrue(model.state.value.chargerSeen)
        // Other state changes keep it.
        model.onStatus(status(LinkState.CONNECTED), clock.now)
        assertEquals(64, model.state.value.ownBatteryPct)
        assertTrue(model.state.value.chargerSeen)
    }

    @Test
    fun aNewRunClearsTheOwnBattery() {
        model.onOwnBattery(OwnBattery(80, true))
        model.reset()
        assertNull(model.state.value.ownBatteryPct)
        assertFalse(model.state.value.ownPlugged)
        assertFalse(model.state.value.chargerSeen)
    }

    @Test
    fun anUnknownParentAttemptSetsTheWarningUntilReset() {
        assertFalse(model.state.value.securityWarning)
        model.onEvent(LinkEvent.SecurityWarning("unknown_parent_attempt"), clock.now)
        assertTrue(model.state.value.securityWarning)
        model.reset()
        assertFalse(model.state.value.securityWarning)
    }

    @Test
    fun calmHintsComeAndGoAndUnknownOnesAreIgnored() {
        model.onEvent(LinkEvent.Hint("clock_skew", true), clock.now)
        model.onEvent(LinkEvent.Hint("something_new", true), clock.now)
        assertEquals(setOf(LinkHint.CLOCK_SKEW), model.state.value.link.hints)
        model.onStatus(status(LinkState.CONNECTED), clock.now)
        assertEquals(setOf(LinkHint.CLOCK_SKEW), model.state.value.link.hints)
        model.onEvent(LinkEvent.Hint("clock_skew", false), clock.now)
        assertTrue(model.state.value.link.hints.isEmpty())
    }

    @Test
    fun otherSettingsSurviveTheListenEvent() {
        model.setSettings(0.3f, 7)
        model.onEvent(LinkEvent.ListenChanged(true), clock.now)
        assertEquals(0.3f, model.state.value.threshold, 0.0001f)
        assertEquals(7, model.state.value.holdSeconds)
    }
}
