package org.guardedsleep.app.link

import org.guardedsleep.app.pairing.PairingLoad
import org.guardedsleep.app.pairing.RolePairings
import org.guardedsleep.app.pairing.StoredPairing
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.Role
import uniffi.guardedsleep_core.CoreBabyHub
import uniffi.guardedsleep_core.CoreLink
import uniffi.guardedsleep_core.HubAction
import uniffi.guardedsleep_core.HubConfig
import uniffi.guardedsleep_core.HubEvent
import uniffi.guardedsleep_core.HubInput
import uniffi.guardedsleep_core.HubStatus
import uniffi.guardedsleep_core.LinkAction
import uniffi.guardedsleep_core.LinkConfig
import uniffi.guardedsleep_core.LinkId
import uniffi.guardedsleep_core.LinkInput
import uniffi.guardedsleep_core.LinkResume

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
class HubSeat(val core: LinkCore, val primary: Boolean)

/**
 * The core baby hub of a baby unit with several parent pairings, shared by one [LinkRunner] per
 * pairing on one thread (`multi-parent-pairings` design section 5). Every rule between the links
 * (talk arbitration, probe window, claims, the microphone per link) is the hub's; this class only
 * carries a link's actions to the runner of that link.
 */
internal class BabyHubHost(
    configs: List<LinkConfig>,
    /** The hub's resume bits changed (per link, in [configs] order): persist them. */
    private val onResume: (List<LinkResume>) -> Unit = {},
    /** The hub's count of connected parent devices changed. */
    private val onStatus: (HubStatus) -> Unit = {},
) {
    private val hub = CoreBabyHub(HubConfig(configs))
    private val deliver = arrayOfNulls<(LinkAction) -> Unit>(configs.size)
    private var open = configs.size

    /** The seats in [configs] order; the first is the primary. */
    val seats: List<HubSeat> =
        configs.indices.map { HubSeat(SeatCore(it.toUByte()), primary = it == 0) }

    /** The persisted bits of a resuming start; only when some link was trusted before. */
    fun setResume(bits: List<LinkResume>) {
        if (bits.any { it.inGrace || it.trustedInSession }) hub.setResume(bits)
    }

    /** Where actions that a neighbour's input caused for link [index] are executed. */
    fun attach(index: Int, executeOnRunner: (LinkAction) -> Unit) {
        deliver[index] = executeOnRunner
    }

    private inner class SeatCore(private val link: LinkId) : LinkCore {
        override fun handle(nowMs: ULong, input: LinkInput): List<LinkAction> =
            route(hub.handleLink(nowMs, link, input))

        override fun reopenJoin(nowMs: ULong): List<LinkAction> =
            route(hub.handle(nowMs, HubInput.ReopenJoin))

        private fun route(actions: List<HubAction>): List<LinkAction> {
            val mine = ArrayList<LinkAction>()
            for (a in actions) {
                if (a is HubAction.Emit) {
                    when (val e = a.event) {
                        is HubEvent.Resume -> onResume(e.links)
                        is HubEvent.Status -> onStatus(e.status)
                        else -> Unit
                    }
                    continue
                }
                val (target, action) = target(a) ?: continue
                if (target == link) mine += action else deliver[target.toInt()]?.invoke(action)
            }
            return mine
        }

        /** The hub's mic switch is per link: the runner of that link gates its own sender. */
        private fun target(a: HubAction): Pair<LinkId, LinkAction>? =
            when (a) {
                is HubAction.Link -> a.link to a.action
                is HubAction.SetMic -> a.link to LinkAction.SetMicEnabled(a.enabled)
                is HubAction.Emit -> null // handled before; only Link and SetMic carry a target
            }

        override fun close() {
            if (--open == 0) hub.close()
        }
    }
}

/**
 * The core hub for [configs] (the primary first), or null where the core refuses them. The primary
 * config stays usable after a refusal, so the caller can fall back to a single run.
 */
internal fun babyHubOrNull(
    configs: List<LinkConfig>,
    onResume: (List<LinkResume>) -> Unit = {},
    onStatus: (HubStatus) -> Unit = {},
): BabyHubHost? {
    val host =
        try {
            BabyHubHost(configs, onResume, onStatus)
        } catch (e: Exception) {
            null
        }
    // The hub copied the seeds and the parent secrets; wipe ours. After a refusal only the others'.
    for (c in if (host == null) configs.drop(1) else configs) {
        c.seed.fill(0)
        c.pinnedParent?.bytes?.fill(0)
    }
    return host
}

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

/** A baby run that started before a second parent pairing was saved runs without its hub. */
internal fun Run.missesHub(pairings: RolePairings) =
    role == Role.BABY &&
        pending == null &&
        extras.isEmpty() &&
        otherParentPairings(pairings, slot).isNotEmpty()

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
        otherParentPairings(pairings, spec.slot).map { (slot, stored) ->
            val peer =
                RunSpec.stored(spec.role, slot, stored, clock.elapsedMs())
                    .resumingFrom(stored, spec.resume != null)
            Run(nextId(), spec.role, slot, null, true, pairings).also { it.resume = peer.resume } to
                peer
        }
    } else emptyList()
