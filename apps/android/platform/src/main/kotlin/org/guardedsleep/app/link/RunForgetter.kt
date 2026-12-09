package org.guardedsleep.app.link

import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.Role
import uniffi.guardedsleep_core.LinkState

/**
 * What the running baby session says about a parent's link and what it does when that parent is
 * forgotten (`baby-hub-five-parents` design section 5): the hub decides, this carries it out.
 */
internal class RunForgetter(
    private val currentRun: () -> Run?,
    private val clock: Clock,
    private val babyModel: BabyModel,
) {
    /**
     * The running baby hub has a verified link to the parent of [slot] (`ConnectionUi.connected`).
     */
    fun connectedNow(role: Role, slot: ConnectionId): Boolean {
        val r = currentRun()?.takeIf { it.role == role && role == Role.BABY } ?: return false
        return (listOf(r) + r.extras).any { it.slot == slot && it.verified }
    }

    /** Forgets the link of [slot] in the running baby session's hub (the hub refuses a trusted). */
    fun forget(slot: ConnectionId): RunForget {
        val r = currentRun()?.takeIf { it.role == Role.BABY } ?: return RunForget.NO_RUN
        val target =
            (listOf(r) + r.extras).firstOrNull { it.slot == slot } ?: return RunForget.NO_RUN
        val hub =
            target.hub ?: return if (target.verified) RunForget.REFUSED else RunForget.SINGLE_LINK
        return when (hub.forget(hub.seats[target.seatIndex], ElapsedMs(clock.elapsedMs()))) {
            HubForget.FORGOTTEN -> {
                // The primary keeps carrying the clock, the ticks and the microphone; a seat that
                // only served this parent ends (its mailboxes were closed by the hub's actions).
                if (target !== r) {
                    r.extras = r.extras - target
                    target.runner.abort()
                }
                showRemainingStatus(r, target)
                RunForget.FORGOTTEN
            }
            HubForget.REFUSED -> RunForget.REFUSED
            HubForget.UNKNOWN -> RunForget.NO_RUN
        }
    }

    /**
     * The baby model shows the carrier run's status, and that run may have been the forgotten link;
     * after a forget it shows "connected" again when another parent is trusted.
     */
    private fun showRemainingStatus(r: Run, forgotten: Run) {
        val carried = r.lastStatus ?: return
        val connected = (listOf(r) + r.extras).any { it !== forgotten && it.verified }
        if (!connected || carried.state == LinkState.CONNECTED) return
        val status = carried.copy(state = LinkState.CONNECTED, level = 0u, key = null, cause = null)
        babyModel.onStatus(status, ElapsedMs(clock.elapsedMs()))
    }
}
