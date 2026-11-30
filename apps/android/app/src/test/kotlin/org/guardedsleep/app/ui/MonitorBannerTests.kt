@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertContentDescriptionContains
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.runComposeUiTest
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.model.AlertStyle
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.PeerStatusUi
import org.guardedsleep.app.ui.model.ReadinessIssue
import org.guardedsleep.app.ui.model.SettingsState
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.ParentMonitorScreen
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** The monitor's banner stack, readiness hints and the pause with its Undo. */
class MonitorBannerTests : ShotBase() {
    private val monitoring = monitoringNursery

    private fun ComposeUiTest.show(content: @Composable () -> Unit) = setContent {
        CompositionLocalProvider(LocalUiEnv provides TestEnv) {
            GuardedSleepTheme(Theme.DARK, content = content)
        }
    }

    private fun connected(
        p: ParentMonitorState = ParentMonitorState(),
        settings: SettingsState = SettingsState(talkCoachSeen = true),
    ) = connectedMonitor(p, settings)

    // ---- banners (3.4, 3.5, 3.6) ----------------------------------------------------------

    private val fourNotices =
        ParentMonitorState(
            peer = PeerStatusUi(micSilent = true, batteryPct = 14, charging = false),
            readiness = listOf(ReadinessIssue.ALARM_VOLUME_ZERO),
        )

    @Test
    fun fourNoticesShowTwoBannersAndAPlusTwoMoreRow() = runComposeUiTest {
        val c =
            connected(
                fourNotices,
                SettingsState(alertStyle = AlertStyle.DISCREET, talkCoachSeen = true),
            )
        show { ParentMonitorScreen(c, {}) }
        onNodeWithTag("parent_banner_mic_silent").assertIsDisplayed()
        onNodeWithTag("parent_banner_alarm_volume_zero").assertIsDisplayed()
        onNodeWithTag("parent_banner_baby_battery_low").assertDoesNotExist()
        onNodeWithTag("parent_banner_vibrate_only").assertDoesNotExist()
        onNodeWithTag("parent_banner_more")
            .assertIsDisplayed()
            .assertContentDescriptionContains("2", substring = true)
        onNodeWithTag("parent_banner_more").performClick()
        onNodeWithTag("sheet_banners").assertIsDisplayed()
        onNodeWithTag("parent_banner_baby_battery_low").assertExists()
        onNodeWithTag("parent_banner_vibrate_only").assertExists()
    }

    @Test
    fun indicatorFoldedTheChipReturnsToItsLabelledForm() = runComposeUiTest {
        val c =
            connected(
                fourNotices,
                SettingsState(alertStyle = AlertStyle.DISCREET, talkCoachSeen = true),
            )
        show { ParentMonitorScreen(c, {}) }
        onNodeWithTag("tool_alert_chip")
            .assert(hasText(str(R.string.native_ui_alert_style_chip_vibrate)))
    }

    @Test
    fun theChipIsIconOnlyWhileItsBannerShows() = runComposeUiTest {
        val c =
            connected(
                ParentMonitorState(),
                SettingsState(alertStyle = AlertStyle.DISCREET, talkCoachSeen = true),
            )
        show { ParentMonitorScreen(c, {}) }
        onNodeWithTag("parent_banner_vibrate_only").assertIsDisplayed()
        onNodeWithTag("tool_alert_chip")
            .assert(hasText(str(R.string.native_ui_alert_style_chip_vibrate)).not())
    }

    @Test
    fun warningBannersAreLiveRegionsAndNotesAreNot() = runComposeUiTest {
        val c =
            connected(
                ParentMonitorState(peer = PeerStatusUi(micSilent = true)),
                SettingsState(alertStyle = AlertStyle.DISCREET, talkCoachSeen = true),
            )
        show { ParentMonitorScreen(c, {}) }
        onNodeWithTag("parent_banner_mic_silent")
            .assert(
                SemanticsMatcher.expectValue(SemanticsProperties.LiveRegion, LiveRegionMode.Polite)
            )
        onNodeWithTag("parent_banner_vibrate_only")
            .assert(SemanticsMatcher.keyNotDefined(SemanticsProperties.LiveRegion))
    }

    @Test
    fun notificationsSwitchedOffShowTheWorstReadinessItemWithFix() = runComposeUiTest {
        val c =
            connected(
                ParentMonitorState(
                    readiness =
                        listOf(ReadinessIssue.NOTIFICATIONS_BLOCKED, ReadinessIssue.NEVER_TESTED)
                )
            )
        show { ParentMonitorScreen(c, {}) }
        onNodeWithTag("parent_banner_notifications_blocked")
            .assert(
                hasText(str(R.string.native_ui_banner_ready_notifications_title), substring = true)
            )
        onNodeWithTag("parent_banner_notifications_blocked_action").assertIsDisplayed()
        onNodeWithTag("parent_banner_never_tested").assertDoesNotExist()
    }

