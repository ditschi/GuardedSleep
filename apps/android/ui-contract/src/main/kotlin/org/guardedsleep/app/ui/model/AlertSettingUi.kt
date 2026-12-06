package org.guardedsleep.app.ui.model

/**
 * One channel of an alert setting: whether it plays and after how long (`rework-noise-alerting`,
 * mirrors the core's `ChannelPlan`). The display is always on and has no plan.
 */
data class ChannelPlanUi(val on: Boolean, val delayMs: Long)

/** The alert setting as the UI shows it and the platform hands it to the core. */
data class AlertSettingUi(val vibration: ChannelPlanUi, val sound: ChannelPlanUi) {
    companion object {
        /** The built-in default, "Sound and vibration" (both channels at once). */
        val SOUND_AND_VIBRATION =
            AlertSettingUi(ChannelPlanUi(on = true, delayMs = 0), ChannelPlanUi(true, 0))
    }
}

/** The presets the picker offers, in order (`rework-noise-alerting`; the core defines them). */
enum class AlertPresetUi {
    SOUND_AND_VIBRATION,
    VIBRATE_FIRST,
    SCREEN_AND_SOUND,
    VIBRATE_ONLY,
    SCREEN_ONLY,
}
