@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextInput
import org.guardedsleep.app.fixtures.ConnectionUi
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.model.AppState
import org.guardedsleep.app.ui.model.ConnectionUi
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.SettingsCallbacks
import org.guardedsleep.app.ui.screens.SettingsPage
import org.guardedsleep.app.ui.screens.SettingsScreen
import org.guardedsleep.app.ui.theme.GuardedSleepTheme

// Shared by the Connection*Tests classes (`device-setup` scenarios).

internal fun ComposeUiTest.show(content: @Composable () -> Unit) = setContent {
    CompositionLocalProvider(LocalUiEnv provides TestEnv) {
        GuardedSleepTheme(Theme.DARK, content = content)
    }
}

internal fun ComposeUiTest.showSettings(
    controller: FakeAppController,
    page: SettingsPage = SettingsPage.ROOT,
) = show { SettingsScreen(controller, SettingsCallbacks({}, {}, {}), initialPage = page) }

internal fun ComposeUiTest.renameConnection(rowTag: String, input: String) {
    onNodeWithTag(rowTag).performScrollTo().performClick()
    onNodeWithTag("rename_connection_field").performTextInput(input)
    onNodeWithTag("rename_connection_save").performClick()
}

internal fun ComposeUiTest.forgetConnection(rowTag: String) {
    onNodeWithTag(rowTag).performScrollTo().performClick()
    onNodeWithTag("dialog_forget_confirm").performClick()
}

internal val oneConnectionApp =
    AppState(
        role = Role.PARENT,
        onboardingDone = true,
        permissionsIntroDone = true,
        paired = true,
        connections = listOf(ConnectionUi("1", null, isDefault = true, selected = true)),
        parentConnections = listOf(ConnectionUi("1", null, isDefault = true, selected = true)),
    )

internal val twoConnectionsApp =
    oneConnectionApp.copy(
        peerName = "Home",
        connections =
            listOf(
                ConnectionUi("1", "Home", isDefault = true, selected = true),
                ConnectionUi("2", "Travel", isDefault = false, selected = false),
            ),
        parentConnections =
            listOf(
                ConnectionUi("1", "Home", isDefault = true, selected = true),
                ConnectionUi("2", "Travel", isDefault = false, selected = false),
            ),
        canAddParentPairing = false,
    )

internal val noConnectionsApp =
    AppState(role = Role.PARENT, onboardingDone = true, permissionsIntroDone = true)

internal val bothRolesConnectionsApp =
    twoConnectionsApp.copy(
        babyConnections = listOf(ConnectionUi("1", "Travel cot", isDefault = true, selected = true))
    )
