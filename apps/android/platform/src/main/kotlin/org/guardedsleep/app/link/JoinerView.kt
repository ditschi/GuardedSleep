package org.guardedsleep.app.link

import org.guardedsleep.app.ui.model.PairingError
import org.guardedsleep.app.ui.model.PairingPhase
import org.guardedsleep.app.ui.model.PairingState

/**
 * What the joining parent device shows of `parent-invites-parent` (the core owns the check code and
 * the answer). The code stays on every state of the pending pairing, so the 20 s "unreachable" hint
 * does not hide it. Memory only; it carries no key material.
 */
internal object JoinerView {
    fun connecting(pending: PendingPairing, shownError: PairingError?) =
        PairingState(PairingPhase.CONNECTING, error = shownError, checkCode = pending.checkCode)

    /** Nothing was stored for this baby unit; the code is gone with the pending pairing. */
    fun declined() = PairingState(PairingPhase.FAILED, error = PairingError.NOT_ACCEPTED)
}
