package org.guardedsleep.app.link

import org.guardedsleep.app.alerts.AlertSink
import org.guardedsleep.app.ui.model.ChildModeUi
import org.guardedsleep.app.ui.model.ChildNoteUi
import org.guardedsleep.app.ui.model.ChildQuestionUi
import org.guardedsleep.app.ui.model.ChildStateUi
import org.guardedsleep.app.ui.model.OtherChildEndUi
import org.guardedsleep.app.ui.model.OtherChildEndUiNote
import org.guardedsleep.app.ui.model.OtherChildStateUi
import uniffi.guardedsleep_core.ChildStateMode
import uniffi.guardedsleep_core.ChildStateReason
import uniffi.guardedsleep_core.LinkEvent

/**
 * What the screen shows of the child state (`one-quiet-rule` D5): this device's own state, the
 * core's question, the answer of a start, and the other parent device's state. The core decides
 * every outcome and every question; this holds only what the screen shows and runs no timer. The
 * clock times are display arithmetic with the wall clock: the core sends no end time.
 */
internal class ChildStateTracker(
    private val sink: AlertSink,
    private val clock: Clock,
    /** A real (not test) noise alert runs: the visit then counts 15 min, else 30 min. */
    private val alertRunning: () -> Boolean,
    /** This parent's link is connected. */
    private val connected: () -> Boolean,
    /** The parent's alert setting allows vibration. */
    private val vibrationOn: () -> Boolean,
) {
    var own: ChildStateUi? = null
        private set

    var question: ChildQuestionUi? = null
        private set

    var note: ChildNoteUi? = null
        private set

    var other: OtherChildStateUi? = null
        private set

    var otherEnd: OtherChildEndUiNote? = null
        private set

    private var lastOtherName: String? = null

    /** The "I'm going to the child" offer: a real alert runs and no state exists on either side. */
    fun goOffered(): Boolean = connected() && alertRunning() && own == null && other == null

    /** A start is allowed while connected and no other parent device holds the state. */
    fun canStart(): Boolean = connected() && other == null

    /** The parent started a state: shown at once, the core's answer follows. */
    fun started(mode: ChildModeUi) {
        note = null
        question = null
        otherEnd = null
        val now = clock.wallMs()
        own =
            when (mode) {
                ChildModeUi.VISIT -> ChildStateUi(mode, untilWallMs = now + visitMs())
                ChildModeUi.STAY -> ChildStateUi(mode)
            }
        syncOffer()
    }

    /** "Yes, still here": the core confirms and asks again later; the shown time moves. */
    fun confirmed() {
        question = null
        val state = own ?: return
        if (state.mode == ChildModeUi.VISIT)
            own = state.copy(untilWallMs = clock.wallMs() + CONFIRM_MS)
    }

    /** The parent left (or answered no): nothing remains of the state. */
    fun left() {
        own = null
        question = null
        syncOffer()
    }

    /** "Alerts on" on the other device's line: gone at once, the core answers with the end. */
    fun alertsOn() {
        other = null
        otherEnd = null
        sink.otherChild(null)
    }

    fun onResult(e: LinkEvent.ChildStateResult) {
        if (e.held) {
            // Another device held the state first: nothing of ours remains.
            own = null
            question = null
            syncOffer()
            return
        }
        val state = own ?: return
        if (e.nobodyElse) own = state.copy(nobodyElse = true)
        else if (!e.delivered) note = ChildNoteUi.NotReached(e.otherName.ifEmpty { null })
    }

    /** The question to show; the loud-child one only while the link status still asks it. */
    fun shownQuestion(loudAsked: Boolean): ChildQuestionUi? = question?.takeIf {
        !it.loudChild || loudAsked
    }

    fun onAsk() {
        if (own == null) return
        question = ChildQuestionUi()
        if (vibrationOn()) sink.pulseOnce()
    }

    fun onAskLoud(e: LinkEvent.AskLoudChild) {
        if (own == null) return
        question = ChildQuestionUi(loudChild = true, otherName = e.otherName.ifEmpty { null })
        if (vibrationOn()) sink.pulseOnce()
    }

    fun onEnded(e: LinkEvent.ChildStateEnded) {
        own = null
        question = null
        note =
            if (e.reason == ChildStateReason.UNANSWERED || e.reason == ChildStateReason.UNCONFIRMED)
                ChildNoteUi.Unconfirmed
            else null
        syncOffer()
    }

    fun onOther(e: LinkEvent.OtherChildState) {
        val name = e.name.ifEmpty { null }
        val mode = e.mode
        if (mode == ChildStateMode.VISIT || mode == ChildStateMode.STAY) {
            otherHolds(
                if (mode == ChildStateMode.STAY) ChildModeUi.STAY else ChildModeUi.VISIT,
                name,
            )
        } else {
            otherLetsGo(e.reason, name)
        }
        syncOffer()
    }

    private fun otherHolds(ui: ChildModeUi, name: String?) {
        val since = other?.takeIf { it.mode == ui }?.sinceWallMs ?: clock.wallMs()
        // No time until the core event carries one: filled when the core field lands.
        val state = OtherChildStateUi(ui, name, since, untilWallMs = null)
        other = state
        otherEnd = null
        lastOtherName = name
        sink.otherChild(state)
    }

    private fun otherLetsGo(reason: ChildStateReason?, name: String?) {
        val had = other != null
        other = null
        sink.otherChild(null)
        if (!had) return
        val end =
            when (reason) {
                ChildStateReason.UNCONFIRMED,
                ChildStateReason.UNANSWERED -> OtherChildEndUi.UNCONFIRMED
                ChildStateReason.LOST -> OtherChildEndUi.LOST
                else -> OtherChildEndUi.ENDED
            }
        otherEnd = OtherChildEndUiNote(end, name ?: lastOtherName)
        if (end != OtherChildEndUi.ENDED && vibrationOn()) sink.pulseOnce()
    }

    /** The end of the event or a reset: no state belongs to a link that is gone. */
    fun clear() {
        own = null
        question = null
        note = null
        if (other != null) sink.otherChild(null)
        other = null
        otherEnd = null
        offeredToSink = false
        sink.childGoOffered(false)
    }

    private var offeredToSink = false

    /** The notification learns of the offer before it is built, and when it changes. */
    fun syncOffer() {
        val offered = goOffered()
        if (offered == offeredToSink) return
        offeredToSink = offered
        sink.childGoOffered(offered)
    }

    private fun visitMs(): Long = if (alertRunning()) ALERT_VISIT_MS else QUIET_VISIT_MS

    private companion object {
        const val ALERT_VISIT_MS = 15 * 60_000L
        const val QUIET_VISIT_MS = 30 * 60_000L
        const val CONFIRM_MS = 15 * 60_000L
    }
}
