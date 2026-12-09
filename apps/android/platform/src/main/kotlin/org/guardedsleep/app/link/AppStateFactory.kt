package org.guardedsleep.app.link

import org.guardedsleep.app.config.PublicLists
import org.guardedsleep.app.pairing.RolePairings
import org.guardedsleep.app.settings.SettingsRepository
import org.guardedsleep.app.ui.model.AppState
import org.guardedsleep.app.ui.model.DeviceCheck
import org.guardedsleep.app.ui.model.ProjectServerUi
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.SettingsState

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
            projectServer = projectServerUi(p.settings),
            // Read the record only when the switch is on: it is a sealed (Keystore) read.
            onlyLocalPeerHint =
                p.settings.onlyLocal && connections.viewedPairingNamesProjectServer(),
            connections = listed,
            parentConnections = connections.connectionsOf(Role.PARENT),
            babyConnections = connections.connectionsOf(Role.BABY),
            // The baby unit replaces its pairing; only the parent adds one, up to the cap.
            canAddParentPairing = pairings.freeId(Role.PARENT) != null,
            monitoring = p.monitoringActive,
            autoStarted = autoStarted && p.monitoringActive,
            backgroundProtection = !(p.monitoringActive && fgsLost),
            deviceCheck = check?.check ?: DeviceCheck.UNKNOWN,
            deviceCheckReasons = check?.reasons ?: emptyList(),
            deviceCheckMailboxes = check?.mailboxes ?: emptyList(),
        )
    }

    /**
     * The operator line is shown only while this device actually uses the project server: it is in
     * the settings list (release builds start with an empty list until the owner switches it on,
     * `alpha-connection-model` 10.3) and the only-local switch is off.
     */
    private fun projectServerUi(p: SettingsState): ProjectServerUi? {
        val server = PublicLists.projectServer
        val inUse = !p.onlyLocal && p.signalingUrls.any { mailboxHost(it) == PROJECT_HOST }
        val privacy = server.privacyPolicy
        val imprint = server.imprint
        return if (inUse && privacy != null && imprint != null) {
            ProjectServerUi(server.operator, server.country, privacy, imprint)
        } else null
    }
}
