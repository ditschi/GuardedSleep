package org.guardedsleep.app

import java.util.concurrent.CopyOnWriteArrayList
import org.guardedsleep.app.lan.LanAddress
import org.guardedsleep.app.lan.LanHost
import org.guardedsleep.app.link.InviteGate
import org.guardedsleep.app.link.InviteLock
import org.guardedsleep.app.pairing.PairingPayload
import org.guardedsleep.app.pairing.StoredPairing
import org.guardedsleep.app.pairing.storedMailboxesFor
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.InviteUi
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.ManageEntryUi
import org.guardedsleep.app.ui.model.PairingError
import org.guardedsleep.app.ui.model.PairingPhase
import org.guardedsleep.app.ui.model.Role
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * Slice 7 of `parent-invites-parent`: the baby platform opens the pending link the hub asks for,
 * holds it over relay and LAN, routes the manager's answer and keeps the admission for the decline
 * linger. The core decides everything; the platform only carries it out.
 */
class InviteBabyTest : LinkHarness() {
    private val unlocked =
        object : InviteGate {
            override fun lock() = InviteLock.UNLOCKED

            override fun requestUnlock() = Unit
        }

    /** Records which admission handles are open, as the LAN listener would hold them. */
    private class RecordingLan : LanHost {
        val open = CopyOnWriteArrayList<String>()

        override fun open(): LanAddress? = LanAddress("192.168.1.20", 47800)

        override fun register(handle: String, psk: ByteArray) {
            open += handle
        }

        override fun unregister(handle: String) {
            open -= handle
        }

        override fun close() = open.clear()

        override fun browse(onFound: (LanAddress) -> Unit, onFailed: () -> Unit) = Unit

        override fun stopBrowse() = Unit
    }

    private fun psk(n: Int) = PairingPayload.b64(ByteArray(32) { n.toByte() })

    private fun saved(n: Int, role: Role, manager: Boolean) =
        StoredPairing(
            psk(n),
            listOf("wss://fake.example"),
            true,
            parentSecretB64url = PairingPayload.b64(ByteArray(32) { (100 + n).toByte() }),
            mailboxes = storedMailboxesFor(listOf("wss://fake.example")),
            connectionName = if (role == Role.BABY) "Mum's phone" else "Baby",
            manager = manager,
        )

    private class Scene(val baby: Unit2, val mum: Unit2, val lan: RecordingLan)

    private fun scene(second: Boolean = true): Scene {
        val lan = RecordingLan()
        val baby = unit("baby-hub", Role.BABY, UnitOptions(lan = lan))
        baby.pairings.store(Role.BABY, ConnectionId("1")).save(saved(1, Role.BABY, true))
        // A second saved parent makes the baby a hub, as in the manager tests.
        if (second) {
            baby.pairings.store(Role.BABY, ConnectionId("2")).save(saved(2, Role.BABY, false))
        }
        baby.controller.chooseRole(Role.BABY)
        val mum = unit("mum", Role.PARENT, UnitOptions(inviteGate = unlocked))
        mum.pairings.store(Role.PARENT, ConnectionId("1")).save(saved(1, Role.PARENT, false))
        mum.controller.chooseRole(Role.PARENT)
        baby.controller.startMonitoring()
        mum.controller.startMonitoring()
        await("connected") { mum.controller.parent.value.link.phase == LinkPhase.CONNECTED }
        await("manager entry") {
            mum.controller.parent.value.manageEntry == ManageEntryUi.AVAILABLE
        }
        return Scene(baby, mum, lan)
    }

    /** Mum asks for an invite, the grandmother's tablet scans it; returns the tablet. */
    private fun joinerArrives(s: Scene): Unit2 {
        s.mum.controller.requestInvite()
        await("invite text shown") { s.mum.controller.parent.value.invite is InviteUi.Showing }
        val text = (s.mum.controller.parent.value.invite as InviteUi.Showing).text
        val tablet = unit("tablet", Role.PARENT, UnitOptions(deviceName = "Grandma's tablet"))
        tablet.controller.submitPairingCode(text)
        return tablet
    }

    // spec: parent-invite/mum-adds-grandma-s-tablet
    // spec: pairing/own-pairing-per-parent-device
    @Test
    fun aConfirmedJoinerBecomesASavedParentOfItsOwn() {
        val s = scene()
        val tablet = joinerArrives(s)
        await("mum is asked") { s.mum.controller.parent.value.invite is InviteUi.Joined }
        assertEquals(2, s.baby.pairings.savedIds(Role.BABY).size)
        s.mum.controller.confirmInvite(true)
        await("tablet paired", 8_000) {
            tablet.controller.pairing.value?.phase == PairingPhase.PAIRED
        }
        assertEquals(3, s.baby.pairings.savedIds(Role.BABY).size)
        assertTrue(
            "the new pairing is not a manager",
            s.baby.pairings.savedIds(Role.BABY).count {
                s.baby.pairings.store(Role.BABY, it).load()?.manager == true
            } == 1,
        )
    }

    // spec: parent-invite/not-this-device
    // spec: link-supervision/pending-link-is-silent-failure-guard
    @Test
    fun aDeclinedJoinerIsNotSavedAndKeepsItsAdmissionForTheLinger() {
        val s = scene()
        val tablet = joinerArrives(s)
        await("mum is asked") { s.mum.controller.parent.value.invite is InviteUi.Joined }
        await("admission open for the pending link") { s.lan.open.size == 3 }
        s.mum.controller.confirmInvite(false)
        await("tablet told no", 8_000) {
            tablet.controller.pairing.value?.error == PairingError.NOT_ACCEPTED
        }
        assertEquals(2, s.baby.pairings.savedIds(Role.BABY).size)
        assertEquals("admission stays during the 20 s linger", 3, s.lan.open.size)
        scheduler.advanceBy(21_000)
        assertEquals("admission is released after the linger", 2, s.lan.open.size)
    }

    // spec: parent-invite/mum-invites-from-her-own-phone
    @Test
    fun aBabyWithOnlyMumSavedCanInviteDad() {
        val s = scene(second = false)
        val dad = joinerArrives(s)
        await("mum is asked") { s.mum.controller.parent.value.invite is InviteUi.Joined }
        s.mum.controller.confirmInvite(true)
        await("dad paired", 8_000) { dad.controller.pairing.value?.phase == PairingPhase.PAIRED }
        assertEquals(2, s.baby.pairings.savedIds(Role.BABY).size)
    }
}
