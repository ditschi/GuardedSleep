package org.guardedsleep.app.fixtures

import org.guardedsleep.app.ui.model.ListenMode
import org.guardedsleep.app.ui.model.TalkUi
import org.guardedsleep.app.ui.model.noiseSettingsView

/**
 * Acceptance verbs of the `audio-monitoring` capability (Listening, talk and room activity). Adding
 * a verb for this capability touches this file and `openspec/glossary/audio-monitoring.md` only.
 */
interface AudioMonitoringVerbs : DeviceContext {
    fun listens() = me.setListen(ListenMode.ON)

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
}
