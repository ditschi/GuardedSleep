package org.guardedsleep.app.ui.screens

import androidx.annotation.StringRes
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Slider
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.Body
import org.guardedsleep.app.ui.common.ControlLabel
import org.guardedsleep.app.ui.common.Glyph
import org.guardedsleep.app.ui.common.GlyphButton
import org.guardedsleep.app.ui.common.GlyphLabel
import org.guardedsleep.app.ui.common.SecondaryButton
import org.guardedsleep.app.ui.model.AppController
import org.guardedsleep.app.ui.model.SettingsState
import org.guardedsleep.app.ui.model.SignalingRowUi
import org.guardedsleep.app.ui.model.TurnSaveResult
import org.guardedsleep.app.ui.model.TurnServerEntry
import org.guardedsleep.app.ui.model.noiseSettingsView

/** The label, test tag and optional error text of a settings text field. */
private class FieldSpec(
    @StringRes val label: Int,
    val tag: String,
    @StringRes val error: Int? = null,
)

@Composable
private fun SettingsTextField(value: String, onChange: (String) -> Unit, spec: FieldSpec) {
    OutlinedTextField(
        value = value,
        onValueChange = onChange,
        label = { Text(stringResource(spec.label)) },
        isError = spec.error != null,
        supportingText = spec.error?.let { { Text(stringResource(it)) } },
        singleLine = true,
        modifier = Modifier.fillMaxWidth().testTag(spec.tag),
    )
}

/** Advanced: the signaling servers, the own TURN server and the heartbeat. */
@Composable
internal fun AdvancedFields(controller: AppController, s: SettingsState) {
    OnlyLocalSwitch(controller, controller.app.collectAsState().value, s)
    SignalingUrlsEditor(controller, s.signalingRows)
    TurnEditor(controller, s)
    HeartbeatSlider(controller, s.heartbeatSeconds)
    BabyWindowRow(controller, s)
    if (s.smartHome.available) SmartHomeEditor(controller, s.smartHome)
}

@Composable
private fun SignalingUrlsEditor(controller: AppController, rows: List<SignalingRowUi>) {
    var newUrl by remember { mutableStateOf("") }
    var urlError by remember { mutableStateOf(false) }
    var removing by remember { mutableStateOf<Int?>(null) }
    Body(
        stringResource(R.string.native_ui_settings_urls_label),
        color = MaterialTheme.colorScheme.onSurface,
    )
    rows.withIndex().forEach { ServerRow(it) { removing = it.index } }
    removing?.let { index ->
        RemoveServerDialog(
            rows.getOrNull(index)?.host.orEmpty(),
            onConfirm = {
                controller.updateSettings { st ->
                    st.copy(signalingUrls = st.signalingUrls.filterIndexed { j, _ -> j != index })
                }
                removing = null
            },
            onDismiss = { removing = null },
        )
    }
    SettingsTextField(
        newUrl,
        {
            newUrl = it
            urlError = false
        },
        FieldSpec(
            R.string.native_ui_settings_url_new,
            "settings_url_new",
            error = R.string.native_ui_settings_url_invalid.takeIf { urlError },
        ),
    )
    SecondaryButton(
        ControlLabel(stringResource(R.string.native_ui_common_add), "settings_url_add"),
        {
            val v = newUrl.trim()
            if (Regex("^wss?://\\S+$").matches(v)) {
                controller.updateSettings { st -> st.copy(signalingUrls = st.signalingUrls + v) }
                newUrl = ""
            } else urlError = true
        },
    )
}

/**
 * One signaling server: the host as title; the project server gets the Default chip and a hint to
 * the switch instead of a trash button, every other row a 48 dp trash that asks first.
 */
