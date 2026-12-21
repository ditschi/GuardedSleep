package org.guardedsleep.app.link

import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.ParentDeviceStatus
import org.guardedsleep.app.ui.model.Role

/**
 * What the running baby session says about a parent's link and what it does when that parent is
 * forgotten (`baby-hub-five-parents` design section 5): the hub decides, this carries it out.
 */
internal class RunForgetter(
    private val currentRun: () -> Run?,
    private val clock: Clock,
) {
    /**
     * The running baby hub has a verified link to the parent of [slot] (`ConnectionUi.connected`).
     */
    fun connectedNow(role: Role, slot: ConnectionId): Boolean {
        val r = babyRun(role) ?: return false
        return r.allLinks.any { it.slot == slot && it.verified }
    }

    /** The hub's row status of the parent of [slot]; null when no baby session runs. */
    fun rowStatusOf(role: Role, slot: ConnectionId): ParentDeviceStatus? =
        babyRun(role)?.allLinks?.firstOrNull { it.slot == slot }?.rowStatus

    /** Forgets the link of [slot] in the running baby session's hub (the hub refuses a trusted). */
    fun forget(slot: ConnectionId): RunForget {
        val r = babyRun() ?: return RunForget.NO_RUN
        val target = r.allLinks.firstOrNull { it.slot == slot } ?: return RunForget.NO_RUN
        val hub =
            target.hub ?: return if (target.verified) RunForget.REFUSED else RunForget.SINGLE_LINK
        return when (
            hub.forget(
                hub.seat(target.seatIndex) ?: return RunForget.NO_RUN,
                ElapsedMs(clock.elapsedMs()),
            )
        ) {
            HubForget.FORGOTTEN -> {
                // The primary keeps carrying the clock, the ticks and the microphone; a seat that
                // only served this parent ends (its mailboxes were closed by the hub's actions).
                if (target !== r) {
                    r.extras = r.extras - target
                    target.runner.abort()
                }
                RunForget.FORGOTTEN
            }
            HubForget.REFUSED -> RunForget.REFUSED
            HubForget.UNKNOWN -> RunForget.NO_RUN
        }
    }

    /**
     * Applies the manager permission of [slot] to the running hub link at once. A single-link run
     * (no hub) reads the stored flag at its next start.
     */
    fun setManager(slot: ConnectionId, enabled: Boolean) {
        val r = babyRun() ?: return
        val target = r.allLinks.firstOrNull { it.slot == slot } ?: return
        val hub = target.hub ?: return
        hub.setManager(
            hub.seat(target.seatIndex) ?: return,
            enabled,
            ElapsedMs(clock.elapsedMs()),
        )
    }

    /**
     * Hands the baby unit's new name of [slot] to the running hub link (`one-quiet-rule`). A
     * single-link run (no hub) reads the stored name at its next start.
     */
    fun setSavedName(slot: ConnectionId, name: String) {
        val r = babyRun() ?: return
        val target = r.allLinks.firstOrNull { it.slot == slot } ?: return
        val hub = target.hub ?: return
        hub.setSavedName(hub.seat(target.seatIndex) ?: return, name, ElapsedMs(clock.elapsedMs()))
    }

    /** The running session when it is a baby's and [role] is the baby role (the only hub). */
    private fun babyRun(role: Role = Role.BABY): Run? =
        currentRun()?.takeIf { role == Role.BABY && it.role == Role.BABY }
}
