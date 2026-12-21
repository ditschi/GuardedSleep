@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.center
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.runComposeUiTest
import androidx.compose.ui.test.swipeUp
import androidx.compose.ui.text.AnnotatedString
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.model.AppState
import org.guardedsleep.app.ui.model.BabyMonitorState
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.ListenMode
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.SettingsState
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.BabyKioskScreen
import org.guardedsleep.app.ui.screens.ParentMonitorScreen
import org.guardedsleep.app.ui.screens.SettingsCallbacks
import org.guardedsleep.app.ui.screens.SettingsPage
import org.guardedsleep.app.ui.screens.SettingsScreen
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import org.robolectric.RuntimeEnvironment

class InteractionTests : ShotBase() {
    private val monitoring =
        AppState(role = Role.PARENT, onboardingDone = true, paired = true, monitoring = true)

    private fun ComposeUiTest.show(content: @Composable () -> Unit) = setContent {
        CompositionLocalProvider(LocalUiEnv provides TestEnv) {
            GuardedSleepTheme(Theme.DARK, content = content)
        }
    }

    private fun connectedController() =
        FakeAppController(app = monitoring, parent = ParentMonitorState(link = Connected))

    @Test
    fun aTapStartsListeningAndAnotherStopsIt() = runComposeUiTest {
        val c = connectedController()
        show { ParentMonitorScreen(c, {}) }
        onNodeWithTag("parent_listen").performClick()
        waitForIdle()
        assertEquals(ListenMode.ON, c.parentFlow.value.listen)
        onNodeWithTag("parent_listen").performClick()
        waitForIdle()
        assertEquals(ListenMode.OFF, c.parentFlow.value.listen)
        assertEquals(
            listOf("setListen:ON", "setListen:OFF"),
            c.calls.filter { it.startsWith("setListen") },
        )
    }

    @Test
    fun theListenBarSaysListeningAndTapToStopWhileOn() = runComposeUiTest {
        val c =
            FakeAppController(
                app = monitoring,
                parent = ParentMonitorState(link = Connected, listen = ListenMode.ON),
            )
        show { ParentMonitorScreen(c, {}) }
        onNodeWithTag("parent_listen")
            .assert(
                hasText(RuntimeEnvironment.getApplication().getString(R.string.native_ui_listen_on))
            )
            .assert(
                SemanticsMatcher.expectValue(
                    SemanticsProperties.StateDescription,
                    RuntimeEnvironment.getApplication()
                        .getString(R.string.native_ui_listen_state_on),
                )
            )
    }

    @Test
    fun holdingTheListenBarDoesNothingMoreThanATap() = runComposeUiTest {
        // No hold and no slide any more: a long press is just a press.
        val c = connectedController()
        show { ParentMonitorScreen(c, {}) }
        onNodeWithTag("parent_listen").performTouchInput {
            down(center)
            advanceEventTime(600)
            moveBy(Offset(0f, -400f))
            up()
        }
        waitForIdle()
        assertTrue(c.calls.none { it == "setListen:HOLD" })
    }

    @Test
    fun listenIsDisabledWhileDisconnected() = runComposeUiTest {
        val c = disconnectedParent(monitoring)
        show { ParentMonitorScreen(c, {}) }
        onNodeWithTag("parent_listen").assertIsNotEnabled()
    }

    private fun ComposeUiTest.showLockedKiosk(): FakeAppController {
        val c =
            FakeAppController(
                app = monitoring.copy(role = Role.BABY),
                baby = BabyMonitorState(link = Connected, kioskLocked = true),
            )
        show { BabyKioskScreen(c) }
        return c
    }

    @Test
    fun holdAndSlideUnlocksKiosk() = runComposeUiTest {
        val c = showLockedKiosk()
        onNodeWithTag("baby_kiosk").performTouchInput { down(Offset(center.x, height - 100f)) }
        mainClock.advanceTimeBy(700)
        onNodeWithTag("baby_kiosk").performTouchInput { moveBy(Offset(0f, -600f)) }
        onNodeWithTag("baby_kiosk").performTouchInput { up() }
        waitForIdle()
        assertTrue(c.calls.contains("setKioskLocked:false"))
    }

    @Test
    fun quickSwipeDoesNotUnlockKiosk() = runComposeUiTest {
        val c = showLockedKiosk()
        onNodeWithTag("baby_kiosk").performTouchInput { swipeUp() }
        waitForIdle()
        assertFalse(c.calls.contains("setKioskLocked:false"))
    }

