package org.guardedsleep.app

import org.guardedsleep.app.link.BabyModel
import org.guardedsleep.app.ui.model.LinkHint
import org.guardedsleep.app.ui.model.ParentDeviceState
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.guardedsleep_core.HubLinkState
import uniffi.guardedsleep_core.HubLinkStatus
import uniffi.guardedsleep_core.HubStatus
import uniffi.guardedsleep_core.LinkEvent
import uniffi.guardedsleep_core.LinkState

class BabyModelTest {
    private val clock = FakeClock()
    private val model = BabyModel(clock)

    @Test
    fun theParentsListenIntentReachesTheBabyScreenAndIsReset() {
        assertFalse(model.state.value.parentListening)
        model.onEvent(0, LinkEvent.ListenChanged(true), clock.elapsed)
        assertTrue(model.state.value.parentListening)
        model.onEvent(0, LinkEvent.ListenChanged(false), clock.elapsed)
        assertFalse(model.state.value.parentListening)
    }

    @Test
    fun theHubStatusFlagsOnlyTheParentDeviceThatMustBePairedAgain() {
        val hub =
            HubStatus(
                1u,
                2u,
                listOf(
                    HubLinkStatus(0u, HubLinkState.CONNECTED, false),
                    HubLinkStatus(1u, HubLinkState.WAITING, true),
                ),
            )
        model.onHubStatus(hub, listOf("Mum", null))
        val devices = model.state.value.parentDevices
        assertEquals(listOf(false, true), devices.map { it.needsPairAgain })
        assertEquals(ParentDeviceState.CONNECTED, devices[0].state)
        // The other parent being connected does not hide it.
        assertEquals(1, devices.count { it.state == ParentDeviceState.CONNECTED })
    }

    @Test
    fun theParentsNameShowsOnlyWhileConnected() {
        model.onEvent(0, LinkEvent.ParentConnected("Pixel 8"), clock.elapsed)
        assertNull(model.state.value.parentName)
        model.onStatus(0, status(LinkState.CONNECTED), clock.elapsed)
        assertEquals("Pixel 8", model.state.value.parentName)
        model.onStatus(0, status(LinkState.RECONNECTING), clock.elapsed)
        assertNull(model.state.value.parentName)
        model.reset()
        model.onStatus(0, status(LinkState.CONNECTED), clock.elapsed)
        assertNull(model.state.value.parentName)
    }

    @Test
    fun anUnknownParentAttemptSetsTheWarningUntilReset() {
        assertFalse(model.state.value.securityWarning)
        model.onEvent(0, LinkEvent.SecurityWarning("unknown_parent_attempt"), clock.elapsed)
        assertTrue(model.state.value.securityWarning)
        model.reset()
        assertFalse(model.state.value.securityWarning)
    }

    @Test
    fun calmHintsComeAndGoAndUnknownOnesAreIgnored() {
        model.onEvent(0, LinkEvent.Hint("clock_skew", true), clock.elapsed)
        model.onEvent(0, LinkEvent.Hint("something_new", true), clock.elapsed)
        assertEquals(setOf(LinkHint.CLOCK_SKEW), model.state.value.link.hints)
        model.onStatus(0, status(LinkState.CONNECTED), clock.elapsed)
        assertEquals(setOf(LinkHint.CLOCK_SKEW), model.state.value.link.hints)
        model.onEvent(0, LinkEvent.Hint("clock_skew", false), clock.elapsed)
        assertTrue(model.state.value.link.hints.isEmpty())
    }

    @Test
    fun otherSettingsSurviveTheListenEvent() {
        model.setSettings(0.3f, 7)
        model.onEvent(0, LinkEvent.ListenChanged(true), clock.elapsed)
        assertEquals(0.3f, model.state.value.threshold, 0.0001f)
        assertEquals(7, model.state.value.holdSeconds)
    }
}
