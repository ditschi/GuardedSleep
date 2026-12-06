@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.runComposeUiTest
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.common.ScreenFlashOverlay
import org.guardedsleep.app.ui.model.AppState
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.SettingsState
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.SettingsCallbacks
import org.guardedsleep.app.ui.screens.SettingsPage
import org.guardedsleep.app.ui.screens.SettingsScreen
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Assert.assertTrue
import org.junit.Test

/** The screen flash option: its switch in the alert settings and the overlay (`parent-alerts`). */
class ScreenFlashUiTests : ShotBase() {
    private fun ComposeUiTest.show(content: @Composable () -> Unit) = setContent {
        CompositionLocalProvider(LocalUiEnv provides TestEnv) {
            GuardedSleepTheme(Theme.DARK, content = content)
        }
    }

    private fun parent() =
        FakeAppController(
            app = AppState(role = Role.PARENT, onboardingDone = true, paired = true),
            settings = SettingsState(),
        )

    @Test
    fun theSwitchIsOffByDefaultAndTurnsTheOptionOn() = runComposeUiTest {
        val c = parent()
        show { SettingsScreen(c, SettingsCallbacks({}, {}, {}), initialPage = SettingsPage.ALERTS) }
        onNodeWithTag("alert_flash_switch").performScrollTo().assertIsDisplayed()
        assertTrue(!c.settingsFlow.value.flashEnabled)
        onNodeWithTag("alert_flash_switch").performClick()
        assertTrue(c.settingsFlow.value.flashEnabled)
    }

    @Test
    fun theOverlayShowsOnlyWhileLit() = runComposeUiTest {
        val c = parent()
        show { ScreenFlashOverlay(c) }
        assertTrue(onAllNodesWithTag("screen_flash_overlay").fetchSemanticsNodes().isEmpty())
        c.flashFlow.value = true
        onNodeWithTag("screen_flash_overlay").assertIsDisplayed()
        c.flashFlow.value = false
        assertTrue(onAllNodesWithTag("screen_flash_overlay").fetchSemanticsNodes().isEmpty())
    }
}
