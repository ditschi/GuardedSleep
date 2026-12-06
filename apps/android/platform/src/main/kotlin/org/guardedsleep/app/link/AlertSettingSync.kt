package org.guardedsleep.app.link

import org.guardedsleep.app.ui.model.AlertPresetUi
import org.guardedsleep.app.ui.model.AlertSettingUi
import org.guardedsleep.app.ui.model.ChannelPlanUi
import uniffi.guardedsleep_core.AlertPreset
import uniffi.guardedsleep_core.AlertSetting
import uniffi.guardedsleep_core.AlertSettingRefused
import uniffi.guardedsleep_core.ChannelPlan
import uniffi.guardedsleep_core.LinkInput
import uniffi.guardedsleep_core.alertDelaysMs
import uniffi.guardedsleep_core.alertPresetSetting
import uniffi.guardedsleep_core.alertSettingRisks
import uniffi.guardedsleep_core.customAlertSetting

/**
 * Maps the alert setting between the UI contract and the core and hands it over. The presets and
 * the risk rule stay in the core (`rework-noise-alerting`); nothing here decides what they mean.
 */
internal object AlertSettingSync {
    fun preset(preset: AlertPresetUi): AlertSettingUi =
        ui(
            alertPresetSetting(
                when (preset) {
                    AlertPresetUi.SOUND_AND_VIBRATION -> AlertPreset.SOUND_AND_VIBRATION
                    AlertPresetUi.VIBRATE_FIRST -> AlertPreset.VIBRATE_FIRST
                    AlertPresetUi.SCREEN_AND_SOUND -> AlertPreset.SCREEN_AND_SOUND
                    AlertPresetUi.VIBRATE_ONLY -> AlertPreset.VIBRATE_ONLY
                    AlertPresetUi.SCREEN_ONLY -> AlertPreset.SCREEN_ONLY
                }
            )
        )

    fun delaysMs(): List<Long> = alertDelaysMs().map { it.toLong() }

    /** The core's validation of a Custom setting; null when it refuses. */
    fun custom(vibration: ChannelPlanUi, sound: ChannelPlanUi): AlertSettingUi? =
        try {
            ui(customAlertSetting(plan(vibration), plan(sound)))
        } catch (_: AlertSettingRefused) {
            null
        }

    fun risky(setting: AlertSettingUi): Boolean = alertSettingRisks(core(setting))

    /** Parent: tells the core the setting of the running session. */
    fun send(runner: LinkRunner, setting: AlertSettingUi) {
        val s = core(setting)
        runner.input(LinkInput.SetAlertSetting(s.vibration, s.sound))
    }

    private fun core(s: AlertSettingUi) = AlertSetting(plan(s.vibration), plan(s.sound))

    private fun plan(p: ChannelPlanUi) = ChannelPlan(p.on, p.delayMs.toULong())

    private fun ui(s: AlertSetting) = AlertSettingUi(ui(s.vibration), ui(s.sound))

    private fun ui(p: ChannelPlan) = ChannelPlanUi(p.on, p.delayMs.toLong())
}
