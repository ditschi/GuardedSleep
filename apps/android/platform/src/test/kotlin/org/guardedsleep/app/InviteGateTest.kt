package org.guardedsleep.app

import java.util.concurrent.CopyOnWriteArrayList
import org.guardedsleep.app.link.InviteGate
import org.guardedsleep.app.link.InviteLock
import org.guardedsleep.app.pairing.PairingPayload
import org.guardedsleep.app.pairing.StoredPairing
import org.guardedsleep.app.pairing.storedMailboxesFor
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.InviteEntryUi
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.ManageEntryUi
import org.guardedsleep.app.ui.model.Role
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.guardedsleep_core.LinkInput

/**
 * Slice 4 of `parent-invites-parent`: the platform answers the lock fact at call time, the core
 * input leaves only while it says unlocked, and every other answer sends nothing. A fake lock port
 * stands in for the keyguard.
 */
class InviteGateTest : LinkHarness() {
    private val one = ConnectionId("1")

    private class FakeLock(var fact: InviteLock) : InviteGate {
        var unlockAsked = 0

        override fun lock() = fact

        override fun requestUnlock() {
            unlockAsked++
        }
    }

    private fun psk(n: Int) = PairingPayload.b64(ByteArray(32) { n.toByte() })

    private fun saved(manager: Boolean, role: Role, n: Int = 1) =
        StoredPairing(
            psk(n),
            listOf("wss://fake.example"),
            true,
            parentSecretB64url = PairingPayload.b64(ByteArray(32) { (100 + n).toByte() }),
            mailboxes = storedMailboxesFor(listOf("wss://fake.example")),
            connectionName = if (role == Role.BABY) "Mum's phone" else "Baby",
            manager = manager,
        )

    private val inputs = CopyOnWriteArrayList<LinkInput>()

    private fun connectedManager(lock: FakeLock, manager: Boolean = true): Unit2 {
        val baby = unit("baby-hub", Role.BABY)
        baby.pairings.store(Role.BABY, one).save(saved(manager, Role.BABY))
        // A second saved parent makes the baby a hub, as in the manager tests.
        baby.pairings.store(Role.BABY, ConnectionId("2")).save(saved(false, Role.BABY, 2))
        baby.controller.chooseRole(Role.BABY)
        val mum =
            unit(
                "parent-a",
                Role.PARENT,
                UnitOptions(inputTap = { inputs += it }, inviteGate = lock),
            )
        mum.pairings.store(Role.PARENT, one).save(saved(false, Role.PARENT))
        mum.controller.chooseRole(Role.PARENT)
        baby.controller.startMonitoring()
        mum.controller.startMonitoring()
        await("connected") { mum.controller.parent.value.link.phase == LinkPhase.CONNECTED }
        if (manager) {
            await("manager entry") {
                mum.controller.parent.value.manageEntry == ManageEntryUi.AVAILABLE
            }
        }
        return mum
    }

    /** Inputs reach the core on the run's executor: wait for a positive, settle for a negative. */
    private fun requests(): Int {
        scheduler.advanceBy(300)
        return inputs.count { it == LinkInput.RequestInvite }
    }

    // spec: parent-invite/mum-invites-from-her-own-phone
    @Test
    fun anUnlockedManagerPhoneSendsTheRequest() {
        val mum = connectedManager(FakeLock(InviteLock.UNLOCKED))
        await("entry offered") {
            mum.controller.parent.value.inviteEntry == InviteEntryUi.AVAILABLE
        }
        mum.controller.requestInvite()
        await("request reaches the core") { inputs.contains(LinkInput.RequestInvite) }
        assertEquals(1, requests())
    }

    // spec: parent-invite/monitor-over-the-lock-screen
    @Test
    fun overTheLockScreenTheTapOnlyAsksForTheUnlock() {
        val lock = FakeLock(InviteLock.KEYGUARD)
        val mum = connectedManager(lock)
        mum.controller.requestInvite()
        assertEquals(1, lock.unlockAsked)
        assertEquals(0, requests())
        lock.fact = InviteLock.UNLOCKED
        assertEquals("no request kept waiting", 0, requests())
        mum.controller.requestInvite()
        await("request reaches the core") { inputs.contains(LinkInput.RequestInvite) }
        assertEquals(1, requests())
    }

    // spec: parent-invite/no-secure-screen-lock-failure-guard
    @Test
    fun withoutASecureScreenLockTheActionSaysSoAndSendsNothing() {
        val mum = connectedManager(FakeLock(InviteLock.NO_SECURE_LOCK))
        await("entry says set a lock") {
            mum.controller.parent.value.inviteEntry == InviteEntryUi.NEEDS_SCREEN_LOCK
        }
        mum.controller.requestInvite()
        assertEquals(0, requests())
    }

    // spec: parent-invite/unlock-state-unknown-failure-guard
    @Test
    fun anUnknownLockStateSendsNothing() {
        val lock = FakeLock(InviteLock.UNKNOWN)
        val mum = connectedManager(lock)
        mum.controller.requestInvite()
        assertEquals(0, requests())
        assertEquals(0, lock.unlockAsked)
    }

    // spec: parent-invite/not-a-manager
    @Test
    fun aParentWithoutThePermissionIsNotOfferedTheAction() {
        val mum = connectedManager(FakeLock(InviteLock.UNLOCKED), manager = false)
        assertEquals(InviteEntryUi.HIDDEN, mum.controller.parent.value.inviteEntry)
        mum.controller.requestInvite()
        assertEquals(0, requests())
    }

    // spec: parent-invite/locked-while-the-code-shows-failure
    @Test
    fun aLockWhileTheCodeShowsCancelsAndRefusesAdd() {
        val lock = FakeLock(InviteLock.UNLOCKED)
        val mum = connectedManager(lock)
        mum.controller.requestInvite()
        lock.fact = InviteLock.KEYGUARD
        mum.controller.confirmInvite(true)
        await("cancel reaches the core") { inputs.contains(LinkInput.CancelInvite) }
        assertTrue(inputs.none { it is LinkInput.ConfirmInvite })
        assertEquals(null, mum.controller.parent.value.invite)
    }
}
