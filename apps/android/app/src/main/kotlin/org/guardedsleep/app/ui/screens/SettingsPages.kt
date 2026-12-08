package org.guardedsleep.app.ui.screens

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Slider
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role as SemRole
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.Body
import org.guardedsleep.app.ui.common.ControlLabel
import org.guardedsleep.app.ui.common.SecondaryButton
import org.guardedsleep.app.ui.common.SoundReading
import org.guardedsleep.app.ui.common.formatTime
import org.guardedsleep.app.ui.common.rememberLanguageChoices
import org.guardedsleep.app.ui.model.AlarmToneId
import org.guardedsleep.app.ui.model.AlertOutput
import org.guardedsleep.app.ui.model.AppController
import org.guardedsleep.app.ui.model.BabyMonitorState
import org.guardedsleep.app.ui.model.Sensitivity
import org.guardedsleep.app.ui.model.SettingsState
import org.guardedsleep.app.ui.model.TalkVolumeSteps
import org.guardedsleep.app.ui.model.Theme

@Composable
internal fun DetectionPage(controller: AppController, s: SettingsState, b: BabyMonitorState) {
    Section(
        null,
        "settings_group_detection",
    ) {
        // The slider moves in even steps of loudness (decibels, `Sensitivity`); the left end is the
        // most sensitive one, so the value runs against the sensitivity position.
        var th by remember(s.threshold) { mutableFloatStateOf(s.threshold) }
        var pos by
            remember(s.threshold) { mutableFloatStateOf(1f - Sensitivity.positionOf(s.threshold)) }
        Body(
            stringResource(R.string.native_ui_settings_sensitivity),
            color = MaterialTheme.colorScheme.onSurface,
        )
        MicLevelBar(SoundReading(b.micLevel, th), tag = "settings_mic_bar")
        Slider(
            value = pos,
            onValueChange = {
                pos = it
                th = Sensitivity.thresholdOf(1f - it)
            },
            onValueChangeFinished = {
                controller.updateSettings { st -> st.copy(threshold = th) }
            },
            valueRange = 0f..1f,
            modifier = Modifier.testTag("settings_threshold"),
        )
        Row(
            Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            Body(stringResource(R.string.native_ui_settings_more_sensitive))
            Body(stringResource(R.string.native_ui_settings_less_sensitive))
        }
        Body(
            stringResource(R.string.native_ui_settings_hold_label),
            color = MaterialTheme.colorScheme.onSurface,
        )
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            HoldOptions.forEach { sec ->
                ChoiceChip(
                    ControlLabel(
                        stringResource(
                            R.string.native_ui_common_seconds_short,
                            sec.toString(),
                        ),
                        "settings_hold_$sec",
                    ),
                    s.holdSeconds == sec,
                ) {
                    controller.updateSettings { st -> st.copy(holdSeconds = sec) }
                }
            }
        }
    }
}

@Composable
internal fun SilencePage(controller: AppController, s: SettingsState, b: BabyMonitorState) {
    Section(null, "settings_group_silence") {
        SwitchRow(
            ControlLabel(
                stringResource(R.string.native_ui_setup_silence_title),
                "settings_silence",
            ),
            s.silenceWhileMonitoring,
        ) { on ->
            controller.updateSettings { st -> st.copy(silenceWhileMonitoring = on) }
        }
        Body(
            stringResource(
                if (b.dndAccess) R.string.native_ui_settings_silence_access_ok
                else R.string.native_ui_baby_silence_no_access
            ),
            tag = "settings_silence_status",
        )
    }
}

@Composable
internal fun TalkPage(controller: AppController, s: SettingsState) {
    // An adult opened the talk-back settings: the "may not be audible" warning ends.
    LaunchedEffect(Unit) { controller.talkSettingsOpened() }
    Section(null, "settings_group_talk") {
        SwitchRow(
            ControlLabel(stringResource(R.string.native_ui_talk_baby_switch), "baby_talk_toggle"),
            s.talkBackEnabled,
        ) { on ->
            controller.updateSettings { st -> st.copy(talkBackEnabled = on) }
        }
        Body(stringResource(R.string.native_ui_talk_baby_switch_hint))
        if (s.talkBackEnabled) TalkVolumeControls(controller, s)
    }
}

