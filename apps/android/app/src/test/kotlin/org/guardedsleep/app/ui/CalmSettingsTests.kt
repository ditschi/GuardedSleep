@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.activity.ComponentActivity
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertHeightIsAtLeast
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertWidthIsAtLeast
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.runAndroidComposeUiTest
import androidx.compose.ui.test.runComposeUiTest
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.fixtures.ConnectionUi
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.model.AppState
import org.guardedsleep.app.ui.model.ConnectionUi
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.SettingsState
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.HomeScreen
import org.guardedsleep.app.ui.screens.ParentMonitorScreen
import org.guardedsleep.app.ui.screens.ParentSheet
import org.guardedsleep.app.ui.screens.RoleScreen
import org.guardedsleep.app.ui.screens.SettingsCallbacks
import org.guardedsleep.app.ui.screens.SettingsPage
import org.guardedsleep.app.ui.screens.SettingsScreen
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * The Settings and Home restyle and the back behaviour of `redesign-calm-ui` group 4: the two
 * Settings groups, Open at start, the privacy and Vibrate-only lines, back and Close on sheets.
 */
class CalmSettingsTests : ShotBase() {
    private fun ComposeUiTest.show(content: @Composable () -> Unit) = setContent {
        CompositionLocalProvider(LocalUiEnv provides TestEnv) {
            GuardedSleepTheme(Theme.DARK, content = content)
        }
    }

    private val parentApp =
        AppState(
            role = Role.PARENT,
            onboardingDone = true,
            permissionsIntroDone = true,
            paired = true,
            peerName = "Nursery",
            connections = listOf(ConnectionUi("1", "Nursery", isDefault = false, selected = true)),
            parentConnections =
                listOf(ConnectionUi("1", "Nursery", isDefault = false, selected = true)),
        )

    // ---- Settings structure ----------------------------------------------------------------

    @Test
    fun theOverviewHasTheConnectionsAndThisDeviceGroups() = runComposeUiTest {
        show { SettingsScreen(FakeAppController(app = parentApp), SettingsCallbacks({}, {}, {})) }
        onNodeWithTag("settings_group_phone").assertIsDisplayed()
        onNodeWithTag("settings_group_phone").performScrollTo().assertIsDisplayed()
        for (row in
            listOf(
                "settings_row_alerts",
                "settings_row_display",
                "settings_row_open_at_start",
                "settings_row_check_setup",
                "settings_row_language",
                "settings_row_about",
                "settings_row_advanced",
            )) {
            onNodeWithTag(row).performScrollTo().assertIsDisplayed()
        }
    }

    @Test
    fun theAlarmToneIsUnderAlertsAndTheServerAddressesUnderAdvanced() =
        runAndroidComposeUiTest<ComponentActivity> {
            val c = FakeAppController(app = parentApp, settings = SettingsState())
            show { SettingsScreen(c, SettingsCallbacks({}, {}, {})) }
            onNodeWithTag("alarm_tone_low").assertDoesNotExist()
            onNodeWithTag("settings_row_alerts").performScrollTo().performClick()
            onNodeWithTag("alarm_tone_low").performScrollTo().assertIsDisplayed()
            activeBack()
            onNodeWithTag("settings_url_new").assertDoesNotExist()
            onNodeWithTag("settings_row_advanced").performScrollTo().performClick()
            onNodeWithTag("advanced_warning_continue").performClick()
            onNodeWithTag("settings_url_new").performScrollTo().assertIsDisplayed()
        }

    @Test
    fun theBabyDeviceOffersItsOwnRowsAndNoAlertsOrDisplay() = runComposeUiTest {
        val baby =
            AppState(
                role = Role.BABY,
                onboardingDone = true,
                permissionsIntroDone = true,
                paired = true,
            )
        show { SettingsScreen(FakeAppController(app = baby), SettingsCallbacks({}, {}, {})) }
        onNodeWithTag("settings_row_detection").performScrollTo().assertIsDisplayed()
        onNodeWithTag("settings_row_silence").assertIsDisplayed()
        onNodeWithTag("settings_row_talk").assertIsDisplayed()
        onNodeWithTag("settings_row_alerts").assertDoesNotExist()
        onNodeWithTag("settings_row_display").assertDoesNotExist()
    }

    @Test
    fun settingsFromHomeWithoutASessionRoleShowsTheRowsOfTheLastRole() = runComposeUiTest {
        val baby =
            AppState(
                role = null,
                lastRole = Role.BABY,
                onboardingDone = true,
                permissionsIntroDone = true,
                paired = true,
                connections = listOf(ConnectionUi("1", "Travel cot", false, true)),
                babyConnections = listOf(ConnectionUi("1", "Travel cot", false, true)),
            )
        show { SettingsScreen(FakeAppController(app = baby), SettingsCallbacks({}, {}, {})) }
        onNodeWithTag("settings_row_detection").performScrollTo().assertIsDisplayed()
        onNodeWithTag("settings_row_alerts").assertDoesNotExist()
    }

    @Test
    fun theOpenAtStartRowSummarisesTheStartMode() = runComposeUiTest {
        val c = FakeAppController(app = parentApp.copy(defaultRole = Role.PARENT))
        show { SettingsScreen(c, SettingsCallbacks({}, {}, {})) }
        onNodeWithTag("settings_row_open_at_start").performScrollTo().performClick()
        onNodeWithTag("start_mode_parent").assertIsDisplayed()
        onNodeWithTag("settings_group_auto_start").performScrollTo().assertIsDisplayed()
    }

