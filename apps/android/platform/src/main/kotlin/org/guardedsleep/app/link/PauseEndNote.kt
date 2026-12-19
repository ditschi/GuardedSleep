package org.guardedsleep.app.link

import uniffi.guardedsleep_core.PauseEndReason

/**
 * The announcement of a pause that ended without the parent's own tap (`parent-alerts`): the core
 * says that and why; this holds the note's end and whether a buzz is still due. The core emits
 * `PauseEnded` before a `NoiseAlertStarted` of the same step, so the buzz waits for the end of the
 * step and an alert that starts in it cancels everything (the alert wins). No timer: the screen
 * hides the note when the wall clock passes [untilWall].
 */
internal class PauseEndNote {
    /** The wall-clock end of the note; null when none shows. */
    var untilWall: Long? = null
        private set

    private var due = false

    fun onEnded(reason: PauseEndReason) {
        // The parent's own tap needs no announcement; a lost link is announced by the link alarm.
        due =
            reason != PauseEndReason.MANUAL &&
                reason != PauseEndReason.UNDO &&
                reason != PauseEndReason.LINK_LOSS
    }

    /** A real alert, or a new pause, makes the announcement moot. */
    fun cancel() {
        due = false
        untilWall = null
    }

    /** The core step is over: true when the one buzz is due now; the note starts. */
    fun flush(wallMs: Long): Boolean {
        if (!due) return false
        due = false
        untilWall = wallMs + NOTE_MS
        return true
    }

    private companion object {
        const val NOTE_MS = 10_000L
    }
}
