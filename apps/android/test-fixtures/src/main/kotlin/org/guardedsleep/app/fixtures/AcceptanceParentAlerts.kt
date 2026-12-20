package org.guardedsleep.app.fixtures

import kotlin.time.Duration
import org.guardedsleep.app.tile.TileTapResult
import org.guardedsleep.app.tile.tapTile
import org.guardedsleep.app.ui.model.AlertPresetUi
import org.guardedsleep.app.ui.model.AlertSettingUi
import org.guardedsleep.app.ui.model.ChildModeUi
import org.guardedsleep.app.ui.model.ChildNoteUi
import org.guardedsleep.app.ui.model.SilenceRequest
import org.guardedsleep.app.ui.model.StartVolumeUi

/**
 * Acceptance verbs of the `parent-alerts` capability (Noise alerts, pause, tile, alert settings,
 * silence request and the test alert). Adding a verb for this capability touches this file and
 * `openspec/glossary/parent-alerts.md` only.
 */
interface ParentAlertsVerbs : DeviceContext {
    /** The device's surroundings are at [rms] (0.0 to 1.0) whenever the app measures them. */
    fun measuresAmbientLevel(rms: Double) = driver.ambientLevel(role, rms)

    /** The setting "start the alert to fit the room" is switched on or off. */
    fun adaptsStartVolume(on: Boolean = true) = me.setAdaptStartVolume(on)

    /** The parent runs the test alert from its own sheet. */
    fun runsTestAlert() = me.requestTestAlert()

    /** The test alert sheet is closed (or left by rotation, which keeps nothing either). */
    fun closesTestSheet() = me.closeTestSheet()

    fun hearsNoise(rms: Double = NOISE_RMS) = driver.noise(rms)

    fun noiseStops() = driver.noise(null)

    /**
     * The baby hears short repeated sounds for [duration]: [LOUD_MS] loud, then [QUIET_MS] quiet,
     * so each sound is far below the noise hold time and the gaps outlast the gate release (2 s),
     * so they never join. Time passes; the microphone is quiet afterwards.
     */
    fun hearsShortSounds(duration: Duration) {
        var elapsed = 0L
        while (elapsed < duration.inWholeMilliseconds) {
            driver.noise(NOISE_RMS)
            driver.advance(LOUD_MS)
            driver.noise(null)
            driver.advance(QUIET_MS)
            elapsed += LOUD_MS + QUIET_MS
        }
    }

    /** The parent taps Quiet: noise alerts on this device are silent for 10 minutes. */
    fun startsQuiet() = me.startPause()

    /** Older name of [startsQuiet] for scenarios that only need a running pause. */
    fun pauses() = startsQuiet()

    /** The parent taps "+10 min": the end moves 10 minutes later, at most 30 minutes from now. */
    fun extendsQuiet() = me.extendPause()

    /** The parent taps the Quiet chip: Quiet ends at once, with no gentle start. */
    fun endsQuiet() = me.endPause()

    /** The parent taps "I'm going to the child": the state "With the child" starts. */
    fun goesToTheChild() = me.goToTheChild()

    /** The parent holds "I'm staying with the child" for 1 second: the staying state starts. */
    fun staysWithTheChild() = me.stayWithTheChild()

    /** The parent taps "Yes, still with the child" at a question. */
    fun confirmsStillWithTheChild() = me.confirmStillWithTheChild()

    /** The parent taps "No longer with the child": the state ends on both parent devices. */
    fun leavesTheChild() = me.leaveTheChild()

    /** The other parent taps "Alerts on": this device alone leaves the silence of a state. */
    fun turnsAlertsOn() = me.alertsOn()

    /**
     * A screen-reader user activates "I'm staying with the child" once (the control arms) or again
     * within 5 s (the state starts), on the device's elapsed clock.
     */
    fun armsStaying() {
        if (stayArming.activate(driver.elapsedMs())) me.stayWithTheChild()
    }

    /** The parent asks the baby phone to silence itself. */
    fun requestsSilence() = me.requestSilenceBaby()

    /** The baby phone has no Do Not Disturb access. */
    fun lacksDoNotDisturbAccess() = driver.doNotDisturbAccess(granted = false)

    /** The system removed the baby phone's quiet-mode rule. */
    fun losesQuietRule() = driver.removeQuietRule()

