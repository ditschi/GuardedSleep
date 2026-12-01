package org.guardedsleep.app.ui.screens

import androidx.annotation.StringRes
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.toggleable
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.RadioButton
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role as SemRole
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.AppCard
import org.guardedsleep.app.ui.common.Body
import org.guardedsleep.app.ui.common.ControlLabel
import org.guardedsleep.app.ui.model.AlertStyle
import org.guardedsleep.app.ui.model.DiscreetEscalation
import org.guardedsleep.app.ui.theme.LocalAppColors

@Composable
internal fun Section(title: Int?, tag: String, content: @Composable () -> Unit) {
    AppCard(Modifier.testTag(tag)) {
        // No heading where the page title already says it; only Open at start has two sections.
        if (title != null) {
            Text(
                stringResource(title),
                Modifier.semantics { heading() },
                style = MaterialTheme.typography.titleMedium,
                fontWeight = FontWeight.SemiBold,
                color = LocalAppColors.current.secondaryText,
            )
        }
        content()
    }
}

@Composable
internal fun ChoiceRow(label: ControlLabel, selected: Boolean, onClick: () -> Unit) {
    Row(
        Modifier.fillMaxWidth()
            .heightIn(min = 48.dp)
            .selectable(selected, role = SemRole.RadioButton, onClick = onClick)
            .testTag(label.tag),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        RadioButton(selected, onClick = null)
        Text(
            label.text,
            style = MaterialTheme.typography.bodyLarge,
            color = MaterialTheme.colorScheme.onSurface,
        )
    }
}

@Composable
internal fun ChoiceChip(label: ControlLabel, selected: Boolean, onClick: () -> Unit) {
    val bg = if (selected) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.surface
    val fg =
        if (selected) MaterialTheme.colorScheme.onPrimary else MaterialTheme.colorScheme.onSurface
    Row(
        Modifier.heightIn(min = 48.dp)
            .androidxBg(bg)
            .selectable(selected, role = SemRole.RadioButton, onClick = onClick)
            .padding(horizontal = 16.dp)
            .testTag(label.tag),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(label.text, color = fg, style = MaterialTheme.typography.titleMedium)
    }
}

private fun Modifier.androidxBg(c: androidx.compose.ui.graphics.Color): Modifier =
    this.then(Modifier.background(c, androidx.compose.foundation.shape.RoundedCornerShape(24.dp)))

@Composable
internal fun SwitchRow(label: ControlLabel, checked: Boolean, onChange: (Boolean) -> Unit) {
    Row(
        Modifier.fillMaxWidth()
            .heightIn(min = 48.dp)
            .toggleable(checked, role = SemRole.Switch, onValueChange = onChange)
            .testTag(label.tag),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Text(
            label.text,
            Modifier.weight(1f),
            style = MaterialTheme.typography.bodyLarge,
            color = MaterialTheme.colorScheme.onSurface,
        )
        Switch(checked, onCheckedChange = null)
    }
}

/** One option of a radio group: its value, label and the test tag shared with the web client. */
internal class ChoiceOption<T>(val value: T, @StringRes val label: Int, val tag: String)

/** A label above a group of radio rows; the row of [selected] is on. */
@Composable
internal fun <T> RadioGroup(
    @StringRes label: Int,
    options: List<ChoiceOption<T>>,
    selected: T,
    onChoose: (T) -> Unit,
) {
    Body(stringResource(label), color = MaterialTheme.colorScheme.onSurface)
    for (option in options) {
        ChoiceRow(
            ControlLabel(stringResource(option.label), option.tag),
            selected == option.value,
        ) {
            onChoose(option.value)
        }
    }
}

private val AlertStyleOptions =
    listOf(
        ChoiceOption(
            AlertStyle.SOUND,
            R.string.native_ui_settings_alert_style_sound,
            "alert_style_sound",
        ),
        ChoiceOption(
            AlertStyle.DISCREET,
            R.string.native_ui_settings_alert_style_discreet,
            "alert_style_discreet",
        ),
    )

/** The two alert styles with the ids shared with the web client; used in Settings and More. */
@Composable
internal fun AlertStyleChoice(style: AlertStyle, onChoose: (AlertStyle) -> Unit) {
    RadioGroup(R.string.native_ui_settings_alert_style_label, AlertStyleOptions, style, onChoose)
}

private val DiscreetEscalationOptions =
    listOf(
        ChoiceOption(
            DiscreetEscalation.ONE_MINUTE,
            R.string.native_ui_settings_discreet_escalation_m1,
            "discreet_escalation_1m",
        ),
        ChoiceOption(
            DiscreetEscalation.TWO_MINUTES,
            R.string.native_ui_settings_discreet_escalation_m2,
            "discreet_escalation_2m",
        ),
        ChoiceOption(
            DiscreetEscalation.FIVE_MINUTES,
            R.string.native_ui_settings_discreet_escalation_m5,
            "discreet_escalation_5m",
        ),
        ChoiceOption(
            DiscreetEscalation.OFF,
            R.string.native_ui_settings_discreet_escalation_off,
            "discreet_escalation_off",
        ),
    )

/** After how long an unacknowledged discreet noise event switches to sound; Off warns. */
@Composable
internal fun DiscreetEscalationChoice(
    choice: DiscreetEscalation,
    onChoose: (DiscreetEscalation) -> Unit,
) {
    RadioGroup(
        R.string.native_ui_settings_discreet_escalation_label,
        DiscreetEscalationOptions,
        choice,
        onChoose,
    )
    if (choice == DiscreetEscalation.OFF) {
        Body(
            stringResource(R.string.native_ui_parent_discreet_off_warning),
            tag = "discreet_escalation_off_warning",
            color = LocalAppColors.current.warn,
        )
    }
}
