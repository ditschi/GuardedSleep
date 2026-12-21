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
import androidx.compose.ui.test.runComposeUiTest
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.ui.common.AlertChipSpec
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.common.ToolRow
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.SettingsState
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Assert.assertTrue
import org.junit.Test
import org.robolectric.RuntimeEnvironment

/** The monitor's tool row: the alert chip and the gear (night mode lives in Settings only). */
class MonitorToolRowTests : ShotBase() {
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

    // ---- tool row (3.3) -------------------------------------------------------------------

    private fun toolRow(label: String = "Alerts: screen, vibration, sound") =
        @Composable {
            ToolRow(
                alert = AlertChipSpec(label, "$label. Change alert setting", {}),
                onSettings = {},
            )
        }

    private fun ComposeUiTest.rowAt(
        fontScale: Float,
        locale: String,
        content: @Composable () -> Unit,
    ) {
        RuntimeEnvironment.setQualifiers("+$locale")
        RuntimeEnvironment.setFontScale(fontScale)
        show(content)
    }

    @Test
    fun theToolRowKeepsTheGearAndOrdersTheControls() {
        for (locale in listOf("en", "de")) {
            for (scale in listOf(1.0f, 1.3f, 2.0f)) {
                runComposeUiTest {
                    try {
                        rowAt(scale, locale, toolRow())
                        val chip =
                            onNodeWithTag("alert_setting_chip")
                                .assertIsDisplayed()
                                .getUnclippedBoundsInRoot()
                        onNodeWithTag("tool_night").assertDoesNotExist()
                        val gear =
                            onNodeWithTag("settings_gear")
                                .assertIsDisplayed()
                                .getUnclippedBoundsInRoot()
                        val msg = "$locale at $scale"
                        if (scale >= 1.5f) {
                            assertTrue("$msg: chip on row 1", chip.bottom <= gear.top)
                        } else {
                            assertTrue(
                                "$msg: one row",
                                // The chip carries a second line, so compare the row's centres.
                                (chip.top + chip.bottom) / 2 - (gear.top + gear.bottom) / 2 in
                                    (-8).dp..8.dp,
                            )
                            assertTrue(msg, chip.left < gear.left)
                        }
                        assertTrue("$msg: gear is 48 dp", gear.right - gear.left >= 48.dp)
                    } finally {
                        RuntimeEnvironment.setQualifiers("+en")
                        RuntimeEnvironment.setFontScale(1f)
                    }
                }
            }
        }
    }

    // spec: ui-appearance/monitor-without-the-choice
    @Test
    fun theToolRowHasNoNightControl() = runComposeUiTest {
        show(toolRow())
        onNodeWithTag("tool_night").assertDoesNotExist()
        onNodeWithTag("settings_gear").assertIsDisplayed()
    }

    @Test
    fun theAlertChipShowsTheWholeSentenceAndSpeaksItWithTheAction() = runComposeUiTest {
        val label = "Alerts: screen, vibration, sound after 1 minute, and a long tail to wrap"
        show(toolRow(label))
        onNodeWithTag("alert_state_line").assert(hasText(label))
        onNodeWithTag("alert_setting_chip")
            .assertContentDescriptionContains("Change alert setting", substring = true)
    }
}
