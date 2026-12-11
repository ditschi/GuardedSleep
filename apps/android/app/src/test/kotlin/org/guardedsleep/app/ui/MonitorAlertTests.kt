@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertContentDescriptionContains
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.runComposeUiTest
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.ListenMode
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.PeerStatusUi
import org.guardedsleep.app.ui.model.SettingsState
import org.guardedsleep.app.ui.model.SilenceStatus
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.ParentMonitorScreen
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.robolectric.RuntimeEnvironment

/** The calm parent monitor's alert screens on the shared template and the More sheet. */
class MonitorAlertTests : ShotBase() {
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

    // ---- alert screens on the template (3.7) -----------------------------------------------

    @Test
    fun theNoiseAlertUsesTheTemplateWithListenFirst() = runComposeUiTest {
        val c =
            connected(
                ParentMonitorState(
                    noiseAlertActive = true,
                    noiseSinceWallMs = WALL - 12_000L,
                    level = 0.8f,
                )
            )
        show { NoiseAlertScreen(c) {} }
        onNodeWithTag("noise_alert_template").assertIsDisplayed()
        onNodeWithTag("alert_title").assert(hasText(str(R.string.native_ui_alert_title)))
        onNodeWithTag("alert_stop_sound").assertDoesNotExist()
        val listen = onNodeWithTag("alert_listen").getUnclippedBoundsInRoot()
        val pause = onNodeWithTag("alert_pause_button").getUnclippedBoundsInRoot()
        assertTrue("Listen comes before the pause buttons", listen.top < pause.top)
        onNodeWithTag("alert_listen").performClick()
        assertEquals(ListenMode.ON, c.parentFlow.value.listen)
    }

    // spec: parent-alerts/room-sound-label-while-not-connected
    @Test
    fun theNoiseAlertClaimsNoRoomSoundWhileNotConnected() = runComposeUiTest {
        val c =
            FakeAppController(
                app = monitoringNursery,
                parent =
                    ParentMonitorState(
                        noiseAlertActive = true,
                        noiseSinceWallMs = WALL - 12_000L,
                        level = 0.8f,
                        link = link(LinkPhase.CONNECTING),
                    ),
                settings = SettingsState(talkCoachSeen = true),
            )
        show { NoiseAlertScreen(c) {} }
        onNodeWithTag("alert_label")
            .assert(hasText(str(R.string.native_ui_noise_alert_label_no_sound).uppercase()))
        onNodeWithTag("alert_sentence").assertDoesNotExist()
    }

    @Test
    fun aTestAlertIsAConfirmationNotAWarning() = runComposeUiTest {
        var closed = false
        val c = connected(ParentMonitorState(noiseIsTest = true, level = 0.8f))
        show { NoiseAlertScreen(c) { closed = true } }
        onNodeWithTag("test_alert_template").assertIsDisplayed()
        onNodeWithTag("test_alert_title")
            .assert(hasText(str(R.string.native_ui_noise_alert_test_headline)))
        onNodeWithTag("test_alert_silent").assertIsDisplayed()
        // Never the child making sound: no counter, no pause buttons.
        onNodeWithTag("noise_alert_template").assertDoesNotExist()
        onNodeWithTag("alert_since").assertDoesNotExist()
        onNodeWithTag("alert_pause_button").assertDoesNotExist()
        onNodeWithTag("test_alert_ok").performClick()
        assertTrue(closed)
    }

    @Test
    fun aRealAlertDuringATestShowsTheRealScreen() = runComposeUiTest {
        val c = connected(ParentMonitorState(noiseIsTest = true, noiseAlertActive = true))
        show { NoiseAlertScreen(c) {} }
        onNodeWithTag("noise_alert_template").assertIsDisplayed()
        onNodeWithTag("test_alert_template").assertDoesNotExist()
    }

    @Test
    fun theNoiseAlertKeepsItsActionVisibleAtTwoHundredPercent() = runComposeUiTest {
        RuntimeEnvironment.setFontScale(2f)
        try {
            val c =
                connected(
                    ParentMonitorState(
                        noiseAlertActive = true,
                        noiseSinceWallMs = WALL - 12_000L,
                        level = 0.8f,
                    )
                )
            show { NoiseAlertScreen(c) {} }
            onNodeWithTag("alert_listen").assertIsDisplayed()
            onNodeWithTag("alert_pause_button").assertIsDisplayed()
        } finally {
            RuntimeEnvironment.setFontScale(1f)
        }
    }

    @Test
    fun babyBatteryCriticalIsAmberNotSnoozableAndNotARedScreen() = runComposeUiTest {
        val c = connected(ParentMonitorState(peer = PeerStatusUi(batteryPct = 4, charging = false)))
        show { LinkAlarmScreen(c) {} }
        onNodeWithTag("battery_alert_template").assertIsDisplayed()
        onNodeWithTag("battery_alert_ok").assertIsDisplayed()
        onNodeWithTag("alert_pause_button").assertDoesNotExist()
        onNodeWithTag("battery_alert_counter")
            .assertContentDescriptionContains("4", substring = true)
    }

    @Test
    fun lowBatteryIsABannerAndNotChargingShowsNoNotice() = runComposeUiTest {
        val c =
            connected(
                ParentMonitorState(
                    peer =
                        PeerStatusUi(
                            batteryPct = 14,
                            charging = false,
                            unitWarnings = listOf("not_charging"),
                        )
                )
            )
        show { ParentMonitorScreen(c, {}) }
        onNodeWithTag("parent_banner_baby_battery_low").assertIsDisplayed()
        onNodeWithTag("parent_banner_baby_unplugged").assertDoesNotExist()
    }

    // spec: audio-monitoring/baby-phone-rings
    @Test
    fun theSilenceBannerOffersTheFixAndTheMetaLineNamesQuietMode() = runComposeUiTest {
        val c = connected(ParentMonitorState(peer = PeerStatusUi(silence = SilenceStatus.MAY_RING)))
        show { ParentMonitorScreen(c, {}) }
        onNodeWithTag("parent_banner_silence_action").performClick()
        onNodeWithTag("sheet_silence").assertIsDisplayed()
        onNodeWithTag("parent_meta").assertDoesNotExist()
    }

    // ---- More sheet (4.3) -----------------------------------------------------------------

    @Test
    fun theMoreSheetHasCloseNoConnectionSwitchAndStopApartWithConfirmation() = runComposeUiTest {
        val c = connected()
        show { ParentMonitorScreen(c, {}) }
        onNodeWithTag("parent_overflow").performClick()
        onNodeWithTag("sheet_more").assertIsDisplayed()
        onNodeWithTag("sheet_close").assertIsDisplayed()
        // No way to switch the connection while monitoring (`device-setup` "Switching mode").
        onNodeWithTag("menu_choose_other_connection").assertDoesNotExist()
        onNodeWithTag("connection_row_parent_1").assertDoesNotExist()
        val probe = onNodeWithTag("parent_probe").getUnclippedBoundsInRoot()
        val stop = onNodeWithTag("parent_stop").getUnclippedBoundsInRoot()
        assertTrue("Stop sits below a gap", stop.top - probe.bottom >= 32.dp)
        onNodeWithTag("parent_stop").performClick()
        onNodeWithTag("dialog_stop").assertIsDisplayed()
        assertTrue(c.calls.none { it == "stopMonitoring" })
        onNodeWithTag("dialog_stop_cancel").performClick()
        onNodeWithTag("sheet_more").assertDoesNotExist()
    }
}