    @Test
    fun aBabyOnlyDeviceHasNoAutomaticStartChoice() = runComposeUiTest {
        val c =
            FakeAppController(
                app =
                    AppState(
                        role = Role.BABY,
                        onboardingDone = true,
                        permissionsIntroDone = true,
                        paired = true,
                        babyConnections = listOf(ConnectionUi("1", "Cot", false, true)),
                    ),
                settings = SettingsState(),
            )
        show {
            SettingsScreen(
                c,
                SettingsCallbacks({}, {}, {}),
                initialPage = SettingsPage.OPEN_AT_START,
            )
        }
        onNodeWithTag("settings_auto_none").assertDoesNotExist()
        onNodeWithTag("settings_baby_default_1").performScrollTo().assertIsDisplayed()
    }

    // ---- back behaviour --------------------------------------------------------------------

    private fun AndroidComposeUiTest<ComponentActivity>.activeBack() {
        runOnUiThread { activity!!.onBackPressedDispatcher.onBackPressed() }
        waitForIdle()
    }

    @Test
    fun backOnASettingsPageReturnsToTheOverviewThenLeaves() =
        runAndroidComposeUiTest<ComponentActivity> {
            var left = 0
            setContent {
                CompositionLocalProvider(LocalUiEnv provides TestEnv) {
                    GuardedSleepTheme(Theme.DARK) {
                        SettingsScreen(
                            FakeAppController(app = parentApp),
                            SettingsCallbacks({ left++ }, {}, {}),
                            initialPage = SettingsPage.ALERTS,
                        )
                    }
                }
            }
            onNodeWithTag("settings_group_alerts").assertIsDisplayed()
            activeBack()
            onNodeWithTag("settings_group_alerts").assertDoesNotExist()
            onNodeWithTag("settings_group_phone").assertIsDisplayed()
            assertEquals(0, left)
            activeBack()
            assertEquals(1, left)
        }

    private val monitoring = parentApp.copy(monitoring = true)

    /** The whole app on a connected, monitoring parent; [away] runs when it moves to background. */
    private fun AndroidComposeUiTest<ComponentActivity>.showMonitorRoot(
        away: () -> Unit
    ): FakeAppController {
        val c = FakeAppController(app = monitoring, parent = ParentMonitorState(link = Connected))
        setContent {
            CompositionLocalProvider(LocalUiEnv provides TestEnv.copy(moveToBackground = away)) {
                GuardedSleepRoot(c)
            }
        }
        return c
    }

    @Test
    fun backOnTheMonitorMovesTheAppToTheBackgroundAndKeepsMonitoring() =
        runAndroidComposeUiTest<ComponentActivity> {
            var away = 0
            val c = showMonitorRoot { away++ }
            activeBack()
            assertEquals(1, away)
            assertTrue(c.appFlow.value.monitoring)
            assertFalse("stopMonitoring" in c.calls)
        }

    @Test
    fun backOnASheetClosesTheSheetAndStaysOnTheMonitor() =
        runAndroidComposeUiTest<ComponentActivity> {
            var away = 0
            val c = showMonitorRoot { away++ }
            onNodeWithTag("parent_overflow").performClick()
            onNodeWithTag("sheet_more").assertIsDisplayed()
            activeBack()
            onNodeWithTag("sheet_more").assertDoesNotExist()
            assertEquals(0, away)
        }

    @Test
    fun backOnAFullScreenAlertDoesNothing() =
        runAndroidComposeUiTest<ComponentActivity> {
            var closed = 0
            val c =
                FakeAppController(
                    app = monitoring,
                    parent =
                        ParentMonitorState(
                            link =
                                link(
                                    org.guardedsleep.app.ui.model.LinkPhase.RECONNECTING,
                                    2,
                                    72_000,
                                )
                        ),
                )
            setContent {
                CompositionLocalProvider(LocalUiEnv provides TestEnv) {
                    LinkAlarmScreen(c) { closed++ }
                }
            }
            activeBack()
            assertEquals(0, closed)
            assertFalse(activity!!.isFinishing)
        }

    // spec: ui-appearance/switch-access-user
    @Test
    fun everySheetHasAVisibleCloseButton() = runComposeUiTest {
        val c = FakeAppController(app = monitoring, parent = ParentMonitorState(link = Connected))
        show {
            ParentMonitorScreen(c, onSettings = {}, initialSheet = ParentSheet.MORE)
        }
        onNodeWithTag("sheet_close")
            .assertIsDisplayed()
            .assertWidthIsAtLeast(48.dp)
            .assertHeightIsAtLeast(48.dp)
            .performClick()
        onNodeWithTag("sheet_more").assertDoesNotExist()
    }

    // ---- Home ------------------------------------------------------------------------------

    @Test
    fun homeShowsThePrivacyLineAndAStartButtonThatStartsWithOneTap() = runComposeUiTest {
        val c = FakeAppController(app = parentApp)
        show { HomeScreen(c, {}) }
        onNodeWithTag("home_privacy").performScrollTo().assertIsDisplayed()
        onNodeWithTag("home_start_parent_1", useUnmergedTree = true).assertIsDisplayed()
        onNodeWithTag("connection_row_parent_1").performClick()
        assertEquals(listOf("startConnection:PARENT:1"), c.calls)
    }

    @Test
    fun theFirstStartShowsThePrivacyLine() = runComposeUiTest {
        show { RoleScreen(FakeAppController(app = AppState())) }
        onNodeWithTag("role_privacy_note").performScrollTo().assertIsDisplayed()
    }
}
