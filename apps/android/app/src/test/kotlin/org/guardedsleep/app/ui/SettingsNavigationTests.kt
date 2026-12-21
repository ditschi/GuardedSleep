@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.activity.ComponentActivity
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.runAndroidComposeUiTest
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.model.PairingPhase
import org.guardedsleep.app.ui.model.PairingState
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.junit.Test

/** Settings navigation of `fix-field-test-audio` group 4: where monitoring ending and Back land. */
class SettingsNavigationTests : ShotBase() {
    private fun AndroidComposeUiTest<ComponentActivity>.back() {
        runOnUiThread { activity!!.onBackPressedDispatcher.onBackPressed() }
        waitForIdle()
    }

    private fun AndroidComposeUiTest<ComponentActivity>.root(
        app: org.guardedsleep.app.ui.model.AppState,
        parent: ParentMonitorState = ParentMonitorState(),
    ): FakeAppController {
        val c = FakeAppController(app = app, parent = parent)
        setContent {
            CompositionLocalProvider(LocalUiEnv provides TestEnv) { GuardedSleepRoot(c) }
        }
        waitForIdle()
        return c
    }

    private fun AndroidComposeUiTest<ComponentActivity>.assertHome() {
        onNodeWithTag("settings_gear").assertIsDisplayed()
    }

    // spec: device-setup/monitoring-ends-under-settings
    @Test
    fun monitoringEndingUnderSettingsLandsOnHomeWithAFreshOverview() =
        runAndroidComposeUiTest<ComponentActivity> {
            val c =
                root(
                    twoConnectionsApp.copy(monitoring = true),
                    ParentMonitorState(link = Connected),
                )
            onNodeWithTag("settings_gear").performClick()
            // A sub page (Alerts: the Connections page is read-only while monitoring).
            onNodeWithTag("settings_row_alerts").performScrollTo().performClick()
            onNodeWithTag("settings_group_alerts").assertIsDisplayed()

            c.appFlow.value = c.appFlow.value.copy(monitoring = false)
            waitForIdle()

            assertHome()
            onNodeWithTag("settings_title").assertDoesNotExist()
            // Reopening Settings starts at the overview, not on the old page.
            onNodeWithTag("settings_gear").performClick()
            onNodeWithTag("settings_group_phone").assertIsDisplayed()
            onNodeWithTag("settings_group_alerts").assertDoesNotExist()
        }

    // spec: device-setup/gear-on-the-monitor
    @Test
    fun theParentMonitorGearOpensSettingsAndBackReturnsToTheMonitor() =
        runAndroidComposeUiTest<ComponentActivity> {
            root(twoConnectionsApp.copy(monitoring = true), ParentMonitorState(link = Connected))
            onNodeWithTag("parent_monitor").assertIsDisplayed()
            onNodeWithTag("settings_gear").performClick()
            onNodeWithTag("settings_group_phone").assertIsDisplayed()

            back()

            onNodeWithTag("parent_monitor").assertIsDisplayed()
            onNodeWithTag("settings_group_phone").assertDoesNotExist()
        }

    // spec: device-setup/gear-on-the-monitor
    @Test
    fun theBabyMonitorShowsTheGearToo() =
        runAndroidComposeUiTest<ComponentActivity> {
            root(BabyApp.copy(permissionsIntroDone = true, monitoring = true))
            onNodeWithTag("baby_monitor").assertIsDisplayed()
            onNodeWithTag("settings_gear").assertIsDisplayed()
            onNodeWithTag("baby_settings").assertDoesNotExist()
            onNodeWithTag("settings_gear").performClick()
            onNodeWithTag("settings_group_phone").assertIsDisplayed()
        }

    // spec: device-setup/more-sheet-without-settings
    // spec: ui-appearance/monitor-without-the-choice
    @Test
    fun theMoreSheetHoldsSessionActionsOnly() =
        runAndroidComposeUiTest<ComponentActivity> {
            root(twoConnectionsApp.copy(monitoring = true), ParentMonitorState(link = Connected))
            onNodeWithTag("parent_overflow").performClick()
            onNodeWithTag("sheet_more").assertIsDisplayed()

            onNodeWithTag("parent_probe").assertDoesNotExist()
            onNodeWithTag("monitor_more_rename").assertExists()
            onNode(hasTestTag("parent_stop") and hasAnyAncestor(hasTestTag("sheet_more")))
                .assertDoesNotExist()
            onNodeWithTag("parent_settings").assertDoesNotExist()
            listOf("off", "on", "auto").forEach {
                onNodeWithTag("more_night_$it").assertDoesNotExist()
            }
        }

    // A guard next to the scenario: only Settings and the pages reached from it are closed.
    @Test
    fun monitoringEndingDoesNotDismissAScan() =
        runAndroidComposeUiTest<ComponentActivity> {
            val c = root(BabyApp.copy(permissionsIntroDone = true, monitoring = true))
            c.pairingFlow.value = PairingState(PairingPhase.SHOWING_CODE, CODE, ELAPSED + 60_000L)
            c.appFlow.value = c.appFlow.value.copy(monitoring = false)
            waitForIdle()

            onNodeWithTag("baby_pair_title").assertIsDisplayed()
        }

    // spec: device-setup/back-after-the-open-at-start-link
    @Test
    fun homeHasNoOpenAtStartLinkAndBackFromTheRowShowsTheSettingsList() =
        runAndroidComposeUiTest<ComponentActivity> {
            root(twoConnectionsApp)
            onNodeWithTag("home_open_at_start").assertDoesNotExist()
            onNodeWithTag("settings_gear").performClick()
            onNodeWithTag("settings_row_open_at_start").performScrollTo().performClick()
            onNodeWithTag("settings_group_start_mode").assertIsDisplayed()
            back()
            onNodeWithTag("settings_group_phone").assertIsDisplayed()
        }

    // spec: device-setup/back-inside-settings-is-unchanged
    @Test
    fun backInsideSettingsStillGoesOverviewThenHome() =
        runAndroidComposeUiTest<ComponentActivity> {
            root(twoConnectionsApp)
            onNodeWithTag("settings_gear").performClick()
            onNodeWithTag("settings_row_alerts").performScrollTo().performClick()
            onNodeWithTag("settings_group_alerts").assertIsDisplayed()
            back()
            onNodeWithTag("settings_group_phone").assertIsDisplayed()
            back()
            assertHome()
        }

    // spec: device-setup/alarm-tone-picker-returns-to-settings
    @Test
    fun backFromTheAlertsPageWithTheInlineToneListReturnsToTheSettingsList() =
        runAndroidComposeUiTest<ComponentActivity> {
            root(twoConnectionsApp)
            onNodeWithTag("settings_gear").performClick()
            onNodeWithTag("settings_row_alerts").performScrollTo().performClick()
            onNodeWithTag("alarm_tone_classic").performScrollTo().assertIsDisplayed()
            back()
            onNodeWithTag("settings_title").assertIsDisplayed()
            onNodeWithTag("alarm_tone_classic").assertDoesNotExist()
        }
}
