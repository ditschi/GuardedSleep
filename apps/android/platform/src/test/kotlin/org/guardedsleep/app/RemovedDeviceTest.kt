package org.guardedsleep.app

import java.util.concurrent.CopyOnWriteArrayList
import org.guardedsleep.app.pairing.PairingPayload
import org.guardedsleep.app.pairing.StoredPairing
import org.guardedsleep.app.pairing.storedMailboxesFor
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.Role
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.guardedsleep_core.LinkEvent
import uniffi.guardedsleep_core.LinkInput
import uniffi.guardedsleep_core.ManageOutcome

/**
 * Slice 4 of `parent-manager-role`, through real controllers and the real core hub: a manager
 * removes an offline parent device, the baby keeps a tombstone (also across its own restart), the
 * removed device is told once and both sides forget it.
 */
class RemovedDeviceTest : LinkHarness() {
    private val one = ConnectionId("1")
    private val two = ConnectionId("2")
    private val events = CopyOnWriteArrayList<LinkEvent>()

    private fun psk(n: Int) = PairingPayload.b64(ByteArray(32) { n.toByte() })

    private fun saved(n: Int, name: String, manager: Boolean) =
        StoredPairing(
            psk(n),
            listOf("wss://fake.example"),
            true,
            parentSecretB64url = PairingPayload.b64(ByteArray(32) { (100 + n).toByte() }),
            mailboxes = storedMailboxesFor(listOf("wss://fake.example")),
            connectionName = name,
            manager = manager,
        )

    private fun removeMum(): Triple<Unit2, Unit2, Unit2> {
        val baby = unit("baby-hub", Role.BABY)
        baby.pairings.store(Role.BABY, one).save(saved(1, "Dad's phone", true))
        baby.pairings.store(Role.BABY, two).save(saved(2, "Mum's phone", false))
        baby.controller.chooseRole(Role.BABY)
        val dad = unit("parent-a", Role.PARENT, UnitOptions(eventTap = { events += it }))
        dad.pairings.store(Role.PARENT, one).save(saved(1, "Baby", false))
        dad.controller.chooseRole(Role.PARENT)
        val mum = unit("parent-b", Role.PARENT)
        mum.pairings.store(Role.PARENT, one).save(saved(2, "Baby", false))
        mum.controller.chooseRole(Role.PARENT)
        baby.controller.startMonitoring()
        dad.controller.startMonitoring()
        await("manager connected") { dad.controller.parent.value.link.phase == LinkPhase.CONNECTED }
        dad.controller.manageInput(LinkInput.RequestManageList)
        await("list arrives") {
            events.filterIsInstance<LinkEvent.ManagePlaces>().lastOrNull()?.places?.size == 2
        }
        val id =
            events
                .filterIsInstance<LinkEvent.ManagePlaces>()
                .last()
                .places
                .first { it.name == "Mum's phone" }
                .id
        dad.controller.manageInput(LinkInput.RemoveParentDevice(id))
        await("removed") {
            events.filterIsInstance<LinkEvent.ManageResult>().any {
                it.outcome == ManageOutcome.REMOVED
            }
        }
        await("pairing gone") { baby.pairings.savedIds(Role.BABY) == listOf(one) }
        return Triple(baby, dad, mum)
    }

    // spec: parent-manager/app-was-off
    // spec: pairing/tombstone-is-purged
    // spec: link-supervision/tombstone-answers-once
    // spec: link-supervision/no-place-no-audio-failure-guard
    // spec: parent-manager/delivered
    @Test
    fun theRemovedDeviceIsToldAfterTheBabyRestartedAndTheTombstoneThenGoes() {
        val (baby, dad, mum) = removeMum()
        val kept = baby.pairings.tombstones.list()
        assertEquals(1, kept.size)
        assertNull(kept.single().second.connectionName)

        // The baby app restarts: the tombstone is a seat again, in the join window of the start.
        baby.controller.stopMonitoring()
        baby.controller.startMonitoring()
        mum.controller.startMonitoring()
        await("removed card on the removed device") { mum.controller.parent.value.removed }
        assertTrue(mum.pairings.removedMarker.isSet())
        await("pairing deleted on the removed device") {
            mum.pairings.savedIds(Role.PARENT).isEmpty()
        }
        await("tombstone purged") { baby.pairings.tombstones.list().isEmpty() }
        assertEquals(listOf(one), baby.pairings.savedIds(Role.BABY))

        mum.controller.acknowledgeRemoved()
        assertFalse(mum.pairings.removedMarker.isSet())
        assertFalse(mum.controller.parent.value.removed)
    }

    // spec: parent-manager/offline-when-removed
    @Test
    fun theRemovedCardSurvivesARestartOfTheRemovedDeviceUntilOk() {
        val (baby, _, mum) = removeMum()
        baby.controller.stopMonitoring()
        baby.controller.startMonitoring()
        mum.controller.startMonitoring()
        await("removed card") { mum.controller.parent.value.removed }

        mum.controller.stopMonitoring()
        val restarted =
            unit(
                "parent-b-again",
                null,
                UnitOptions(settings = mum.settings, pairings = mum.pairings),
            )
        assertTrue(restarted.controller.parent.value.removed)
        restarted.controller.acknowledgeRemoved()
        assertFalse(restarted.pairings.removedMarker.isSet())
    }
}
