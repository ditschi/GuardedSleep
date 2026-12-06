package org.guardedsleep.app.journey

import org.guardedsleep.app.ui.model.AlertSettingUi
import org.guardedsleep.app.ui.model.ChannelPlanUi

/*
 * The alert setting in the language of the `parent-alerts` scenarios (`rework-noise-alerting` 4.1):
 * Given / When / Then helpers over the two-phone host. Nodes are selected by the stable test ids of
 * the design ("Copy and test ids"); the option rows carry one id per preset,
 * `alert_setting_option_<preset slug>`, in the Settings default picker and in the quick-switch
 * sheet alike. Copy is never selected or compared, only the shape of the line (see
 * [parentSeesStateLine]).
 */

/** The presets a scenario names, with the plans the spec gives them (the display has no plan). */
enum class Preset(val slug: String, val setting: AlertSettingUi) {
    SOUND_AND_VIBRATION("sound_and_vibration", plans(vibration = NOW, sound = NOW)),
    VIBRATE_FIRST("vibrate_first", plans(vibration = NOW, sound = after(60_000))),
    SCREEN_AND_SOUND("screen_and_sound", plans(vibration = OFF, sound = NOW)),
    VIBRATE_ONLY("vibrate_only", plans(vibration = NOW, sound = OFF)),
    SCREEN_ONLY("screen_only", plans(vibration = OFF, sound = OFF));

    val optionTag: String
        get() = "alert_setting_option_$slug"

    /** A setting without sound is risky (`parent-alerts` "Risky setting warning"). */
    val risky: Boolean
        get() = !setting.sound.on
}

/** A choice of a Custom control; the id is `alert_custom_<channel>_<slug>` (design.md). */
enum class CustomChoice(val slug: String, val plan: ChannelPlanUi) {
    OFF("off", ChannelPlanUi(on = false, delayMs = 0)),
    NOW("now", ChannelPlanUi(on = true, delayMs = 0)),
    AFTER_30("after_30", ChannelPlanUi(on = true, delayMs = 30_000)),
    AFTER_60("after_60", ChannelPlanUi(on = true, delayMs = 60_000)),
}

/** The two Custom controls. */
enum class CustomChannel(val slug: String) {
    VIBRATION("vibration"),
    SOUND("sound");

    fun choiceTag(choice: CustomChoice) = "alert_custom_${slug}_${choice.slug}"
}

private val NOW = ChannelPlanUi(on = true, delayMs = 0)
private val OFF = ChannelPlanUi(on = false, delayMs = 0)

private fun after(ms: Long) = ChannelPlanUi(on = true, delayMs = ms)

private fun plans(vibration: ChannelPlanUi, sound: ChannelPlanUi) = AlertSettingUi(vibration, sound)

// ---- Given / When: the parent's settings --------------------------------------------------------

/** The parent is on Home (monitoring stopped) and opens Settings > Alerts. */
fun JourneyHost.parentOpensTheAlertSettings() {
    tap(Device.PARENT, "home_settings")
    awaitShown(Device.PARENT, "settings_nav_alerts")
    tap(Device.PARENT, "settings_nav_alerts")
    awaitShown(Device.PARENT, "alert_setting_default_picker")
}

/** The parent picks [preset] in the default picker of Settings > Alerts. */
fun JourneyHost.parentPicksTheDefault(preset: Preset) {
    awaitShown(Device.PARENT, preset.optionTag)
    tap(Device.PARENT, preset.optionTag)
}

/** The parent answers the confirmation of a risky default: the phone will not make a sound. */
fun JourneyHost.parentConfirmsTheRiskyDefault() {
    awaitShown(Device.PARENT, "alert_setting_default_confirm")
    tap(Device.PARENT, "alert_setting_default_confirm")
}

/** Settings are left to Home (back from the page, back from the overview). */
fun JourneyHost.parentLeavesTheSettings() {
    tap(Device.PARENT, "settings_back")
    tap(Device.PARENT, "settings_back")
    awaitShown(Device.PARENT, "home")
}

/**
 * From Home: opens Settings, picks [preset] as the default (a risky one is confirmed) and leaves.
 */
fun JourneyHost.parentChoosesTheDefault(preset: Preset) {
    parentOpensTheAlertSettings()
    parentPicksTheDefault(preset)
    if (preset.risky) parentConfirmsTheRiskyDefault()
    parentLeavesTheSettings()
}

