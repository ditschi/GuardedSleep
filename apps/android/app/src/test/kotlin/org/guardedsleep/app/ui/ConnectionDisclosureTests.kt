@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.runComposeUiTest
import org.guardedsleep.app.ui.model.AppState
import org.guardedsleep.app.ui.model.ProjectServerUi
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.SettingsState
import org.guardedsleep.app.ui.screens.SettingsPage
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * `alpha-connection-model` 5.3: the Connection disclosure, the operator line and the only-local
 * switch in Settings (web reference: `settings_project*`, `settings_only_local*`).
 */
class ConnectionDisclosureTests : ShotBase() {
    private val operator =
        ProjectServerUi("Example Operator", "DE", "https://p.example", "https://i.example")
    private val parentApp =
        AppState(role = Role.PARENT, onboardingDone = true, paired = true, projectServer = operator)

    @Test
    fun theDisclosureAndTheOperatorLineShowWhenTheBuildUsesTheProjectServer() = runComposeUiTest {
        showSettings(FakeAppController(app = parentApp), SettingsPage.CONNECTIONS)
        onNodeWithTag("settings_project_disclosure").performScrollTo().assertIsDisplayed()
        onNodeWithTag("settings_project_operator").assertDoesNotExist()
        onNodeWithTag("settings_project_who").performScrollTo().performClick()
        onNodeWithTag("settings_project_operator").performScrollTo().assertIsDisplayed()
        onNodeWithTag("settings_project_privacy").performScrollTo().assertIsDisplayed()
        onNodeWithTag("settings_project_imprint").performScrollTo().assertIsDisplayed()
    }

    @Test
    fun noDisclosureWhenTheProjectServerIsNotInUse() = runComposeUiTest {
        showSettings(
            FakeAppController(app = parentApp.copy(projectServer = null)),
            SettingsPage.CONNECTIONS,
        )
        onNodeWithTag("settings_project_disclosure").assertDoesNotExist()
        onNodeWithTag("settings_project_who").assertDoesNotExist()
    }

    @Test
    fun theOnlyLocalSwitchSitsInAdvancedAndWritesTheSetting() = runComposeUiTest {
        val c = FakeAppController(app = parentApp, settings = SettingsState(advancedEnabled = true))
        showSettings(c, SettingsPage.ADVANCED)
        onNodeWithTag("settings_only_local_hint").performScrollTo().assertIsDisplayed()
        onNodeWithTag("settings_only_local").performScrollTo().performClick()
        assertTrue(c.settingsFlow.value.onlyLocal)
        onNodeWithTag("settings_only_local").performScrollTo().performClick()
        assertFalse(c.settingsFlow.value.onlyLocal)
    }

    @Test
    fun thePeerHintShowsOnlyWhenTheContractSaysSo() = runComposeUiTest {
        val c =
            FakeAppController(
                app = parentApp,
                settings = SettingsState(advancedEnabled = true, onlyLocal = true),
            )
        showSettings(c, SettingsPage.ADVANCED)
        onNodeWithTag("only_local_peer_hint").assertDoesNotExist()
        c.appFlow.value = parentApp.copy(onlyLocalPeerHint = true)
        onNodeWithTag("only_local_peer_hint").performScrollTo().assertIsDisplayed()
    }
}
