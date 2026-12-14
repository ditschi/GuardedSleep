package org.guardedsleep.app.link

import org.guardedsleep.app.pairing.PairingLoad
import org.guardedsleep.app.pairing.RolePairings
import org.guardedsleep.app.pairing.StoredPairing
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.Role
import uniffi.guardedsleep_core.CoreLink
import uniffi.guardedsleep_core.LinkAction
import uniffi.guardedsleep_core.LinkInput

/** What a [LinkRunner] needs from the core: its input in, the actions for its own platform out. */
interface LinkCore {
    fun handle(nowMs: ULong, input: LinkInput): List<LinkAction>

    /** Baby hub: the unlocked baby UI opens a rejoin window; a core of one link has none. */
    fun reopenJoin(nowMs: ULong): List<LinkAction> = emptyList()

    fun close()
}

/** One pairing, one [CoreLink] (the parent, and a baby with one parent pairing). */
internal class SingleLinkCore(private val core: CoreLink) : LinkCore {
    override fun handle(nowMs: ULong, input: LinkInput): List<LinkAction> =
        core.handle(nowMs, input)

    override fun close() = core.close()
}

/**
 * A runner's place under a [BabyHubHost]. The primary runner also carries what exists once per
 * phone: the clock, the ticks, the microphone, the device status and the media engine.
 */
class HubSeat(val core: LinkCore, val primary: Boolean, val link: Int)

/**
 * The other saved, readable parent pairings of a baby unit, which the hub runs next to [active].
 */
internal fun otherParentPairings(
    pairings: RolePairings,
    active: ConnectionId,
): List<Pair<ConnectionId, StoredPairing>> =
    pairings
        .savedIds(Role.BABY)
        .filter { it != active }
        .mapNotNull { id ->
            (pairings.store(Role.BABY, id).loadResult() as? PairingLoad.Loaded)?.pairing?.let {
                id to it
            }
        }

/**
 * A baby run that does not serve every saved parent pairing: it started before one was saved (the
 * hub, also a one-parent one, is built at the start from what is saved then).
 */
internal fun Run.missesHub(pairings: RolePairings): Boolean {
    if (role != Role.BABY || pending != null) return false
    if (hub == null) return true
    val served = allLinks.map { it.slot }.toSet()
    return otherParentPairings(pairings, slot).any { (id, _) -> id !in served }
}

/**
 * The other parent pairings a monitoring baby run adds to its hub (none for a parent or a check).
 */
internal fun hubPeerRuns(
    pairings: RolePairings,
    spec: RunSpec,
    clock: Clock,
    nextId: () -> Int,
): List<Pair<Run, RunSpec>> =
    if (spec.role == Role.BABY && spec.monitoring) {
        val live =
            otherParentPairings(pairings, spec.slot).map { (slot, stored) ->
                val peer =
                    RunSpec.stored(spec.role, slot, stored, clock.elapsedMs())
                        .resumingFrom(stored, spec.resume != null)
                Run(nextId(), spec.role, slot, null, true, pairings).also {
                    it.resume = peer.resume
                    it.ownGateWanted = stored.ownGate
                } to peer
            }
        // A removed parent device's tombstone is a seat of its own; the core decides when it opens.
        val tombs =
            pairings.tombstones.list().map { (n, stored) ->
                // The id names no saved pairing slot, so nothing else matches this run by slot.
                val peer =
                    RunSpec.stored(
                        spec.role,
                        ConnectionId("tombstone-$n"),
                        stored,
                        clock.elapsedMs(),
                    )
                Run(nextId(), spec.role, peer.slot, null, true, pairings).also {
                    it.tombstoneSlot = n
                } to peer
            }
        live + tombs
    } else emptyList()
