@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui.theme

import androidx.activity.ComponentActivity
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.runAndroidComposeUiTest
import androidx.core.view.WindowInsetsControllerCompat
import org.guardedsleep.app.ui.common.ScreenRoot
import org.guardedsleep.app.ui.model.Theme
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/** System bar icons are dark only where the surface behind the bars is light. */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class SystemBarsTest {
    @Test
    fun onlyTheCalmDayBackgroundTakesDarkIcons() {
        assertTrue(darkSystemBarIcons(AppScheme.DAY.colorScheme().background))
        val dark =
            listOf(
                AppScheme.DUSK.colorScheme().background,
                AppScheme.EMBER.colorScheme().background,
                SafetyColors.linkWarning.background,
                SafetyColors.noise.background,
                SafetyColors.noConnection.background,
                SafetyColors.loudAlarm.background,
                SafetyColors.batteryCritical.background,
            )
        for (c in dark) assertFalse("$c", darkSystemBarIcons(c))
    }

    @Test
    fun theWindowFollowsTheScreenBehindTheBars() =
        runAndroidComposeUiTest<ComponentActivity> {
            var warned by mutableStateOf(false)
            var scheme by mutableStateOf(AppScheme.DAY)
            setContent {
                GuardedSleepTheme(Theme.LIGHT, scheme = scheme) {
                    LinkWarningTheme(warned) { ScreenRoot("screen") {} }
                }
            }
            fun expectDarkIcons(expected: Boolean, case: String) {
                waitForIdle()
                runOnIdle {
                    val window = activity!!.window
                    val bars = WindowInsetsControllerCompat(window, window.decorView)
                    assertEquals("$case status", expected, bars.isAppearanceLightStatusBars)
                    assertEquals("$case nav", expected, bars.isAppearanceLightNavigationBars)
                }
            }
            expectDarkIcons(true, "Day")
            warned = true
            expectDarkIcons(false, "level-1 tint")
            warned = false
            expectDarkIcons(true, "tint ended")
            scheme = AppScheme.EMBER
            expectDarkIcons(false, "night")
            scheme = AppScheme.DUSK
            expectDarkIcons(false, "Dusk")
        }
}
