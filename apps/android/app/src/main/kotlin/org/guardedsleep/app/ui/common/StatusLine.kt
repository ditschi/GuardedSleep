package org.guardedsleep.app.ui.common

import org.guardedsleep.app.ui.model.AlertSettingUi
import org.guardedsleep.app.ui.model.ChildStateUi
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.ListenMode
import org.guardedsleep.app.ui.model.OtherChildStateUi
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.pausedAt

/*
 * The one line at the top of the parent monitor: what this phone does now and when that changes.
 * A pure function of the contract model (AGENTS.md section 5.1); the screen only words it. The web
 * client mirrors the table in `status-line.ts`.
 */

/** The cases of the status line; times are wall-clock milliseconds the screen formats. */
sealed interface StatusLine {
    /** Watching; a noise starts screen, vibration and sound together. */
    data object AtOnce : StatusLine

    /** Watching; neither vibration nor sound is on, only the screen reacts. */
    data object ScreenOnly : StatusLine

    /** Watching with a setting that delays a channel; the screen spells it out. */
    data class Custom(val setting: AlertSettingUi) : StatusLine

    /** Quiet runs until the time (`one-quiet-rule`). */
    data class Paused(val untilWallMs: Long) : StatusLine

    /** The fixed gentle start after Quiet ended at its time runs until the time. */
    data class Gentle(val untilWallMs: Long) : StatusLine

    /** Listen is on: the room plays instead of the alert tone. */
    data object Listening : StatusLine

    /** A noise alert is running now. */
    data object NoiseNow : StatusLine

    /** The question "Still with the child?" is open on this device. */
    data object ChildQuestion : StatusLine

    /** This device holds a child state. */
    data class OwnChild(val state: ChildStateUi) : StatusLine

    /** The other parent device holds a child state that silences this one. */
    data class OtherChild(val state: OtherChildStateUi) : StatusLine
}

private fun watching(setting: AlertSettingUi): StatusLine {
    if (!setting.vibration.on && !setting.sound.on) return StatusLine.ScreenOnly
    val atOnce =
        setting.vibration.on &&
            setting.sound.on &&
            setting.vibration.delayMs == 0L &&
            setting.sound.delayMs == 0L
    return if (atOnce) StatusLine.AtOnce else StatusLine.Custom(setting)
}

/**
 * The line for [p], or null while there is nothing to promise (no link). [sessionDefault] is the
 * stored default setting, used until the platform has sent the session's own.
 */
fun statusLineOf(p: ParentMonitorState, sessionDefault: AlertSettingUi, wallMs: Long): StatusLine? =
    when {
        // A connection alarm outranks everything; Quiet still shows while the link is down.
        p.link.phase != LinkPhase.CONNECTED ->
            if (p.pausedAt(wallMs)) StatusLine.Paused(p.pause?.untilWallMs ?: wallMs) else null
        p.noiseAlertActive -> StatusLine.NoiseNow
        else -> childLineOf(p) ?: calmLineOf(p, sessionDefault, wallMs)
    }

/** The question, then the own state, then the other parent's state; null when none holds. */
private fun childLineOf(p: ParentMonitorState): StatusLine? {
    val own = p.childState
    val other = p.otherChildState
    return when {
        p.childQuestion != null -> StatusLine.ChildQuestion
        own != null -> StatusLine.OwnChild(own)
        other != null -> StatusLine.OtherChild(other)
        else -> null
    }
}

/** Quiet, Listen, the gentle start, else what the alert setting promises. */
private fun calmLineOf(p: ParentMonitorState, sessionDefault: AlertSettingUi, wallMs: Long) =
    when {
        p.pausedAt(wallMs) -> StatusLine.Paused(p.pause?.untilWallMs ?: wallMs)
        p.listen == ListenMode.ON -> StatusLine.Listening
        (p.softWindowUntilWallMs ?: Long.MIN_VALUE) > wallMs ->
            StatusLine.Gentle(p.softWindowUntilWallMs ?: wallMs)
        else -> watching(p.alertSetting ?: sessionDefault)
    }

/**
 * True while the end note ("Watching.", "Watching again. Gentle alert until …" or "Loud for 1 min.
 * Quiet ended") shows: the platform sets its end, the clock ends it.
 */
fun pauseEndedNoteShows(p: ParentMonitorState, wallMs: Long): Boolean =
    (p.pauseEndedNoteUntilWallMs ?: Long.MIN_VALUE) > wallMs && !p.pausedAt(wallMs)
