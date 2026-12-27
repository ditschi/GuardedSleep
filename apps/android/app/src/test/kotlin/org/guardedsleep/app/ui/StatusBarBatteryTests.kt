@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.assertContentDescriptionContains
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.runComposeUiTest
import org.guardedsleep.app.ui.common.BatteryReading
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.common.StatusBar
import org.guardedsleep.app.ui.common.StatusBarEnd
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * `fix-field-test-audio` group 7: the baby battery in the parent bar is a symbol before the
 * percent, with the bolt before the symbol while charging.
 */
class StatusBarBatteryTests : ShotBase() {
    private fun ComposeUiTest.bar(battery: BatteryReading?) = setContent {
        CompositionLocalProvider(LocalUiEnv provides TestEnv) {
            GuardedSleepTheme(Theme.DARK) {
                StatusBar(Connected, "Nursery", end = StatusBarEnd(battery))
            }
        }
    }

    private fun ComposeUiTest.part(tag: String): SemanticsNodeInteraction =
        onNodeWithTag(tag, useUnmergedTree = true)

    private fun left(n: SemanticsNodeInteraction) = n.fetchSemanticsNode().boundsInRoot.left

    // spec: connection-status/connected-with-battery
    @Test
    fun connectedShowsTheSymbolBeforeThePercent() = runComposeUiTest {
        bar(BatteryReading(55, charging = false))
        part("parent_bar_battery_icon").assertIsDisplayed()
        onNodeWithText("55%", useUnmergedTree = true).assertIsDisplayed()
        assertTrue(
            "the symbol sits before the percent",
            left(part("parent_bar_battery_icon")) <
                left(onNodeWithText("55%", useUnmergedTree = true)),
        )
        part("parent_bar_battery_bolt").assertDoesNotExist()
        onNodeWithTag("parent_bar_battery").assertContentDescriptionContains("55", substring = true)
    }

    // spec: connection-status/charging
    @Test
    fun chargingShowsTheBoltThenTheSymbolThenThePercent() = runComposeUiTest {
        bar(BatteryReading(80, charging = true))
        part("parent_bar_battery_bolt").assertIsDisplayed()
        part("parent_bar_battery_icon").assertIsDisplayed()
        assertTrue(
            "bolt, symbol, percent in that order",
            left(part("parent_bar_battery_bolt")) < left(part("parent_bar_battery_icon")) &&
                left(part("parent_bar_battery_icon")) <
                    left(onNodeWithText("80%", useUnmergedTree = true)),
        )
    }

    // spec: connection-status/battery-reading-unknown
    @Test
    fun noReadingShowsNothing() = runComposeUiTest {
        bar(null)
        part("parent_bar_battery").assertDoesNotExist()
        part("parent_bar_battery_icon").assertDoesNotExist()
        part("parent_bar_battery_bolt").assertDoesNotExist()
    }
}
