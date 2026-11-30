package org.guardedsleep.app.link

import org.guardedsleep.app.config.AlertPolicy
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.MissedEventsUi

/**
 * "Quiet since" and the outage bookkeeping of the parent: after an outage quiet must be earned, and
 * only a complete missed-sound summary (or the grace period) settles it.
 */
internal class QuietState {
    /** Wall time the baby has been quiet since; null while not earned. */
    var sinceWall: Long? = null

    var restoredAfterMs: Long? = null

    var missed: MissedEventsUi? = null

    var awaitingMissedUntil: ElapsedMs? = null
        private set

    private var beforeOutageWall: Long? = null
    private var reconnectWall: Long? = null

    fun reset() {
        sinceWall = null
        beforeOutageWall = null
        reconnectWall = null
        awaitingMissedUntil = null
        restoredAfterMs = null
        missed = null
    }

    /** The link just connected; [prev] says whether this is a reconnect after an outage. */
    fun onConnected(prev: LinkPhase, now: ElapsedMs, wall: Long) {
        reconnectWall = wall
        if (prev == LinkPhase.RECONNECTING) {
            // After an outage "quiet" must be earned: only a complete summary restores it.
            sinceWall = null
            awaitingMissedUntil = now + AlertPolicy.MISSED_EVENTS_GRACE_MS
        } else {
            sinceWall = wall
            beforeOutageWall = null
            awaitingMissedUntil = null
        }
    }

    /** A connected link just dropped. */
    fun onOutage() {
        beforeOutageWall = sinceWall
        sinceWall = null
        awaitingMissedUntil = null
        // A new outage replaces the "Connected again" card and its sound result.
        restoredAfterMs = null
        missed = null
    }

    /** The baby's summary of what the outage missed arrived. */
    fun onMissed(summary: MissedEventsUi) {
        missed = summary
        if (awaitingMissedUntil == null) return
        awaitingMissedUntil = null
        val covered = summary.complete && summary.count == 0
        sinceWall = if (covered) beforeOutageWall ?: reconnectWall else reconnectWall
    }

    /** No summary arrived (baby restarted, or older peer): the honest fallback is the reconnect. */
    fun endAwaitingIfDue(now: ElapsedMs) {
        val until = awaitingMissedUntil ?: return
        if (now < until) return
        awaitingMissedUntil = null
        sinceWall = reconnectWall
    }
}