    @Test
    fun theLowVolumeHintShowsWhenNothingElseFails() = runComposeUiTest {
        val c = connected(ParentMonitorState(readiness = listOf(ReadinessIssue.ALARM_VOLUME_LOW)))
        show { ParentMonitorScreen(c, {}) }
        onNodeWithTag("parent_banner_alarm_volume_low")
            .assert(
                hasText(
                    str(R.string.native_ui_banner_ready_alarm_volume_low_title),
                    substring = true,
                )
            )
    }

    @Test
    fun vibrateOnlyBannerSaysNoSoundAndOffersTurnSoundOn() = runComposeUiTest {
        val c =
            connected(
                settings = SettingsState(alertStyle = AlertStyle.DISCREET, talkCoachSeen = true)
            )
        show { ParentMonitorScreen(c, {}) }
        onNodeWithTag("parent_banner_vibrate_only")
            .assert(hasText(str(R.string.native_ui_alert_style_vibrate_title), substring = true))
            .assert(hasText(str(R.string.native_ui_alert_style_body_no_sound), substring = true))
        onNodeWithTag("parent_banner_vibrate_only_action").performClick()
        waitForIdle()
        assertEquals(AlertStyle.SOUND, c.settingsFlow.value.alertStyle)
    }

    @Test
    fun withEscalationOffTheBannerSaysNoiseAlertsNeverMakeASound() = runComposeUiTest {
        val c =
            connected(
                settings =
                    SettingsState(
                        alertStyle = AlertStyle.DISCREET,
                        discreetEscalation = org.guardedsleep.app.ui.model.DiscreetEscalation.OFF,
                        talkCoachSeen = true,
                    )
            )
        show { ParentMonitorScreen(c, {}) }
        onNodeWithTag("parent_banner_vibrate_only")
            .assert(hasText(str(R.string.native_ui_alert_style_body_never), substring = true))
    }

    // ---- pause (3.6) ----------------------------------------------------------------------

    @Test
    fun pausedByMistakeUndoEndsThePause() = runComposeUiTest {
        val c = connected()
        show { ParentMonitorScreen(c, {}) }
        onNodeWithTag("parent_snooze").performClick()
        onNodeWithTag("sheet_snooze_10").performClick()
        onNodeWithTag("parent_pause_snackbar").assertIsDisplayed()
        onNodeWithTag("parent_banner_paused").assertIsDisplayed()
        onNodeWithTag("parent_pause_undo").performClick()
        waitForIdle()
        assertEquals(listOf("snooze:10", "cancelSnooze"), c.calls.filter { it.contains("nooze") })
        onNodeWithTag("parent_pause_snackbar").assertDoesNotExist()
        onNodeWithTag("parent_banner_paused").assertDoesNotExist()
    }

    @Test
    fun theUndoGoesAwayAfterEightSeconds() = runComposeUiTest {
        val c = connected()
        show { ParentMonitorScreen(c, {}) }
        onNodeWithTag("parent_snooze").performClick()
        onNodeWithTag("sheet_snooze_30").performClick()
        onNodeWithTag("parent_pause_snackbar").assertIsDisplayed()
        mainClock.advanceTimeBy(8_500)
        onNodeWithTag("parent_pause_snackbar").assertDoesNotExist()
        // The pause itself stays.
        assertTrue(c.calls.none { it == "cancelSnooze" })
    }

    @Test
    fun aPauseWhileANoiseEventRunsOffersNoUndo() = runComposeUiTest {
        val c =
            connected(
                ParentMonitorState(
                    noiseAlertActive = true,
                    noiseSinceWallMs = WALL - 5_000L,
                    level = 0.6f,
                ),
                SettingsState(alertStyle = AlertStyle.DISCREET, talkCoachSeen = true),
            )
        show { ParentMonitorScreen(c, {}) }
        onNodeWithTag("parent_snooze").performClick()
        onNodeWithTag("sheet_snooze_10").performClick()
        waitForIdle()
        onNodeWithTag("parent_pause_snackbar").assertDoesNotExist()
        assertTrue(c.calls.contains("snooze:10"))
    }

    @Test
    fun aPauseFromARunningVibrateOnlyAlertOffersNoUndoAndClosesTheAlert() = runComposeUiTest {
        var closed = false
        val c =
            connected(
                ParentMonitorState(noiseAlertActive = true, level = 0.8f),
                SettingsState(alertStyle = AlertStyle.DISCREET, talkCoachSeen = true),
            )
        show { NoiseAlertScreen(c) { closed = true } }
        onNodeWithTag("alert_snooze_10").performClick()
        assertTrue(closed)
        onNodeWithTag("parent_pause_snackbar").assertDoesNotExist()
    }

    @Test
    fun theOldStoredDiscreetValueRendersAsVibrateOnly() = runComposeUiTest {
        // The stored identifier is unchanged ("discreet"); only the copy says Vibrate only.
        val c =
            connected(
                settings =
                    SettingsState(alertStyle = AlertStyle.valueOf("DISCREET"), talkCoachSeen = true)
            )
        show { ParentMonitorScreen(c, {}) }
        onNodeWithTag("parent_banner_vibrate_only")
            .assert(hasText(str(R.string.native_ui_alert_style_vibrate_title), substring = true))
        assertEquals("Vibrate only", str(R.string.native_ui_alert_style_vibrate_title))
    }
}
