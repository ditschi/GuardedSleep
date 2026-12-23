package org.guardedsleep.app

import java.io.File
import org.guardedsleep.app.ui.model.InviteUi
import org.guardedsleep.app.ui.model.PairingPhase
import org.guardedsleep.app.ui.model.Role
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * Slice 3 of `baby-unit-invite`: how the baby unit's own invite ends in the platform. The core
 * decides; the platform sends the alive sign only while the invite screen is in front and cancels
 * on a lock or on leaving the screen. Nothing of the invite is persisted.
 */
class BabyUnitInviteEndsTest : BabyInviteRig() {
    private fun Night.showing(): InviteUi.Showing {
        baby.controller.addParentDevice()
        await("the baby unit shows a code") { baby.babyInvite() is InviteUi.Showing }
        return baby.babyInvite() as InviteUi.Showing
    }

    /** A late "Add" after the invite ended: nothing is stored and the tablet is not paired. */
    private fun assertAddStoresNothing(n: Night, tablet: Unit2) {
        n.baby.controller.answerBabyInvite(true)
        scheduler.advanceBy(5_000)
        assertEquals(1, n.baby.pairings.savedIds(Role.BABY).size)
        assertNotEquals(PairingPhase.PAIRED, tablet.controller.pairing.value?.phase)
    }

    /** True when [text] is in any file the units wrote below the test folder. */
    private fun storedAnywhere(text: String) =
        tmp.root.walkTopDown().filter(File::isFile).any { String(it.readBytes()).contains(text) }

    // spec: parent-invite/the-screen-stops-reporting-failure-guard
    @Test
    fun theAliveSignGoesOnlyWhileTheInviteScreenIsInFront() {
        val n = night(saved = 1, listening = 0)
        n.showing()
        // Nobody reports the screen in front: the core ends the invite after 15 s of silence.
        scheduler.advanceBy(20_000)
        assertFalse(n.baby.babyInvite() is InviteUi.Showing)

        n.baby.controller.cancelBabyInvite()
        n.showing()
        n.baby.controller.babyInviteInFront(true)
        // In front: the sign repeats on the runners' ticks, far past the 15 s of silence.
        scheduler.advanceBy(60_000)
        assertTrue(n.baby.babyInvite() is InviteUi.Showing)
    }

    // spec: parent-invite/baby-unit-locked-while-the-code-shows-failure
    @Test
    fun theKioskLockCancelsTheInviteAndANewDeviceIsNotAdded() {
        val n = night(saved = 1, listening = 0)
        val tablet = scanned(n)
        n.baby.controller.setKioskLocked(true)
        assertNull(n.baby.babyInvite())
        n.baby.controller.setKioskLocked(false)
        assertNull("unlocking shows neither code nor question", n.baby.babyInvite())
        assertAddStoresNothing(n, tablet)
    }

    // spec: parent-invite/baby-unit-locked-while-the-code-shows-failure
    @Test
    fun aScanOfTheOldCodeAfterTheLockIsNotAdded() {
        val n = night(saved = 1, listening = 0)
        val code = n.showing().text
        n.baby.controller.babyInviteInFront(true)
        n.baby.controller.setKioskLocked(true)
        val tablet = unit("late", Role.PARENT, UnitOptions(deviceName = "Late tablet"))
        tablet.controller.submitPairingCode(code)
        scheduler.advanceBy(10_000)
        assertNull(n.baby.babyInvite())
        assertEquals(1, n.baby.pairings.savedIds(Role.BABY).size)
    }

    // spec: parent-invite/baby-unit-locked-while-the-code-shows-failure
    @Test
    fun theScreenTurningOffEndsTheInviteAndALateAddStoresNothing() {
        val n = night(saved = 1, listening = 0)
        val tablet = scanned(n)
        // Screen off or another app in front: the invite screen leaves the front.
        n.baby.controller.babyInviteInFront(false)
        assertNull(n.baby.babyInvite())
        assertAddStoresNothing(n, tablet)
    }

    // spec: parent-invite/monitoring-stops-failure
    @Test
    fun stoppingMonitoringEndsTheInvite() {
        val n = night(saved = 1, listening = 0)
        val tablet = scanned(n)
        n.baby.controller.stopMonitoring()
        scheduler.runUntilIdle()
        assertNull(n.baby.babyInvite())
        assertAddStoresNothing(n, tablet)
    }

    // spec: parent-invite/app-restarts-failure
    @Test
    fun anInviteLeavesNothingBehindForARestart() {
        val n = night(saved = 1, listening = 0)
        val code = n.showing().text
        n.baby.controller.babyInviteInFront(true)
        val tablet = unit("tablet", Role.PARENT, UnitOptions(deviceName = "Grandma's tablet"))
        tablet.controller.submitPairingCode(code)
        await("the baby unit asks") { n.baby.babyInvite() is InviteUi.Joined }
        // Nothing of the invite is on disk or in the pairing store.
        assertFalse("the invite text is on disk", storedAnywhere(code))
        assertEquals(1, n.baby.pairings.savedIds(Role.BABY).size)
        // The app restarts: a new controller on the same stores has no invite.
        val again =
            unit(
                "baby-again",
                null,
                UnitOptions(settings = n.baby.settings, pairings = n.baby.pairings),
            )
        assertNull(again.controller.baby.value.invite)
        assertNotEquals(PairingPhase.PAIRED, tablet.controller.pairing.value?.phase)
    }

    // spec: pairing/no-copyable-text-while-monitoring
    @Test
    fun theCodeOfAMonitoringBabyUnitIsNeverWrittenDown() {
        val n = night(saved = 1, listening = 0)
        val code = n.showing().text
        n.baby.controller.babyInviteInFront(true)
        scheduler.advanceBy(10_000)
        assertFalse(storedAnywhere(code))
        assertFalse(n.baby.babyInvite().toString().contains(code))
    }
}
