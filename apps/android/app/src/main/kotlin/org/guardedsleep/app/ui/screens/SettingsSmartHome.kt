package org.guardedsleep.app.ui.screens

import androidx.annotation.StringRes
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.Body
import org.guardedsleep.app.ui.common.ControlLabel
import org.guardedsleep.app.ui.common.PrimaryButton
import org.guardedsleep.app.ui.common.SecondaryButton
import org.guardedsleep.app.ui.common.formatTime
import org.guardedsleep.app.ui.model.AppController
import org.guardedsleep.app.ui.model.MqttEntry
import org.guardedsleep.app.ui.model.SmartHomeFailure
import org.guardedsleep.app.ui.model.SmartHomeRefusal
import org.guardedsleep.app.ui.model.SmartHomeSaveResult
import org.guardedsleep.app.ui.model.SmartHomeTarget
import org.guardedsleep.app.ui.model.SmartHomeTestOutcome
import org.guardedsleep.app.ui.model.SmartHomeUi

/** The alerts-leave-home warning the parent has to confirm for one host. */
private class PendingWarning(
    val host: String,
    val save: suspend (confirmedHost: String) -> SmartHomeSaveResult,
)

/**
 * What the Smart home section shows besides the saved values. The password and the test results are
 * plain state: they never reach saved UI state.
 */
private class SmartHomeStatus {
    var pending by mutableStateOf<PendingWarning?>(null)
    var refusal by mutableStateOf<SmartHomeRefusal?>(null)
    var outcomes by mutableStateOf<List<SmartHomeTestOutcome>>(emptyList())

    /** Shows what [save] answered; a warning keeps [save] to run again once confirmed. */
    suspend fun run(
        confirmedHost: String? = null,
        save: suspend (confirmedHost: String?) -> SmartHomeSaveResult,
    ) {
        refusal = null
        pending = null
        when (val result = save(confirmedHost)) {
            is SmartHomeSaveResult.NeedsWarning -> pending = PendingWarning(result.host, save)
            is SmartHomeSaveResult.Refused -> refusal = result.reason
            SmartHomeSaveResult.Saved -> Unit
        }
    }
}

/** The editable MQTT fields; the port stays text until it is saved. */
private class MqttFields(saved: MqttEntry?) {
    var host by mutableStateOf(saved?.host.orEmpty())
    var port by mutableStateOf((saved?.port ?: MqttEntry.DEFAULT_TLS_PORT).toString())
    var tls by mutableStateOf(saved?.tls ?: true)
    var user by mutableStateOf(saved?.user.orEmpty())
    var password by mutableStateOf("")
    var prefix by mutableStateOf(saved?.prefix ?: MqttEntry.DEFAULT_PREFIX)
    var discovery by mutableStateOf(saved?.discovery ?: true)

    fun entry() =
        MqttEntry(
            host.trim(),
            port.trim().toIntOrNull() ?: 0,
            tls,
            user,
            password,
            prefix,
            discovery,
        )
}

/** Settings › Advanced › Smart home: a webhook and an MQTT broker that hear about alerts. */
@Composable
internal fun SmartHomeEditor(controller: AppController, saved: SmartHomeUi) {
    val status = remember { SmartHomeStatus() }
    val scope = rememberCoroutineScope()
    Body(
        stringResource(R.string.native_ui_settings_smart_home_title),
        color = MaterialTheme.colorScheme.onSurface,
    )
    Body(stringResource(R.string.native_ui_settings_smart_home_intro))
    Body(stringResource(R.string.native_ui_settings_smart_home_help), tag = "smart_home_help")
    saved.lastFailureWallMs?.let {
        Body(
            stringResource(R.string.native_ui_settings_smart_home_last_failure, formatTime(it)),
            tag = "smart_home_last_failure",
            color = MaterialTheme.colorScheme.error,
        )
    }
    WebhookEditor(controller, saved, status, scope)
    MqttEditor(controller, saved, status, scope)
    status.refusal?.let { Body(stringResource(refusalText(it)), tag = "smart_home_refusal") }
    status.pending?.let { WarningCard(it, status, scope) }
    TestEvents(controller, saved, status, scope)
}

