@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.activity.ComponentActivity
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.runAndroidComposeUiTest
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.model.GateValuesUi
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.SensitivityButtonUi
import org.guardedsleep.app.ui.model.SensitivityUi
import org.guardedsleep.app.ui.model.SettingsState
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.ParentMonitorScreen
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Assert.assertEquals
import org.junit.Test

/**
 * The window of the noise gate on screen (`alarm-on-intermittent-crying`, slice 5): the baby's
 * Advanced row and the parent's "More" row in Sensitivity, selected by the shared `gate_window_*`
 * ids. Which choices exist and the 2x rule come from the contract models.
 */
class WindowSettingUiTest : ShotBase() {
    private fun AndroidComposeUiTest<ComponentActivity>.openAdvanced(c: FakeAppController) {
        setContent {
            CompositionLocalProvider(LocalUiEnv provides TestEnv) { GuardedSleepRoot(c) }
        }
        waitForIdle()
        onNodeWithTag("settings_gear").performClick()
        onNodeWithTag("settings_row_advanced").performScrollTo().performClick()
        onNodeWithTag("advanced_warning_continue").performClick()
    }

    private fun babyController(hold: Int = 5, window: Int = 20) =
        FakeAppController(
            app = BabyApp.copy(permissionsIntroDone = true),
            settings = SettingsState(holdSeconds = hold, windowSeconds = window),
        )

    // spec: device-setup/window-row-on-the-baby
    @Test
    fun theBabyAdvancedPageOffersTheFiveWindowsAndMarksTwentySeconds() =
        runAndroidComposeUiTest<ComponentActivity> {
            openAdvanced(babyController())

            onNodeWithTag("gate_window_row").performScrollTo().assertIsDisplayed()
            onNodeWithTag("gate_window_hint").performScrollTo().assertIsDisplayed()
            listOf(10, 20, 30, 45, 60).forEach {
                onNodeWithTag("gate_window_$it").performScrollTo().assertIsDisplayed()
            }
            onNodeWithTag("gate_window_20").performScrollTo().assertIsSelected()
        }

    // spec: device-setup/window-row-on-the-baby
    @Test
    fun aLongHoldHidesTheWindowsThatAreTooShort() =
        runAndroidComposeUiTest<ComponentActivity> {
            openAdvanced(babyController(hold = 15, window = 30))

            onNodeWithTag("gate_window_10").assertDoesNotExist()
            onNodeWithTag("gate_window_20").assertDoesNotExist()
            onNodeWithTag("gate_window_30").performScrollTo().assertIsDisplayed()
            onNodeWithTag("gate_window_60").performScrollTo().assertIsDisplayed()
        }

    // spec: device-setup/window-row-on-the-baby
    @Test
    fun choosingAWindowStoresItInTheSettings() =
        runAndroidComposeUiTest<ComponentActivity> {
            val c = babyController()
            openAdvanced(c)

            onNodeWithTag("gate_window_45").performScrollTo().performClick()

            assertEquals(45, c.settingsFlow.value.windowSeconds)
        }

    private fun parentWith(values: GateValuesUi?) =
        connectedMonitor(
            ParentMonitorState(
                sensitivity = SensitivityUi(button = SensitivityButtonUi.ENABLED, values = values)
            ),
            SettingsState(talkCoachSeen = true),
        )

    private fun AndroidComposeUiTest<ComponentActivity>.showParent(c: FakeAppController) {
        setContent {
            CompositionLocalProvider(LocalUiEnv provides TestEnv) {
                GuardedSleepTheme(Theme.DARK) {
                    ParentMonitorScreen(c, {})
                }
            }
        }
        onNodeWithTag("parent_sensitivity_button").performScrollTo().performClick()
    }

    // spec: device-setup/window-row-on-the-parent
    @Test
    fun theParentSeesTheWindowRowAndSendsItWithApply() =
        runAndroidComposeUiTest<ComponentActivity> {
            val c = parentWith(GateValuesUi(-40f, 5, 20))
            showParent(c)

            onNodeWithTag("gate_window_row").performScrollTo().assertIsDisplayed()
            onNodeWithTag("gate_window_45").performScrollTo().performClick()
            onNodeWithTag("parent_sensitivity_apply").performScrollTo().performClick()

            assertEquals(
                listOf("requestNoiseGate:-40.0:5000:45000"),
                c.calls.filter { it.startsWith("requestNoiseGate") },
            )
        }

    // spec: device-setup/no-window-row-for-an-old-baby
    @Test
    fun aBabyWithoutAWindowGetsNoRowAndASendWithoutIt() =
        runAndroidComposeUiTest<ComponentActivity> {
            val c = parentWith(GateValuesUi(-40f, 5, null))
            showParent(c)

            onNodeWithTag("gate_window_row").assertDoesNotExist()
            onNodeWithTag("parent_sensitivity_apply").performScrollTo().performClick()

            assertEquals(
                listOf("requestNoiseGate:-40.0:5000:null"),
                c.calls.filter { it.startsWith("requestNoiseGate") },
            )
        }
}
