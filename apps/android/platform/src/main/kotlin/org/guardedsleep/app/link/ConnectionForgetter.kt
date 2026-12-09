package org.guardedsleep.app.link

import org.guardedsleep.app.pairing.RolePairings
import org.guardedsleep.app.settings.SettingsRepository
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.Role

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
) {
    /** Forgets a saved connection that no session uses; the one in use ends its session first. */
    fun connection(role: Role, id: ConnectionId) {
        // Re-checked at confirm: a connection that is gone or in use is left alone.
        if (!connections.isSaved(role, id) || connections.inUse(role, id)) return
        if (settingsRepo.current.role == role && id == connections.activeId(role))
            return pairing(role, id)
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
