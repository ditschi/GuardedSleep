package org.guardedsleep.app.fixtures

import org.guardedsleep.app.ui.model.GateRelationUi
import org.guardedsleep.app.ui.model.GateRequestUi
import org.guardedsleep.app.ui.model.GateValuesUi
import org.guardedsleep.app.ui.model.GateWarningUi
import org.guardedsleep.app.ui.model.ListenMode
import org.guardedsleep.app.ui.model.ParentGateUi
import org.guardedsleep.app.ui.model.SensitivityButtonUi
import org.guardedsleep.app.ui.model.TalkUi
import org.guardedsleep.app.ui.model.noiseSettingsView

/**
 * Acceptance verbs of the `audio-monitoring` capability (Listening, talk and room activity). Adding
 * a verb for this capability touches this file and `openspec/glossary/audio-monitoring.md` only.
 */
interface AudioMonitoringVerbs : DeviceContext {
    fun listens() = me.setListen(ListenMode.ON)

    fun extendsListen() = me.extendListen()

    fun stopsListening() = me.setListen(ListenMode.OFF)

    fun talks() = driver.talk(role, pressed = true)

    fun seesRoomActivity() =
        check(me.parent.value.roomActiveSinceWallMs != null) { "$role sees no room activity" }

    fun seesNoRoomActivity() =
        check(me.parent.value.roomActiveSinceWallMs == null) {
            "$role sees room activity since ${me.parent.value.roomActiveSinceWallMs}"
        }

    fun seesTalk(state: TalkUi) =
        check(me.parent.value.talk == state) {
            "$role sees talk ${me.parent.value.talk}, not $state"
        }

    private val noiseView
        get() = noiseSettingsView(role, me.settings.value)

    /** The user picks a hold time of [seconds] in Settings. */
    fun choosesHold(seconds: Int) = me.updateSettings { it.copy(holdSeconds = seconds) }

    /** The user picks an audio tail of [seconds] in Settings (baby). */
    fun choosesTail(seconds: Int) = me.updateSettings { it.copy(audioTailSeconds = seconds) }

    fun seesHoldChoices(vararg seconds: Int, selected: Int) =
        check(noiseView.holdChoices == seconds.toList() && noiseView.holdSelected == selected) {
            "$role shows hold ${noiseView.holdChoices} with ${noiseView.holdSelected}, " +
                "not ${seconds.toList()} with $selected"
        }

    /** The stored hold stays exactly [seconds], whichever choice the list shows as selected. */
    fun seesTheExactHold(seconds: Int) =
        check(me.settings.value.holdSeconds == seconds) {
            "$role keeps hold ${me.settings.value.holdSeconds}, not $seconds"
        }

    fun seesTailChoices(vararg seconds: Int, selected: Int) =
        check(noiseView.tailChoices == seconds.toList() && noiseView.tailSelected == selected) {
            "$role shows tail ${noiseView.tailChoices} with ${noiseView.tailSelected}, " +
                "not ${seconds.toList()} with $selected"
        }

    fun seesNoTailSetting() =
        check(noiseView.tailChoices == null) { "$role shows tail ${noiseView.tailChoices}" }

    /** The hold setting shows (or, with false, does not show) the hint "more alerts". */
    fun seesMoreAlertsHint(shown: Boolean) =
        check(noiseView.moreAlertsHint == shown) {
            "$role hint is ${noiseView.moreAlertsHint}, not $shown"
        }

    /** Baby: the user picks a window of [seconds] in Advanced settings. */
    fun choosesWindow(seconds: Int) = me.updateSettings { it.copy(windowSeconds = seconds) }

    fun seesWindowChoices(vararg seconds: Int, selected: Int) =
        check(noiseView.windowChoices == seconds.toList() && noiseView.windowSelected == selected) {
            "$role shows window ${noiseView.windowChoices} with ${noiseView.windowSelected}, " +
                "not ${seconds.toList()} with $selected"
        }

    fun seesNoWindowSetting() =
        check(noiseView.windowChoices == null) { "$role shows window ${noiseView.windowChoices}" }

    /** Parent: this device sets its own link's window (seconds) on the baby, nothing else. */
    fun changesItsOwnWindow(seconds: Int) = me.requestNoiseGate(null, null, seconds * 1000L)

    /** Parent: the control shows the window of this link's last status; null means no row. */
    fun seesSensitivityWindow(seconds: Int?) =
        check(sensitivity.values?.windowSeconds == seconds) {
            "$role shows window ${sensitivity.values?.windowSeconds}, not $seconds"
        }

    /** Parent: this device sets its own link's threshold (dBFS) and hold (seconds) on the baby. */
    fun changesItsOwnGate(thresholdDbfs: Double?, holdSeconds: Int?) =
        me.requestNoiseGate(thresholdDbfs?.let(::linearOf), holdSeconds?.let { it * 1000L })

    /** Baby: the user moves the threshold slider to [dbfs] (any touch of the baby's controls). */
    fun movesTheThresholdSlider(dbfs: Double) = me.updateSettings {
        it.copy(threshold = linearOf(dbfs).toFloat())
    }

    /** Baby: the user taps "Reset all parents". */
    fun resetsAllParents() = me.resetAllParents()

    private fun gateOf(name: String): ParentGateUi? =
        me.baby.value.parentGates.find { it.name == name }