    @Test
    fun pauseTileCallsController() = runComposeUiTest {
        val c = connectedController()
        show { ParentMonitorScreen(c, {}) }
        onNodeWithTag("alert_pause_button").performClick()
        assertTrue(c.calls.contains("startPause"))
        onNodeWithTag("quiet_extend_button").performClick()
        assertTrue(c.calls.contains("extendPause"))
        // spec: parent-alerts/a-tap-on-the-quiet-chip-ends-quiet
        onNodeWithTag("quiet_chip").performClick()
        assertTrue(c.calls.contains("endPause"))
    }

    @Test
    fun stopMonitoringIsOnTheMonitorAndNeedsConfirmation() = runComposeUiTest {
        val c = connectedController()
        show { ParentMonitorScreen(c, {}) }
        // One entry: on the monitor, none in the More sheet.
        onNodeWithTag("parent_overflow").performClick()
        onNode(hasTestTag("parent_stop") and hasAnyAncestor(hasTestTag("sheet_more")))
            .assertDoesNotExist()
        onNodeWithTag("sheet_close").performClick()
        onNodeWithTag("parent_stop").performClick()
        assertFalse(c.calls.contains("stopMonitoring"))
        onNodeWithTag("dialog_stop_cancel").performClick()
        assertFalse(c.calls.contains("stopMonitoring"))
        onNodeWithTag("parent_stop").performClick()
        onNodeWithTag("dialog_stop_confirm").performClick()
        assertTrue(c.calls.contains("stopMonitoring"))
    }

    @Test
    fun acknowledgeButtonCallsController() = runComposeUiTest {
        val c =
            FakeAppController(
                app = monitoring,
                parent = ParentMonitorState(link = link(LinkPhase.RECONNECTING, 2, 95_000)),
            )
        show { LinkAlarmScreen(c, {}) }
        onNodeWithTag("link_alarm_ack").performClick()
        assertEquals(listOf("acknowledgeAlarm"), c.calls)
    }

    @Test
    fun acknowledgeOnMonitorScreenDuringLevel2() = runComposeUiTest {
        val c =
            FakeAppController(
                app = monitoring,
                parent = ParentMonitorState(link = link(LinkPhase.RECONNECTING, 2, 95_000)),
            )
        show { ParentMonitorScreen(c, {}) }
        onNodeWithTag("parent_ack").performClick()
        assertTrue(c.calls.contains("acknowledgeAlarm"))
    }

    @Test
    fun theAlertSettingChipOpensTheAlertSetting() = runComposeUiTest {
        val c = connectedController()
        show { ParentMonitorScreen(c, {}) }
        onNodeWithTag("alert_setting_chip").performClick()
        onNodeWithTag("alert_setting_sheet").assertIsDisplayed()
    }

    @Test
    fun pairingTextIsHiddenUntilRequested() = runComposeUiTest {
        val exp = ELAPSED + 200_000
        val c =
            FakeAppController(
                app = monitoring.copy(role = Role.BABY, monitoring = false),
                pairing =
                    org.guardedsleep.app.ui.model.PairingState(
                        org.guardedsleep.app.ui.model.PairingPhase.SHOWING_CODE,
                        "guardedsleep://secret",
                        exp,
                    ),
            )
        show { org.guardedsleep.app.ui.screens.PairBabyScreen(c) }
        onNodeWithTag("baby_pair_code_text").assertDoesNotExist()
        onNodeWithTag("baby_pair_show_text").performClick()
        onNodeWithTag("baby_pair_code_text").assertIsDisplayed()
    }

    @Test
    fun expiredCodeHidesCopyAndBrightness() = runComposeUiTest {
        val c =
            FakeAppController(
                app = monitoring.copy(role = Role.BABY, monitoring = false),
                pairing =
                    org.guardedsleep.app.ui.model.PairingState(
                        org.guardedsleep.app.ui.model.PairingPhase.EXPIRED,
                        "guardedsleep://secret",
                        ELAPSED - 1,
                    ),
            )
        show { org.guardedsleep.app.ui.screens.PairBabyScreen(c) }
        onNodeWithTag("baby_pair_copy").assertDoesNotExist()
        onNodeWithTag("baby_pair_brighter").assertDoesNotExist()
        onNodeWithTag("baby_pair_new_code").assertIsDisplayed()
    }

    private fun ComposeUiTest.showJoiner(
        view: org.guardedsleep.app.ui.screens.PairParentView,
        onCancel: () -> Unit = {},
    ) = show {
        CompositionLocalProvider(
            org.guardedsleep.app.ui.screens.LocalScannerView provides { _, _ -> }
        ) {
            org.guardedsleep.app.ui.screens.ParentPairContent(
                view,
                org.guardedsleep.app.ui.screens.PasteField(
                    "",
                    {},
                    androidx.compose.runtime.remember { FocusRequester() },
                ),
                org.guardedsleep.app.ui.screens.PairParentActions({}, {}, {}, {}, onCancel),
            )
        }
    }

