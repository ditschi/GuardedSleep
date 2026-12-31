package org.guardedsleep.app.link

import org.guardedsleep.app.pairing.LastUsedDay
import org.guardedsleep.app.pairing.PairingStore
import org.guardedsleep.app.pairing.PairingSummary
import org.guardedsleep.app.pairing.RolePairings
import org.guardedsleep.app.settings.SettingsRepository
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.ConnectionUi
import org.guardedsleep.app.ui.model.Role

/** The saved connections of both roles and which one this session uses. */
internal class ConnectionBook(
    private val settingsRepo: SettingsRepository,
    private val pairings: RolePairings,
    /** Today as a local epoch day. */
    val today: () -> Int = { 0 },
    /** The running session: whether a parent is connected and its status line (baby unit). */
    private val runs: RunForgetter? = null,
) {
    /**
     * The pairing this session uses: the user's choice while it still exists, else the default
     * pairing, else slot 1 (nothing saved yet). The baby unit runs only one link in this version,
     * so with several saved parent pairings it uses the default one.
     */
    fun activeId(role: Role): ConnectionId {
        // The choice belongs to the session role; another role's list uses its default.
        val chosen = settingsRepo.current.takeIf { it.role == role }?.pairingId
        return chosen?.let(::ConnectionId)?.takeIf { it in pairings.savedIds(role) }
            ?: pairings.defaultId(role)
            ?: pairings.ids(role).first()
    }

    /**
     * A session uses the pairing, also while it starts or recovers. The baby unit's session serves
     * all its parents, so any of them is in use while it runs.
     */
    fun inUse(role: Role, id: ConnectionId): Boolean {
        val s = settingsRepo.current
        return s.monitoringActive && s.role == role && (role == Role.BABY || id == activeId(role))
    }

    fun noneSaved(role: Role): Boolean = pairings.savedIds(role).isEmpty()

    /**
     * The default role follows the pairings (`device-setup` "Default role follows the pairings"):
     * the first saved pairing sets it, forgetting the last pairing of the default role moves it to
     * the other paired role, and a device that stored "Ask every time" takes its role once. Only
     * the default role is written; no pairing is touched. A running monitoring is left alone: the
     * service resumes its own role and the default settles at the next start.
     */
    fun syncDefaultRole() {
        val s = settingsRepo.current
        if (s.monitoringActive) return
        val paired = Role.entries.filterNot(::noneSaved).toSet()
        val decided = StartDecision.role(paired, s.defaultRole, s.lastRole)
        if (decided != s.defaultRole) settingsRepo.update { it.copy(defaultRole = decided) }
    }

    /**
     * A cancelled pairing leaves a session role that has nothing saved: back to the default role's
     * Home, or to the role choice when no role is paired at all.
     */
    fun leaveEmptyRole() {
        syncDefaultRole()
        val role = settingsRepo.current.role ?: return
        if (noneSaved(role)) settingsRepo.update { it.copy(role = it.defaultRole) }
    }

    /** The free slot a new pairing is saved to; null at the cap (a pairing is never replaced). */
    fun newPairingId(role: Role): ConnectionId? = pairings.freeId(role)

    /**
     * The role Settings and the connection lists act on: the session role, else the one this device
     * used last (Home with start mode "Ask every time" has no session role yet).
     */
    fun viewRole(): Role? = settingsRepo.current.let { it.role ?: it.lastRole }

    /** The store of the pairing this session uses; null before a role is chosen. */
    fun activeStoreOrNull(): PairingStore? =
        settingsRepo.current.role?.let { pairings.store(it, activeId(it)) }

    /** Whether the pairing Settings shows names the project server among its mailboxes. */
    fun viewedPairingNamesProjectServer(): Boolean {
        val role = viewRole() ?: return false
        val store = pairings.store(role, activeId(role))
        val summary = store.summary ?: store.load()?.let(PairingSummary::of) ?: return false
        return summary.mailboxUrls.any(::isProjectHost)
    }

    /** The saved connections of [role] as the screens list them; the session's one is selected. */
    fun connectionsOf(role: Role): List<ConnectionUi> {
        val active = activeId(role)
        val today = today()
        return pairings.list(role).map {
            ConnectionUi(
                it.id,
                it.name,
                it.isDefault,
                it.id == active,
                LastUsedDay.clamped(it.lastUsedDay, today),
                connected = runs?.connectedNow(role, it.id) ?: false,
                manager = it.manager,
                status = if (role == Role.BABY) runs?.rowStatusOf(role, it.id) else null,
                addedAtMs = it.addedAtMs,
            )
        }
    }

    fun isSaved(role: Role, id: ConnectionId): Boolean = id in pairings.savedIds(role)

    /** Renames a saved connection; false when it is not saved or the name is refused. */
    fun rename(role: Role, id: ConnectionId, name: String): Boolean =
        (isSaved(role, id) && pairings.rename(role, id, name)).also {
            // A rename on the baby unit reaches the running hub link at once (`one-quiet-rule`).
            if (it && role == Role.BABY) runs?.setSavedName(id, name)
        }

    /** Cold start: the pre-roles pairing migrates, a stopped session forgets its choices. */
    fun startFresh() {
        // The pre-roles single pairing belongs to the role that install had chosen.
        // A forget that a process death cut short ends before any hub runs (`baby-hub-five-parents`
        // §5); then a record from before the pairing id existed gets one.
        pairings.completePendingForgets()
        pairings.migrateLegacy(settingsRepo.current.role)
        pairings.assignMissingIds()
        syncDefaultRole()
        // Cold start: a running monitoring keeps its role (the service resumes it); otherwise the
        // start mode decides, and null shows Home (or the first-start choice).
        if (settingsRepo.current.monitoringActive) return
        // The connection choice is per session: a cold start preselects the default again.
        settingsRepo.update {
            it.copy(
                role = it.defaultRole,
                pairingId = null,
                parked = it.parked.mapValues { (_, l) -> l.copy(pairingId = null) },
            )
        }
    }
}
