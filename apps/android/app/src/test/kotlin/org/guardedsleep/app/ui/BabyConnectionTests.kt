@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertTextContains
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.runComposeUiTest
import org.guardedsleep.app.ui.common.LocalOverKeyguard
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.model.BabyMonitorState
import org.guardedsleep.app.ui.model.CauseHint
import org.guardedsleep.app.ui.model.ConnectedNames
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.LinkUi
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.BabyMonitorScreen
import org.guardedsleep.app.ui.screens.HomeScreen
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * `alpha-connection-model` 5.3, baby side (web reference: `baby_connected_to`,
 * `baby_not_my_device`, `baby_security_warning`) and the parent's forget note.
 */
class BabyConnectionTests : ShotBase() {
    private fun ComposeUiTest.show(c: FakeAppController) = setContent {
        CompositionLocalProvider(LocalUiEnv provides TestEnv) {
            GuardedSleepTheme(Theme.DARK, forceDark = true) {
                BabyMonitorScreen(c, onSettings = {})
            }
        }
    }

    // spec: parent-invite/removed-at-the-cot
    // spec: pairing/someone-else-paired-first
    @Test
    fun theBabyNamesTheParentAndNotMyDeviceForgetsThePairingAfterConfirmation() = runComposeUiTest {
        val c =
            FakeAppController(
                app = BabyApp,
                baby =
                    BabyMonitorState(
                        link = Connected,
                        parentName = "Lena",
                        connectedNames = ConnectedNames(listOf("Lena")),
                    ),
            )
        show(c)
        onNodeWithTag("baby_connected_to").performScrollTo().assertIsDisplayed()
        onNodeWithTag("baby_not_my_device").performScrollTo().performClick()
        onNodeWithTag("dialog_forget").assertIsDisplayed()
        onNodeWithTag("dialog_forget_cancel").performClick()
        assertTrue("nothing forgotten on cancel", "forgetPairing" !in c.calls)
        onNodeWithTag("baby_not_my_device").performScrollTo().performClick()
        onNodeWithTag("dialog_forget_confirm").performClick()
        assertEquals("forgetPairing", c.calls.last())
    }

    // spec: pairing/nobody-connected
    @Test
    fun theLineSaysNobodyIsConnectedWithoutAParent() = runComposeUiTest {
        show(FakeAppController(app = BabyApp, baby = BabyMonitorState(link = Connected)))
        onNodeWithTag("baby_connected_to")
            .performScrollTo()
            .assertTextEquals("No parent device is connected")
        onNodeWithTag("baby_not_my_device").assertDoesNotExist()
    }

    // spec: pairing/every-connected-name
    @Test
    fun theLineNamesEveryConnectedParentDeviceInOrder() = runComposeUiTest {
        val names = ConnectedNames(listOf("Mum's phone", "Dad's phone"))
        val c =
            FakeAppController(
                app = BabyApp,
                baby = BabyMonitorState(link = Connected, connectedNames = names),
            )
        show(c)
        onNodeWithTag("baby_connected_to")
            .performScrollTo()
            .assertTextEquals("Connected: Mum's phone, Dad's phone")
        c.babyFlow.value =
            BabyMonitorState(
                link = Connected,
                connectedNames = ConnectedNames(listOf("Mum's phone")),
            )
        onNodeWithTag("baby_connected_to").assertTextEquals("Connected: Mum's phone")
    }

    // spec: pairing/no-names-over-the-lock-screen-failure-guard
    @Test
    fun overTheLockScreenTheLineIsTheCountOnly() = runComposeUiTest {
        val names = ConnectedNames(listOf("Mum's phone", "Dad's phone"))
        setContent {
            CompositionLocalProvider(
                LocalUiEnv provides TestEnv,
                LocalOverKeyguard provides true,
            ) {
                GuardedSleepTheme(Theme.DARK, forceDark = true) {
                    BabyMonitorScreen(
                        FakeAppController(
                            app = BabyApp,
                            baby = BabyMonitorState(link = Connected, connectedNames = names),
                        ),
                        onSettings = {},
                    )
                }
            }
        }
        onNodeWithTag("baby_connected_to").performScrollTo().assertTextEquals("2 parents connected")
    }

    // spec: pairing/refused-parent
    @Test
    fun theSecurityWarningShowsForARefusedParentOnly() = runComposeUiTest {
        val c = FakeAppController(app = BabyApp, baby = BabyMonitorState(link = Connected))
        show(c)
        onNodeWithTag("baby_security_warning").assertDoesNotExist()
        c.babyFlow.value = BabyMonitorState(link = Connected, securityWarning = true)
        onNodeWithTag("baby_security_warning").performScrollTo().assertIsDisplayed()
    }

    @Test
    fun forgettingOnTheParentSaysTheBabyStaysPaired() = runComposeUiTest {
        setContent {
            CompositionLocalProvider(LocalUiEnv provides TestEnv) {
                GuardedSleepTheme(Theme.DARK, forceDark = true) {
                    HomeScreen(FakeAppController(app = bothRolesConnectionsApp), {})
                }
            }
        }
        onNodeWithTag("connection_forget_button_parent_1").performScrollTo().performClick()
        onNodeWithTag("dialog_forget_body")
            .assertTextContains("forget it there too", substring = true)
        onNodeWithTag("dialog_forget_cancel").performClick()
        onNodeWithTag("connection_forget_button_baby_1").performScrollTo().performClick()
        onNodeWithTag("dialog_forget_body").assertTextContains("show a new code", substring = true)
        assertTrue(
            "baby-side body has no parent-side note",
            onAllNodesWithText("forget it there too", substring = true)
                .fetchSemanticsNodes()
                .isEmpty(),
        )
    }

    @Test
    fun anOversizedConnectionMessageShowsAVisibleStatusOnTheBaby() = runComposeUiTest {
        val link =
            LinkUi(phase = LinkPhase.CONNECTING, level = 1, causeHint = CauseHint.SIGNAL_TOO_LARGE)
        show(FakeAppController(app = BabyApp, baby = BabyMonitorState(link = link)))
        onNodeWithTag("baby_status").assertTextContains("too large", substring = true)
    }
}
