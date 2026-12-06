package org.guardedsleep.app.ui.screens

import androidx.annotation.StringRes
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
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

/** The Custom row: on while its editor is open or the setting is no preset. */
private class CustomRow(val open: Boolean, val onOpen: () -> Unit)

/** One radio row per preset, then Custom; the row whose setting equals [current] is on. */
@Composable
private fun PresetChoices(
    controller: AppController,
    current: AlertSettingUi,
    custom: CustomRow,
    onChoose: (AlertSettingUi) -> Unit,
) {
    val presets = rememberPresets(controller)
    for (row in PresetRows) {
        val setting = presets.getValue(row.preset)
        ChoiceRow(
            ControlLabel(stringResource(row.label), "alert_setting_option_${row.slug}"),
            !custom.open && current == setting,
        ) {
            onChoose(setting)
        }
    }
    ChoiceRow(
        ControlLabel(
            stringResource(R.string.native_ui_alert_setting_preset_custom),
            "alert_setting_option_custom",
        ),
        custom.open || current !in presets.values,
        custom.onOpen,
    )
}

/** The name of the setting the user knows: its preset label, or the effect sentence for Custom. */
@Composable
internal fun alertSettingName(controller: AppController, setting: AlertSettingUi): String {
    val presets = rememberPresets(controller)
    val row = PresetRows.firstOrNull { presets[it.preset] == setting }
    return if (row != null) stringResource(row.label) else alertStateLine(setting)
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
            delayText(delayMs),
        )

/**
 * Monitor: the risk reminder of a running setting without sound (the chip itself is in the tool
 * row).
 */
@Composable
internal fun ColumnScope.AlertSettingRisk(controller: AppController, running: AlertSettingUi) {
    // Outside the banner stack on purpose: it is never folded into "+N more".
    val dismissed = controller.parent.collectAsState().value.riskyChipDismissed
    if (controller.alertSettingRisky(running) && !dismissed) RiskyChip(controller)
}

@Composable
private fun RiskyChip(controller: AppController) {
    // The safe default when it has sound, else Sound and vibration; warning colours (never the
    // theme), dismissable for this run.
    val default = controller.settings.collectAsState().value.defaultAlertSetting
    val target =
        if (controller.alertSettingRisky(default)) {
            controller.alertPreset(AlertPresetUi.SOUND_AND_VIBRATION)
        } else {
            default
        }
    AppCard(Modifier.testTag("alert_risky_chip"), container = SafetyColors.warnContainer) {
        Text(
            stringResource(R.string.native_ui_alert_setting_risky_title),
            style = MaterialTheme.typography.titleMedium,
        )
        SecondaryButton(
            ControlLabel(
                stringResource(
                    R.string.native_ui_alert_setting_chip_switch,
                    alertSettingName(controller, target),
                ),
                "alert_risky_switch_button",
            ),
            { controller.switchSessionAlertSetting(target) },
        )
        SecondaryButton(
            ControlLabel(
                stringResource(R.string.native_ui_alert_setting_chip_dismiss),
                "alert_risky_dismiss_button",
            ),
            { controller.dismissRiskyChip() },
        )
    }
}

/**
 * The quick switch: it changes the running session only and is never stored. A setting without
 * sound whose warning was not seen yet is applied at once and the warning shows in the sheet (it
 * never blocks the choice); a seen one closes the sheet as any other.
 */
@Composable
internal fun AlertSettingSheet(
    controller: AppController,
    running: AlertSettingUi,
    onDismiss: () -> Unit,
) {
    val acknowledged = controller.settings.collectAsState().value.acknowledgedRiskyWarnings
    var editingCustom by remember { mutableStateOf(false) }
    var warned by remember { mutableStateOf(false) }
    SheetOverlay(
        "alert_setting_sheet",
        stringResource(R.string.native_ui_alert_setting_title),
        onDismiss,
    ) {
        PresetChoices(controller, running, CustomRow(editingCustom) { editingCustom = true }) {
            val unseen = controller.alertSettingRisky(it) && it !in acknowledged
            controller.switchSessionAlertSetting(it)
            controller.acknowledgeRisk(it)
            editingCustom = false
            warned = unseen
            if (!unseen) onDismiss()
        }
        if (editingCustom) {
            CustomAlertEditor(controller, running) {
                controller.switchSessionAlertSetting(it)
                // The editor showed the warning while the pair was set.
                controller.acknowledgeRisk(it)
                onDismiss()
            }
        } else if (warned) {
            RiskyWarningCard()
        }
    }
}

/**
 * Settings › Alerts: the default for every start. A risky choice is stored only after the parent
 * confirms; until then the old default stays. Custom has its own editor, whose save stores the pair
 * after the warning has been shown.
 */
@Composable
internal fun DefaultAlertSettingPicker(controller: AppController, stored: AlertSettingUi) {
    var pending by remember { mutableStateOf<AlertSettingUi?>(null) }
    var editingCustom by remember { mutableStateOf(false) }
    Column(
        Modifier.fillMaxWidth().testTag("alert_setting_default_picker"),
        verticalArrangement = Arrangement.spacedBy(4.dp),
    ) {
        Body(
            stringResource(R.string.native_ui_alert_setting_default_label),
            color = MaterialTheme.colorScheme.onSurface,
        )
        PresetChoices(
            controller,
            pending ?: stored,
            CustomRow(editingCustom) {
                pending = null
                editingCustom = true
            },
        ) { choice ->
            editingCustom = false
            if (controller.alertSettingRisky(choice)) {
                pending = choice
            } else {
                pending = null
                controller.updateSettings { it.copy(defaultAlertSetting = choice) }
            }
        }
        if (editingCustom) {
            CustomAlertEditor(controller, stored) {
                controller.acknowledgeRisk(it)
                controller.updateSettings { st -> st.copy(defaultAlertSetting = it) }
                editingCustom = false
            }
        }
        pending?.let { choice ->
            RiskyDefaultConfirmation(
                onConfirm = {
                    controller.acknowledgeRisk(choice)
                    controller.updateSettings { it.copy(defaultAlertSetting = choice) }
                    pending = null
                },
                onKeep = { pending = null },
            )
        }
    }
}

@Composable
private fun RiskyDefaultConfirmation(onConfirm: () -> Unit, onKeep: () -> Unit) {
    RiskyWarningCard()
    PrimaryButton(
        ControlLabel(
            stringResource(R.string.native_ui_alert_setting_default_confirm),
            "alert_setting_default_confirm",
        ),
        onConfirm,
    )
    QuietButton(
        ControlLabel(
            stringResource(R.string.native_ui_alert_setting_default_keep),
            "alert_setting_default_keep",
        ),
        onKeep,
    )
}
