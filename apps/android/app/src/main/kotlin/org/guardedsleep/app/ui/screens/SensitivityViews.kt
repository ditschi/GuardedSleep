package org.guardedsleep.app.ui.screens

import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.MaterialTheme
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
import org.guardedsleep.app.ui.model.SensitivityButtonUi
import org.guardedsleep.app.ui.model.SensitivityUi
import org.guardedsleep.app.ui.model.wholeDbfsOf
import org.guardedsleep.app.ui.model.windowChoicesFor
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
            warningText(w),
            style = MaterialTheme.typography.titleMedium,
        )
    }
}

@Composable
private fun warningText(w: GateWarningUi): String =
    stringResource(
        if (w == GateWarningUi.ALERTS_LATE) R.string.native_ui_gate_warn_alerts_late
        else R.string.native_ui_gate_warn_quiet
    )

@Composable
private fun SensitivityControl(s: SensitivityUi, controller: AppController) {
    val start =
        s.values ?: GateValuesUi(NoiseChoices.START_THRESHOLD, NoiseChoices.START_HOLD_SECONDS)
    var threshold by remember(start) { mutableFloatStateOf(start.threshold) }
    var hold by remember(start) { mutableIntStateOf(start.holdSeconds) }
    // No window row when the baby's status carries none (an older baby): then none is sent.
    var window by remember(start) { mutableStateOf(start.windowSeconds) }
    Body(
        stringResource(
            R.string.native_ui_gate_board_values,
            wholeDbfsOf(threshold).toString(),
            hold.toString(),
        ),
        tag = "parent_sensitivity_values",
    )
    GateSliderBlock(start.threshold, "parent_sensitivity_slider") { threshold = it.threshold }
    Body(
        stringResource(R.string.native_ui_settings_hold_label),
        color = MaterialTheme.colorScheme.onSurface,
    )
    ChoiceRow(
        SecondsChoices(NoiseChoices.HOLD_SECONDS, hold, "parent_sensitivity_hold_"),
        { stringResource(R.string.native_ui_common_seconds_short, it.toString()) },
    ) {
        hold = it
    }
    window?.let { w ->
        WindowChoicesRow(
            WindowRowSpec(
                R.string.native_ui_sensitivity_window_label,
                windowChoicesFor(hold),
                maxOf(w, hold * 2),
            )
        ) {
            window = it
        }
    }
    // The chip of the values being chosen, before they are sent.
    val chosen = controller.gateWarning(threshold.toDouble(), hold * 1000L)
    if (chosen != GateWarningUi.NONE) {
        Body(
            warningText(chosen),
            color = SafetyColors.warn,
            tag = "parent_sensitivity_choice_warning",
        )
    }
    PrimaryButton(
        ControlLabel(
            stringResource(R.string.native_ui_sensitivity_apply),
            "parent_sensitivity_apply",
        ),
        onClick = {
            controller.requestNoiseGate(
                threshold.toDouble(),
                hold * 1000L,
                window?.let { maxOf(it, hold * 2) * 1000L },
            )
        },
        modifier = Modifier.fillMaxWidth(),
    )
}

@Composable
private fun SensitivityNotes(s: SensitivityUi) {
    RequestNote(s.request)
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
    RelationNote(s.relation)
}

@Composable
private fun RequestNote(request: GateRequestUi?) {
    val text =
        when (request) {
            GateRequestUi.PENDING -> R.string.native_ui_sensitivity_pending
            GateRequestUi.APPLIED -> R.string.native_ui_sensitivity_applied
            GateRequestUi.FAILED -> R.string.native_ui_sensitivity_failed
            null -> return
        }
    Body(stringResource(text), tag = "parent_sensitivity_request")
}

@Composable
private fun RelationNote(relation: GateRelationUi?) {
    val text =
        when (relation) {
            GateRelationUi.MORE_SENSITIVE -> R.string.native_ui_sensitivity_relation_more
            GateRelationUi.SAME -> R.string.native_ui_sensitivity_relation_same
            GateRelationUi.LESS_SENSITIVE -> R.string.native_ui_sensitivity_relation_less
            null -> return
        }
    Body(stringResource(text), tag = "parent_sensitivity_relation")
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
