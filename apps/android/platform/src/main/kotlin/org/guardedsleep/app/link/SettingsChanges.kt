package org.guardedsleep.app.link

import org.guardedsleep.app.ui.model.AlarmTones
import org.guardedsleep.app.ui.model.SettingsState

/** The settings the baby's talk-back offer to the core is built from. */
internal data class TalkBackChoice(val enabled: Boolean, val volumePct: Int, val chime: Boolean)

internal val SettingsState.talkBackChoice
    get() = TalkBackChoice(talkBackEnabled, talkVolumePct, talkChime)

/**
 * This state after a UI transform: the TURN fields live in the sealed store and change only through
 * `setTurnServer`, so they stay as [before] had them; the alarm tone is normalised.
 */
internal fun SettingsState.keepingTurnOf(before: SettingsState): SettingsState =
    copy(
        turnUrl = before.turnUrl,
        turnUsername = before.turnUsername,
        turnPasswordSaved = before.turnPasswordSaved,
        connectionAlarmTone = AlarmTones.normalize(connectionAlarmTone),
    )

internal fun SettingsState.noiseGateChangedFrom(before: SettingsState): Boolean =
    threshold != before.threshold || holdSeconds != before.holdSeconds

internal fun SettingsState.softAlertChangedFrom(before: SettingsState): Boolean =
    softAlertEnabled != before.softAlertEnabled || softAlertWindowMin != before.softAlertWindowMin
