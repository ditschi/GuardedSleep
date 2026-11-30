package org.guardedsleep.app.link

import org.guardedsleep.app.config.AlertPolicy
import org.guardedsleep.app.ui.model.TalkEnd
import org.guardedsleep.app.ui.model.TalkPermission
import org.guardedsleep.app.ui.model.TalkUi
import uniffi.guardedsleep_core.TalkState

/** The parent's talk-back state for the button, how the last talk ended and the permission step. */
internal class TalkTracker {
    var ui: TalkUi = TalkUi.Idle
        private set

    var end: TalkEnd? = null
        private set

    var permission = TalkPermission.NONE

    /** Detection pauses while somebody talks (the core's `NoisePaused`). */
    var noisePaused = false

    var unconfirmed = false

    var micSilent = false
        private set

    /** The 10 s listen the core starts after a talk, until this elapsed time. */
    var afterListenUntil: Long? = null

    private var noticeAt = 0L
    private var micQuietSince: Long? = null

    /** True while a request or a talk runs (the platform interrupts only then). */
    fun isActive(): Boolean = ui is TalkUi.Requesting || ui is TalkUi.Talking

    fun reset() {
        ui = TalkUi.Idle
        end = null
        noisePaused = false
        unconfirmed = false
        clearMicSilent()
        afterListenUntil = null
    }

    /** The talk button went down: the last result is stale now. */
    fun pressed() {
        end = null
        unconfirmed = false
        noticeAt = 0L
        if (ui is TalkUi.Denied) ui = TalkUi.Idle
    }

    /**
     * The level of the parent's own microphone while a talk has it attached. Presentation only:
     * nothing here reaches the core, and the line stays visual (never spoken).
     */
    fun onMicLevel(rms: Double, now: Long) {
        if (ui !is TalkUi.Talking) return
        if (rms >= AlertPolicy.TALK_MIC_SILENT_BELOW) {
            clearMicSilent()
            return
        }
        val since = micQuietSince ?: now.also { micQuietSince = it }
        micSilent = now - since >= AlertPolicy.TALK_MIC_SILENT_MS
    }

    /** Applies the core's talk state; true when this ended a talk. */
    fun onChanged(state: TalkState, now: Long): Boolean {
        when (state) {
            TalkState.Requesting -> {
                ui = TalkUi.Requesting
                end = null
                unconfirmed = false
                clearMicSilent()
            }
            is TalkState.Talking -> ui = TalkUi.Talking(state.untilMs.toLong())
            is TalkState.Ended -> {
                onEnded(state, now)
                return true
            }
            is TalkState.Denied -> {
                val (reason, retry) = TalkMapping.deny(state.reason)
                ui = TalkUi.Denied(reason, retry?.let { now + it })
                noticeAt = now
            }
        }
        return false
    }

    private fun onEnded(state: TalkState.Ended, now: Long) {
        ui = TalkUi.Idle
        clearMicSilent()
        end = TalkMapping.end(state.reason)
        // A release or a stop needs no message, so it starts no timer (as on the web).
        noticeAt = if (end == TalkEnd.RELEASED || end == TalkEnd.STOPPED) 0L else now
    }

    /** The notice of a refused or ended talk fades after a while. */
    fun tick(now: Long) {
        if (noticeAt == 0L || now - noticeAt < NOTICE_MS) return
        noticeAt = 0L
        end = null
        if (ui is TalkUi.Denied) ui = TalkUi.Idle
    }

    private fun clearMicSilent() {
        micQuietSince = null
        micSilent = false
    }

    private companion object {
        const val NOTICE_MS = 8_000L
    }
}
