@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.runComposeUiTest
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.model.AlertSettingUi
import org.guardedsleep.app.ui.model.ChannelPlanUi
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.SettingsState
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.ParentMonitorScreen
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.guardedsleep.app.ui.theme.SafetyColors
import org.junit.Assert.assertEquals
import org.junit.Test

/**
 * The risky chip takes the fixed warning colours and carries a dismiss button
 * (`risky-chip-warn-dismiss`). Extra evidence on a faked model; the colour is the safety token, so
 * night mode cannot tint it.
 */
class RiskyChipColoursTest : ShotBase() {
    private val vibrateOnly =
        AlertSettingUi(
            ChannelPlanUi(on = true, delayMs = 0),
            ChannelPlanUi(on = false, delayMs = 0),
        )

    /** The colour most pixels of the node have (text and icons are few). */
    private fun androidx.compose.ui.test.ComposeUiTest.backgroundOf(tag: String): Color =
        onNodeWithTag(tag).dominantColor()

    // spec: parent-alerts/chip-in-warning-colours
    @Test
    fun theChipShowsInTheWarningColoursWithADismissButton() = runComposeUiTest {
        val c =
            connectedMonitor(
                ParentMonitorState(),
                SettingsState(defaultAlertSetting = vibrateOnly, talkCoachSeen = true),
            )
        setContent {
            CompositionLocalProvider(LocalUiEnv provides TestEnv) {
                GuardedSleepTheme(Theme.DARK) { ParentMonitorScreen(c, {}) }
            }
        }

        onNodeWithTag("alert_risky_chip").assertIsDisplayed()
        assertEquals(
            SafetyColors.warnContainer.toArgb().toUInt().toString(16),
            backgroundOf("alert_risky_chip").toArgb().toUInt().toString(16),
        )
        onNodeWithTag("alert_risky_dismiss_button").assertIsDisplayed()
    }
}