/** The parent opens Custom in the default picker of Settings > Alerts (the two controls show). */
fun JourneyHost.parentOpensCustomInTheDefaultPicker() {
    parentOpensTheAlertSettings()
    awaitShown(Device.PARENT, "alert_setting_option_custom")
    tap(Device.PARENT, "alert_setting_option_custom")
    awaitShown(Device.PARENT, "alert_custom_sound")
}

/** The parent sets one Custom control to [choice]. */
fun JourneyHost.parentSets(channel: CustomChannel, choice: CustomChoice) {
    awaitShown(Device.PARENT, channel.choiceTag(choice))
    tap(Device.PARENT, channel.choiceTag(choice))
}

/** The parent saves the Custom setting (`alert_custom_save`). */
fun JourneyHost.parentSavesTheCustomSetting() {
    awaitShown(Device.PARENT, "alert_custom_save")
    tap(Device.PARENT, "alert_custom_save")
}

// ---- Given / When: the monitor ------------------------------------------------------------------

/** Monitoring ends on the parent phone and a new start follows from Home. */
fun JourneyHost.parentStopsAndStartsMonitoringAgain() {
    stopMonitoring(Device.PARENT)
    startFromHome(Device.PARENT)
}

/** The next day: the app starts again over the saved settings and monitoring starts from Home. */
fun JourneyHost.parentStartsMonitoringNextDay() {
    // The caller may have stopped monitoring already (Settings is only reachable from Home).
    if (!isShown(Device.PARENT, "home")) stopMonitoring(Device.PARENT)
    restart(Device.PARENT)
    awaitShown(Device.PARENT, "home")
    // The restarted controller loads its saved state in the background; a tap before that lands on
    // the previous frame.
    step(RESTART_SETTLE_MS)
    startFromHome(Device.PARENT)
}

private const val RESTART_SETTLE_MS = 2_000L

/**
 * The quick switch: the state chip, then a preset, and nothing in between (two taps,
 * `parent-alerts` "Quick alert switch").
 */
fun JourneyHost.parentSwitchesInTwoTaps(preset: Preset) {
    tap(Device.PARENT, "alert_setting_chip")
    awaitShown(Device.PARENT, "alert_setting_sheet")
    tap(Device.PARENT, preset.optionTag)
}

/** The parent taps the hint that switches a risky setting to the default or Sound and vibration. */
fun JourneyHost.parentTapsTheRiskyChip() {
    awaitShown(Device.PARENT, "alert_risky_chip")
    tap(Device.PARENT, "alert_risky_switch_button")
}

// ---- Then ---------------------------------------------------------------------------------------

/** What the parent platform handed to the core (`SetAlertSetting`) is [preset]'s setting. */
fun JourneyHost.coreRunsTheSetting(preset: Preset) =
    org.junit.Assert.assertEquals(
        "the setting at the core of the parent phone",
        preset.setting,
        phones.parentAlertSettingAtCore,
    )

/** The default stored on the parent phone is [preset]'s setting. */
fun JourneyHost.storedDefaultIs(preset: Preset) =
    org.junit.Assert.assertEquals(
        "the default stored on the parent phone",
        preset.setting,
        phones.parent.settings.value.defaultAlertSetting,
    )

/** The baby phone knows nothing about the parent's setting: its own default is untouched. */
fun JourneyHost.babyPhoneKeepsTheBuiltInDefault() =
    org.junit.Assert.assertEquals(
        Preset.SOUND_AND_VIBRATION.setting,
        phones.baby.settings.value.defaultAlertSetting,
    )

/** The monitor shows the state line; its text is returned (for comparing the shape of lines). */
fun JourneyHost.parentSeesStateLine(): String {
    awaitShown(Device.PARENT, "alert_state_line")
    return text(Device.PARENT, "alert_state_line")
}

/** The tags of the choices a Custom control offers, in no order. */
fun JourneyHost.customChoicesOf(channel: CustomChannel): Set<String> =
    tagsOn(Device.PARENT).filter { it.startsWith("alert_custom_${channel.slug}_") }.toSet()

/** The default stored on the parent phone is [setting] (for a Custom setting). */
fun JourneyHost.storedDefaultIsSetting(setting: AlertSettingUi) =
    org.junit.Assert.assertEquals(
        "the default stored on the parent phone",
        setting,
        phones.parent.settings.value.defaultAlertSetting,
    )

/** The warning of [preset] is stored as seen on the parent phone. */
fun JourneyHost.warningIsAcknowledged(preset: Preset) =
    org.junit.Assert.assertTrue(
        "the warning of ${preset.slug} is stored as seen",
        preset.setting in phones.parent.settings.value.acknowledgedRiskyWarnings,
    )
