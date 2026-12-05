package org.guardedsleep.app.ui.screens

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.model.AlertOutput
import org.guardedsleep.app.ui.model.OutputRouteUi
import org.guardedsleep.app.ui.model.OutputUi
import org.guardedsleep.app.ui.model.RouteFallbackUi
import org.guardedsleep.app.ui.theme.LocalAppColors

/**
 * Names where the alert audio goes and, after a disconnect, the hint that it is now on the phone
 * speaker (`parent-alerts` "Alert output follows the system route"). Shows nothing for the phone
 * speaker itself or while "Always on the phone speaker" is set; the Bluetooth name is on screen
 * only.
 */
@Composable
internal fun OutputLines(output: OutputUi, alertOutput: AlertOutput) {
    if (alertOutput != AlertOutput.DEFAULT) return
    val line = routeLine(output.route)
    val hint = output.fallback?.let { stringResource(fallbackRes(it)) }
    if (line == null && hint == null) return
    Column(Modifier.fillMaxWidth().padding(horizontal = 6.dp)) {
        if (line != null) {
            Text(
                line,
                Modifier.testTag("alert_output_line"),
                style = MaterialTheme.typography.bodyLarge,
                color = LocalAppColors.current.secondaryText,
            )
        }
        if (hint != null) {
            Text(
                hint,
                Modifier.testTag("alert_output_fallback_hint"),
                style = MaterialTheme.typography.bodyLarge,
                color = MaterialTheme.colorScheme.onBackground,
            )
        }
    }
}

@Composable
private fun routeLine(route: OutputRouteUi): String? =
    when (route) {
        OutputRouteUi.Phone -> null
        OutputRouteUi.Headphones -> stringResource(R.string.native_ui_output_line_headphones)
        OutputRouteUi.UsbAudio -> stringResource(R.string.native_ui_output_line_usb)
        is OutputRouteUi.Bluetooth ->
            // A device without a name gets the generic label, never an empty name.
            route.name?.let { stringResource(R.string.native_ui_output_line_bluetooth, it) }
                ?: stringResource(R.string.native_ui_output_line_bluetooth_unnamed)
    }

private fun fallbackRes(fallback: RouteFallbackUi): Int =
    when (fallback) {
        RouteFallbackUi.HEADPHONES -> R.string.native_ui_output_fallback_headphones
        RouteFallbackUi.BLUETOOTH -> R.string.native_ui_output_fallback_bluetooth
    }
