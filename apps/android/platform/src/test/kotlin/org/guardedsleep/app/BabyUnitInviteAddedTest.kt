package org.guardedsleep.app

import kotlin.math.abs
import org.guardedsleep.app.ui.model.InviteUi
import org.guardedsleep.app.ui.model.Role
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** What the parents and the list see of a device that the baby unit added (`baby-unit-invite`). */
class BabyUnitInviteAddedTest : BabyInviteRig() {
    // spec: parent-invite/added-at-the-baby-unit
    @Test
    fun theAddTimeIsStoredWithTheNewPairingAndTheRowCarriesIt() {
        val n = night(saved = 1, listening = 1)
        val tablet = scanned(n)
        val addedAt = scheduler.wallMs()
        addsIt(n, tablet)

        val row = n.baby.controller.app.value.connections.last()
        assertTrue(abs(addedAt - checkNotNull(row.addedAtMs)) < 5_000)
        // The sealed record holds it; the first parent's own record has none.
        val stored = n.baby.pairings.store(Role.BABY, row.id).load()
        assertNotNull(stored?.addedAtMs)
        assertNull(
            n.baby.pairings
                .store(Role.BABY, n.baby.pairings.ids(Role.BABY).first())
                .load()
                ?.addedAtMs
        )
    }

    // spec: parent-invite/babysitter-adds-her-own-phone
    @Test
    fun theSecondParentDeviceGetsTheNoticeWithoutTheNewName() {
        val n = night(saved = 2, listening = 2)
        val tablet = scanned(n)
        addsIt(n, tablet, placeFree = false)
        scheduler.runUntilIdle()
        // Grandma's tablet is saved, and no state of a listening parent carries its name.
        n.parents.forEach { p ->
            assertFalse(p.controller.parent.value.toString().contains("Grandma"))
            assertFalse(p.controller.app.value.toString().contains("Grandma"))
        }
        assertEquals(3, n.baby.controller.app.value.connections.size)
    }

    // spec: link-supervision/removed-and-pending-devices-stay-off-the-list
    @Test
    fun aPendingDeviceNeverGetsARowAlsoAfterTheScreenClosedWithoutAdd() {
        val n = night(saved = 1, listening = 1)
        scanned(n)
        assertEquals(1, n.baby.controller.app.value.connections.size)
        n.baby.controller.cancelBabyInvite()
        await("the invite ended") {
            n.baby.babyInvite() !is InviteUi.Showing && n.baby.babyInvite() !is InviteUi.Joined
        }
        scheduler.runUntilIdle()
        assertEquals(1, n.baby.controller.app.value.connections.size)
        assertEquals(1, n.baby.pairings.savedIds(Role.BABY).size)
    }
}