    /** The parent taps the Quick Settings tile. On a locked screen Quiet waits for [unlocks]. */
    fun tapsQuickSettingsTile() {
        val result =
            tapTile(me, driver.wallMs()) { block ->
                if (locked) pendingUnlock = block else block.run()
            }
        if (result == TileTapResult.OPEN_APP) appOpened = true
    }

    fun locksScreen() {
        locked = true
    }

    /** The device is unlocked; what waited for the unlock runs now. */
    fun unlocks() {
        locked = false
        driver.keyguardLocked(role, false)
        pendingUnlock?.run()
        pendingUnlock = null
    }

    /** The parent stores [preset] as the default for every start (Settings > Alerts). */
    fun choosesDefaultAlertSetting(preset: AlertPresetUi) {
        val setting = me.alertPreset(preset)
        me.updateSettings { it.copy(defaultAlertSetting = setting) }
    }

    /** The parent switches the running session to [preset] (the quick switch); it is not stored. */
    fun switchesAlertSetting(preset: AlertPresetUi) =
        me.switchSessionAlertSetting(me.alertPreset(preset))

    /** The parent taps dismiss on the risky chip. */
    fun dismissesRiskyChip() = me.dismissRiskyChip()

    fun seesNoiseAlert() = check(me.parent.value.noiseAlertActive) { "$role sees no noise alert" }

    fun hasNoNoiseAlert() =
        check(driver.noiseAlerts(role) == 0) {
            "$role raised ${driver.noiseAlerts(role)} noise alerts"
        }

    fun hasRaisedFullNoiseAlerts(count: Int) =
        check(driver.alertStarts(role).screens == count) {
            "$role raised ${driver.alertStarts(role).screens} full noise alerts, expected $count"
        }

    /**
     * The alert sequence started once: one display alert, one vibration start, the warning tone.
     */
    fun hasStartedItsAlertOnce() {
        val a = driver.alertStarts(role)
        check(a.screens == 1 && a.vibrations == 1 && a.tones >= 1) {
            "$role started $a, expected one display alert, one vibration start and the warning tone"
        }
    }

    /** No display alert, vibration or warning tone started (a pause, or no noise). */
    fun hasStartedNoAlertChannel() {
        val a = driver.alertStarts(role)
        check(a == AlertStarts(0, 0, 0)) { "$role started $a, expected no alert channel" }
    }

    fun seesSilenceRequest(state: SilenceRequest) =
        check(me.parent.value.silenceRequest == state) {
            "$role sees the silence request ${me.parent.value.silenceRequest}, not $state"
        }

    /** The baby screen says quiet mode was turned on by the parent device. */
    fun seesQuietModeTurnedOnByParent() = checkQuietModeOwner(byParent = true)

    /** The baby screen says plainly that quiet mode is on, without naming the parent. */
    fun seesQuietModeTurnedOnByItself() = checkQuietModeOwner(byParent = false)

    private fun checkQuietModeOwner(byParent: Boolean) {
        val b = me.baby.value
        check(b.silenceApplied == true) { "$role shows quiet mode off" }
        check(b.silenceByParent == byParent) {
            "$role shows quiet mode turned on by the parent: ${b.silenceByParent}, not $byParent"
        }
    }

    fun seesStartVolume(volume: StartVolumeUi) =
        check(me.parent.value.testStartVolume == volume) {
            "$role shows ${me.parent.value.testStartVolume}, not $volume"
        }

    fun seesNoStartVolume() =
        check(me.parent.value.testStartVolume == null) { "$role still shows a start volume" }

    /** The running setting is the one the core defines for [preset]. */
    fun hasAlertSetting(preset: AlertPresetUi) =
        check(runningAlertSetting() == me.alertPreset(preset)) {
            "$role runs ${runningAlertSetting()}, not $preset"
        }

    /** The risky chip is shown: a setting without sound runs and the chip was not dismissed. */
    fun seesRiskyChip() = check(riskyChipShown()) { "$role sees no risky chip" }

    fun seesNoRiskyChip() = check(!riskyChipShown()) { "$role sees the risky chip" }

    private fun runningAlertSetting(): AlertSettingUi =
        me.parent.value.alertSetting ?: me.settings.value.defaultAlertSetting

    private fun riskyChipShown() =
        me.alertSettingRisky(runningAlertSetting()) && !me.parent.value.riskyChipDismissed

    private val pauseUi
        get() = me.parent.value.pause

    fun seesPauseFor(duration: Duration) {
        val remaining = pauseUi?.let { it.untilWallMs - driver.wallMs() }
        check(remaining == duration.inWholeMilliseconds) {
            "$role sees a pause with $remaining ms left, not $duration"
        }
    }

