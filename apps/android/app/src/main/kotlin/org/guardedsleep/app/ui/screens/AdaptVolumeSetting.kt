package org.guardedsleep.app.ui.screens

import androidx.compose.runtime.Composable
import org.guardedsleep.app.ui.model.AppController
import org.guardedsleep.app.ui.model.SettingsState

/** What the setting needs from the system's microphone permission; tests replace it. */
internal interface MicPermissionPort {
    val granted: Boolean
    val blockedForGood: Boolean

    fun request(onResult: (Boolean) -> Unit)

    fun openSystemSettings()
}

/** "Adapt start volume to surroundings": switch, disclosure and the permission flow. */
@Composable
internal fun AdaptVolumeSetting(
    controller: AppController,
    s: SettingsState,
    permission: MicPermissionPort,
) = Unit
