@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.runComposeUiTest
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.model.AppState
import org.guardedsleep.app.ui.model.GateWarningUi
import org.guardedsleep.app.ui.model.NightMode
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.SensitivityButtonUi
import org.guardedsleep.app.ui.model.SensitivityUi
import org.guardedsleep.app.ui.model.SettingsState
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.ParentMonitorScreen
import org.guardedsleep.app.ui.screens.SettingsCallbacks
import org.guardedsleep.app.ui.screens.SettingsScreen
import org.guardedsleep.app.ui.theme.AppScheme
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.guardedsleep.app.ui.theme.SafetyColors
import org.junit.Assert.assertEquals
import org.junit.Test

/**
 * The parent's Sensitivity control on a faked model (`parent-adjusts-sensitivity` slice 11): the
 * warning chip keeps the safety colours in night mode, and Settings has no sensitivity row.
 */
class ParentSensitivityScreenTest : ShotBase() {
    private val risky =
        ParentMonitorState(
            sensitivity =
                SensitivityUi(
                    button = SensitivityButtonUi.ENABLED,
                    warning = GateWarningUi.ALERTS_LATE,
                )
        )

    // spec: audio-monitoring/warning-colours-do-not-follow-night-mode
    @Test
    fun theWarningChipKeepsTheSafetyColoursInNightMode() = runComposeUiTest {
        val c =
            connectedMonitor(risky, SettingsState(talkCoachSeen = true, nightMode = NightMode.ON))
        setContent {
            CompositionLocalProvider(LocalUiEnv provides TestEnv) {
                GuardedSleepTheme(Theme.DARK, scheme = AppScheme.EMBER) {
                    ParentMonitorScreen(c, {})
                }
            }
        }

        onNodeWithTag("parent_sensitivity_warning_chip").assertIsDisplayed()
        assertEquals(
            SafetyColors.warnContainer.toArgb().toUInt().toString(16),
            onNodeWithTag("parent_sensitivity_warning_chip")
                .dominantColor()
                .toArgb()
                .toUInt()
                .toString(16),
        )
    }

    // spec: device-setup/parent-settings-list-has-no-sensitivity-row
    @Test
    fun theParentSettingsListHasNoSensitivityRow() = runComposeUiTest {
        val c =
            FakeAppController(
                app =
                    AppState(
                        role = Role.PARENT,
                        onboardingDone = true,
                        permissionsIntroDone = true,
                        paired = true,
                        peerName = "Nursery",
                    )
            )
        setContent {
            CompositionLocalProvider(LocalUiEnv provides TestEnv) {
                GuardedSleepTheme(Theme.DARK) { SettingsScreen(c, SettingsCallbacks({}, {}, {})) }
            }
        }

        onNodeWithTag("parent_sensitivity_row").assertDoesNotExist()
        onNodeWithTag("settings_threshold_row").assertDoesNotExist()
    }
}
