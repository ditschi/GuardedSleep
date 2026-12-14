package org.guardedsleep.app.ui.screens

import androidx.annotation.StringRes
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.Body

/**
 * The label, an optional hint and the choices of one window row (`alarm-on-intermittent-crying`).
 */
internal class WindowRowSpec(
    @StringRes val label: Int,
    val choices: List<Int>,
    val selected: Int?,
    @StringRes val hint: Int? = null,
)

/**
 * The window of the noise gate as one row of seconds choices, shared by the baby's Advanced page
 * and the parent's Sensitivity control; the ids `gate_window_row`, `gate_window_<s>` and
 * `gate_window_hint` match the web client.
 */
@Composable
internal fun WindowChoicesRow(spec: WindowRowSpec, onPick: (Int) -> Unit) {
    Column(Modifier.testTag("gate_window_row"), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Body(stringResource(spec.label), color = MaterialTheme.colorScheme.onSurface)
        ChoiceRow(
            SecondsChoices(spec.choices, spec.selected, "gate_window_"),
            { stringResource(R.string.native_ui_common_seconds_short, it.toString()) },
            onPick,
        )
        spec.hint?.let { Body(stringResource(it), tag = "gate_window_hint") }
    }
}