/** Steps of 10 percent of the alarm stream maximum, 10 to 70; "Play chime" below tries it. */
@Composable
private fun TalkVolumeControls(controller: AppController, s: SettingsState) {
    var pct by remember(s.talkVolumePct) { mutableFloatStateOf(s.talkVolumePct.toFloat()) }
    Body(
        stringResource(R.string.native_ui_talk_baby_volume, pct.toInt().toString()),
        color = MaterialTheme.colorScheme.onSurface,
    )
    Slider(
        value = pct,
        onValueChange = { pct = TalkVolumeSteps.snap(it.toInt()).toFloat() },
        onValueChangeFinished = {
            controller.updateSettings { st -> st.copy(talkVolumePct = pct.toInt()) }
        },
        valueRange = TalkVolumeSteps.MIN_PCT.toFloat()..TalkVolumeSteps.MAX_PCT.toFloat(),
        steps = (TalkVolumeSteps.MAX_PCT - TalkVolumeSteps.MIN_PCT) / TalkVolumeSteps.STEP_PCT - 1,
        modifier = Modifier.testTag("baby_talk_volume"),
    )
    SecondaryButton(
        ControlLabel(
            stringResource(R.string.native_ui_talk_baby_play_chime),
            "baby_talk_play_chime",
        ),
        { controller.playTalkChimeSample() },
    )
    SwitchRow(
        ControlLabel(stringResource(R.string.native_ui_talk_baby_chime), "baby_talk_chime_toggle"),
        s.talkChime,
    ) { on ->
        controller.updateSettings { st -> st.copy(talkChime = on) }
    }
}

/** What the Alerts page can open or run: the alarm tone picker and the test alert. */
internal class AlertsActions(val onOpenAlarmTone: () -> Unit, val onTestAlert: () -> Unit)

@Composable
internal fun AlertsPage(controller: AppController, s: SettingsState, actions: AlertsActions) {
    Section(null, "settings_group_alerts") {
        DefaultAlertSettingPicker(controller, s.defaultAlertSetting)
        AlarmToneRow(s.connectionAlarmTone, actions.onOpenAlarmTone)
        AlertOutputChoice(controller, s.alertOutput)
        AlertGainSlider(controller, s.alertGainPct)
        SwitchRow(
            ControlLabel(stringResource(R.string.native_ui_flash_title), "alert_flash_switch"),
            s.flashEnabled,
        ) { on ->
            controller.updateSettings { st -> st.copy(flashEnabled = on) }
        }
        Body(stringResource(R.string.native_ui_flash_description))
        SwitchRow(
            ControlLabel(
                stringResource(R.string.native_ui_wearables_title),
                "alert_wearables_switch",
            ),
            s.alertWearables,
        ) { on ->
            controller.updateSettings { st -> st.copy(alertWearables = on) }
        }
        Body(stringResource(R.string.native_ui_wearables_description))
        Body(
            wearablesHelpText(),
            tag = "alert_wearables_help",
        )
        SoftAlertSetting(controller, s)
        AdaptVolumeSetting(controller, s)
        SecondaryButton(
            ControlLabel(stringResource(R.string.native_ui_probe_button), "settings_test_alert"),
            actions.onTestAlert,
        )
        Body(
            s.lastTestWallMs?.let {
                stringResource(R.string.native_ui_settings_last_test, formatTime(it))
            } ?: stringResource(R.string.native_ui_settings_never_tested),
            tag = "settings_last_test",
        )
    }
}

/** The tone of the connection alarm (parent only); the picker is its own screen. */
@Composable
private fun AlarmToneRow(toneId: AlarmToneId, onOpen: () -> Unit) {
    Row(
        Modifier.fillMaxWidth()
            .heightIn(min = 56.dp)
            .clickable(role = SemRole.Button, onClick = onOpen)
            .testTag("settings_alarm_tone"),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        Column(Modifier.weight(1f)) {
            Text(
                stringResource(R.string.native_ui_settings_alarm_tone_label),
                style = MaterialTheme.typography.bodyLarge,
                color = MaterialTheme.colorScheme.onSurface,
            )
            Body(alarmToneName(toneId), tag = "settings_alarm_tone_name")
        }
    }
}