    // spec: parent-invite/check-code-at-scan-time
    @Test
    fun theJoiningParentShowsItsCheckCodeWhileConnecting() = runComposeUiTest {
        val code = org.guardedsleep.app.ui.screens.ShownCheckCode("4821")
        showJoiner(
            org.guardedsleep.app.ui.screens.PairParentView(
                org.guardedsleep.app.ui.model.PairingPhase.CONNECTING,
                null,
                true,
                code,
            )
        )
        onNodeWithTag("parent_pair_check_code").assertIsDisplayed()
        onNodeWithText("Check code: 4821").assertIsDisplayed()
    }

    // spec: pairing/single-use
    @Test
    fun aDeclinedJoinerSeesNotAcceptedWithOk() = runComposeUiTest {
        var done = false
        showJoiner(
            org.guardedsleep.app.ui.screens.PairParentView(
                org.guardedsleep.app.ui.model.PairingPhase.FAILED,
                org.guardedsleep.app.ui.model.PairingError.NOT_ACCEPTED,
                true,
            ),
            onCancel = { done = true },
        )
        onNodeWithTag("parent_pair_error").assertIsDisplayed()
        onNodeWithTag("parent_pair_not_accepted_ok").performClick()
        assertEquals(true, done)
    }

    // spec: parent-invite/no-answer-failure
    @Test
    fun tryAgainIsOfferedOnlyWhileRetriesAreLeft() = runComposeUiTest {
        val unreachable = org.guardedsleep.app.ui.model.PairingError.UNREACHABLE
        val failed = org.guardedsleep.app.ui.model.PairingPhase.FAILED
        showJoiner(
            org.guardedsleep.app.ui.screens.PairParentView(
                failed,
                unreachable,
                true,
                retriesLeft = false,
            )
        )
        onNodeWithTag("parent_pair_retry").assertDoesNotExist()
        onNodeWithTag("parent_pair_retries_used").assertIsDisplayed()
    }

    @Test
    fun noRecordedClockLeak() {
        assertEquals(1_000_000L, ELAPSED)
    }

    private fun advancedSettings() =
        FakeAppController(
            app = monitoring,
            settings = SettingsState(advancedEnabled = true),
        )

    @Test
    fun turnCredentialsErrorIsShownForUserNameWithoutPassword() = runComposeUiTest {
        val c = advancedSettings()
        show {
            SettingsScreen(c, SettingsCallbacks({}, {}, {}), initialPage = SettingsPage.ADVANCED)
        }
        onNodeWithTag("settings_turn").performScrollTo().performTextInput("turn:h:3478")
        onNodeWithTag("settings_turn_user").performScrollTo().performTextInput("user")
        onNodeWithTag("settings_turn_save").performScrollTo().performClick()
        waitForIdle()
        onNodeWithText("both user name and password", substring = true).assertIsDisplayed()
        assertEquals(null, c.settingsFlow.value.turnUrl)
    }

    @Test
    fun savedPasswordLeavesTheFieldEmptyWithAHint() = runComposeUiTest {
        val c = advancedSettings()
        show {
            SettingsScreen(c, SettingsCallbacks({}, {}, {}), initialPage = SettingsPage.ADVANCED)
        }
        onNodeWithTag("settings_turn_remove").assertDoesNotExist()
        onNodeWithTag("settings_turn").performScrollTo().performTextInput("turn:h:3478")
        onNodeWithTag("settings_turn_user").performScrollTo().performTextInput("user")
        onNodeWithTag("settings_turn_pass").performScrollTo().performTextInput("pw")
        onNodeWithTag("settings_turn_save").performScrollTo().performClick()
        waitForIdle()
        assertTrue(c.settingsFlow.value.turnPasswordSaved)
        onNodeWithTag("settings_turn_pass")
            .assert(
                SemanticsMatcher.expectValue(SemanticsProperties.EditableText, AnnotatedString(""))
            )
        onNodeWithText("Password saved", substring = true).assertIsDisplayed()
        onNodeWithTag("settings_turn_remove").performScrollTo().performClick()
        waitForIdle()
        assertFalse(c.settingsFlow.value.turnPasswordSaved)
        onNodeWithTag("settings_turn_remove").assertDoesNotExist()
    }
}
