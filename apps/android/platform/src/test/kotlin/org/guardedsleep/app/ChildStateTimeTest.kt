package org.guardedsleep.app

import org.guardedsleep.app.fixtures.RecordingSink
import org.guardedsleep.app.link.ParentModel
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test
import uniffi.guardedsleep_core.ChildStateMode
import uniffi.guardedsleep_core.LinkEvent
import uniffi.guardedsleep_core.LinkState

/**
 * `one-quiet-rule`: the clock times of the child state are the receipt time plus the remaining time
 * the core names; the platform counts no minutes of its own (layer rule, safety timing in the
 * core).
 */
class ChildStateTimeTest {
    private val clock = FakeClock()
    private val model = ParentModel(clock, RecordingSink(), RecordingEffects()) { 0.12 }

    private fun event(e: LinkEvent) = model.onEvent(e, clock.now)

    private fun other(until: ULong?) =
        LinkEvent.OtherChildState(ChildStateMode.VISIT, "Anna", null, until)

    // spec: parent-alerts/the-other-parent-goes-to-the-child
    @Test
    fun theOtherParentsTimeIsTheReceiptTimePlusTheRemainingTime() {
        event(other(600_000UL))
        assertEquals(clock.wall + 600_000L, model.state.value.otherChildState?.untilWallMs)
    }

    @Test
    fun aVisitWithoutATimeStaysWithTheChildOnly() {
        event(other(null))
        assertNull(model.state.value.otherChildState?.untilWallMs)
    }

    // spec: parent-alerts/with-the-child-while-no-alert-runs
    @Test
    fun theHoldersTimeIsTheReceiptTimePlusTheCoresRemainingTime() {
        model.onStatus(status(LinkState.CONNECTED), clock.now)
        model.childStarted(org.guardedsleep.app.ui.model.ChildModeUi.VISIT, clock.now)
        assertNull(model.state.value.childState?.untilWallMs)
        event(LinkEvent.OwnChildStateTime(1_800_000UL))
        assertEquals(clock.wall + 1_800_000L, model.state.value.childState?.untilWallMs)
    }
}
