package org.guardedsleep.app.link

import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.atomic.AtomicInteger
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
class HubSeat(val core: LinkCore, val primary: Boolean, val link: Int)

/**
 * What the baby hub asks of the platform for a parent-invites-parent invite
 * (`parent-invites-parent` slice 7). The core decides everything (who may invite, the windows, add
 * or decline); the platform only builds the pending link's inputs and holds its runner, mailboxes
 * and LAN admission.
 */
internal interface InviteSeats {
    /** The pending link's config and invite text for a manager's request; null when none exists. */
    fun build(): BuiltInvite?

    /** The core opened the pending link [link]: its runner starts and its admission opens. */
    fun opened(link: Int)

    /**
     * The pending link [link] ended undecided or declined and the core released it (its mailboxes
     * are closed): the runner ends and the admission goes. Never called for an added link.
     */
    fun released(link: Int)

    companion object {
        val NONE =
            object : InviteSeats {
                override fun build(): BuiltInvite? = null

                override fun opened(link: Int) = Unit

                override fun released(link: Int) = Unit
            }
    }
}

/** The pending link of one invite before the core gave it an id. */
internal class BuiltInvite(val run: Run, val config: LinkConfig, val text: String)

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
    /** The parent-invites-parent hooks; none for a hub that is only built for tests. */
    private val invites: InviteSeats = InviteSeats.NONE,
) {
    private val hub = CoreBabyHub(HubConfig(configs))

    /** Keyed by the core's link id: a pending link burns ids, so ids are not list positions. */
    private val deliver = ConcurrentHashMap<Int, (LinkAction) -> Unit>()
    private val open = AtomicInteger(configs.size)

    /** Declined pending links the core has not released yet (the linger keeps their mailboxes). */
    private val declined = ConcurrentHashMap.newKeySet<Int>()

    /** The seats by link id; ids 0 until the saved links in [configs] order, the first primary. */
    val seats: ConcurrentHashMap<Int, HubSeat> =
        ConcurrentHashMap<Int, HubSeat>().also { m ->
            configs.indices.forEach { m[it] = HubSeat(SeatCore(it.toUByte()), it == 0, it) }
        }

    fun seat(link: Int): HubSeat? = seats[link]

    /** The seat of the pending link the core just opened. */
    fun addSeat(link: Int): HubSeat {
        open.incrementAndGet()
        return HubSeat(SeatCore(link.toUByte()), primary = false, link = link).also {
            seats[link] = it
        }
    }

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
        if (seats[seat.link] !== seat) return HubForget.UNKNOWN
        val link = seat.link.toUByte()
        var result = HubForget.UNKNOWN
        val actions = hub.handle(now.value.toULong(), HubInput.ForgetLink(link))
        route(now.value.toULong(), link, actions) { e ->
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
        if (seats[seat.link] !== seat) return
        val link = seat.link.toUByte()
        val actions = hub.handle(now.value.toULong(), HubInput.SetManager(link, enabled))
        route(now.value.toULong(), link, actions)
    }

    /**
     * The hub's actions for the runner of [origin] come back; the others go to their runners. Hub
     * events are handled here, [seen] sees them too.
     */
    private fun route(
        now: ULong,
        origin: LinkId,
        actions: List<HubAction>,
        seen: (HubEvent) -> Unit = {},
    ): List<LinkAction> {
        val mine = ArrayList<LinkAction>()
        val closed = HashSet<Int>()
        for (a in actions) {
            if (a is HubAction.Emit) {
                mine += onEvent(now, origin, a.event, seen)
                continue
            }
            val (target, action) = target(a) ?: continue
            if (action is LinkAction.CloseMailbox) closed += target.toInt()
            if (target == origin) mine += action else deliver[target.toInt()]?.invoke(action)
        }
        // After the whole batch: the runner got its close actions first (one queue, in order).
        for (id in closed) if (declined.remove(id)) invites.released(id)
        return mine
    }

    /** One hub event; the actions it causes for [origin] come back. */
    private fun onEvent(
        now: ULong,
        origin: LinkId,
        e: HubEvent,
        seen: (HubEvent) -> Unit,
    ): List<LinkAction> {
        when (e) {
            is HubEvent.Resume -> onResume(e.links)
            is HubEvent.Status -> onStatus(e.status)
            is HubEvent.TombstoneKept ->
                seats[e.link.toInt()]?.let { onTombstoneKept(it, e.removedAtS.toLong()) }
            is HubEvent.TombstoneEnded -> seats[e.link.toInt()]?.let(onTombstoneEnded)
            is HubEvent.ParentRemoved -> seats[e.link.toInt()]?.let(onParentRemoved)
            is HubEvent.InviteNeeded -> return openInvite(now, origin, e.by, seen)
            is HubEvent.InviteOpened -> invites.opened(e.link.toInt())
            is HubEvent.InviteEnded -> if (!e.added) declined += e.link.toInt()
            else -> seen(e)
        }
        return emptyList()
    }

    /** A manager asked: the platform builds the pending link, the core opens it. */
    private fun openInvite(
        now: ULong,
        origin: LinkId,
        by: LinkId,
        seen: (HubEvent) -> Unit,
    ): List<LinkAction> {
        // No invite to offer: the core's own build window ends the request (inviter may ask again).
        val built = invites.build() ?: return emptyList()
        val input = HubInput.OpenInvite(by, built.config, built.text)
        val actions = hub.handle(now, input)
        // The hub copied the seed; wipe ours.
        built.config.seed.fill(0)
        return route(now, origin, actions, seen)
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
            route(nowMs, link, hub.handleLink(nowMs, link, input))

        override fun reopenJoin(nowMs: ULong): List<LinkAction> =
            route(nowMs, link, hub.handle(nowMs, HubInput.ReopenJoin))

        override fun close() {
            if (open.decrementAndGet() == 0) hub.close()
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
    invites: InviteSeats = InviteSeats.NONE,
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
                invites,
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
