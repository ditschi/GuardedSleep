@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.runComposeUiTest
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.model.BabyMonitorState
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.BabyKioskScreen
import org.guardedsleep.app.ui.screens.BabyMonitorScreen
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Assert.assertNotEquals
import org.junit.Test
import org.robolectric.RuntimeEnvironment

/** `link-supervision` "Baby waits after a parent stop": the words under the stopped line (6.10). */
class BabyParentStoppedTest : ShotBase() {
    private val stopped = BabyMonitorState(link = link(LinkPhase.PEER_STOPPED, 0, 4_000))

    /** The text of `native.ui.baby.status.parentStoppedWaiting`; the key must exist first. */
    private fun waitingText(): String {
        val app = RuntimeEnvironment.getApplication()
        val id =
            app.resources.getIdentifier(
                "native_ui_baby_status_parent_stopped_waiting",
                "string",
                app.packageName,
            )
        assertNotEquals("the key native.ui.baby.status.parentStoppedWaiting exists", 0, id)
        return app.getString(id)
    }

    @Test
    fun theUnlockedBabyScreenSaysItKeepsListening() = runComposeUiTest {
        val text = waitingText()
        setContent {
            CompositionLocalProvider(LocalUiEnv provides TestEnv) {
                GuardedSleepTheme(Theme.DARK, forceDark = true) {
                    BabyMonitorScreen(
                        FakeAppController(app = BabyApp, baby = stopped),
                        onSettings = {},
                    )
                }
            }
        }
        onNodeWithText(text).assertIsDisplayed()
    }

    @Test
    fun theTouchWokenKioskSaysItKeepsListening() = runComposeUiTest {
        val text = waitingText()
        showKiosk()
        onNodeWithTag("baby_kiosk").performTouchInput {
            down(center)
            up()
        }
        waitForIdle()
        onNodeWithText(text).assertIsDisplayed()
    }

    private fun ComposeUiTest.showKiosk() = setContent {
        CompositionLocalProvider(LocalUiEnv provides TestEnv) {
            GuardedSleepTheme(Theme.DARK, forceDark = true) {
                BabyKioskScreen(
                    FakeAppController(
                        app = BabyApp.copy(role = Role.BABY),
                        baby = stopped.copy(kioskLocked = true),
                    )
                )
            }
        }
    }
}
