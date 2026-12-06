@file:OptIn(androidx.compose.foundation.layout.ExperimentalLayoutApi::class)

package org.guardedsleep.app.ui.screens

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.Body
import org.guardedsleep.app.ui.common.ControlLabel
import org.guardedsleep.app.ui.model.AppController
import org.guardedsleep.app.ui.model.SettingsState

/** The window choices of the soft alert in minutes (`parent-alerts` "Soft alert setting"). */
private val SoftWindowChoices = listOf(5, 10, 20, 30)

/**
 * The soft alert after a pause that ended through quiet: a switch, what it does, and how long the
 * window lasts. Parent only; the core decides everything else.
 */
@Composable
internal fun SoftAlertSetting(controller: AppController, s: SettingsState) {
    SwitchRow(
        ControlLabel(stringResource(R.string.native_ui_soft_alert_switch), "soft_alert_switch"),
        s.softAlertEnabled,
    ) { on ->
        controller.updateSettings { st -> st.copy(softAlertEnabled = on) }
    }
    Body(stringResource(R.string.native_ui_soft_alert_description), tag = "soft_alert_explainer")
    Body(
        stringResource(R.string.native_ui_soft_alert_window),
        color = MaterialTheme.colorScheme.onSurface,
    )
    FlowRow(
        Modifier.fillMaxWidth().testTag("soft_alert_window"),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        SoftWindowChoices.forEach { minutes ->
            ChoiceChip(
                ControlLabel(
                    stringResource(R.string.native_ui_snooze_minutes, minutes.toString()),
                    "soft_alert_window_$minutes",
                ),
                s.softAlertWindowMin == minutes,
            ) {
                controller.updateSettings { st -> st.copy(softAlertWindowMin = minutes) }
            }
        }
    }
}
