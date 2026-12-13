@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertContentDescriptionContains
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.runComposeUiTest
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.model.OtherParentUi
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.PeerStatusUi
import org.guardedsleep.app.ui.model.ReadinessIssue
import org.guardedsleep.app.ui.screens.ParentMonitorScreen
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** The monitor's banner stack, readiness hints and the pause with its Undo. */
class MonitorBannerTests : ShotBase() {
    private val monitoring = monitoringNursery

    // ---- banners (3.4, 3.5, 3.6) ----------------------------------------------------------

    private val threeNotices =
        ParentMonitorState(
            peer = PeerStatusUi(micSilent = true, batteryPct = 14, charging = false),
            readiness = listOf(ReadinessIssue.ALARM_VOLUME_ZERO),
        )

    @Test
    fun theOtherParentLineSaysTheOtherDeviceIsNotConnected() = runComposeUiTest {
        val c = connectedParent(ParentMonitorState(otherParent = OtherParentUi.ABSENT))
        showDark { ParentMonitorScreen(c, {}) }
        onNodeWithTag("other_parent_line").assertTextEquals("Other parent device: not connected")
    }

    @Test
    fun theOtherParentLineIsAbsentWithoutASecondParent() = runComposeUiTest {
        showDark { ParentMonitorScreen(connectedParent(ParentMonitorState()), {}) }
        onNodeWithTag("other_parent_line").assertDoesNotExist()
    }

    @Test
    fun threeNoticesShowTwoBannersAndAPlusOneMoreRow() = runComposeUiTest {
        val c = connectedParent(threeNotices)
        showDark { ParentMonitorScreen(c, {}) }
        onNodeWithTag("parent_banner_mic_silent").assertIsDisplayed()
        onNodeWithTag("parent_banner_alarm_volume_zero").assertIsDisplayed()
        onNodeWithTag("parent_banner_baby_battery_low").assertDoesNotExist()
        onNodeWithTag("parent_banner_more")
            .assertIsDisplayed()
            .assertContentDescriptionContains("1", substring = true)
        onNodeWithTag("parent_banner_more").performClick()
        onNodeWithTag("sheet_banners").assertIsDisplayed()
        onNodeWithTag("parent_banner_baby_battery_low").assertExists()
    }

    // spec: parent-alerts/gentle-alerts-banner
    @Test
    fun theOpenSoftWindowShowsTheGentleAlertsBanner() = runComposeUiTest {
        val c = connectedParent(ParentMonitorState(softWindowUntilWallMs = WALL + 10 * 60_000L))
        showDark { ParentMonitorScreen(c, {}) }
        onNodeWithTag("gentle_alerts_banner").assertIsDisplayed()
    }

    @Test
    fun noGentleAlertsBannerWithoutAnOpenSoftWindow() = runComposeUiTest {
        val c = connectedParent(ParentMonitorState())
        showDark { ParentMonitorScreen(c, {}) }
        onNodeWithTag("gentle_alerts_banner").assertDoesNotExist()
    }

    @Test
    fun warningBannersAreLiveRegions() = runComposeUiTest {
        val c = connectedParent(ParentMonitorState(peer = PeerStatusUi(micSilent = true)))
        showDark { ParentMonitorScreen(c, {}) }
        onNodeWithTag("parent_banner_mic_silent")
            .assert(
                SemanticsMatcher.expectValue(SemanticsProperties.LiveRegion, LiveRegionMode.Polite)
            )
    }

    @Test
    fun notificationsSwitchedOffShowTheWorstReadinessItemWithFix() = runComposeUiTest {
        val c =
            connectedParent(
                ParentMonitorState(
                    readiness =
                        listOf(ReadinessIssue.NOTIFICATIONS_BLOCKED, ReadinessIssue.NEVER_TESTED)
                )
            )
        showDark { ParentMonitorScreen(c, {}) }
        onNodeWithTag("parent_banner_notifications_blocked")
            .assert(
                hasText(str(R.string.native_ui_banner_ready_notifications_title), substring = true)
            )
        onNodeWithTag("parent_banner_notifications_blocked_action").assertIsDisplayed()
        onNodeWithTag("parent_banner_never_tested").assertDoesNotExist()
    }

    // spec: parent-alerts/low-alarm-volume
    @Test
    fun theLowVolumeHintShowsWhenNothingElseFails() = runComposeUiTest {
        val c =
            connectedParent(ParentMonitorState(readiness = listOf(ReadinessIssue.ALARM_VOLUME_LOW)))
        showDark { ParentMonitorScreen(c, {}) }
        onNodeWithTag("parent_banner_alarm_volume_low")
            .assert(
                hasText(
                    str(R.string.native_ui_banner_ready_alarm_volume_low_title),
                    substring = true,
                )
            )
        // The hint offers a way to raise the volume: the fix button opens the sound settings.
        onNodeWithTag("parent_banner_alarm_volume_low_action").assertIsDisplayed()
    }

    // ---- pause (3.6) ----------------------------------------------------------------------

    @Test
    fun pausedByMistakeUndoEndsThePause() = runComposeUiTest {
        val c = connectedParent()
        showDark { ParentMonitorScreen(c, {}) }
        onNodeWithTag("alert_pause_button").performClick()
        onNodeWithTag("parent_pause_snackbar").assertIsDisplayed()
        onNodeWithTag("pause_banner").assertIsDisplayed()
        onNodeWithTag("pause_undo_button").performClick()
        waitForIdle()
        assertEquals(
            listOf("startPause:10:false", "undoPause"),
            c.calls.filter { it.contains("Pause") },
        )
        onNodeWithTag("parent_pause_snackbar").assertDoesNotExist()
        onNodeWithTag("pause_banner").assertDoesNotExist()
    }

    @Test
    fun aPauseWhileANoiseEventRunsOffersNoUndo() = runComposeUiTest {
        val c =
            connectedParent(
                ParentMonitorState(
                    noiseAlertActive = true,
                    noiseSinceWallMs = WALL - 5_000L,
                    level = 0.6f,
                )
            )
        showDark { ParentMonitorScreen(c, {}) }
        onNodeWithTag("alert_pause_button").performClick()
        waitForIdle()
        onNodeWithTag("parent_pause_snackbar").assertDoesNotExist()
        assertTrue(c.calls.contains("startPause:10:false"))
    }

    @Test
    fun aPauseFromARunningAlertOffersNoUndoAndClosesTheAlert() = runComposeUiTest {
        var closed = false
        val c = connectedParent(ParentMonitorState(noiseAlertActive = true, level = 0.8f))
        showDark { NoiseAlertScreen(c) { closed = true } }
        onNodeWithTag("alert_pause_button").performClick()
        assertTrue(closed)
        onNodeWithTag("parent_pause_snackbar").assertDoesNotExist()
    }
}
