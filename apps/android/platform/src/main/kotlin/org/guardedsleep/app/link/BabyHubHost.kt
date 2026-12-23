package org.guardedsleep.app.link

import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.atomic.AtomicInteger
import java.util.concurrent.atomic.AtomicLong
import org.guardedsleep.app.ui.model.InviteUi
import uniffi.guardedsleep_core.CoreBabyHub
import uniffi.guardedsleep_core.HubAction
import uniffi.guardedsleep_core.HubConfig
import uniffi.guardedsleep_core.HubEvent
import uniffi.guardedsleep_core.HubInput
import uniffi.guardedsleep_core.HubStatus
import uniffi.guardedsleep_core.Inviter
import uniffi.guardedsleep_core.LinkAction
import uniffi.guardedsleep_core.LinkConfig
import uniffi.guardedsleep_core.LinkId
import uniffi.guardedsleep_core.LinkInput
import uniffi.guardedsleep_core.LinkResume
import uniffi.guardedsleep_core.inviteAliveEveryMs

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

/** What the hub tells the platform about its links; each hook defaults to nothing. */
internal class HubCallbacks(
    /** The hub's resume bits changed (per link, in config order): persist them. */
    val onResume: (List<LinkResume>) -> Unit = {},
    /** The hub's count of connected parent devices changed. */
    val onStatus: (HubStatus) -> Unit = {},
    /** A manager removed the parent device of this seat; the hub already forgot its link. */
    val onParentRemoved: (HubSeat) -> Unit = {},
    /** The hub kept a tombstone for this seat's parent device (before [onParentRemoved]). */
    val onTombstoneKept: (HubSeat, Long) -> Unit = { _, _ -> },
    /** The hub ended the tombstone of this seat (delivered, expired or dropped). */
    val onTombstoneEnded: (HubSeat) -> Unit = {},
    /** The baby unit's own invite moved on (`baby-unit-invite`): an offer, a joiner or an end. */
    val onLocalInvite: (InviteUi?) -> Unit = {},
)

/**
 * The core baby hub of a baby unit with several parent pairings, shared by one [LinkRunner] per
 * pairing on one thread (`multi-parent-pairings` design section 5). Every rule between the links
 * (talk arbitration, probe window, claims, the microphone per link) is the hub's; this class only
 * carries a link's actions to the runner of that link.
 */
