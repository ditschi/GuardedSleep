@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.runComposeUiTest
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.SettingsState
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.ParentMonitorScreen
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Test

/**
 * The test sheet asks about the watch after its first question, only while "Also alert on my watch
 * and wearables" is on (`add-watch-and-assistive-alerts` slice 6, D6). The question lives only in
 * the sheet (UI-local stage, no contract field), so these are Compose tests over the fake
 * controller, not DSL verbs over TestPhones.
 */
class ProbeSheetWatchQuestionTests : ShotBase() {
    private fun ComposeUiTest.show(content: @Composable () -> Unit) = setContent {
        CompositionLocalProvider(LocalUiEnv provides TestEnv) {
            GuardedSleepTheme(Theme.DARK, content = content)
        }
    }

    /** Runs the test alert and answers the first question with "Yes". */
    private fun ComposeUiTest.runTestAndAnswerFirstQuestion(c: FakeAppController) {
        show { ParentMonitorScreen(c, {}) }
        onNodeWithTag("parent_overflow").performClick()
        onNodeWithTag("parent_probe").performClick()
        onNodeWithTag("sheet_probe_run").performClick()
        mainClock.advanceTimeBy(5_500)
        waitForIdle()
        onNodeWithTag("sheet_probe_yes").performClick()
    }

    // spec: parent-alerts/test-alert-asks-about-the-watch
    @Test
    fun theTestSheetAsksAboutTheWatchAndNoShowsTheHelpWithoutChangingASetting() = runComposeUiTest {
        val settings = SettingsState(talkCoachSeen = true, alertWearables = true)
        val c = connectedMonitor(ParentMonitorState(), settings)
        runTestAndAnswerFirstQuestion(c)

        onNodeWithTag("test_alert_paired_yes").assertIsDisplayed()
        onNodeWithTag("test_alert_paired_none").assertIsDisplayed()
        onNodeWithTag("test_alert_paired_no").assertIsDisplayed()
        onNodeWithTag("test_alert_paired_no").performClick()

        onNodeWithTag("test_alert_paired_help")
            .assert(hasText(str(R.string.native_ui_wearables_help), substring = true))
        assertEquals(settings, c.settings.value)
        assertFalse("a setting was written", c.calls.contains("updateSettings"))
    }

    // spec: parent-alerts/no-watch-question-with-the-setting-off
    @Test
    fun withTheSettingOffTheSheetAsksNothingAboutOtherDevices() = runComposeUiTest {
        val c =
            connectedMonitor(
                ParentMonitorState(),
                SettingsState(talkCoachSeen = true, alertWearables = false),
            )
        runTestAndAnswerFirstQuestion(c)

        onNodeWithTag("test_alert_paired_yes").assertDoesNotExist()
        onNodeWithTag("test_alert_paired_no").assertDoesNotExist()
        onNodeWithTag("test_alert_paired_none").assertDoesNotExist()
    }
}
