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

    /**
     * The after-talk listen the core announces (`AfterTalkListenStarted`), until this core time.
     */
    var afterListenUntil: ElapsedMs? = null
        private set

    /** The core's end of the window, in its own milliseconds (the platform adds nothing). */
    fun windowEndsAt(untilMs: ULong) {
        afterListenUntil = ElapsedMs(untilMs.toLong())
    }

    /** The window is over (the core ended it, or the parent chose otherwise). */
    fun closeWindow() {
        afterListenUntil = null
    }

    private var noticeAt: ElapsedMs? = null
    private var micQuietSince: ElapsedMs? = null

    /** True while a request or a talk runs (the platform interrupts only then). */
    fun isActive(): Boolean = ui is TalkUi.Requesting || ui is TalkUi.Talking

    fun reset() {
        ui = TalkUi.Idle
        end = null
        noisePaused = false
        unconfirmed = false
        clearMicSilent()
        closeWindow()
    }

    /** The talk button went down: the last result is stale now. */
    fun pressed() {
        end = null
        unconfirmed = false
        noticeAt = null
        if (ui is TalkUi.Denied) ui = TalkUi.Idle
    }

    /**
     * The level of the parent's own microphone while a talk has it attached. Presentation only:
     * nothing here reaches the core, and the line stays visual (never spoken). False when no talk
     * runs, so the level changed nothing.
     */
    fun onMicLevel(rms: Double, now: ElapsedMs): Boolean {
        if (ui !is TalkUi.Talking) return false
        if (rms >= AlertPolicy.TALK_MIC_SILENT_BELOW) {
            clearMicSilent()
        } else {
            val since = micQuietSince ?: now.also { micQuietSince = it }
            micSilent = now - since >= AlertPolicy.TALK_MIC_SILENT_MS
        }
        return true
    }

    /** Applies the core's talk state; true when this ended a talk. */
    fun onChanged(state: TalkState, now: ElapsedMs): Boolean {
        when (state) {
            TalkState.Requesting -> {
                ui = TalkUi.Requesting
                end = null
                unconfirmed = false
                clearMicSilent()
            }
            is TalkState.Talking -> {
                ui = TalkUi.Talking(state.untilMs.toLong())
                closeWindow()
            }
            is TalkState.Ended -> {
                onEnded(state, now)
                return true
            }
            is TalkState.Denied -> {
                val (reason, retry) = TalkMapping.deny(state.reason)
                ui = TalkUi.Denied(reason, retry?.let { (now + it).value })
                noticeAt = now
            }
        }
        return false
    }

    private fun onEnded(state: TalkState.Ended, now: ElapsedMs) {
        ui = TalkUi.Idle
        clearMicSilent()
        end = TalkMapping.end(state.reason)
        // A release or a stop needs no message, so it starts no timer (as on the web).
        noticeAt = if (end == TalkEnd.RELEASED || end == TalkEnd.STOPPED) null else now
    }

    /** The notice of a refused or ended talk fades after a while. */
    fun tick(now: ElapsedMs) {
        val shown = noticeAt ?: return
        if (now - shown < NOTICE_MS) return
        noticeAt = null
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
