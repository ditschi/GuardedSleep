package org.guardedsleep.app.ui.screens

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.Body
import org.guardedsleep.app.ui.common.ControlLabel
import org.guardedsleep.app.ui.common.QuietButton
import org.guardedsleep.app.ui.model.AppController
import org.guardedsleep.app.ui.model.AppState
import org.guardedsleep.app.ui.model.ProjectServerUi
import org.guardedsleep.app.ui.model.SettingsState

/**
 * The Connection block on top of the Settings list: what the project server sees and who runs it
 * (`device-setup` "The Connection section"). Hidden while the build does not use the project
 * server.
 */
@Composable
internal fun ProjectServerSection(server: ProjectServerUi) {
    var showOperator by rememberSaveable { mutableStateOf(false) }
    Section(null, "settings_connection_block") {
        Body(
            stringResource(R.string.native_ui_connection_project_disclosure),
            tag = "settings_project_disclosure",
            color = MaterialTheme.colorScheme.onSurface,
        )
        QuietButton(
            ControlLabel(
                stringResource(R.string.native_ui_connection_project_who),
                "settings_project_who",
            ),
            { showOperator = !showOperator },
        )
        if (showOperator) OperatorLines(server)
        // The one control that turns the project server off is the switch in Advanced.
        Body(
            stringResource(R.string.native_ui_settings_signaling_project_server_hint),
            tag = "settings_connection_switch_hint",
        )
    }
}

@Composable
private fun OperatorLines(server: ProjectServerUi) {
    val uri = LocalUriHandler.current
    Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
        Body(
            stringResource(
                R.string.native_ui_connection_project_operator,
                server.operator,
                server.country,
            ),
            tag = "settings_project_operator",
            color = MaterialTheme.colorScheme.onSurface,
        )
        QuietButton(
            ControlLabel(
                stringResource(R.string.native_ui_connection_project_privacy),
                "settings_project_privacy",
            ),
            { uri.openUri(server.privacyPolicy) },
        )
        QuietButton(
            ControlLabel(
                stringResource(R.string.native_ui_connection_project_imprint),
                "settings_project_imprint",
            ),
            { uri.openUri(server.imprint) },
        )
    }
}

/** Advanced: the switch that keeps every connection off the internet, with its hints. */
@Composable
internal fun OnlyLocalSwitch(controller: AppController, app: AppState, s: SettingsState) {
    SwitchRow(
        ControlLabel(
            stringResource(R.string.native_ui_connection_only_local),
            "settings_only_local",
        ),
        s.onlyLocal,
    ) { on ->
        controller.updateSettings { st -> st.copy(onlyLocal = on) }
    }
    Body(
        stringResource(R.string.native_ui_connection_only_local_hint),
        tag = "settings_only_local_hint",
    )
    if (s.onlyLocal && app.onlyLocalPeerHint) {
        Body(
            stringResource(R.string.native_ui_connection_peer_hint),
            tag = "only_local_peer_hint",
            color = MaterialTheme.colorScheme.onSurface,
        )
    }
}