    /** Quiet runs on this device and ends at [duration] from now unless a breakthrough comes. */
    fun seesQuietUntil(duration: Duration) = seesPauseFor(duration)

    /** No Quiet runs on this device. */
    fun seesNoQuiet() = seesNoPause()

    /** This device holds "With the child"; the next question comes [duration] from now. */
    fun seesWithTheChildUntil(duration: Duration) {
        val state = me.parent.value.childState
        val remaining = state?.untilWallMs?.let { it - driver.wallMs() }
        check(state?.mode == ChildModeUi.VISIT && remaining == duration.inWholeMilliseconds) {
            "$role sees the state $state with $remaining ms left, not a visit with $duration"
        }
    }

    /** This device holds "Staying with the child": no time is shown. */
    fun seesStayingWithTheChild() {
        val state = me.parent.value.childState
        check(state?.mode == ChildModeUi.STAY && state.untilWallMs == null) {
            "$role sees the state $state, not staying"
        }
    }

    /** The other parent device holds a state (going, or staying with [staying]). */
    fun seesOtherParentWithTheChild(staying: Boolean = false) {
        val other = me.parent.value.otherChildState
        val mode = if (staying) ChildModeUi.STAY else ChildModeUi.VISIT
        check(other?.mode == mode) { "$role sees the other parent's state $other, not $mode" }
    }

    /** No child state, own or the other parent's, silences this device. */
    fun seesNoChildState() {
        val p = me.parent.value
        check(p.childState == null && p.otherChildState == null) {
            "$role still sees a state: ${p.childState} / ${p.otherChildState}"
        }
    }

    /** The question "Still with the child?" is open on this device. */
    fun seesStillWithTheChildQuestion() =
        check(me.parent.value.childQuestion != null) { "$role sees no question" }

    /** No question "Still with the child?" is open on this device. */
    fun seesNoStillWithTheChildQuestion() =
        check(me.parent.value.childQuestion == null) { "$role still sees the question" }

    /** The holder is told that the other parent device was not reached. */
    fun seesOtherParentNotReached() {
        val note = me.parent.value.childNote
        check(note is ChildNoteUi.NotReached) { "$role sees the note $note, not 'not reached'" }
    }

    /** Quiet ended early because the child was loud for 60 s within 120 s; the full alert runs. */
    fun seesBreakthrough() =
        check(pauseUi == null && me.parent.value.noiseSinceWallMs != null) {
            "$role sees no breakthrough: pause $pauseUi, noise ${me.parent.value.noiseSinceWallMs}"
        }

    fun seesNoPause() = check(pauseUi == null) { "$role sees a pause: $pauseUi" }

    fun seesAppOpened() = check(appOpened) { "$role did not open the app" }

    /** The parent switches "Also alert on my watch and wearables" on or off (Settings > Alerts). */
    fun alertsOnWearables(on: Boolean) = me.updateSettings { it.copy(alertWearables = on) }

    /** The stored "Also alert on my watch and wearables" is [on]. */
    fun hasAlertWearables(on: Boolean) =
        check(me.settings.value.alertWearables == on) {
            "$role has alertWearables ${me.settings.value.alertWearables}, not $on"
        }

    /** The notification bridge to the watch is unavailable (out of range, Bluetooth off). */
    fun losesWatchBridge() {
        feedback.watchBridgeAvailable = false
    }

    /**
     * What the parent sees when it picks [preset] for the running session: whether the one-time
     * risk warning shows, the risky chip, and the effect of the setting (the state line is a pure
     * function of it).
     */
    fun picksAndSeesRisk(preset: AlertPresetUi): RiskView {
        val setting = me.alertPreset(preset)
        val acknowledged = me.settings.value.acknowledgedRiskyWarnings
        val warningShown = me.alertSettingRisky(setting) && setting !in acknowledged
        me.switchSessionAlertSetting(setting)
        // The sheet records that the warning was seen (AlertCustomViews.acknowledgeRisk).
        if (me.alertSettingRisky(setting)) {
            me.updateSettings {
                it.copy(acknowledgedRiskyWarnings = it.acknowledgedRiskyWarnings + setting)
            }
        }
        return RiskView(setting, warningShown, riskyChipShown())
    }
}

/**
 * The risk-related view of an alert setting: warning, chip and the setting behind the state line.
 */
data class RiskView(val setting: AlertSettingUi, val warningShown: Boolean, val chipShown: Boolean)
