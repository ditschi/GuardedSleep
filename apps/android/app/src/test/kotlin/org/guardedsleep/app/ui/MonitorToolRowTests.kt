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
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.AlertChipSpec
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.common.ToolRow
import org.guardedsleep.app.ui.model.NightMode
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.SettingsState
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Assert.assertTrue
import org.junit.Test
import org.robolectric.RuntimeEnvironment

/** The monitor's tool row: the gear, the night control and the alert chip. */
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

    private fun toolRow(night: NightMode?, label: String = "Alerts: screen, vibration, sound") =
        @Composable {
            ToolRow(
                alert = AlertChipSpec(label, "$label. Change alert setting", "This session only", {}),
                night = night?.let { it to {} },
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
                        rowAt(scale, locale, toolRow(NightMode.ON))
                        val chip =
                            onNodeWithTag("alert_setting_chip")
                                .assertIsDisplayed()
                                .getUnclippedBoundsInRoot()
                        val night =
                            onNodeWithTag("tool_night")
                                .assertIsDisplayed()
                                .getUnclippedBoundsInRoot()
                        val gear =
                            onNodeWithTag("settings_gear")
                                .assertIsDisplayed()
                                .getUnclippedBoundsInRoot()
                        val msg = "$locale at $scale"
                        // Reading order is the traversal order: chip, night, settings.
                        assertTrue(msg, night.left < gear.left)
                        if (scale >= 1.5f) {
                            assertTrue("$msg: chip on row 1", chip.bottom <= night.top)
                            assertTrue("$msg: night and gear share row 2", night.top == gear.top)
                        } else {
                            assertTrue(
                                "$msg: one row",
                                // The chip carries a second line, so compare the row's centres.
                                (chip.top + chip.bottom) / 2 - (gear.top + gear.bottom) / 2 in
                                    (-8).dp..8.dp,
                            )
                            assertTrue(msg, chip.left < night.left)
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

    @Test
    fun theNightControlIsIconOnlyWhenOffAndAboveOnePointOneFive() = runComposeUiTest {
        show(toolRow(NightMode.OFF))
        onNodeWithTag("tool_night")
            .assertContentDescriptionContains(str(R.string.native_ui_tool_night_a11y_off))
        onNodeWithTag("tool_night").assert(hasText(str(R.string.native_ui_tool_night_on)).not())
    }

    @Test
    fun theNightControlShowsOnAndAutoAtNormalTextSize() {
        for ((state, label) in
            listOf(
                NightMode.ON to R.string.native_ui_tool_night_on,
                NightMode.AUTO to R.string.native_ui_tool_night_auto,
            )) {
            runComposeUiTest {
                show(toolRow(state))
                onNodeWithTag("tool_night").assert(hasText(str(label)))
            }
        }
        runComposeUiTest {
            try {
                rowAt(1.3f, "en", toolRow(NightMode.ON))
                onNodeWithTag("tool_night")
                    .assert(hasText(str(R.string.native_ui_tool_night_on)).not())
            } finally {
                RuntimeEnvironment.setFontScale(1f)
            }
        }
    }

    @Test
    fun theAlertChipShowsTheWholeSentenceAndSpeaksItWithTheAction() = runComposeUiTest {
        val label = "Alerts: screen, vibration, sound after 1 minute, and a long tail to wrap"
        show(toolRow(null, label))
        onNodeWithTag("alert_state_line").assert(hasText(label))
        onNodeWithTag("alert_setting_chip")
            .assertContentDescriptionContains("Change alert setting", substring = true)
    }
}
