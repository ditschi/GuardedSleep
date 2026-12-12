package org.guardedsleep.app

import org.guardedsleep.app.link.ElapsedMs
import org.guardedsleep.app.link.InviteLock
import org.guardedsleep.app.link.InviteView
import org.guardedsleep.app.link.JoinerView
import org.guardedsleep.app.link.PendingPairing
import org.guardedsleep.app.ui.model.InviteEntryUi
import org.guardedsleep.app.ui.model.InviteUi
import org.guardedsleep.app.ui.model.ManageEntryUi
import org.guardedsleep.app.ui.model.PairingError
import org.guardedsleep.app.ui.model.PairingPhase
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Test
import uniffi.guardedsleep_core.LinkEvent

/** Slice 5b of `parent-invites-parent`: the joining device's screens and the inviter's gate. */
class InviteJoinerTest {
    private fun pending() = PendingPairing("psk", null, ElapsedMs(0), null)

    // spec: parent-invite/check-code-at-scan-time
    @Test
    fun theCheckCodeStaysOnTheConnectingScreenAndTheUnreachableHint() {
        val p = pending().also { it.checkCode = "4821" }
        assertEquals("4821", JoinerView.connecting(p, null).checkCode)
        val hint = JoinerView.connecting(p, PairingError.UNREACHABLE)
        assertEquals("4821", hint.checkCode)
        assertEquals(PairingPhase.CONNECTING, hint.phase)
    }

    // spec: pairing/single-use
    @Test
    fun aDeclinedDeviceSeesNotAcceptedAndNoCode() {
        val s = JoinerView.declined()
        assertEquals(PairingPhase.FAILED, s.phase)
        assertEquals(PairingError.NOT_ACCEPTED, s.error)
        assertNull(s.checkCode)
    }

    // spec: parent-invite/link-down
    @Test
    fun theInviteActionIsNotOfferedWhileTheLinkIsDown() {
        val entry = InviteView().entry(ManageEntryUi.AVAILABLE, false, InviteLock.UNLOCKED)
        assertEquals(InviteEntryUi.HIDDEN, entry)
    }

    // spec: parent-invite/invite-never-persisted-failure-guard
    @Test
    fun theInviteTextNeverReachesAStringForALog() {
        val secret = "guardedsleep-invite-secret-text"
        val view = InviteView()
        view.onOffered(LinkEvent.InviteOffered(secret), 0)
        assertFalse(view.invite.toString().contains(secret))
        assertFalse(InviteUi.Showing(secret, 0).toString().contains(secret))
        view.clear()
        assertNull(view.invite)
    }
}
