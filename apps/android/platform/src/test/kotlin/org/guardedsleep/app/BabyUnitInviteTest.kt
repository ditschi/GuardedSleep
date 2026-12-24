package org.guardedsleep.app

import org.guardedsleep.app.ui.model.InviteRefusalUi
import org.guardedsleep.app.ui.model.InviteUi
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.ManageEntryUi
import org.guardedsleep.app.ui.model.ParentDeviceStatus
import org.guardedsleep.app.ui.model.Role
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * Slice 1 of `baby-unit-invite`: the unlocked baby unit opens an invite itself, a third device
 * scans it, the baby unit confirms. The core decides; the platform only forwards. Red until the
 * platform opens the invite (tasks 1.3).
 */
class BabyUnitInviteTest : BabyInviteRig() {
    // spec: parent-invite/grandma-is-added-at-the-cot
    // spec: parent-invite/add
    @Test
    fun grandmaIsAddedAtTheCotAndMumStaysConnected() {
        val n = night(saved = 1, listening = 1)
        val tablet = scanned(n)
        val asked = n.baby.babyInvite() as InviteUi.Joined
        assertEquals("Grandma's tablet", asked.deviceName)
        assertEquals(tablet.controller.pairing.value?.checkCode, asked.check)
        assertEquals("nothing is stored before Add", 1, n.baby.pairings.savedIds(Role.BABY).size)

        addsIt(n, tablet)
        assertEquals(2, n.baby.pairings.savedIds(Role.BABY).size)
        assertEquals(ParentDeviceStatus.CONNECTED, rowStatus(n, 2))
        assertEquals(LinkPhase.CONNECTED, n.parents[0].controller.parent.value.link.phase)
        assertEquals(null, n.baby.babyInvite())
    }

    // spec: parent-invite/both-places-held
    @Test
    fun withBothPlacesHeldTheNewDeviceIsSavedAndNobodyDrops() {
        val n = night(saved = 2, listening = 2)
        val tablet = scanned(n)
        addsIt(n, tablet, placeFree = false)
        assertEquals(3, n.baby.pairings.savedIds(Role.BABY).size)
        assertEquals(ParentDeviceStatus.PLACES_FULL, rowStatus(n, 3))
        n.parents.forEach {
            assertEquals(LinkPhase.CONNECTED, it.controller.parent.value.link.phase)
        }
    }

    // spec: parent-invite/ten-parent-devices-saved-failure
    @Test
    fun withTenParentDevicesSavedNoCodeIsShown() {
        val n = night(saved = 10, listening = 0)
        n.baby.controller.addParentDevice()
        await("the baby unit says it is full") {
            n.baby.babyInvite() == InviteUi.Refused(InviteRefusalUi.FULL)
        }
        assertEquals(10, n.baby.pairings.savedIds(Role.BABY).size)
    }

    // spec: parent-invite/mum-s-invite-is-open-failure
    @Test
    fun whileMumsInviteIsOpenTheBabyUnitShowsNoCode() {
        val n = night(saved = 2, listening = 1)
        val mum = n.parents[0]
        await("manager entry") {
            mum.controller.parent.value.manageEntry == ManageEntryUi.AVAILABLE
        }
        mum.controller.requestInvite()
        await("mum's code") { mum.controller.parent.value.invite is InviteUi.Showing }

        n.baby.controller.addParentDevice()
        await("the baby unit says an invite is open") {
            n.baby.babyInvite() == InviteUi.Refused(InviteRefusalUi.BUSY)
        }
        assertTrue(mum.controller.parent.value.invite is InviteUi.Showing)
    }

    // spec: parent-invite/the-baby-unit-s-invite-is-open-failure
    @Test
    fun whileTheBabyUnitsInviteIsOpenMumIsToldAnInviteIsOpen() {
        val n = night(saved = 2, listening = 1)
        val mum = n.parents[0]
        await("manager entry") {
            mum.controller.parent.value.manageEntry == ManageEntryUi.AVAILABLE
        }
        n.baby.controller.addParentDevice()
        await("the baby unit shows a code") { n.baby.babyInvite() is InviteUi.Showing }

        mum.controller.requestInvite()
        await("mum is told an invite is open") {
            mum.controller.parent.value.invite == InviteUi.Refused(InviteRefusalUi.BUSY)
        }
        assertTrue(n.baby.babyInvite() is InviteUi.Showing)
    }

    // spec: parent-invite/no-parent-device-is-connected
    @Test
    fun aFriendIsAddedWhileNoParentDeviceIsConnected() {
        val n = night(saved = 1, listening = 0)
        val tablet = scanned(n)
        addsIt(n, tablet)
        tablet.controller.startMonitoring()
        await("friend connected", 8_000) {
            tablet.controller.parent.value.link.phase == LinkPhase.CONNECTED
        }
        assertEquals(2, n.baby.pairings.savedIds(Role.BABY).size)
    }
}
