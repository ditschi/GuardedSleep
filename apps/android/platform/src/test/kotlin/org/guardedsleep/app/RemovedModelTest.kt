package org.guardedsleep.app

import org.guardedsleep.app.fixtures.RecordingSink
import org.guardedsleep.app.fixtures.SinkEvent
import org.guardedsleep.app.link.ParentModel
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.guardedsleep_core.LinkEvent

/**
 * `parent-manager-role` slice 4: what the parent model shows when the baby device proves a manager
 * removed this device. The core decides; the model shows one card and posts one notification.
 */
class RemovedModelTest {
    private val clock = FakeClock()
    private val sink = RecordingSink()
    private val model = ParentModel(clock, sink, RecordingEffects()) { 0.12 }

    // spec: parent-manager/delivered
    @Test
    fun theCardShowsOnceWithOneNotificationAndTheSavedPairingGoes() {
        var deleted = 0
        model.onRemovedByManager = { deleted++ }
        model.onEvent(LinkEvent.Removed, clock.now)
        model.onEvent(LinkEvent.Removed, clock.now)
        assertTrue(model.state.value.removed)
        assertEquals(1, deleted)
        assertEquals(1, sink.events.count { it == SinkEvent.RemovedNotification(true) })
    }

    // spec: parent-manager/delivered
    @Test
    fun okEndsTheCardAndItsNotification() {
        model.onEvent(LinkEvent.Removed, clock.now)
        model.acknowledgeRemoved()
        assertFalse(model.state.value.removed)
        assertEquals(SinkEvent.RemovedNotification(false), sink.events.last())
    }
}