@Composable
private fun WebhookEditor(
    controller: AppController,
    saved: SmartHomeUi,
    status: SmartHomeStatus,
    scope: CoroutineScope,
) {
    var url by remember(saved.webhookUrl) { mutableStateOf(saved.webhookUrl.orEmpty()) }
    OutlinedTextField(
        value = url,
        onValueChange = { url = it },
        label = { Text(stringResource(R.string.native_ui_settings_smart_home_webhook)) },
        singleLine = true,
        modifier = Modifier.fillMaxWidth().testTag("smart_home_webhook_url"),
    )
    SaveRemoveRow(
        "smart_home_webhook",
        removable = saved.webhookUrl != null,
        onSave = {
            scope.launch { status.run { controller.saveWebhookOutput(url.trim(), it) } }
        },
        onRemove = { controller.clearSmartHomeOutput(SmartHomeTarget.WEBHOOK) },
    )
}

@Composable
private fun SaveRemoveRow(
    tagBase: String,
    removable: Boolean,
    onSave: () -> Unit,
    onRemove: () -> Unit,
) {
    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        SecondaryButton(
            ControlLabel(stringResource(R.string.native_ui_common_save), "${tagBase}_save"),
            onSave,
        )
        if (removable) {
            SecondaryButton(
                ControlLabel(stringResource(R.string.native_ui_common_remove), "${tagBase}_remove"),
                onRemove,
            )
        }
    }
}

@Composable
private fun MqttEditor(
    controller: AppController,
    saved: SmartHomeUi,
    status: SmartHomeStatus,
    scope: CoroutineScope,
) {
    val f = remember(saved.mqtt) { MqttFields(saved.mqtt) }
    MqttTextField(f.host, mqttLabel(R.string.native_ui_settings_smart_home_mqtt_host, "host")) {
        f.host = it
    }
    MqttTextField(
        f.port,
        mqttLabel(R.string.native_ui_settings_smart_home_mqtt_port, "port"),
        KeyboardType.Number,
    ) {
        f.port = it
    }
    SwitchRow(
        ControlLabel(
            stringResource(R.string.native_ui_settings_smart_home_mqtt_tls),
            "smart_home_mqtt_tls",
        ),
        f.tls,
    ) {
        f.tls = it
    }
    MqttTextField(f.user, mqttLabel(R.string.native_ui_settings_smart_home_mqtt_user, "user")) {
        f.user = it
    }
    MqttPasswordField(f, saved.mqttPasswordSaved)
    MqttTextField(
        f.prefix,
        mqttLabel(R.string.native_ui_settings_smart_home_mqtt_prefix, "prefix"),
    ) {
        f.prefix = it
    }
    SwitchRow(
        ControlLabel(
            stringResource(R.string.native_ui_settings_smart_home_mqtt_discovery),
            "smart_home_mqtt_discovery",
        ),
        f.discovery,
    ) {
        f.discovery = it
    }
    SaveRemoveRow(
        "smart_home_mqtt",
        removable = saved.mqtt != null,
        onSave = {
            val entry = f.entry()
            f.password = ""
            scope.launch { status.run { controller.saveMqttOutput(entry, it) } }
        },
        onRemove = { controller.clearSmartHomeOutput(SmartHomeTarget.MQTT) },
    )
}

@Composable
private fun MqttPasswordField(f: MqttFields, passwordSaved: Boolean) {
    OutlinedTextField(
        value = f.password,
        onValueChange = { f.password = it },
        label = { Text(stringResource(R.string.native_ui_settings_smart_home_mqtt_password)) },
        supportingText =
            passwordSaved
                .takeIf { it }
                ?.let {
                    {
                        Text(
                            stringResource(
                                R.string.native_ui_settings_smart_home_mqtt_password_saved
                            )
                        )
                    }
                },
        visualTransformation = PasswordVisualTransformation(),
        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Password),
        singleLine = true,
        modifier = Modifier.fillMaxWidth().testTag("smart_home_mqtt_password"),
    )
}

@Composable
private fun mqttLabel(@StringRes label: Int, tagSuffix: String) =
    ControlLabel(stringResource(label), "smart_home_mqtt_$tagSuffix")

@Composable
private fun MqttTextField(
    value: String,
    label: ControlLabel,
    keyboardType: KeyboardType = KeyboardType.Text,
    onChange: (String) -> Unit,
) {
    OutlinedTextField(
        value = value,
        onValueChange = onChange,
        label = { Text(label.text) },
        keyboardOptions = KeyboardOptions(keyboardType = keyboardType),
        singleLine = true,
        modifier = Modifier.fillMaxWidth().testTag(label.tag),
    )
}

