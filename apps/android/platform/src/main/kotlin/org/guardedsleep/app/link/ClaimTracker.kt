package org.guardedsleep.app.link

import org.guardedsleep.app.alerts.AlertSink
import org.guardedsleep.app.ui.model.ClaimResultUi
import org.guardedsleep.app.ui.model.ClaimedElsewhereUi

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

    // stub for the child state UI step: the claim's answer (`ChildStateResult`) and the other
    // parent device's state (`OtherChildState`) are not shown yet; the core no longer sends the
    // old claim result, claimed-elsewhere and claim-ended events.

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
        sink.claimedElsewhere(false)
        onAudibleChanged()
    }
}