@Composable
private fun ServerRow(entry: IndexedValue<SignalingRowUi>, onRemove: () -> Unit) {
    val (index, row) = entry
    val isProject = row.isProjectServer
    Row(
        Modifier.fillMaxWidth().testTag("signaling_row_$index"),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        Column(Modifier.weight(1f)) {
            Text(
                if (isProject) stringResource(R.string.native_ui_settings_signaling_project_title)
                else row.host,
                style = MaterialTheme.typography.bodyLarge,
                color = MaterialTheme.colorScheme.onSurface,
            )
            if (isProject) {
                Text(
                    row.host,
                    Modifier.testTag("signaling_project_host"),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
            if (isProject) {
                Body(
                    stringResource(R.string.native_ui_settings_signaling_project_server_hint),
                    tag = "signaling_project_hint",
                )
            }
        }
        if (isProject) {
            Text(
                stringResource(R.string.native_ui_settings_signaling_default_chip),
                Modifier.testTag("signaling_default_chip"),
                style = MaterialTheme.typography.labelLarge,
                color = MaterialTheme.colorScheme.primary,
            )
        } else {
            val label = stringResource(R.string.native_ui_settings_signaling_remove, row.host)
            GlyphButton(
                GlyphLabel(Glyph.TRASH, label, "signaling_delete_$index"),
                { onRemove() },
            )
        }
    }
}

/**
 * The remembered states behind the TURN form, each with its own lifetime (see [rememberTurnForm]).
 */
private class TurnFields(
    val address: MutableState<String>,
    val username: MutableState<String>,
    val password: MutableState<String>,
    val result: MutableState<TurnSaveResult?>,
)

/**
 * The address follows the saved URL and the user name the saved user name, each on its own; the
 * password and the result never reset on a settings change. The password is plain state: it must
 * not reach saved UI state.
 */
@Composable
private fun rememberTurnForm(s: SettingsState): TurnForm {
    val address = remember(s.turnUrl) { mutableStateOf(s.turnUrl.orEmpty()) }
    val user = remember(s.turnUsername) { mutableStateOf(s.turnUsername.orEmpty()) }
    val password = remember { mutableStateOf("") }
    val result = remember { mutableStateOf<TurnSaveResult?>(null) }
    return TurnForm(TurnFields(address, user, password, result))
}

private class TurnForm(fields: TurnFields) {
    var address by fields.address
    var username by fields.username
    var password by fields.password
    var result by fields.result

    fun save(controller: AppController) {
        val r = controller.setTurnServer(TurnServerEntry(address, username, password))
        result = r.takeIf { it != TurnSaveResult.SAVED && it != TurnSaveResult.CLEARED }
        if (result == null) password = ""
    }

    fun clear(controller: AppController) {
        controller.clearTurnServer()
        password = ""
        result = null
    }
}

@Composable
private fun TurnEditor(controller: AppController, s: SettingsState) {
    val form = rememberTurnForm(s)
    SettingsTextField(
        form.address,
        {
            form.address = it
            form.result = null
        },
        FieldSpec(
            R.string.native_ui_settings_turn_label,
            "settings_turn",
            error =
                R.string.native_ui_settings_turn_invalid.takeIf {
                    form.result == TurnSaveResult.INVALID_ADDRESS
                },
        ),
    )
    SettingsTextField(
        form.username,
        {
            form.username = it
            form.result = null
        },
        FieldSpec(R.string.native_ui_settings_turn_username, "settings_turn_user"),
    )
    TurnPasswordField(form, s.turnPasswordSaved)
    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        SecondaryButton(
            ControlLabel(stringResource(R.string.native_ui_common_save), "settings_turn_save"),
            { form.save(controller) },
        )
        if (s.turnUrl != null) {
            SecondaryButton(
                ControlLabel(
                    stringResource(R.string.native_ui_common_remove),
                    "settings_turn_remove",
                ),
                { form.clear(controller) },
            )
        }
    }
}

@Composable
private fun TurnPasswordField(form: TurnForm, passwordSaved: Boolean) {
    val credentialsError = form.result == TurnSaveResult.INVALID_CREDENTIALS
    val hint =
        when {
            credentialsError -> R.string.native_ui_settings_turn_credentials_invalid
            passwordSaved -> R.string.native_ui_settings_turn_password_saved
            else -> null
        }
    OutlinedTextField(
        value = form.password,
        onValueChange = {
            form.password = it
            form.result = null
        },
        label = { Text(stringResource(R.string.native_ui_settings_turn_password)) },
        isError = credentialsError,
        supportingText = hint?.let { { Text(stringResource(it)) } },
        visualTransformation = PasswordVisualTransformation(),
        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Password),
        singleLine = true,
        modifier = Modifier.fillMaxWidth().testTag("settings_turn_pass"),
    )
}

@Composable
private fun HeartbeatSlider(controller: AppController, heartbeat: Int) {
    // A value stored before the cap came down to 10 s shows as 10.
    var hb by remember(heartbeat) { mutableFloatStateOf(heartbeat.coerceIn(5, 10).toFloat()) }
    Body(
        stringResource(R.string.native_ui_settings_heartbeat, hb.toInt().toString()),
        tag = "settings_heartbeat_label",
        color = MaterialTheme.colorScheme.onSurface,
    )
    Slider(
        value = hb,
        onValueChange = { hb = it },
        onValueChangeFinished = {
            controller.updateSettings { st -> st.copy(heartbeatSeconds = hb.toInt()) }
        },
        valueRange = 5f..10f,
        steps = 4,
        modifier = Modifier.testTag("settings_heartbeat"),
    )
}

/** Baby only: the window within which pauses in the crying still add up to one alert. */
@Composable
private fun BabyWindowRow(controller: AppController, s: SettingsState) {
    val role = controller.app.collectAsState().value.role ?: return
    val noise = noiseSettingsView(role, s)
    val choices = noise.windowChoices ?: return
    WindowChoicesRow(
        WindowRowSpec(
            R.string.native_ui_settings_gate_window_label,
            choices,
            noise.windowSelected,
            R.string.native_ui_settings_gate_window_hint,
        )
    ) { sec ->
        controller.updateSettings { st -> st.copy(windowSeconds = sec) }
    }
}
