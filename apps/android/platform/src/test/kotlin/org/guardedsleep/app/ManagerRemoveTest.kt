package org.guardedsleep.app

import java.util.concurrent.CopyOnWriteArrayList
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.Role
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.guardedsleep_core.LinkEvent
import uniffi.guardedsleep_core.LinkInput
import uniffi.guardedsleep_core.ManageOutcome

/**
 * Slice 3 of `parent-manager-role`: a manager's removal request, through real [LinkController]s and
 * the real core hub over the fake relay. The platform deletes the pairing the core names and leaves
 * the running link alone.
 */
class ManagerRemoveTest : LinkHarness() {
    private val one = ConnectionId("1")
    private val two = ConnectionId("2")

    private val events = CopyOnWriteArrayList<LinkEvent>()

    private fun places() =
        events.filterIsInstance<LinkEvent.ManagePlaces>().lastOrNull()?.places.orEmpty()

    // spec: parent-manager/remove-a-parent-device-that-is-offline
    // spec: parent-manager/slot-is-free
    // spec: link-supervision/removal-does-not-touch-running-links-failure-guard
    @Test
    fun aManagerRemovesAnOfflineParentDeviceAndTheRunningLinkStays() {
        val (baby, dad) = managerOnline(events)

        dad.controller.manageInput(LinkInput.RequestManageList)
        await("list arrives") { places().size == 2 }
        val mum = places().first { it.name == "Mum's phone" }
        assertTrue(mum.removable)
        assertTrue(places().first { it.you }.manager)

        dad.controller.manageInput(LinkInput.RemoveParentDevice(mum.id))
        await("result arrives") {
            events.filterIsInstance<LinkEvent.ManageResult>().any {
                it.outcome == ManageOutcome.REMOVED
            }
        }
        await("pairing deleted") { baby.pairings.savedIds(Role.BABY) == listOf(one) }
        assertEquals(LinkPhase.CONNECTED, dad.controller.parent.value.link.phase)
    }

    // spec: parent-manager/not-a-manager-failure
    // spec: parent-manager/request-without-the-parent-secret-attack
    @Test
    fun aParentWithoutThePermissionCannotRemoveAnything() {
        val (baby, dad) = managerOnline(events)
        baby.controller.setConnectionManager(Role.BABY, one, false)

        dad.controller.manageInput(LinkInput.RemoveParentDevice(1u))
        dad.controller.manageInput(LinkInput.RequestManageList)
        scheduler.advanceBy(3_000)

        assertEquals(listOf(one, two), baby.pairings.savedIds(Role.BABY))
    }
}