internal class BabyHubHost(
    configs: List<LinkConfig>,
    private val callbacks: HubCallbacks = HubCallbacks(),
    /** The parent-invites-parent hooks; none for a hub that is only built for tests. */
    private val invites: InviteSeats = InviteSeats.NONE,
) {

    private val hub = CoreBabyHub(HubConfig(configs))

    /** Keyed by the core's link id: a pending link burns ids, so ids are not list positions. */
    private val deliver = ConcurrentHashMap<Int, (LinkAction) -> Unit>()
    private val open = AtomicInteger(configs.size)

    /** The invite screen of the baby unit is in front; the alive sign is due while it is. */
    @Volatile private var inviteFront = false
    private val lastAliveMs = AtomicLong(0)

    /** How often the screen in front tells the core it is there; the core owns the number. */
    private val aliveEveryMs = inviteAliveEveryMs().toLong()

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

    /** "Reset all parents": every link follows the baby's default again (the core's rule). */
    fun resetAllParents(now: ElapsedMs) {
        route(now.value.toULong(), null, hub.handle(now.value.toULong(), HubInput.ResetAllParents))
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
     * Hands the baby unit's saved name of [seat]'s parent device to the core, which prefers it to
     * the announced one in the child-state lines. The core cleans it; nothing a parent sends can
     * reach this input.
     */
    fun setSavedName(seat: HubSeat, name: String, now: ElapsedMs) {
        if (seats[seat.link] !== seat) return
        val link = seat.link.toUByte()
        val actions = hub.handle(now.value.toULong(), HubInput.SetSavedName(link, name))
        route(now.value.toULong(), link, actions)
    }

    /** The unlocked baby unit asks for an invite of its own (`baby-unit-invite`). */
    fun requestLocalInvite(now: ElapsedMs) = send(HubInput.RequestLocalInvite, now)

    /** The person at the baby unit answers: true adds, false declines, null cancels. */
    fun answerLocalInvite(accept: Boolean?, now: ElapsedMs) =
        send(HubInput.AnswerLocalInvite(accept), now)

    /**
     * The invite screen is in front or not. While it is, the alive sign goes to the core now and
     * then every [aliveEveryMs] on the runners' ticks; the core ends the invite when it stops.
     */
    fun inviteInFront(front: Boolean, now: ElapsedMs) {
        inviteFront = front
        // Leaving the front ends the invite at once; the core's silence rule is the backstop.
        if (front) alive(now) else answerLocalInvite(null, now)
    }

    private fun alive(now: ElapsedMs) {
        lastAliveMs.set(now.value)
        send(HubInput.LocalInviteAlive, now)
    }

    /**
     * One hub input of the baby unit itself: it has no link, so every action goes to the runner of
     * its target, in order, and none is taken for a seat's own.
     */
    private fun send(input: HubInput, now: ElapsedMs) {
        val ms = now.value.toULong()
        route(ms, null, hub.handle(ms, input))
    }

    /**
     * The hub's actions for the runner of [origin] come back; the others go to their runners. With
     * no origin (an input of the baby unit itself) all go to their runners and nothing comes back.
     * Hub events are handled here, [seen] sees them too.
     */
    private fun route(
        now: ULong,
        origin: LinkId?,
        actions: List<HubAction>,
        seen: (HubEvent) -> Unit = {},
    ): List<LinkAction> {
        val batch = Routing(now, origin, seen)
        actions.forEach { routeOne(it, batch) }
        // After the whole batch: the runner got its close actions first (one queue, in order).
        for (id in batch.closed) if (declined.remove(id)) invites.released(id)
        return batch.mine
    }

    private fun routeOne(a: HubAction, batch: Routing) {
        if (a is HubAction.Emit) {
            batch.mine += onEvent(a.event, batch)
            return
        }
        val (target, action) = target(a) ?: return
        if (action is LinkAction.CloseMailbox) batch.closed += target.toInt()
        if (batch.origin != null && target == batch.origin) batch.mine += action
        else deliver[target.toInt()]?.invoke(action)
    }

    /** One hub event; the actions it causes for the batch's origin come back. */
    private fun onEvent(e: HubEvent, batch: Routing): List<LinkAction> {
        if (e is HubEvent.InviteNeeded) return openInvite(e.by, batch)
        if (!reportToPlatform(e, batch.now) && !trackInvite(e)) batch.seen(e)
        return emptyList()
    }

    /** The events the platform persists or shows; false for any other. */
    private fun reportToPlatform(e: HubEvent, now: ULong): Boolean {
        when (e) {
            is HubEvent.Resume -> callbacks.onResume(e.links)
            is HubEvent.Status -> callbacks.onStatus(e.status)
            is HubEvent.TombstoneKept ->
                seats[e.link.toInt()]?.let { callbacks.onTombstoneKept(it, e.removedAtS.toLong()) }
            is HubEvent.TombstoneEnded -> seats[e.link.toInt()]?.let(callbacks.onTombstoneEnded)
            is HubEvent.ParentRemoved -> seats[e.link.toInt()]?.let(callbacks.onParentRemoved)
            is HubEvent.LocalInviteOffer,
            is HubEvent.LocalInviteJoined,
            is HubEvent.LocalInviteEnded ->
                // Mapped here: the raw event holds the invite text and the device name.
                callbacks.onLocalInvite(LocalInviteView.after(e, now.toLong()))
            else -> return false
        }
        return true
    }

    /** The events of a pending link's life; false for any other. */
    private fun trackInvite(e: HubEvent): Boolean {
        when (e) {
            is HubEvent.InviteOpened -> invites.opened(e.link.toInt())
            is HubEvent.InviteEnded -> if (!e.added) declined += e.link.toInt()
            else -> return false
        }
        return true
    }

    /** A manager asked: the platform builds the pending link, the core opens it. */
    private fun openInvite(by: Inviter, batch: Routing): List<LinkAction> {
        // No invite to offer: the core's own build window ends the request (inviter may ask again).
        val built = invites.build() ?: return emptyList()
        val actions = hub.handle(batch.now, HubInput.OpenInvite(by, built.config, built.text))
        // The hub copied the seed; wipe ours.
        built.config.seed.fill(0)
        return route(batch.now, batch.origin, actions, batch.seen)
    }

    /** The hub's mic switch is per link: the runner of that link gates its own sender. */
    private fun target(a: HubAction): Pair<LinkId, LinkAction>? =
        when (a) {
            is HubAction.Link -> a.link to a.action
            is HubAction.SetMic -> a.link to LinkAction.SetMicEnabled(a.enabled)
            is HubAction.Emit -> null // handled before; only Link and SetMic carry a target
        }

    private inner class SeatCore(private val link: LinkId) : LinkCore {
        override fun handle(nowMs: ULong, input: LinkInput): List<LinkAction> {
            if (inviteFront && nowMs.toLong() - lastAliveMs.get() >= aliveEveryMs) {
                alive(ElapsedMs(nowMs.toLong()))
            }
            return route(nowMs, link, hub.handleLink(nowMs, link, input))
        }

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
    callbacks: HubCallbacks = HubCallbacks(),
    invites: InviteSeats = InviteSeats.NONE,
): BabyHubHost? {
    val host =
        try {
            BabyHubHost(configs, callbacks, invites)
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
 * One batch of hub actions caused by [origin] (none for the baby unit's own input) at [now]: what
 * comes back to it, and what closed.
 */
private class Routing(val now: ULong, val origin: LinkId?, val seen: (HubEvent) -> Unit) {
    val mine = ArrayList<LinkAction>()
    val closed = HashSet<Int>()
}
