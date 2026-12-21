@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.runComposeUiTest
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.model.BabyMonitorState
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.BabyMonitorScreen
import org.guardedsleep.app.ui.screens.ParentMonitorScreen
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Assert.assertTrue
import org.junit.Test

/** `device-setup` "One Stop entry on each monitor": Stop is on the monitor and asks first. */
class StopEntryTests : ShotBase() {
    // spec: device-setup/one-stop-entry-on-each-monitor
    @Test
    fun theParentMonitorShowsOneStopButtonThatAsksFirst() = runComposeUiTest {
        val c = connectedParent()
        setContent {
            CompositionLocalProvider(LocalUiEnv provides TestEnv) {
                GuardedSleepTheme(Theme.DARK) { ParentMonitorScreen(c, {}) }
            }
        }
        onNodeWithTag("parent_stop").assertIsDisplayed().performClick()
        onNodeWithTag("dialog_stop").assertIsDisplayed()
        assertTrue(c.calls.none { it == "stopMonitoring" })
        onNodeWithTag("dialog_stop_confirm").performClick()
        assertTrue(c.calls.contains("stopMonitoring"))
    }

    // spec: device-setup/one-stop-entry-on-each-monitor
    @Test
    fun theBabyMonitorShowsItsStopButtonWithoutScrollingAndAsksFirst() = runComposeUiTest {
        val c =
            FakeAppController(
                app = BabyApp,
                baby = BabyMonitorState(link = link(LinkPhase.CONNECTED, 0, 0)),
            )
        setContent {
            CompositionLocalProvider(LocalUiEnv provides TestEnv) {
                GuardedSleepTheme(Theme.DARK, forceDark = true) {
                    BabyMonitorScreen(c, onSettings = {})
                }
            }
        }
        onNodeWithTag("baby_stop").assertIsDisplayed().performClick()
        onNodeWithTag("dialog_stop").assertIsDisplayed()
        assertTrue(c.calls.none { it == "stopMonitoring" })
    }
}
