package org.guardedsleep.app.link

import org.guardedsleep.app.alerts.AlertSink
import org.guardedsleep.app.ui.model.ClaimResultUi
import org.guardedsleep.app.ui.model.ClaimedElsewhereUi
import uniffi.guardedsleep_core.LinkEvent

/**
 * The going-to-the-baby claim of one running event (`multi-parent-pairings` 7.3): whether this
 * parent sent it and its answer, whether the other parent device claimed the event, and what the
 * alert sink is told. The core decides every outcome; this only holds what the screen shows.
 */
internal class ClaimTracker(
    private val sink: AlertSink,
    private val clock: Clock,
    /** A real, running alert while the other parent device is connected (the model knows). */
    private val eligible: () -> Boolean,
    /** What is audible changed: the other phone going quiet, and its end. */
    private val onAudibleChanged: () -> Unit,
) {
    var result: ClaimResultUi? = null
        private set

    var elsewhere: ClaimedElsewhereUi? = null
        private set

    private var sent = false
    private var elsewhereEventId: ULong? = null
    private var offeredToSink = false

    /** Offered while the model says a claim makes sense and none was sent for this event. */
    fun offered(): Boolean = eligible() && !sent

    /** The notification learns of the offer before it is built, and when it changes. */
    fun sync() {
        val offered = offered()
        if (offered == offeredToSink) return
        offeredToSink = offered
        sink.claimOffered(offered)
    }

    /** False when nothing is offered: no second tap, no claim without an alert. */
    fun send(): Boolean {
        if (!offered()) return false
        sent = true
        result = null
        sync()
        return true
    }

    fun onResult(e: LinkEvent.NoiseClaimResult, raised: ULong?) {
        if (e.eventId != raised) return
        result = if (e.delivered) ClaimResultUi.DELIVERED else ClaimResultUi.NOT_DELIVERED
    }

    /**
     * The other parent device is going to the baby: this phone goes quiet, its screen says so and
     * Listen stays. The claimer's name does not travel in v1, so the line names the device. The
     * core's `sinceMs` counts on the hub clock, which this phone cannot map to its wall clock; the
     * time shown is when the claim arrived here.
     */
    fun onClaimedElsewhere(e: LinkEvent.NoiseClaimedElsewhere, raised: ULong?) {
        if (e.eventId != raised) return
        elsewhereEventId = e.eventId
        elsewhere = ClaimedElsewhereUi(sinceWallMs = clock.wallMs())
        sink.claimedElsewhere(true)
        onAudibleChanged()
    }

    /** The claim ended (claimer gone or expired) while the event runs: the alert resumes. */
    fun onEnded(e: LinkEvent.NoiseClaimEnded) {
        if (e.eventId == elsewhereEventId) endElsewhere()
    }

    /** Claim state belongs to one event: the end of the event clears all of it. */
    fun clear() {
        sent = false
        result = null
        endElsewhere()
        sync()
    }

    private fun endElsewhere() {
        if (elsewhere == null) return
        elsewhere = null
        elsewhereEventId = null
        sink.claimedElsewhere(false)
        onAudibleChanged()
    }
}