    /** Baby: the one line "Changed from the parent device: old -> new" is shown for [name]. */
    fun seesGateLine(name: String, from: GateReading, to: GateReading) {
        val line = gateOf(name)?.changedFrom
        check(
            line != null &&
                line.first.matches(from.dbfs, from.holdSeconds) &&
                line.second.matches(to.dbfs, to.holdSeconds)
        ) {
            "$role shows line $line for $name, not $from -> $to"
        }
    }

    /** Baby: no "Changed from the parent device" line is shown for any parent. */
    fun seesNoGateLines() =
        check(me.baby.value.parentGates.none { it.changedFrom != null }) {
            "$role still shows lines ${me.baby.value.parentGates}"
        }

    /** Baby: [name]'s link runs on these values (the persistent per-pairing values). */
    fun seesGateValues(name: String, dbfs: Double, holdSeconds: Int) =
        check(gateOf(name)?.values?.matches(dbfs, holdSeconds) == true) {
            "$role shows ${gateOf(name)?.values} for $name, not $dbfs dBFS/${holdSeconds}s"
        }

    /** Baby: [name] carries the "Own setting" chip, and the risky chip exactly when [risky]. */
    fun seesOwnSettingChip(name: String, risky: Boolean = false) =
        check(gateOf(name)?.let { it.ownSetting && it.risky == risky } == true) {
            "$role shows ${gateOf(name)} for $name, not an own setting (risky $risky)"
        }

    /** Baby: [name] carries no "Own setting" chip. */
    fun seesNoOwnSettingChip(name: String) =
        check(gateOf(name)?.ownSetting != true) { "$role shows an own setting for $name" }

    /** Baby: the slider is labelled "Default for new and unchanged parents". */
    fun seesTheSliderAsTheDefault(shown: Boolean = true) =
        check(me.baby.value.thresholdIsDefault == shown) {
            "$role slider default label is ${me.baby.value.thresholdIsDefault}, not $shown"
        }

    /** Baby: the slider (its own setting) stands at [dbfs]. */
    fun seesTheSliderAt(dbfs: Double) =
        check(Math.abs(me.settings.value.threshold - linearOf(dbfs)) < 1e-4) {
            "$role slider is ${me.settings.value.threshold}, not $dbfs dBFS"
        }

    private val sensitivity
        get() = me.parent.value.sensitivity

    /** Parent: the "Sensitivity" button is shown and enabled on the monitoring screen. */
    fun seesTheSensitivityButton() = checkButton(SensitivityButtonUi.ENABLED)

    /** Parent: no "Sensitivity" button (not connected). */
    fun seesNoSensitivityButton() = checkButton(SensitivityButtonUi.HIDDEN)

    /** Parent: the button is disabled with "Reconnect once with this baby device ...". */
    fun seesTheSensitivityButtonDisabledForReconnect() =
        checkButton(SensitivityButtonUi.DISABLED_NEEDS_RECONNECT)

    private fun checkButton(expected: SensitivityButtonUi) =
        check(sensitivity.button == expected) {
            "$role shows the sensitivity button ${sensitivity.button}, not $expected"
        }

    /** Parent: choosing these values in the control gives this warning chip (apply stays on). */
    fun seesWarningForChoice(dbfs: Double, holdSeconds: Int, warning: GateWarningUi) {
        val shown = me.gateWarning(linearOf(dbfs), holdSeconds * 1000L)
        check(shown == warning) {
            "$role shows $shown for $dbfs dBFS/${holdSeconds}s, not $warning"
        }
    }

    /** Parent: the chip of this link's status, shown whenever the control is closed. */
    fun seesSensitivityWarning(warning: GateWarningUi) =
        check(sensitivity.warning == warning) {
            "$role shows the sensitivity warning ${sensitivity.warning}, not $warning"
        }

    /** Parent: the request is pending, applied or failed (null: none). */
    fun seesSensitivityRequest(state: GateRequestUi?) =
        check(sensitivity.request == state) {
            "$role shows the sensitivity request ${sensitivity.request}, not $state"
        }

    /** Parent: the control shows the values of this link's last status. */
    fun seesSensitivityValues(dbfs: Double, holdSeconds: Int) =
        check(sensitivity.values?.matches(dbfs, holdSeconds) == true) {
            "$role shows ${sensitivity.values}, not $dbfs dBFS/${holdSeconds}s"
        }

    /** Parent: the line "Dad: less sensitive"; null means no relation line. */
    fun seesSensitivityRelation(relation: GateRelationUi?) =
        check(sensitivity.relation == relation) {
            "$role shows the relation ${sensitivity.relation}, not $relation"
        }

    /** Parent: the control says this device alerts at its own setting. */
    fun seesTheOwnSettingStatement() =
        check(sensitivity.ownSettingStatement) { "$role shows no own-setting statement" }

    /** Parent: "Undo" is offered (or, with false, not). */
    fun seesSensitivityUndo(offered: Boolean = true) =
        check(sensitivity.undoAvailable == offered) {
            "$role undo is ${sensitivity.undoAvailable}, not $offered"
        }

    /** Parent: taps "Undo". */
    fun undoesTheSensitivityChange() = me.undoNoiseGate()

    private fun linearOf(dbfs: Double): Double = Math.pow(10.0, dbfs / 20.0)

    private fun GateValuesUi.matches(dbfs: Double, holdSeconds: Int) =
        Math.abs(threshold - linearOf(dbfs)) < 1e-4 && this.holdSeconds == holdSeconds
}

/** A gate reading of a parent's line: a threshold in dBFS and a hold in seconds. */
data class GateReading(val dbfs: Double, val holdSeconds: Int)
