package org.guardedsleep.app.ui.screens

import androidx.annotation.StringRes
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.AppCard
import org.guardedsleep.app.ui.common.Body
import org.guardedsleep.app.ui.common.ControlLabel
import org.guardedsleep.app.ui.common.PrimaryButton
import org.guardedsleep.app.ui.common.QuietButton
import org.guardedsleep.app.ui.common.SecondaryButton
import org.guardedsleep.app.ui.common.SheetOverlay
import org.guardedsleep.app.ui.model.AlertPresetUi
import org.guardedsleep.app.ui.model.AlertSettingUi
import org.guardedsleep.app.ui.model.AppController
import org.guardedsleep.app.ui.theme.SafetyColors

/** A preset as the picker lists it: the value, its label and the slug of the stable test id. */
private class PresetRow(val preset: AlertPresetUi, @StringRes val label: Int, val slug: String)

private val PresetRows =
    listOf(
        PresetRow(
            AlertPresetUi.SOUND_AND_VIBRATION,
            R.string.native_ui_alert_setting_preset_sound_vibration,
            "sound_and_vibration",
        ),
        PresetRow(
            AlertPresetUi.VIBRATE_FIRST,
            R.string.native_ui_alert_setting_preset_vibrate_first,
            "vibrate_first",
        ),
        PresetRow(
            AlertPresetUi.SCREEN_AND_SOUND,
            R.string.native_ui_alert_setting_preset_screen_sound,
            "screen_and_sound",
        ),
        PresetRow(
            AlertPresetUi.VIBRATE_ONLY,
            R.string.native_ui_alert_setting_preset_vibrate_only,
            "vibrate_only",
        ),
        PresetRow(
            AlertPresetUi.SCREEN_ONLY,
            R.string.native_ui_alert_setting_preset_screen_only,
            "screen_only",
        ),
    )

/** The presets as the core defines them; the UI compares, it never rebuilds them. */
@Composable
private fun rememberPresets(controller: AppController): Map<AlertPresetUi, AlertSettingUi> =
    remember(controller) { AlertPresetUi.entries.associateWith { controller.alertPreset(it) } }

/** One radio row per preset; the row whose setting equals [current] is on. */
@Composable
private fun PresetChoices(
    controller: AppController,
    current: AlertSettingUi,
    onChoose: (AlertSettingUi) -> Unit,
) {
    val presets = rememberPresets(controller)
    for (row in PresetRows) {
        val setting = presets.getValue(row.preset)
        ChoiceRow(
            ControlLabel(stringResource(row.label), "alert_setting_option_${row.slug}"),
            current == setting,
        ) {
            onChoose(setting)
        }
    }
}

/** The effect sentence: "Alerts: screen, vibration, sound after 1 min" (display is always on). */
@Composable
internal fun alertStateLine(setting: AlertSettingUi): String {
    val screen = stringResource(R.string.native_ui_alert_setting_channel_screen)
    val effects = buildList {
        add(screen)
        if (setting.vibration.on) {
            add(
                channelText(
                    stringResource(R.string.native_ui_alert_setting_channel_vibration),
                    setting.vibration.delayMs,
                )
            )
        }
        if (setting.sound.on) {
            add(
                channelText(
                    stringResource(R.string.native_ui_alert_setting_channel_sound),
                    setting.sound.delayMs,
                )
            )
        }
    }
    return stringResource(
        R.string.native_ui_alert_setting_state_line,
        effects.joinToString(stringResource(R.string.native_ui_alert_setting_state_line_separator)),
    )
}

@Composable
private fun channelText(channel: String, delayMs: Long): String =
    if (delayMs <= 0) channel
    else
        stringResource(
            R.string.native_ui_alert_setting_state_line_delayed,
            channel,
            stringResource(
                if (delayMs < ONE_MINUTE_MS) R.string.native_ui_alert_setting_delay30
                else R.string.native_ui_alert_setting_delay60
            ),
        )

private const val ONE_MINUTE_MS = 60_000L

/** Monitor: what the running session does, the way to change it, and the risk reminder. */
@Composable
internal fun ColumnScope.AlertSettingLine(
    controller: AppController,
    running: AlertSettingUi,
    onOpen: () -> Unit,
) {
    Body(alertStateLine(running), tag = "alert_state_line")
    SecondaryButton(
        ControlLabel(
            stringResource(R.string.native_ui_alert_setting_chip_title),
            "alert_setting_chip",
        ),
        onOpen,
    )
    // Outside the banner stack on purpose: it is never folded into "+N more".
    if (controller.alertSettingRisky(running)) RiskyChip(controller)
}

@Composable
private fun RiskyChip(controller: AppController) {
    AppCard(Modifier.testTag("alert_risky_chip"), container = SafetyColors.warnContainer) {
        Text(
            stringResource(R.string.native_ui_alert_setting_risky_title),
            color = SafetyColors.warn,
            style = MaterialTheme.typography.titleMedium,
        )
        SecondaryButton(
            ControlLabel(
                stringResource(R.string.native_ui_alert_setting_chip_switch),
                "alert_risky_switch_button",
            ),
            {
                controller.switchSessionAlertSetting(
                    controller.alertPreset(AlertPresetUi.SOUND_AND_VIBRATION)
                )
            },
        )
    }
}

/** The quick switch: it changes the running session only and is never stored. */
@Composable
internal fun AlertSettingSheet(
    controller: AppController,
    running: AlertSettingUi,
    onDismiss: () -> Unit,
) {
    SheetOverlay(
        "alert_setting_sheet",
        stringResource(R.string.native_ui_alert_setting_title),
        onDismiss,
    ) {
        PresetChoices(controller, running) {
            controller.switchSessionAlertSetting(it)
            onDismiss()
        }
    }
}

/**
 * Settings › Alerts: the default for every start. A risky choice is stored only after the parent
 * confirms; until then the old default stays.
 */
@Composable
internal fun DefaultAlertSettingPicker(controller: AppController, stored: AlertSettingUi) {
    var pending by remember { mutableStateOf<AlertSettingUi?>(null) }
    Column(
        Modifier.fillMaxWidth().testTag("alert_setting_default_picker"),
        verticalArrangement = Arrangement.spacedBy(4.dp),
    ) {
        Body(
            stringResource(R.string.native_ui_alert_setting_default_label),
            color = MaterialTheme.colorScheme.onSurface,
        )
        PresetChoices(controller, pending ?: stored) { choice ->
            if (controller.alertSettingRisky(choice)) {
                pending = choice
            } else {
                pending = null
                controller.updateSettings { it.copy(defaultAlertSetting = choice) }
            }
        }
        pending?.let { choice ->
            AppCard(container = SafetyColors.warnContainer) {
                Text(
                    stringResource(R.string.native_ui_alert_setting_risky_title),
                    Modifier.testTag("alert_risky_warning"),
                    color = SafetyColors.warn,
                    style = MaterialTheme.typography.titleMedium,
                )
                Body(
                    stringResource(R.string.native_ui_alert_setting_risky_body),
                    color = SafetyColors.warn,
                )
                PrimaryButton(
                    ControlLabel(
                        stringResource(R.string.native_ui_alert_setting_default_confirm),
                        "alert_setting_default_confirm",
                    ),
                    {
                        controller.updateSettings { it.copy(defaultAlertSetting = choice) }
                        pending = null
                    },
                )
                QuietButton(
                    ControlLabel(
                        stringResource(R.string.native_ui_alert_setting_default_keep),
                        "alert_setting_default_keep",
                    ),
                    { pending = null },
                )
            }
        }
    }
}