/** The privacy warning: shown inline, confirmed once per new host. */
@Composable
private fun WarningCard(
    pending: PendingWarning,
    status: SmartHomeStatus,
    scope: CoroutineScope,
) {
    Body(
        stringResource(R.string.native_ui_settings_smart_home_warning_title),
        color = MaterialTheme.colorScheme.onSurface,
        tag = "smart_home_warning",
    )
    Body(stringResource(R.string.native_ui_settings_smart_home_warning_body))
    Body(pending.host, tag = "smart_home_warning_host")
    PrimaryButton(
        ControlLabel(stringResource(R.string.native_ui_common_cancel), "smart_home_warning_cancel"),
        { status.pending = null },
    )
    SecondaryButton(
        ControlLabel(
            stringResource(R.string.native_ui_settings_smart_home_warning_confirm),
            "smart_home_warning_confirm",
        ),
        {
            scope.launch { status.run(pending.host) { pending.save(it.orEmpty()) } }
        },
        modifier = Modifier.fillMaxWidth(),
    )
}

@Composable
private fun TestEvents(
    controller: AppController,
    saved: SmartHomeUi,
    status: SmartHomeStatus,
    scope: CoroutineScope,
) {
    if (saved.webhookUrl == null && saved.mqtt == null) return
    SecondaryButton(
        ControlLabel(
            stringResource(R.string.native_ui_settings_smart_home_test_event),
            "smart_home_test_event",
        ),
        { scope.launch { status.outcomes = controller.sendSmartHomeTestEvent() } },
    )
    status.outcomes.forEach { Outcome(controller, it) }
}

@Composable
private fun Outcome(controller: AppController, o: SmartHomeTestOutcome) {
    val name = stringResource(targetName(o.target))
    val result =
        stringResource(
            o.failure?.let(::failureText) ?: R.string.native_ui_settings_smart_home_delivered
        )
    Body(
        stringResource(R.string.native_ui_settings_smart_home_result, name, result),
        tag = "smart_home_result_${o.target.name.lowercase()}",
    )
    val fingerprint = o.fingerprint ?: return
    Body(
        stringResource(R.string.native_ui_settings_smart_home_fingerprint, fingerprint),
        tag = "smart_home_fingerprint_${o.target.name.lowercase()}",
    )
    val tag =
        if (o.target == SmartHomeTarget.WEBHOOK) "smart_home_trust_certificate"
        else "smart_home_trust_certificate_mqtt"
    SecondaryButton(
        ControlLabel(stringResource(R.string.native_ui_settings_smart_home_trust), tag),
        { controller.trustSmartHomeCertificate(o.target, fingerprint) },
    )
}

@StringRes
private fun targetName(t: SmartHomeTarget): Int =
    if (t == SmartHomeTarget.WEBHOOK) R.string.native_ui_settings_smart_home_target_webhook
    else R.string.native_ui_settings_smart_home_target_mqtt

@StringRes
private fun refusalText(r: SmartHomeRefusal): Int =
    when (r) {
        SmartHomeRefusal.INVALID_ADDRESS ->
            R.string.native_ui_settings_smart_home_refusal_invalid_address
        SmartHomeRefusal.NOT_REACHABLE ->
            R.string.native_ui_settings_smart_home_refusal_not_reachable
        SmartHomeRefusal.INTERNET_IN_CLEAR ->
            R.string.native_ui_settings_smart_home_refusal_internet_in_clear
        SmartHomeRefusal.LOOPBACK -> R.string.native_ui_settings_smart_home_refusal_loopback
    }

@StringRes
private fun failureText(f: SmartHomeFailure): Int =
    when (f) {
        SmartHomeFailure.NOT_REACHABLE ->
            R.string.native_ui_settings_smart_home_failure_not_reachable
        SmartHomeFailure.TIMEOUT -> R.string.native_ui_settings_smart_home_failure_timeout
        SmartHomeFailure.NOT_LOCAL_NOT_ENCRYPTED ->
            R.string.native_ui_settings_smart_home_failure_not_local_not_encrypted
        SmartHomeFailure.CERTIFICATE_ERROR ->
            R.string.native_ui_settings_smart_home_failure_certificate_error
        SmartHomeFailure.CERTIFICATE_UNTRUSTED ->
            R.string.native_ui_settings_smart_home_failure_certificate_untrusted
        SmartHomeFailure.CERTIFICATE_CHANGED ->
            R.string.native_ui_settings_smart_home_failure_certificate_changed
        SmartHomeFailure.REJECTED -> R.string.native_ui_settings_smart_home_failure_rejected
    }
