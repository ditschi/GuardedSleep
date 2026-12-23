package org.guardedsleep.app

import org.guardedsleep.app.link.InviteGate
import org.guardedsleep.app.link.InviteLock
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.InviteRefusalUi
import org.guardedsleep.app.ui.model.InviteUi
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.ManageEntryUi
import org.guardedsleep.app.ui.model.PairingPhase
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
class BabyUnitInviteTest : LinkHarness() {
    private val unlocked =
        object : InviteGate {
            override fun lock() = InviteLock.UNLOCKED

            override fun requestUnlock() = Unit
        }

    /** One baby unit with [saved] saved parent devices; the first [listening] are started. */
    private class Night(val baby: Unit2, val parents: List<Unit2>)

    private fun night(saved: Int, listening: Int): Night {
        val baby = unit("baby", Role.BABY, UnitOptions(lan = RecordingLan()))
        (1..saved).forEach {
            baby.pairings
                .store(Role.BABY, ConnectionId("$it"))
                .save(savedPairing(it, "Parent $it", manager = it == 1))
        }
        baby.controller.chooseRole(Role.BABY)
        val parents =
            (1..listening).map {
                unit("parent-$it", Role.PARENT, UnitOptions(inviteGate = unlocked)).also { p ->
                    p.pairings.store(Role.PARENT, ConnectionId("1")).save(savedPairing(it, "Baby"))
                    p.controller.chooseRole(Role.PARENT)
                }
            }
        baby.controller.startMonitoring()
        parents.forEach { it.controller.startMonitoring() }
        parents.forEach {
            await("connected") { it.controller.parent.value.link.phase == LinkPhase.CONNECTED }
        }
        // The baby unit's own hub starts on the runners' first tick, also with nobody listening.
        scheduler.runUntilIdle()
        return Night(baby, parents)
    }

    private fun Unit2.babyInvite() = controller.baby.value.invite

    /** The baby unit shows its code; the third device scans it and waits for the answer. */
    private fun scanned(n: Night): Unit2 {
        n.baby.controller.addParentDevice()
        await("the baby unit shows a code") { n.baby.babyInvite() is InviteUi.Showing }
        // The code screen is composed and in front: it tells the core someone is looking.
        n.baby.controller.babyInviteInFront(true)
        val text = (n.baby.babyInvite() as InviteUi.Showing).text
        val tablet = unit("tablet", Role.PARENT, UnitOptions(deviceName = "Grandma's tablet"))
        tablet.controller.submitPairingCode(text)
        await("the baby unit asks") { n.baby.babyInvite() is InviteUi.Joined }
        return tablet
    }

    /**
     * The person at the baby unit taps "Add". The tablet ends up paired when a place is free; with
     * both places held it is saved but waits for a place.
     */
    private fun addsIt(n: Night, tablet: Unit2, placeFree: Boolean = true) {
        val before = n.baby.pairings.savedIds(Role.BABY).size
        n.baby.controller.answerBabyInvite(true)
        await("the new device is saved") { n.baby.pairings.savedIds(Role.BABY).size == before + 1 }
        if (placeFree) {
            await("tablet paired", 8_000) {
                tablet.controller.pairing.value?.phase == PairingPhase.PAIRED
            }
        }
    }

    private fun rowStatus(n: Night, place: Int) =
        n.baby.controller.app.value.connections.getOrNull(place - 1)?.status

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
