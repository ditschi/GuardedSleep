package org.guardedsleep.app.ui.screens

import androidx.annotation.StringRes
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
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
import org.guardedsleep.app.ui.model.AlertSettingUi
import org.guardedsleep.app.ui.model.AppController
import org.guardedsleep.app.ui.model.ChannelPlanUi
import org.guardedsleep.app.ui.theme.SafetyColors

/**
 * The text of a core delay inside a sentence ("sound after 30 s"). The two delays the core offers
 * are named; any other value is spelled in seconds, never rounded to one of them.
 */
@Composable
internal fun delayText(delayMs: Long): String =
    when (delayMs) {
        DELAY_30_MS -> stringResource(R.string.native_ui_alert_setting_delay30)
        DELAY_60_MS -> stringResource(R.string.native_ui_alert_setting_delay60)
        else ->
            stringResource(R.string.native_ui_alert_setting_delay_seconds_other, secondsOf(delayMs))
    }

/** The label of a Custom choice: Off, Now, or "After <delay>". */
@Composable
private fun choiceText(plan: ChannelPlanUi): String =
    when {
        !plan.on -> stringResource(R.string.native_ui_alert_setting_delay_off)
        plan.delayMs == 0L -> stringResource(R.string.native_ui_alert_setting_delay_now)
        plan.delayMs == DELAY_30_MS ->
            stringResource(R.string.native_ui_alert_setting_delay_after30)
        plan.delayMs == DELAY_60_MS ->
            stringResource(R.string.native_ui_alert_setting_delay_after60)
        else ->
            stringResource(
                R.string.native_ui_alert_setting_delay_after_other,
                secondsOf(plan.delayMs),
            )
    }

private fun secondsOf(delayMs: Long) = (delayMs / MS_PER_SECOND).toString()

/** The id slug of a choice: `off`, `now`, `after_<seconds>`. */
private fun choiceSlug(plan: ChannelPlanUi): String =
    when {
        !plan.on -> "off"
        plan.delayMs == 0L -> "now"
        else -> "after_${secondsOf(plan.delayMs)}"
    }

private const val DELAY_30_MS = 30_000L
private const val DELAY_60_MS = 60_000L
private const val MS_PER_SECOND = 1_000L

/** The warning for a setting without sound; the parent is assumed to be awake. */
@Composable
internal fun RiskyWarningCard() {
    AppCard(Modifier.testTag("alert_risky_warning"), container = SafetyColors.warnContainer) {
        Text(
            stringResource(R.string.native_ui_alert_setting_risky_title),
            color = SafetyColors.warn,
            style = MaterialTheme.typography.titleMedium,
        )
        Body(stringResource(R.string.native_ui_alert_setting_risky_body), color = SafetyColors.warn)
    }
}

/** Records that the parent has seen the warning of [setting] (once per setting, on this device). */
internal fun AppController.acknowledgeRisk(setting: AlertSettingUi) {
    if (alertSettingRisky(setting)) {
        updateSettings {
            it.copy(acknowledgedRiskyWarnings = it.acknowledgedRiskyWarnings + setting)
        }
    }
}

/**
 * The two Custom controls and the save. Offers Off and every delay the core lists (Now is the delay
 * 0); validity is the core's answer, so a refused pair disables the save and says why. The warning
 * for a missing sound shows as soon as the pair is valid and risky.
 */
@Composable
internal fun CustomAlertEditor(
    controller: AppController,
    initial: AlertSettingUi,
    onSave: (AlertSettingUi) -> Unit,
) {
    var vibration by remember { mutableStateOf(initial.vibration) }
    var sound by remember { mutableStateOf(initial.sound) }
    val choices = remember(controller) { customChoices(controller.alertDelaysMs()) }
    val valid = controller.customAlertSetting(vibration, sound)
    Column(Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(4.dp)) {
        CustomControl(CustomChannel.VIBRATION, choices, vibration) { vibration = it }
        CustomControl(CustomChannel.SOUND, choices, sound) { sound = it }
        if (valid == null) {
            Body(
                stringResource(R.string.native_ui_alert_setting_custom_needs_now),
                tag = "alert_custom_needs_now",
                color = SafetyColors.warn,
            )
        } else if (controller.alertSettingRisky(valid)) {
            RiskyWarningCard()
        }
        PrimaryButton(
            ControlLabel(
                stringResource(R.string.native_ui_alert_setting_custom_save),
                "alert_custom_save",
            ),
            { valid?.let(onSave) },
            enabled = valid != null,
        )
    }
}

/** Off, then each delay the core offers (it lists Now as the delay 0), in the core's order. */
private fun customChoices(delaysMs: List<Long>): List<ChannelPlanUi> =
    listOf(ChannelPlanUi(on = false, delayMs = 0)) +
        delaysMs.map { ChannelPlanUi(on = true, delayMs = it) }

/** The two Custom controls: the label and the slug of the stable test ids. */
private enum class CustomChannel(@StringRes val label: Int, val slug: String) {
    VIBRATION(R.string.native_ui_alert_setting_custom_vibration, "vibration"),
    SOUND(R.string.native_ui_alert_setting_custom_sound, "sound"),
}

@Composable
private fun CustomControl(
    channel: CustomChannel,
    choices: List<ChannelPlanUi>,
    selected: ChannelPlanUi,
    onChoose: (ChannelPlanUi) -> Unit,
) {
    Column(Modifier.fillMaxWidth().testTag("alert_custom_${channel.slug}")) {
        Body(stringResource(channel.label), color = MaterialTheme.colorScheme.onSurface)
        for (plan in choices) {
            ChoiceRow(
                ControlLabel(choiceText(plan), "alert_custom_${channel.slug}_${choiceSlug(plan)}"),
                selected = plan == selected,
            ) {
                onChoose(plan)
            }
        }
    }
}
