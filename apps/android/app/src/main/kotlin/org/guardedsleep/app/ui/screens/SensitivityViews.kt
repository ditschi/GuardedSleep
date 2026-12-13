package org.guardedsleep.app.ui.screens

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Slider
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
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
import org.guardedsleep.app.ui.common.SecondaryButton
import org.guardedsleep.app.ui.model.AppController
import org.guardedsleep.app.ui.model.GateRelationUi
import org.guardedsleep.app.ui.model.GateRequestUi
import org.guardedsleep.app.ui.model.GateValuesUi
import org.guardedsleep.app.ui.model.GateWarningUi
import org.guardedsleep.app.ui.model.NoiseChoices
import org.guardedsleep.app.ui.model.Sensitivity
import org.guardedsleep.app.ui.model.SensitivityButtonUi
import org.guardedsleep.app.ui.model.SensitivityUi
import org.guardedsleep.app.ui.model.wholeDbfsOf
import org.guardedsleep.app.ui.theme.SafetyColors

/**
 * The parent's "Sensitivity" control on the monitoring screen (`parent-adjusts-sensitivity`): a
 * button that opens a slider and hold choices, request states, Undo and the warning chip. The chip
 * also shows while the control is closed. Every decision comes from the model; this only draws it.
 */
@Composable
internal fun SensitivityEntry(s: SensitivityUi, controller: AppController) {
    var open by remember { mutableStateOf(false) }
    if (s.warning != GateWarningUi.NONE) WarningChip(s.warning)
    when (s.button) {
        SensitivityButtonUi.HIDDEN -> return
        SensitivityButtonUi.DISABLED_NEEDS_RECONNECT -> {
            SecondaryButton(
                ControlLabel(
                    stringResource(R.string.native_ui_sensitivity_button),
                    "parent_sensitivity_button",
                ),
                onClick = {},
                modifier = Modifier.fillMaxWidth(),
                enabled = false,
            )
            Body(
                stringResource(R.string.native_ui_sensitivity_needs_reconnect),
                tag = "parent_sensitivity_needs_reconnect",
            )
            return
        }
        SensitivityButtonUi.ENABLED -> Unit
    }
    SecondaryButton(
        ControlLabel(
            stringResource(R.string.native_ui_sensitivity_button),
            "parent_sensitivity_button",
        ),
        onClick = { open = !open },
        modifier = Modifier.fillMaxWidth(),
    )
    if (open) SensitivityControl(s, controller)
    SensitivityNotes(s)
    SensitivityUndo(s, controller)
}

@Composable
private fun WarningChip(w: GateWarningUi) {
    // Safety colour: a risky value is a warning, never tinted by the colour scheme.
    AppCard(
        Modifier.testTag("parent_sensitivity_warning_chip"),
        container = SafetyColors.warnContainer,
    ) {
        Text(
            stringResource(
                if (w == GateWarningUi.ALERTS_LATE) R.string.native_ui_gate_warn_alerts_late
                else R.string.native_ui_gate_warn_quiet
            ),
            style = MaterialTheme.typography.titleMedium,
        )
    }
}

@Composable
private fun SensitivityControl(s: SensitivityUi, controller: AppController) {
    val start =
        s.values ?: GateValuesUi(Sensitivity.thresholdOf(0.5f), NoiseChoices.HOLD_SECONDS[3])
    var pos by remember(start) { mutableFloatStateOf(1f - Sensitivity.positionOf(start.threshold)) }
    var hold by remember(start) { mutableIntStateOf(start.holdSeconds) }
    val threshold = Sensitivity.thresholdOf(1f - pos)
    Body(
        stringResource(
            R.string.native_ui_gate_board_values,
            wholeDbfsOf(threshold).toString(),
            hold.toString(),
        ),
        tag = "parent_sensitivity_values",
    )
    Slider(
        value = pos,
        onValueChange = { pos = it },
        valueRange = 0f..1f,
        modifier = Modifier.testTag("parent_sensitivity_slider"),
    )
    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
        Body(stringResource(R.string.native_ui_settings_more_sensitive))
        Body(stringResource(R.string.native_ui_settings_less_sensitive))
    }
    Body(
        stringResource(R.string.native_ui_settings_hold_label),
        color = MaterialTheme.colorScheme.onSurface,
    )
    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        NoiseChoices.HOLD_SECONDS.forEach { sec ->
            ChoiceChip(
                ControlLabel(
                    stringResource(R.string.native_ui_common_seconds_short, sec.toString()),
                    "parent_sensitivity_hold_$sec",
                ),
                hold == sec,
            ) {
                hold = sec
            }
        }
    }
    // The chip of the values being chosen, before they are sent.
    val chosen = controller.gateWarning(threshold.toDouble(), hold * 1000L)
    if (chosen != GateWarningUi.NONE) {
        Body(
            stringResource(
                if (chosen == GateWarningUi.ALERTS_LATE) R.string.native_ui_gate_warn_alerts_late
                else R.string.native_ui_gate_warn_quiet
            ),
            color = SafetyColors.warn,
            tag = "parent_sensitivity_choice_warning",
        )
    }
    PrimaryButton(
        ControlLabel(
            stringResource(R.string.native_ui_sensitivity_apply),
            "parent_sensitivity_apply",
        ),
        onClick = { controller.requestNoiseGate(threshold.toDouble(), hold * 1000L) },
        modifier = Modifier.fillMaxWidth(),
    )
}

@Composable
private fun SensitivityNotes(s: SensitivityUi) {
    val state =
        when (s.request) {
            GateRequestUi.PENDING -> R.string.native_ui_sensitivity_pending
            GateRequestUi.APPLIED -> R.string.native_ui_sensitivity_applied
            GateRequestUi.FAILED -> R.string.native_ui_sensitivity_failed
            null -> null
        }
    if (state != null) Body(stringResource(state), tag = "parent_sensitivity_request")
    if (s.tooSoon) {
        Body(
            stringResource(R.string.native_ui_sensitivity_too_soon),
            tag = "parent_sensitivity_too_soon",
        )
    }
    if (s.ownSettingStatement) {
        Body(
            stringResource(R.string.native_ui_sensitivity_own_setting),
            tag = "parent_sensitivity_own",
        )
    }
    val relation =
        when (s.relation) {
            GateRelationUi.MORE_SENSITIVE -> R.string.native_ui_sensitivity_relation_more
            GateRelationUi.SAME -> R.string.native_ui_sensitivity_relation_same
            GateRelationUi.LESS_SENSITIVE -> R.string.native_ui_sensitivity_relation_less
            null -> null
        }
    if (relation != null) Body(stringResource(relation), tag = "parent_sensitivity_relation")
}

/** Undo sits beside the notes, only while the core offers it. */
@Composable
private fun SensitivityUndo(s: SensitivityUi, controller: AppController) {
    if (!s.undoAvailable) return
    SecondaryButton(
        ControlLabel(
            stringResource(R.string.native_ui_sensitivity_undo),
            "parent_sensitivity_undo",
        ),
        onClick = { controller.undoNoiseGate() },
        modifier = Modifier.fillMaxWidth(),
    )
}