private val AlertOutputOptions =
    listOf(
        ChoiceOption(
            AlertOutput.DEFAULT,
            R.string.native_ui_settings_output_default,
            "settings_output_default",
        ),
        ChoiceOption(
            AlertOutput.SPEAKER_ONLY,
            R.string.native_ui_settings_output_speaker,
            "settings_output_speaker",
        ),
    )

@Composable
private fun AlertOutputChoice(controller: AppController, output: AlertOutput) {
    RadioGroup(R.string.native_ui_settings_output_label, AlertOutputOptions, output) { choice ->
        controller.updateSettings { st -> st.copy(alertOutput = choice) }
    }
}

@Composable
private fun AlertGainSlider(controller: AppController, gainPct: Int) {
    var gain by remember(gainPct) { mutableFloatStateOf(gainPct.toFloat()) }
    Body(
        stringResource(R.string.native_ui_settings_gain, gain.toInt().toString()),
        tag = "settings_gain_label",
        color = MaterialTheme.colorScheme.onSurface,
    )
    Slider(
        value = gain,
        onValueChange = { gain = it },
        onValueChangeFinished = {
            controller.updateSettings { st -> st.copy(alertGainPct = gain.toInt()) }
        },
        valueRange = 25f..150f,
        modifier = Modifier.testTag("settings_gain"),
    )
}

@Composable
internal fun DisplayPage(controller: AppController, s: SettingsState) {
    Section(null, "settings_group_display") {
        Theme.entries.forEach { theme ->
            ChoiceRow(
                ControlLabel(themeLabel(theme), "settings_theme_" + theme.name.lowercase()),
                s.theme == theme,
            ) {
                controller.updateSettings { st -> st.copy(theme = theme) }
            }
        }
    }
    NightSection(controller, s)
}

@Composable
internal fun LanguagePage(controller: AppController, s: SettingsState) {
    Section(null, "settings_group_language") {
        // "Match system" is translated; the languages are shown by endonym
        // (generated).
        val langs = rememberLanguageChoices().map { it.tag to it.endonym }
        ChoiceRow(
            ControlLabel(
                stringResource(R.string.native_ui_settings_lang_system),
                "settings_lang_system",
            ),
            s.language == null,
        ) {
            controller.updateSettings { st -> st.copy(language = null) }
        }
        langs.forEach { (code, name) ->
            ChoiceRow(ControlLabel(name, "settings_lang_$code"), s.language == code) {
                controller.updateSettings { st -> st.copy(language = code) }
            }
        }
    }
}

@Composable
internal fun AboutPage(buildInfo: BuildInfo) {
    Section(null, "settings_group_about") {
        Body(
            stringResource(R.string.native_ui_setup_limits_body),
            tag = "settings_limits",
        )
        Body(
            stringResource(
                R.string.native_ui_settings_version,
                buildInfo.version,
                buildInfo.commit,
                buildInfo.commitTime,
            ),
            tag = "settings_version",
        )
        Body(
            stringResource(R.string.native_ui_settings_font_credit),
            tag = "settings_font_credit",
        )
    }
}

@Composable
internal fun AdvancedPage(
    controller: AppController,
    s: SettingsState,
    onConfirmAdvanced: () -> Unit,
) {
    Section(null, "settings_group_advanced") {
        SwitchRow(
            ControlLabel(
                stringResource(R.string.native_ui_settings_advanced_toggle),
                "settings_advanced_toggle",
            ),
            s.advancedEnabled,
        ) { on ->
            if (on) onConfirmAdvanced()
            else controller.updateSettings { st -> st.copy(advancedEnabled = false) }
        }
        if (s.advancedEnabled) AdvancedFields(controller, s)
    }
}

@Composable
internal fun themeLabel(theme: Theme): String =
    stringResource(
        when (theme) {
            Theme.DARK -> R.string.native_ui_settings_theme_dark
            Theme.LIGHT -> R.string.native_ui_settings_theme_light
            Theme.SYSTEM -> R.string.native_ui_settings_theme_system
        }
    )

/**
 * The plain-words help of the watch setting, shown in Settings and after "No" on the test sheet.
 */
@Composable
internal fun wearablesHelpText(): String =
    listOf(
            stringResource(R.string.native_ui_wearables_help),
            stringResource(R.string.native_ui_wearables_help_flash),
            stringResource(R.string.native_ui_wearables_help_test),
            stringResource(R.string.native_ui_wearables_help_phone_apps),
        )
        .joinToString("\n\n")
