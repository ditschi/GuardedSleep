package org.guardedsleep.app

import org.guardedsleep.app.fixtures.RecordingSink
import org.guardedsleep.app.link.BabyModel
import org.guardedsleep.app.link.ParentModel
import org.guardedsleep.app.ui.model.CauseHint
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test
import uniffi.guardedsleep_core.LinkEvent
import uniffi.guardedsleep_core.LinkState

/**
 * `alpha-connection-model` 5.3 (security review of 3.4, M7): the core refuses to send an SDP that
 * outgrows its envelope class and says so with `Failed("signal_oversized")`. The contract turns
 * that into a visible cause instead of a silent outage.
 */
class SignalOversizedTest {
    private val clock = FakeClock()
    private val oversized = LinkEvent.Failed("signal_oversized")

    @Test
    fun theParentShowsTheCauseUntilTheLinkConnects() {
        val model = ParentModel(clock, RecordingSink(), RecordingEffects()) { 0.12 }
        model.onStatus(status(LinkState.CONNECTING), clock.now)
        model.onEvent(oversized, clock.now)
        assertEquals(CauseHint.SIGNAL_TOO_LARGE, model.state.value.link.causeHint)
        model.onStatus(status(LinkState.CONNECTED), clock.now)
        assertNull(model.state.value.link.causeHint)
    }

    @Test
    fun theBabyShowsTheCauseAndAResetClearsIt() {
        val model = BabyModel(clock)
        model.onStatus(status(LinkState.CONNECTING), clock.now)
        model.onEvent(oversized, clock.now)
        assertEquals(CauseHint.SIGNAL_TOO_LARGE, model.state.value.link.causeHint)
        model.reset()
        model.onStatus(status(LinkState.CONNECTING), clock.now)
        assertNull(model.state.value.link.causeHint)
    }

    @Test
    fun otherFailuresDoNotSetIt() {
        val model = BabyModel(clock)
        model.onStatus(status(LinkState.CONNECTING), clock.now)
        model.onEvent(LinkEvent.Failed("something_else"), clock.now)
        assertNull(model.state.value.link.causeHint)
    }
}
