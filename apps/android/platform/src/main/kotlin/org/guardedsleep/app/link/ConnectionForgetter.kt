package org.guardedsleep.app.link

import org.guardedsleep.app.pairing.PairingId
import org.guardedsleep.app.pairing.RolePairings
import org.guardedsleep.app.settings.SettingsRepository
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.Role

/** What the running baby session answered to a forget of one parent link. */
internal enum class RunForget {
    FORGOTTEN,
    REFUSED,

    /** The session runs one link only and the parent is not connected. */
    SINGLE_LINK,

    /** No session holds the link. */
    NO_RUN,
}

/**
 * Forgetting saved connections: one, the one in use, or all (`manage-saved-connections` §4, §6).
 * Controller-owned state (the run, the pairing screen, the app state) comes in as small callbacks.
 */
internal class ConnectionForgetter(
    private val settingsRepo: SettingsRepository,
    private val pairings: RolePairings,
    private val connections: ConnectionBook,
    private val lanSession: LanSession,
    private val babySilence: BabySilence,
    private val parentModel: ParentModel,
    private val deviceCheck: DeviceCheckState,
    private val stopMonitoring: () -> Unit,
    private val cancelPairing: () -> Unit,
    private val refreshApp: () -> Unit,
    /** Asks the running baby session's hub to forget the link of a slot. */
    private val forgetOnRun: (ConnectionId) -> RunForget,
) {
    /** Forgets a saved connection that no session uses; the one in use ends its session first. */
    fun connection(role: Role, id: ConnectionId) {
        // Re-checked at confirm: a connection that is gone is left alone.
        if (!connections.isSaved(role, id)) return
        if (connections.inUse(role, id)) return inSession(role, id)
        if (settingsRepo.current.role == role && id == connections.activeId(role))
            return pairing(role, id)
        record(role, id)
    }

    /**
     * A baby unit that monitors forgets a parent that is not connected; the hub decides, in this
     * order (`baby-hub-five-parents` §5): the hub forgets the link, the marker is written, the
     * record and key go, the marker goes. A connected parent is refused and nothing is touched. A
     * parent in use for a role that is no baby unit stays (its session ends first, by the user).
     */
    private fun inSession(role: Role, id: ConnectionId) {
        if (role != Role.BABY) return
        forgetOnBaby(role, id, pairings.pairingIdOf(role, id))
    }

    private fun forgetOnBaby(role: Role, id: ConnectionId, pairingId: PairingId?) =
        when (forgetOnRun(id)) {
            RunForget.FORGOTTEN -> onForgotten(role, id, pairingId)
            RunForget.REFUSED -> refreshApp()
            // One link and no hub: the session of a parent that is not connected ends with it.
            RunForget.SINGLE_LINK -> pairing(role, id)
            RunForget.NO_RUN -> onNoRun(role, id)
        }

    /**
     * The hub removed the parent device of [id] on a manager's request: the record and key go like
     * after a forget the hub allowed (the marker first); the session goes on with the others.
     */
    fun removedByManager(id: ConnectionId) {
        val role = Role.BABY
        pairings.forgetMarked(role, id, pairings.pairingIdOf(role, id))
        lanSession.forgotten(id)
        refreshApp()
    }

    /**
     * This parent device learned from the baby device that a manager removed it: the saved baby
     * pairing goes crash-safely (marker, record and key, marker). The run stays until OK on the
     * card, which ends it.
     */
    fun removedOnParent(id: ConnectionId) {
        val role = Role.PARENT
        pairings.forgetMarked(role, id, pairings.pairingIdOf(role, id))
        lanSession.forgotten(id)
        refreshApp()
    }

    private fun onForgotten(role: Role, id: ConnectionId, pairingId: PairingId?) {
        val last = leavesNone(role)
        pairings.forgetMarked(role, id, pairingId)
        // The last parent leaves nothing to monitor: the session ends like a forgotten one.
        if (last) return pairing(role, id)
        lanSession.forgotten(id)
        refreshApp()
    }

    /** No session runs yet (the service has not started): the record goes alone. */
    private fun onNoRun(role: Role, id: ConnectionId) =
        if (leavesNone(role)) pairing(role, id) else record(role, id)

    /** True when forgetting one more connection leaves [role] none; tested before the delete. */
    private fun leavesNone(role: Role) = pairings.savedIds(role).size <= 1

    private fun record(role: Role, id: ConnectionId) {
        pairings.forget(role, id)
        lanSession.forgotten(id)
        roleHasNoPairing(role)
        refreshApp()
    }

    /** Stops the session, then forgets [id]; the pause goes with the role's last pairing. */
    fun pairing(role: Role, id: ConnectionId) {
        stopMonitoring()
        cancelPairing()
        pairings.forget(role, id)
        lanSession.forgotten(id)
        val roleEmpty = roleHasNoPairing(role)
        settingsRepo.update { it.withoutPairingState(clearPause = roleEmpty) }
        if (roleEmpty) parentModel.clearPause()
        deviceCheck.invalidate()
        refreshApp()
    }

    /**
     * Forgets every connection of both roles. A running session refuses it and nothing is deleted
     * (the dialog may predate the session). True only when no record and no key is left.
     */
    fun all(): Boolean {
        if (settingsRepo.current.monitoringActive) return false
        cancelPairing()
        val gone = pairings.forgetAll()
        pairings.allIds().forEach(lanSession::forgotten)
        babySilence.deactivate()
        parentModel.clearPause()
        settingsRepo.update { it.withoutPairingState() }
        deviceCheck.invalidate()
        refreshApp()
        return gone
    }

    /** Quiet mode and a pause end with the role's last pairing; true when none is left. */
    private fun roleHasNoPairing(role: Role) =
        connections.noneSaved(role).also { if (it && role == Role.BABY) babySilence.deactivate() }
}
