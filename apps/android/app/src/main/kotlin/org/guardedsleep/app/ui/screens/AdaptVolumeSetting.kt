package org.guardedsleep.app.ui.screens

import android.Manifest
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.Body
import org.guardedsleep.app.ui.common.ControlLabel
import org.guardedsleep.app.ui.common.QuietButton
import org.guardedsleep.app.ui.common.SystemSettings
import org.guardedsleep.app.ui.common.findActivity
import org.guardedsleep.app.ui.common.rememberMicrophoneGranted
import org.guardedsleep.app.ui.model.AppController
import org.guardedsleep.app.ui.model.SettingsState
import org.guardedsleep.app.ui.theme.LocalAppColors

/** What the setting needs from the system's microphone permission; tests replace it. */
internal interface MicPermissionPort {
    val granted: Boolean
    val blockedForGood: Boolean

    fun request(onResult: (Boolean) -> Unit)

    fun openSystemSettings()
}

/**
 * The real port: asks only when the switch is turned on (one request, no automatic jump to the
 * system settings; the setting offers that as its own button after a refusal).
 */
@Composable
internal fun rememberMicPermissionPort(): MicPermissionPort {
    val ctx = LocalContext.current
    val granted = rememberMicrophoneGranted()
    var pending by remember { mutableStateOf<((Boolean) -> Unit)?>(null) }
    val launcher =
        rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { ok ->
            pending?.invoke(ok)
            pending = null
        }
    return remember(granted) {
        object : MicPermissionPort {
            override val granted = granted
            // Only meaningful after a refusal: the system shows no rationale and no dialog any
            // more.
            override val blockedForGood
                get() =
                    !granted &&
                        ctx.findActivity()
                            ?.shouldShowRequestPermissionRationale(
                                Manifest.permission.RECORD_AUDIO
                            ) == false

            override fun request(onResult: (Boolean) -> Unit) {
                pending = onResult
                launcher.launch(Manifest.permission.RECORD_AUDIO)
            }

            override fun openSystemSettings() =
                SystemSettings.launch(ctx, SystemSettings.appDetails(ctx))
        }
    }
}

/**
 * "Adapt start volume to surroundings": the switch, what it does (always visible, with the
 * disclosure), and the permission flow. The permission is asked only here, when the switch is
 * turned on; the measurer never asks (`parent-alerts`).
 */
@Composable
internal fun AdaptVolumeSetting(
    controller: AppController,
    s: SettingsState,
    permission: MicPermissionPort,
) {
    var refused by remember { mutableStateOf(false) }
    SwitchRow(
        ControlLabel(stringResource(R.string.native_ui_adapt_volume_switch), "adapt_volume_switch"),
        s.adaptStartVolume,
    ) { on ->
        onAdaptSwitch(on, controller, permission) { refused = it }
    }
    Body(stringResource(R.string.native_ui_adapt_volume_description))
    Body(
        stringResource(R.string.native_ui_adapt_volume_android_disclosure),
        tag = "adapt_volume_disclosure",
    )
    if (refused) {
        Body(
            stringResource(R.string.native_ui_adapt_volume_refused),
            tag = "adapt_volume_refused_note",
            color = LocalAppColors.current.warn,
        )
    }
    val micMissing = s.adaptStartVolume && !permission.granted
    if (micMissing) {
        Body(
            stringResource(R.string.native_ui_adapt_volume_not_allowed),
            tag = "adapt_volume_mic_not_allowed",
            color = LocalAppColors.current.warn,
        )
    }
    val refusedForGood = refused && permission.blockedForGood
    if (refusedForGood || micMissing) {
        QuietButton(
            ControlLabel(
                stringResource(R.string.native_ui_adapt_volume_system_settings),
                "adapt_volume_system_settings",
            ),
            permission::openSystemSettings,
        )
    }
}

/** The permission is asked only on turning on; [onRefused] tells the page how it went. */
private fun onAdaptSwitch(
    on: Boolean,
    controller: AppController,
    permission: MicPermissionPort,
    onRefused: (Boolean) -> Unit,
) {
    fun set(value: Boolean) = controller.updateSettings { st -> st.copy(adaptStartVolume = value) }
    when {
        !on -> {
            onRefused(false)
            set(false)
        }
        permission.granted -> set(true)
        else ->
            permission.request { ok ->
                onRefused(!ok)
                if (ok) set(true)
            }
    }
}

/** The settings page's instance, wired to the system permission. */
@Composable
internal fun AdaptVolumeSetting(controller: AppController, s: SettingsState) =
    AdaptVolumeSetting(controller, s, rememberMicPermissionPort())
