@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.runComposeUiTest
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.model.SettingsState
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.SoftAlertSetting
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** The soft alert setting of Settings (`parent-alerts` "Soft alert setting"). */
class SoftAlertSettingUiTest : ShotBase() {
    // spec: parent-alerts/switched-off
    @Test
    fun theSwitchTurnsTheSoftAlertOffAndTheSettingExplainsIt() = runComposeUiTest {
        val c = FakeAppController()
        setContent {
            CompositionLocalProvider(LocalUiEnv provides TestEnv) {
                GuardedSleepTheme(Theme.DARK) { SoftAlertSetting(c, c.settingsFlow.value) }
            }
        }
        onNodeWithTag("soft_alert_explainer").assertIsDisplayed()
        assertTrue(c.settingsFlow.value.softAlertEnabled)
        onNodeWithTag("soft_alert_switch").performClick()
        assertFalse(c.settingsFlow.value.softAlertEnabled)
    }

    // spec: parent-alerts/window-set-to-5-minutes
    @Test
    fun theWindowChipsChooseFiveTenTwentyOrThirtyMinutes() = runComposeUiTest {
        val c = FakeAppController(settings = SettingsState())
        setContent {
            CompositionLocalProvider(LocalUiEnv provides TestEnv) {
                GuardedSleepTheme(Theme.DARK) { SoftAlertSetting(c, c.settingsFlow.value) }
            }
        }
        assertEquals("10 minutes by default", 10, c.settingsFlow.value.softAlertWindowMin)
        onNodeWithTag("soft_alert_window_5").performClick()
        assertEquals(5, c.settingsFlow.value.softAlertWindowMin)
    }
}
