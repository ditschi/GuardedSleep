package org.guardedsleep.app.ui.screens

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.ConnectionNameField
import org.guardedsleep.app.ui.common.ControlLabel
import org.guardedsleep.app.ui.common.PrimaryButton
import org.guardedsleep.app.ui.common.ScreenRoot
import org.guardedsleep.app.ui.common.ScrollColumn
import org.guardedsleep.app.ui.common.Title
import org.guardedsleep.app.ui.model.AppController
import org.guardedsleep.app.ui.model.AppState
import org.guardedsleep.app.ui.model.Role

/**
 * The step after a pairing on both roles: the connection already has a name (the peer's device name
 * or a default), shown here to change. Only Done saves an edit; leaving keeps the stored name.
 */
@Composable
internal fun NameStepScreen(controller: AppController, app: AppState, onDone: () -> Unit) {
    val connection = app.connections.firstOrNull { it.selected }
    var text by remember(connection?.id) { mutableStateOf(connection?.name.orEmpty()) }
    var invalid by remember { mutableStateOf(false) }
    ScreenRoot("pairing_name_step") {
        ScrollColumn(verticalArrangement = Arrangement.spacedBy(16.dp)) {
            Title(
                stringResource(
                    if (app.viewRole == Role.BABY)
                        R.string.native_ui_connections_name_step_title_parent
                    else R.string.native_ui_connections_name_step_title_baby
                ),
                "pairing_name_title",
            )
            ConnectionNameField(
                text,
                {
                    text = it
                    invalid = false
                },
                invalid,
                "pairing_name_field",
            )
            PrimaryButton(
                ControlLabel(
                    stringResource(R.string.native_ui_connections_name_step_done),
                    "pairing_name_done",
                ),
                onClick = {
                    val trimmed = text.trim()
                    val unchanged = trimmed == connection?.name
                    if (connection == null || unchanged) onDone()
                    else if (controller.renameConnection(app.viewRole, connection.id, trimmed))
                        onDone()
                    else invalid = true
                },
            )
        }
    }
}
