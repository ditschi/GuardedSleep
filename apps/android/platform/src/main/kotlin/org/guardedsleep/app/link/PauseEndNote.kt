package org.guardedsleep.app.link

import uniffi.guardedsleep_core.PauseEndReason

/**
 * The end note of Quiet (`parent-alerts`): the core says that and why Quiet ended; this holds the
 * note's end and whether the parent's own tap did it. Nothing vibrates. The core emits `PauseEnded`
 * before a `NoiseAlertStarted` of the same step, so the note waits for the end of the step. An
 * alert that starts in it cancels the note of a time end (the alert wins), but not the note of a
 * breakthrough: "Loud for 1 min. Quiet ended" stands beside its alert. No timer: the screen hides
 * the note when the wall clock passes [untilWall].
 */
internal class PauseEndNote {
    /** The wall-clock end of the note; null when none shows. */
    var untilWall: Long? = null
        private set

    /** The parent's own chip tap ended Quiet: the note reads "Watching.". */
    var byTap: Boolean = false
        private set

    private var due = false
    private var breakthrough = false

    fun onEnded(reason: PauseEndReason) {
        due = true
        breakthrough = reason == PauseEndReason.BREAKTHROUGH
        byTap = reason == PauseEndReason.MANUAL
    }

    /** A real alert, or a new pause, makes the announcement moot. */
    fun cancel() {
        due = false
        breakthrough = false
        untilWall = null
    }

    /** A real alert starts: it replaces the note of a time end, not the note of a breakthrough. */
    fun onAlertStarted() {
        if (!breakthrough) cancel()
    }

    /** The core step is over: true when the note starts now. */
    fun flush(wallMs: Long): Boolean {
        if (!due) return false
        due = false
        breakthrough = false
        untilWall = wallMs + NOTE_MS
        return true
    }

    private companion object {
        const val NOTE_MS = 10_000L
    }
}
