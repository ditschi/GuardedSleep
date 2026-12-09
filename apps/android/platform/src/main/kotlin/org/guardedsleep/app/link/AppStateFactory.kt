package org.guardedsleep.app.link

import org.guardedsleep.app.pairing.RolePairings
import org.guardedsleep.app.settings.SettingsRepository
import org.guardedsleep.app.ui.model.AppState
import org.guardedsleep.app.ui.model.DeviceCheck
import org.guardedsleep.app.ui.model.Role

/** Builds the UI's [AppState] from the persisted choices, the saved connections and the check. */
internal class AppStateFactory(
    private val settingsRepo: SettingsRepository,
    private val pairings: RolePairings,
    private val connections: ConnectionBook,
    private val talkGate: TalkGate,
    private val deviceCheck: DeviceCheckState,
) {
    /**
     * [autoStarted]: the automatic start began this session; [fgsLost]: the service ended early.
     */
    fun build(autoStarted: Boolean, fgsLost: Boolean): AppState {
        val check = deviceCheck.result()
        val p = settingsRepo.current
        val listed = (p.role ?: p.lastRole)?.let(connections::connectionsOf) ?: emptyList()
        return AppState(
            role = p.role,
            lastRole = p.lastRole,
            defaultRole = p.defaultRole,
            onboardingDone = p.onboardingDone,
            permissionsIntroDone = p.permissionsIntroDone,
            microphoneNeeded = p.role == Role.BABY && !talkGate.micPermission(),
            paired = listed.isNotEmpty(),
            peerName = listed.firstOrNull { it.selected }?.name ?: p.peerName,
            connections = listed,
            todayEpochDay = connections.today(),
            parentConnections = connections.connectionsOf(Role.PARENT),
            babyConnections = connections.connectionsOf(Role.BABY),
            connectionCaps = RolePairings.CAPS,
            canAddParentPairing = pairings.freeId(Role.PARENT) != null,
            monitoring = p.monitoringActive,
            autoStarted = autoStarted && p.monitoringActive,
            backgroundProtection = !(p.monitoringActive && fgsLost),
            deviceCheck = check?.check ?: DeviceCheck.UNKNOWN,
            deviceCheckReasons = check?.reasons ?: emptyList(),
            deviceCheckMailboxes = check?.mailboxes ?: emptyList(),
        )
    }
}
