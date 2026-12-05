@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.runComposeUiTest
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.model.AlertSettingUi
import org.guardedsleep.app.ui.model.ChannelPlanUi
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.PeerStatusUi
import org.guardedsleep.app.ui.model.ReadinessIssue
import org.guardedsleep.app.ui.model.SettingsState
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.ParentMonitorScreen
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Assert.assertEquals
import org.junit.Test

/**
 * The risky chip is not a banner (`parent-alerts` "Alert state line and risky chip"). Extra
 * evidence on a faked model: the headless phones cannot raise three banners at once.
 */
class AlertChipNeverFoldedTest : ShotBase() {
    private val vibrateOnly =
        AlertSettingUi(
            ChannelPlanUi(on = true, delayMs = 0),
            ChannelPlanUi(on = false, delayMs = 0),
        )

    // spec: parent-alerts/chip-is-never-folded-failure
    @Test
    fun theChipStaysVisibleAndOutOfThePlusMoreRowWhenThreeBannersShow() = runComposeUiTest {
        // Microphone silent, alarm volume zero and a low baby battery: three banners, one folded.
        val c =
            connectedMonitor(
                ParentMonitorState(
                    peer = PeerStatusUi(micSilent = true, batteryPct = 14, charging = false),
                    readiness = listOf(ReadinessIssue.ALARM_VOLUME_ZERO),
                ),
                SettingsState(defaultAlertSetting = vibrateOnly, talkCoachSeen = true),
            )
        setContent {
            CompositionLocalProvider(LocalUiEnv provides TestEnv) {
                GuardedSleepTheme(Theme.DARK) { ParentMonitorScreen(c, {}) }
            }
        }

        onNodeWithTag("parent_banner_more").assertIsDisplayed()
        onNodeWithTag("alert_risky_chip").assertIsDisplayed()

        onNodeWithTag("parent_banner_more").performClick()
        onNodeWithTag("sheet_banners").assertIsDisplayed()
        val chipsInTheFoldedList =
            onAllNodesWithTagIn("alert_risky_chip", "sheet_banners").fetchSemanticsNodes().size
        assertEquals("the chip is listed among the folded banners", 0, chipsInTheFoldedList)
    }

    private fun androidx.compose.ui.test.ComposeUiTest.onAllNodesWithTagIn(
        tag: String,
        ancestor: String,
    ) = onAllNodes(hasTestTag(tag) and hasAnyAncestor(hasTestTag(ancestor)))
}
