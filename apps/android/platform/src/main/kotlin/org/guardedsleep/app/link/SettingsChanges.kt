package org.guardedsleep.app.link

import org.guardedsleep.app.outputs.SmartHomePort
import org.guardedsleep.app.settings.PersistedState
import org.guardedsleep.app.ui.model.AlarmTones
import org.guardedsleep.app.ui.model.SettingsState
import org.guardedsleep.app.ui.model.SmartHomeUi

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
        smartHome = before.smartHome,
        connectionAlarmTone = AlarmTones.normalize(connectionAlarmTone),
    )

/** This state with the smart home settings and the failure time of [port] (none without one). */
internal fun SettingsState.withSmartHome(port: SmartHomePort?): SettingsState =
    copy(
        smartHome =
            (port?.saved()?.copy(lastFailureWallMs = port.health.lastFailureWallMs)
                    ?: SmartHomeUi())
                .copy(available = smartHome.available)
    )

internal fun SettingsState.noiseGateChangedFrom(before: SettingsState): Boolean =
    threshold != before.threshold ||
        holdSeconds != before.holdSeconds ||
        windowSeconds != before.windowSeconds

internal fun SettingsState.audioTailChangedFrom(before: SettingsState): Boolean =
    audioTailSeconds != before.audioTailSeconds

internal fun SettingsState.softAlertChangedFrom(before: SettingsState): Boolean =
    softAlertEnabled != before.softAlertEnabled || softAlertWindowMin != before.softAlertWindowMin

/** The session's pairing-bound state cleared after its pairing was forgotten. */
internal fun PersistedState.withoutPairingState(clearPause: Boolean = true): PersistedState =
    copy(peerName = null, pairingId = null).let {
        if (clearPause) it.copy(pauseUntilWallMs = null, pauseNoiseSeen = false) else it
    }
