package org.guardedsleep.app.link

import java.util.concurrent.ConcurrentHashMap
import org.guardedsleep.app.media.InboundAudioStats
import uniffi.guardedsleep_core.LinkConfig
import uniffi.guardedsleep_core.LinkEvent
import uniffi.guardedsleep_core.LinkStatus

/**
 * What the controller gives a baby hub for an invite (`parent-invites-parent`): the pending link's
 * inputs, and the LAN admission of its key. Nothing here decides; the core's hub does.
 */
internal interface InviteMaker {
    /** A fresh invite (key, mailboxes, own LAN address) and the run that will carry it; or null. */
    fun make(): BuiltInvite?

    /** The pending link runs: its key is admitted at the LAN listener and the core told it. */
    fun admit(run: Run)

    /** The pending link ended undecided or declined: its admission goes. */
    fun release(run: Run)

    companion object {
        val NONE =
            object : InviteMaker {
                override fun make(): BuiltInvite? = null

                override fun admit(run: Run) = Unit

                override fun release(run: Run) = Unit
            }
    }
}

/**
 * The pending link of the baby hub: one more seat and runner next to the saved ones, while the core
 * keeps an invite open. The seat is keyed by the core's link id (a pending link burns ids).
 */
internal class InviteRuns(
    private val primary: Run,
    private val maker: InviteMaker,
    private val recorder: PairingRecorder,
    private val host: RunHost,
    private val seatRuns: ConcurrentHashMap<Int, Run>,
    private val hub: () -> BabyHubHost?,
    private val runnerFor: (Run, LinkConfig, HubSeat) -> LinkRunner,
) : InviteSeats {
    private var building: BuiltInvite? = null

    override fun build(): BuiltInvite? = maker.make().also { building = it }

    override fun opened(link: Int) {
        val built = building ?: return
        val hub = hub() ?: return
        building = null
        val run = built.run
        run.hub = hub
        run.seatIndex = link
        run.runner = runnerFor(run, built.config, hub.addSeat(link))
        seatRuns[link] = run
        primary.extras = primary.extras + run
        run.runner.start()
        primary.runner.reportWallClockNow()
        maker.admit(run)
    }

    override fun released(link: Int) {
        val run = seatRuns.remove(link) ?: return
        primary.extras = primary.extras - run
        // After the close actions the hub already delivered: one queue, in order.
        run.runner.abort()
        maker.release(run)
    }
}

/**
 * The listener of an invited link: it keeps the record of the parent device that was added. The
 * other seats' callbacks are dropped as before (only the primary run is current).
 */
internal class InviteListener(
    private val primary: Run,
    private val r: Run,
    private val host: RunHost,
    private val recorder: PairingRecorder,
) : LinkListener {
    override fun onStatus(status: LinkStatus, at: ElapsedMs) {
        if (!host.isCurrent(primary)) return
        val verified = status.state == uniffi.guardedsleep_core.LinkState.CONNECTED
        if (r.verified == verified) return
        r.verified = verified
        host.connectionsChanged()
    }

    override fun onEvent(event: LinkEvent, at: ElapsedMs) {
        if (!host.isCurrent(primary)) return
        when (event) {
            is LinkEvent.ParentPinned ->
                try {
                    // The core emits this when the manager chose "Add": persist before anything
                    // else, as the first pin of a pairing is.
                    recorder
                        .persistParentSecret(r, event.secret.bytes, event.windowUntilS?.toLong())
                        ?.let { saved ->
                            saved.pinnedSecret?.fill(0)
                            saved.pinnedSecret = null
                            r.pending = null
                            recorder.markAdded(r)
                            host.connectionsChanged()
                        }
                } finally {
                    event.secret.bytes.fill(0)
                }
            is LinkEvent.MailboxesUpdated -> recorder.persistMailboxes(r, event.mailboxes)
            is LinkEvent.ParentConnected -> recorder.nameFromPeer(r, event.name)
            else -> Unit
        }
    }

    override fun onTick(at: ElapsedMs) = Unit

    override fun onMicLevel(rms: Double, at: ElapsedMs) = Unit

    override fun onRemoteLevel(rms: Double, at: ElapsedMs) = Unit

    override fun onTalkMicLevel(rms: Double, at: ElapsedMs) = Unit

    override fun onInboundStats(stats: InboundAudioStats, at: ElapsedMs) = Unit

    override fun onTornDown() = Unit
}
