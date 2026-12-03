@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.runComposeUiTest
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.common.StopMonitoringDialog
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Assert.assertEquals
import org.junit.Test
import org.robolectric.RuntimeEnvironment

/** `device-setup` "Stopping monitoring on the parent": two equal-weight buttons (task 6.9). */
class StopDialogButtonsTest : ShotBase() {
    private fun assertEqualButtons(fontScale: Float) {
        RuntimeEnvironment.setFontScale(fontScale)
        runComposeUiTest {
            setContent {
                CompositionLocalProvider(LocalUiEnv provides TestEnv) {
                    GuardedSleepTheme(Theme.DARK) {
                        StopMonitoringDialog(name = "Nursery", onConfirm = {}, onDismiss = {})
                    }
                }
            }
            val keep = onNodeWithTag("dialog_stop_cancel").fetchSemanticsNode().size
            val stop = onNodeWithTag("dialog_stop_confirm").fetchSemanticsNode().size
            assertEquals("button width at font scale $fontScale", keep.width, stop.width)
            assertEquals("button height at font scale $fontScale", keep.height, stop.height)
        }
    }

    @Test fun bothButtonsAreEquallySizedAtNormalFontScale() = assertEqualButtons(1f)

    @Test fun bothButtonsAreEquallySizedAtDoubleFontScale() = assertEqualButtons(2f)
}
