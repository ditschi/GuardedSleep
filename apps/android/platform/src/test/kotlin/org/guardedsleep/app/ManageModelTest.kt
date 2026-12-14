package org.guardedsleep.app

import org.guardedsleep.app.fixtures.RecordingSink
import org.guardedsleep.app.fixtures.SinkEvent
import org.guardedsleep.app.link.ParentModel
import org.guardedsleep.app.ui.model.ManageAnswerUi
import org.guardedsleep.app.ui.model.ManageEntryUi
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.guardedsleep_core.DeviceStatus
import uniffi.guardedsleep_core.LinkEvent
import uniffi.guardedsleep_core.ManageOutcome
import uniffi.guardedsleep_core.ManagedPlace
import uniffi.guardedsleep_core.Ringer

/**
 * `parent-manager-role` slice 5: what the parent model shows of the manager role. The baby unit's
 * status says whether managing exists; the core decides everything else.
 */
class ManageModelTest {
    private val clock = FakeClock()
    private val sink = RecordingSink()
    private val model = ParentModel(clock, sink, RecordingEffects()) { 0.12 }

    private fun peer(manager: Boolean?, changes: UByte? = null) =
        LinkEvent.PeerStatus(
            DeviceStatus(
                null,
                null,
                Ringer.NORMAL,
                null,
                null,
                null,
                null,
                null,
                null,
                null,
                null,
                null,
                emptyList(),
                null,
                null,
                null,
                null,
                null,
                null,
                null,
                null,
                null,
                null,
                null,
                manager,
                changes,
            )
        )

    private fun place(id: UInt, you: Boolean = false) =
        ManagedPlace(id, "Phone $id", true, false, you, !you)

    // spec: parent-manager/old-baby-unit
    @Test
    fun aStatusWithoutTheFieldOffersTheUpdateHintAndNoTimerGuess() {
        model.onEvent(peer(null), clock.now)
        assertEquals(ManageEntryUi.NEEDS_UPDATE, model.state.value.manageEntry)
    }

    @Test
    fun aManagerOffersTheScreenAndAnotherParentNothing() {
        model.onEvent(peer(true), clock.now)
        assertEquals(ManageEntryUi.AVAILABLE, model.state.value.manageEntry)
        model.onEvent(peer(false), clock.now)
        assertEquals(ManageEntryUi.HIDDEN, model.state.value.manageEntry)
    }

    @Test
    fun theListNumbersThePlacesAndARemovalLeavesItAtOnce() {
        model.onEvent(
            LinkEvent.ManagePlaces(listOf(place(1u, you = true), place(2u)), 2u),
            clock.now,
        )
        assertEquals(listOf(1, 2), model.state.value.places?.places?.map { it.position })
        model.onEvent(LinkEvent.ManageResult(2u, ManageOutcome.REMOVED), clock.now)
        val shown = model.state.value.places
        assertEquals(listOf(1L), shown?.places?.map { it.id })
        assertEquals(ManageAnswerUi.REMOVED, shown?.answer)
    }

    // spec: parent-manager/dad-s-phone-is-dark
    @Test
    fun aChangeShowsOneQuietNoticeUntilOkAndOnlyALaterChangeBringsItBack() {
        model.onEvent(peer(true, 1u), clock.now)
        assertEquals(1, model.state.value.removalNotice)
        assertTrue(sink.events.any { it is SinkEvent.RemovalNoticeNotification })
        model.acknowledgeRemovalNotice()
        assertNull(model.state.value.removalNotice)
        model.onEvent(peer(true, 1u), clock.now)
        assertNull(model.state.value.removalNotice)
        model.onEvent(peer(true, 2u), clock.now)
        assertEquals(2, model.state.value.removalNotice)
    }

    // spec: parent-invite/names-stay-off-the-lock-screen-failure-guard
    @Test
    fun theNoticeCarriesNoDeviceNameToTheNotificationSink() {
        model.onEvent(LinkEvent.InviteJoined("Grandma's tablet", "4821"), clock.now)
        model.onEvent(peer(true, 1u), clock.now)
        assertTrue(sink.events.any { it is SinkEvent.RemovalNoticeNotification })
        assertTrue(sink.events.none { it.toString().contains("Grandma") })
    }
}
