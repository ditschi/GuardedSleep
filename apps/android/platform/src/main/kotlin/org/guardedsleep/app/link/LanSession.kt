package org.guardedsleep.app.link

import org.guardedsleep.app.lan.LanAddress
import org.guardedsleep.app.lan.LanHost
import org.guardedsleep.app.pairing.PairingLoad
import org.guardedsleep.app.pairing.PairingPayload
import org.guardedsleep.app.pairing.RolePairings
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.Role
import uniffi.guardedsleep_core.LinkInput

/**
 * What the link controller asks of the baby's LAN listener (`add-offline-lan` 2.1): when to open
 * and close it, which pairing keys it admits, and when the core is told its address. The listener
 * itself only moves bytes; admission and limits are the core's (AGENTS.md section 7.8).
 */
internal class LanSession(
    private val lan: LanHost,
    private val pairings: RolePairings,
    private val monitoringActive: () -> Boolean,
) {
    /** A session wants the listener, whether or not the phone has an address for it yet. */
    private var listening = false
    private var monitoring = false
    private var inviteSlot: ConnectionId? = null

    /** The listener has opened since the last close and holds this session's keys. */
    private var keysAdmitted = false

    /** The keys of showing invites: the listener keeps none while it is closed. */
    private val pendingKeys = mutableMapOf<ConnectionId, String>()

    /** The `ws://` entry for a new invite, or null without a private address (nothing is bound). */
    @Synchronized fun inviteUrl(): String? = openAndAdmit()?.wsUrl

    /** Admits the joiner of the invite that carries [psk] (base64url). */
    @Synchronized
    fun registerInvite(slot: ConnectionId, psk: String) {
        inviteSlot = slot
        pendingKeys[slot] = psk
        register(slot, psk)
    }

    private fun register(slot: ConnectionId, psk: String) {
        PairingPayload.decodePsk(psk)?.let { lan.register(handleOf(slot), it) }
    }

    /** Admits the pending link of a hub invite and tells its core where this phone listens. */
    @Synchronized
    fun admitPending(run: Run, psk: String) {
        pendingKeys[run.slot] = psk
        val address = openAndAdmit()
        register(run.slot, psk)
        address?.let { run.runner.input(listenerAt(it)) }
    }

    /**
     * Opens the listener. When it newly opened, admits every key of the session: it keeps none from
     * before it was open. Null while the phone has no private address.
     */
    private fun openAndAdmit(): LanAddress? {
        val address = lan.open() ?: return null
        if (!keysAdmitted) {
            keysAdmitted = true
            if (monitoring) registerSaved()
            pendingKeys.forEach { (slot, psk) -> register(slot, psk) }
        }
        return address
    }

    private fun close() {
        keysAdmitted = false
        lan.close()
    }

    private fun registerSaved() =
        pairings.savedIds(Role.BABY).forEach { slot ->
            val loaded = pairings.store(Role.BABY, slot).loadResult() as? PairingLoad.Loaded
            loaded?.let { register(slot, it.pairing.pskB64url) }
        }

    /** The first invite's run, with monitoring not on yet: it waits on the listener too. */
    private fun inviteStarted(run: Run) {
        listening = true
        openAndAdmit()?.let { tell(run, listenerAt(it)) }
    }

    /** The invite ended (cancelled or expired): nothing stays open unless monitoring is. */
    @Synchronized
    fun inviteEnded() {
        inviteSlot?.let(::released)
        inviteSlot = null
        if (!monitoringActive()) {
            listening = false
            pendingKeys.clear()
            close()
        }
    }

    /** An invite's key frees its admission slot, unless the invite became a saved pairing. */
    @Synchronized
    fun released(slot: ConnectionId) {
        pendingKeys.remove(slot)
        if (slot !in pairings.savedIds(Role.BABY)) forgotten(slot)
    }

    /**
     * Baby monitoring runs: open, admit every saved parent pairing and tell the core where we are.
     * Without an address yet, [networkChanged] does it once there is one.
     */
    @Synchronized
    fun monitoringStarted(run: Run) {
        if (run.role != Role.BABY) return
        listening = true
        monitoring = true
        // Open for an invite already: the saved pairings are still to be admitted.
        keysAdmitted = false
        openAndAdmit()?.let { tell(run, listenerAt(it)) }
    }

    /** A run started: the parent browses, the baby listens while it monitors or shows a code. */
    @Synchronized
    fun runStarted(run: Run, monitoring: Boolean) {
        when {
            run.role == Role.PARENT -> browse(run)
            monitoring -> monitoringStarted(run)
            run.pending != null -> inviteStarted(run)
        }
    }

    /** Parent: each address discovery finds goes to the core, which owns retries and rotation. */
    private fun browse(run: Run) =
        lan.browse(
            { run.runner.input(LinkInput.LanCandidate(it.host, it.port.toUShort())) },
            onFailed = {},
        )

    /** The run ended (stop or abort): the parent stops browsing and releases its lock. */
    fun runStopped(run: Run) {
        if (run.role == Role.PARENT) lan.stopBrowse()
    }

    /** The default network changed: the core learns the new address, or that none is left. */
    @Synchronized
    fun networkChanged(run: Run) {
        if (!listening || run.role != Role.BABY) return
        tell(run, openAndAdmit()?.let(::listenerAt) ?: LinkInput.LanListenerStopped)
    }

    /** Monitoring stopped: the baby's [run], if any, hears first, then the listener closes. */
    @Synchronized
    fun monitoringStopped(run: Run?) {
        listening = false
        monitoring = false
        pendingKeys.clear()
        run?.takeIf { it.role == Role.BABY }?.let { tell(it, LinkInput.LanListenerStopped) }
        close()
    }

    @Synchronized
    fun forgotten(slot: ConnectionId) {
        pendingKeys.remove(slot)
        lan.unregister(handleOf(slot))
    }

    private fun handleOf(slot: ConnectionId) = "pairing-${slot.value}"

    /** Every link of the run's hub. */
    private fun tell(run: Run, input: LinkInput) = run.allLinks.forEach { it.runner.input(input) }

    /** The baby is told to join its own listener (`baby-joins-own-listener` D2). */
    private fun listenerAt(a: LanAddress) =
        LinkInput.LanListener(a.host, a.port.toUShort(), join = true)
}
