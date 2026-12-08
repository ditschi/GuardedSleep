package org.guardedsleep.app.link

import org.guardedsleep.app.pairing.RolePairings
import org.guardedsleep.app.settings.SettingsRepository
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.Role

/**
 * "The first time the parent role is entered in this app start": set once per process (this
 * construction) and consumed by that entry (first foreground with the parent role, first start of a
 * parent connection). The start mode and the parent default are independent. The baby unit
 * monitoring or showing an invite first clears [pending]. Touched on the main thread only
 * (lifecycle callbacks and UI actions).
 */
internal class AutoStart(
    private val settingsRepo: SettingsRepository,
    private val pairings: RolePairings,
    private val pairingOpen: () -> Boolean,
    private val select: (ConnectionId) -> Unit,
    private val startMonitoring: () -> Unit,
) {
    var pending = true

    /** True for the monitoring session the automatic start began, until monitoring stops. */
    var started = false

    /**
     * Parent only (`device-setup`, "Automatic start with the default connection"): a connection the
     * user marked as default starts monitoring on the first entry into the parent role. A running
     * or resumable monitoring flag, an open pairing, unfinished onboarding or a missing marker act
     * on nothing, but the entry is used up. Returns true when it started monitoring.
     */
    fun startOnce(): Boolean {
        if (!pending) return false
        val p = settingsRepo.current
        if (p.role != Role.PARENT) return false
        pending = false
        if (!p.onboardingDone || p.monitoringActive) return false
        if (pairingOpen()) return false
        val id = pairings.markedDefaultId(Role.PARENT) ?: return false
        select(id)
        started = true
        startMonitoring()
        return true
    }
}
