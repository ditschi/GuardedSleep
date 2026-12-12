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

/** What the hub answered to a forget of one link. */
internal enum class HubForget {
    FORGOTTEN,
    REFUSED,

    /** The hub does not know the link (already forgotten). */
    UNKNOWN,
}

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
    /** A manager removed the parent device of this seat; the hub already forgot its link. */
    private val onParentRemoved: (HubSeat) -> Unit = {},
    /** The hub kept a tombstone for this seat's parent device (before [onParentRemoved]). */
    private val onTombstoneKept: (HubSeat, Long) -> Unit = { _, _ -> },
    /** The hub ended the tombstone of this seat (delivered, expired or dropped). */
    private val onTombstoneEnded: (HubSeat) -> Unit = {},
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

    /**
     * Forgets the link of [seat] for good, if the hub allows it (never a trusted link). Safe from
     * any thread (the hub is locked); the actions it causes run on the runners' thread.
     */
    fun forget(seat: HubSeat, now: ElapsedMs): HubForget {
        val link = seats.indexOf(seat).takeIf { it >= 0 }?.toUByte() ?: return HubForget.UNKNOWN
        var result = HubForget.UNKNOWN
        val actions = hub.handle(now.value.toULong(), HubInput.ForgetLink(link))
        route(link, actions) { e ->
            when (e) {
                is HubEvent.LinkForgotten -> result = HubForget.FORGOTTEN
                is HubEvent.ForgetRefused -> result = HubForget.REFUSED
                else -> Unit
            }
        }
        return result
    }

    /**
     * Changes the manager permission of the running link of [seat] at once (`parent-manager-role`).
     * The core applies it; nothing a parent sends can reach this input.
     */
    fun setManager(seat: HubSeat, enabled: Boolean, now: ElapsedMs) {
        val link = seats.indexOf(seat).takeIf { it >= 0 }?.toUByte() ?: return
        val actions = hub.handle(now.value.toULong(), HubInput.SetManager(link, enabled))
        route(link, actions)
    }

    /**
     * The hub's actions for the runner of [origin] come back; the others go to their runners. Hub
     * events are handled here, [seen] sees them too.
     */
    private fun route(
        origin: LinkId,
        actions: List<HubAction>,
        seen: (HubEvent) -> Unit = {},
    ): List<LinkAction> {
        val mine = ArrayList<LinkAction>()
        for (a in actions) {
            if (a is HubAction.Emit) {
                when (val e = a.event) {
                    is HubEvent.Resume -> onResume(e.links)
                    is HubEvent.Status -> onStatus(e.status)
                    is HubEvent.TombstoneKept ->
                        onTombstoneKept(seats[e.link.toInt()], e.removedAtS.toLong())
                    is HubEvent.TombstoneEnded -> onTombstoneEnded(seats[e.link.toInt()])
                    is HubEvent.ParentRemoved -> onParentRemoved(seats[e.link.toInt()])
                    else -> seen(e)
                }
                continue
            }
            val (target, action) = target(a) ?: continue
            if (target == origin) mine += action else deliver[target.toInt()]?.invoke(action)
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

    private inner class SeatCore(private val link: LinkId) : LinkCore {
        override fun handle(nowMs: ULong, input: LinkInput): List<LinkAction> =
            route(link, hub.handleLink(nowMs, link, input))

        override fun reopenJoin(nowMs: ULong): List<LinkAction> =
            route(link, hub.handle(nowMs, HubInput.ReopenJoin))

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
    onParentRemoved: (HubSeat) -> Unit = {},
    onTombstoneKept: (HubSeat, Long) -> Unit = { _, _ -> },
    onTombstoneEnded: (HubSeat) -> Unit = {},
): BabyHubHost? {
    val host =
        try {
            BabyHubHost(
                configs,
                onResume,
                onStatus,
                onParentRemoved,
                onTombstoneKept,
                onTombstoneEnded,
            )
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
        val live =
            otherParentPairings(pairings, spec.slot).map { (slot, stored) ->
                val peer =
                    RunSpec.stored(spec.role, slot, stored, clock.elapsedMs())
                        .resumingFrom(stored, spec.resume != null)
                Run(nextId(), spec.role, slot, null, true, pairings).also {
                    it.resume = peer.resume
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
