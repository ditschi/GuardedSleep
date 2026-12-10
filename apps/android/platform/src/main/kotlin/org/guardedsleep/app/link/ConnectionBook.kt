package org.guardedsleep.app.link

import org.guardedsleep.app.pairing.LastUsedDay
import org.guardedsleep.app.pairing.PairingStore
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
    /** The hub of the running session has a verified link to this parent right now. */
    private val connectedNow: (Role, ConnectionId) -> Boolean = { _, _ -> false },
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
        val mailboxes = pairings.store(role, activeId(role)).load()?.mailboxes ?: return false
        return mailboxes.any { isProjectHost(it.url) }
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
                connected = connectedNow(role, it.id),
            )
        }
    }

    fun isSaved(role: Role, id: ConnectionId): Boolean = id in pairings.savedIds(role)

    /** Renames a saved connection; false when it is not saved or the name is refused. */
    fun rename(role: Role, id: ConnectionId, name: String): Boolean =
        isSaved(role, id) && pairings.rename(role, id, name)

    /** Cold start: the pre-roles pairing migrates, a stopped session forgets its choices. */
    fun startFresh() {
        // The pre-roles single pairing belongs to the role that install had chosen.
        // A forget that a process death cut short ends before any hub runs (`baby-hub-five-parents`
        // §5); then a record from before the pairing id existed gets one.
        pairings.completePendingForgets()
        pairings.migrateLegacy(settingsRepo.current.role)
        pairings.assignMissingIds()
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
