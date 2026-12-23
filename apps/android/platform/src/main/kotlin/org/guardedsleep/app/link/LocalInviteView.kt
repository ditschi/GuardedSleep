package org.guardedsleep.app.link

import org.guardedsleep.app.ui.model.InviteRefusalUi
import org.guardedsleep.app.ui.model.InviteUi
import uniffi.guardedsleep_core.HubEvent
import uniffi.guardedsleep_core.LocalInviteEnd

/**
 * What the baby unit shows of its own invite (`baby-unit-invite`). The core owns the invite, its
 * windows and every end; this only maps its events. Memory only: the invite text holds the pairing
 * secret, so nothing here is logged, stored or handed to anything but the contract state.
 */
internal object LocalInviteView {
    /** The state after [e]; null when the invite is over without a sentence for the person. */
    fun after(e: HubEvent, nowMs: Long): InviteUi? =
        when (e) {
            is HubEvent.LocalInviteOffer -> InviteUi.Showing(e.invite, nowMs)
            is HubEvent.LocalInviteJoined -> InviteUi.Joined(e.deviceName, e.check)
            is HubEvent.LocalInviteEnded -> refusalOf(e.reason)?.let(InviteUi::Refused)
            else -> null
        }

    /** Added, declined by the person and cancelled need no sentence; every other end has one. */
    private fun refusalOf(r: LocalInviteEnd): InviteRefusalUi? =
        when (r) {
            LocalInviteEnd.ADDED,
            LocalInviteEnd.DECLINED,
            LocalInviteEnd.CANCELLED -> null
            LocalInviteEnd.EXPIRED -> InviteRefusalUi.EXPIRED
            LocalInviteEnd.UNANSWERED -> InviteRefusalUi.UNANSWERED
            LocalInviteEnd.BURNED -> InviteRefusalUi.BURNED
            LocalInviteEnd.BUSY -> InviteRefusalUi.BUSY
            LocalInviteEnd.FULL -> InviteRefusalUi.FULL
            LocalInviteEnd.UNNAMED -> InviteRefusalUi.UNNAMED
            LocalInviteEnd.UNSUPPORTED -> InviteRefusalUi.UNSUPPORTED
        }
}
