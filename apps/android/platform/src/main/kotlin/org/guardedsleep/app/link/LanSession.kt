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
    @Volatile private var listening = false
    @Volatile private var inviteSlot: ConnectionId? = null

    /** The `ws://` entry for a new invite, or null without a private address (nothing is bound). */
    fun inviteUrl(): String? = lan.open()?.wsUrl

    /** Admits the joiner of the invite that carries [psk] (base64url). */
    fun registerInvite(slot: ConnectionId, psk: String) {
        inviteSlot = slot
        register(slot, psk)
    }

    private fun register(slot: ConnectionId, psk: String) {
        PairingPayload.decodePsk(psk)?.let { lan.register(handleOf(slot), it) }
    }

    /** Admits the pending link of a hub invite and tells its core where this phone listens. */
    fun admitPending(run: Run, psk: String) {
        register(run.slot, psk)
        val address = lan.open() ?: return
        run.runner.input(listenerAt(address))
    }

    /** The first invite's run, with monitoring not on yet: it waits on the listener too. */
    private fun inviteStarted(run: Run) {
        val address = lan.open() ?: return
        listening = true
        tell(run, listenerAt(address))
    }

    /** The invite ended (cancelled or expired): nothing stays open unless monitoring is. */
    fun inviteEnded() {
        // The invite's key frees its admission slot, unless the invite became a saved pairing.
        inviteSlot?.takeIf { it !in pairings.savedIds(Role.BABY) }?.let(::forgotten)
        inviteSlot = null
        if (!monitoringActive()) {
            listening = false
            lan.close()
        }
    }

    /**
     * Baby monitoring runs: open, admit every saved parent pairing and tell the core where we are.
     */
    fun monitoringStarted(run: Run) {
        if (run.role != Role.BABY) return
        val address = lan.open() ?: return
        listening = true
        pairings.savedIds(Role.BABY).forEach { slot ->
            val loaded = pairings.store(Role.BABY, slot).loadResult() as? PairingLoad.Loaded
            loaded?.let { register(slot, it.pairing.pskB64url) }
        }
        tell(run, listenerAt(address))
    }

    /** A run started: the parent browses, the baby listens while it monitors or shows a code. */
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
    fun networkChanged(run: Run) {
        if (!listening || run.role != Role.BABY) return
        tell(run, lan.open()?.let(::listenerAt) ?: LinkInput.LanListenerStopped)
    }

    /** Monitoring stopped: the baby's [run], if any, hears first, then the listener closes. */
    fun monitoringStopped(run: Run?) {
        listening = false
        run?.takeIf { it.role == Role.BABY }?.let { tell(it, LinkInput.LanListenerStopped) }
        lan.close()
    }

    fun forgotten(slot: ConnectionId) = lan.unregister(handleOf(slot))

    private fun handleOf(slot: ConnectionId) = "pairing-${slot.value}"

    /** Every link of the run's hub. */
    private fun tell(run: Run, input: LinkInput) = run.allLinks.forEach { it.runner.input(input) }

    /** The baby is told to join its own listener (`baby-joins-own-listener` D2). */
    private fun listenerAt(a: LanAddress) =
        LinkInput.LanListener(a.host, a.port.toUShort(), join = true)
}
