@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.runComposeUiTest
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.model.AppState
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.SettingsState
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.SettingsCallbacks
import org.guardedsleep.app.ui.screens.SettingsPage
import org.guardedsleep.app.ui.screens.SettingsScreen
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** The soft alert setting of Settings (`parent-alerts` "Soft alert setting"). */
class SoftAlertSettingUiTest : ShotBase() {
    private fun parent() =
        FakeAppController(
            app = AppState(role = Role.PARENT, onboardingDone = true, paired = true),
            settings = SettingsState(),
        )

    private fun ComposeUiTest.show(c: FakeAppController) = setContent {
        CompositionLocalProvider(LocalUiEnv provides TestEnv) {
            GuardedSleepTheme(Theme.DARK) {
                SettingsScreen(c, SettingsCallbacks({}, {}, {}), initialPage = SettingsPage.ALERTS)
            }
        }
    }

    // spec: parent-alerts/switched-off
    @Test
    fun theSwitchTurnsTheSoftAlertOffAndTheSettingExplainsIt() = runComposeUiTest {
        val c = parent()
        show(c)
        onNodeWithTag("soft_alert_explainer").performScrollTo().assertIsDisplayed()
        assertTrue(c.settingsFlow.value.softAlertEnabled)
        onNodeWithTag("soft_alert_switch").performScrollTo().performClick()
        assertFalse(c.settingsFlow.value.softAlertEnabled)
    }

    // spec: parent-alerts/window-set-to-5-minutes
    @Test
    fun theWindowChipsChooseFiveTenTwentyOrThirtyMinutes() = runComposeUiTest {
        val c = parent()
        show(c)
        assertEquals("10 minutes by default", 10, c.settingsFlow.value.softAlertWindowMin)
        onNodeWithTag("soft_alert_window_5").performScrollTo().performClick()
        assertEquals(5, c.settingsFlow.value.softAlertWindowMin)
    }
}
