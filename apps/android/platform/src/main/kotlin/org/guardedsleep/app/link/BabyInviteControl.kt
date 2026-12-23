package org.guardedsleep.app.link

import org.guardedsleep.app.ui.model.Role

/**
 * The taps of the baby unit's own invite (`baby-unit-invite`): the core decides, this forwards the
 * taps and the alive sign of the screen in front to the running baby hub, if there is one.
 */
internal class BabyInviteControl(
    private val run: () -> Run?,
    private val model: BabyModel,
    private val clock: Clock,
) {
    fun add() = hub { it.requestLocalInvite(now()) }

    fun answer(accept: Boolean) = hub { it.answerLocalInvite(accept, now()) }

    fun cancel() {
        hub { it.answerLocalInvite(null, now()) }
        model.clearInvite()
    }

    fun inFront(front: Boolean) {
        hub { it.inviteInFront(front, now()) }
        // Leaving the front ends the invite at once; the core's silence rule is the backstop. The
        // screen shows what the core said, so a refusal stays until it is dismissed.
        if (!front) hub { it.answerLocalInvite(null, now()) }
    }

    private fun now() = ElapsedMs(clock.elapsedMs())

    private fun hub(call: (BabyHubHost) -> Unit) {
        run()?.takeIf { it.role == Role.BABY }?.hub?.let(call)
    }
}
