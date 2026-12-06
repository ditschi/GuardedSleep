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
import org.guardedsleep.app.ui.model.AlertSettingUi
import org.guardedsleep.app.ui.model.ChannelPlanUi
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.SettingsState
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.ParentMonitorScreen
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * The test sheet names the active alert setting (`rework-noise-alerting` 5.5, `parent-alerts` "Test
 * alert": "the test sheet names \"Vibrate only\"").
 */
class ProbeSheetSettingTests : ShotBase() {
    private fun ComposeUiTest.show(content: @Composable () -> Unit) = setContent {
        CompositionLocalProvider(LocalUiEnv provides TestEnv) {
            GuardedSleepTheme(Theme.DARK, content = content)
        }
    }

    // spec: parent-alerts/test-with-a-vibrate-only-setting
    @Test
    fun theTestSheetNamesTheActiveSettingVibrateOnly() = runComposeUiTest {
        val vibrateOnly = AlertSettingUi(ChannelPlanUi(true, 0), ChannelPlanUi(false, 0))
        val c =
            connectedMonitor(
                ParentMonitorState(alertSetting = vibrateOnly),
                SettingsState(talkCoachSeen = true),
            )
        show { ParentMonitorScreen(c, {}) }
        onNodeWithTag("parent_overflow").performClick()
        onNodeWithTag("parent_probe").performClick()
        onNodeWithTag("sheet_probe").assertIsDisplayed()
        onNodeWithTag("sheet_probe_style")
            .assert(hasText(str(R.string.native_ui_alert_setting_preset_vibrate_only), true))
    }

    // spec: parent-alerts/offered-once
    @Test
    fun theOfferOnTheTestSheetComesUntilItIsDismissedAndThenNeverAgain() = runComposeUiTest {
        val c = connectedMonitor(ParentMonitorState(), SettingsState(talkCoachSeen = true))
        show { ParentMonitorScreen(c, {}) }
        onNodeWithTag("parent_overflow").performClick()
        onNodeWithTag("parent_probe").performClick()
        onNodeWithTag("sheet_probe_adapt_offer").assertIsDisplayed()
        onNodeWithTag("sheet_probe_adapt_offer_dismiss").performClick()
        onNodeWithTag("sheet_probe_adapt_offer").assertDoesNotExist()
        assertTrue(c.settings.value.adaptOfferDismissed)
    }
}
