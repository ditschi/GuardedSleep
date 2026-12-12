package org.guardedsleep.app.link

import org.guardedsleep.app.ui.model.InviteEntryUi
import org.guardedsleep.app.ui.model.InviteRefusalUi
import org.guardedsleep.app.ui.model.InviteUi
import org.guardedsleep.app.ui.model.ManageEntryUi
import uniffi.guardedsleep_core.InviteRefusal
import uniffi.guardedsleep_core.LinkEvent

/**
 * What the inviting parent device shows of `parent-invites-parent`. The core owns the invite, its
 * window and the refusals; this only maps its events. Memory only: the invite text holds the
 * pairing secret, so nothing here is logged, stored or handed to anything but the contract state.
 */
internal class InviteView {
    var invite: InviteUi? = null
        private set

    /** `parent-invites-parent`: the invite screen shows what the baby unit made. */
    fun handlers(on: DispatchBuilder<LinkEvent, ElapsedMs>) {
        on.on<LinkEvent.InviteOffered> { e, now -> onOffered(e, now.value) }
        on.on<LinkEvent.InviteRefused> { e, _ -> onRefused(e) }
        on.on<LinkEvent.InviteJoined> { e, _ -> onJoined(e) }
        // The joining device shows its own check code; a parent in this role never does.
        on.onIgnored<LinkEvent.CheckCode>()
        on.onIgnored<LinkEvent.InviteDeclined>()
    }

    fun requested() {
        invite = InviteUi.Requesting
    }

    fun onOffered(e: LinkEvent.InviteOffered, atMs: Long) {
        // An offer that was already on its way when the parent cancelled or locked must not bring
        // the code back: only an invite this device is waiting for shows.
        if (invite != InviteUi.Requesting) return
        invite = InviteUi.Showing(e.invite, atMs)
    }

    fun onRefused(e: LinkEvent.InviteRefused) {
        invite = InviteUi.Refused(refusalOf(e.reason))
    }

    fun onJoined(e: LinkEvent.InviteJoined) {
        invite = InviteUi.Joined(e.name, e.check)
    }

    fun clear() {
        invite = null
    }

    /**
     * The action follows the manager entry (connected, permission on, capable baby unit) and the
     * lock fact of this call: a missing secure lock or an unknown state says so instead of offering
     * it. Over the keyguard it stays offered; the tap asks for the unlock.
     */
    fun entry(manage: ManageEntryUi, connected: Boolean, lock: InviteLock): InviteEntryUi =
        when {
            !connected || manage == ManageEntryUi.HIDDEN -> InviteEntryUi.HIDDEN
            manage == ManageEntryUi.NEEDS_UPDATE -> InviteEntryUi.NEEDS_UPDATE
            lock == InviteLock.NO_SECURE_LOCK || lock == InviteLock.UNKNOWN ->
                InviteEntryUi.NEEDS_SCREEN_LOCK
            else -> InviteEntryUi.AVAILABLE
        }

    private fun refusalOf(r: InviteRefusal) =
        when (r) {
            InviteRefusal.BUSY -> InviteRefusalUi.BUSY
            InviteRefusal.FULL -> InviteRefusalUi.FULL
            InviteRefusal.UNAVAILABLE -> InviteRefusalUi.UNAVAILABLE
            InviteRefusal.BURNED -> InviteRefusalUi.BURNED
            InviteRefusal.EXPIRED -> InviteRefusalUi.EXPIRED
            InviteRefusal.UNNAMED -> InviteRefusalUi.UNNAMED
            InviteRefusal.UNSUPPORTED -> InviteRefusalUi.UNSUPPORTED
        }
}
