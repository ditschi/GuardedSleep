@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.runComposeUiTest
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.PauseUi
import org.guardedsleep.app.ui.model.SettingsState
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.ParentMonitorScreen
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * The parent monitor while Quiet runs (`one-quiet-rule`, `parent-alerts`): one chip ends Quiet, one
 * button extends it, there is no Undo and no duration choice, and the copy says Quiet. The state is
 * the contract's [PauseUi]; the UI only renders it. Nodes are selected by test id.
 */
class QuietMonitorTests : ShotBase() {
    private val settings = SettingsState(talkCoachSeen = true)

    // Wall clock of the test env is 02:14 UTC: Quiet that ends 86 minutes later ends at 03:40.
    private val minute = 60_000L
    private val at0340 = WALL + 86 * minute

    private fun ComposeUiTest.show(content: @Composable () -> Unit) = setContent {
        CompositionLocalProvider(LocalUiEnv provides TestEnv) {
            GuardedSleepTheme(Theme.DARK, content = content)
        }
    }

    private fun text(c: ComposeUiTest, tag: String): String =
        c.onNodeWithTag(tag)
            .fetchSemanticsNode()
            .config
            .getOrNull(SemanticsProperties.Text)
            .orEmpty()
            .joinToString("") { it.text }

    /** The monitor of a connected parent with Quiet running until 3:40, shown. */
    private fun ComposeUiTest.showQuietMonitor() =
        connectedMonitor(ParentMonitorState(pause = PauseUi(untilWallMs = at0340)), settings).also {
            show { ParentMonitorScreen(it, {}) }
        }

    private fun ComposeUiTest.count(tag: String) =
        onAllNodes(hasTestTag(tag)).fetchSemanticsNodes().size

    // spec: parent-alerts/a-tap-on-the-quiet-chip-ends-quiet
    @Test
    fun aTapOnTheQuietChipEndsQuietAtOnce() = runComposeUiTest {
        val c = showQuietMonitor()
        onNodeWithTag("quiet_chip").performClick()
        waitForIdle()
        assertTrue("the chip ends Quiet: ${c.calls}", "endPause" in c.calls)
        assertEquals(null, c.parentFlow.value.pause)
    }

    // spec: parent-alerts/quiet-during-a-running-alert
    @Test
    fun theStatusLineNamesTheEndAndTheBannerStatesTheRuleOnce() = runComposeUiTest {
        val c =
            connectedMonitor(ParentMonitorState(pause = PauseUi(untilWallMs = at0340)), settings)
        show { ParentMonitorScreen(c, {}) }
        val line = text(this, "status_line")
        assertTrue("Quiet until 3:40 (any locale format): $line", line.startsWith("Quiet until"))
        assertTrue(line.contains("3:40"))
        val banner = text(this, "pause_rule")
        assertTrue(
            "the rule sentence: $banner",
            banner.contains(
                "Only this device is quiet. Rings again when the child cries for 1 min."
            ),
        )
    }

    // spec: parent-alerts/quiet-with-no-alert-running
    @Test
    fun quietOffersNoDurationChoiceAndNoUndo() = runComposeUiTest {
        val c =
            connectedMonitor(
                ParentMonitorState(pause = PauseUi(untilWallMs = at0340)),
                settings,
            )
        show { ParentMonitorScreen(c, {}) }
        for (minutes in listOf(5, 10, 30)) assertEquals(0, count("pause_duration_$minutes"))
        assertEquals("no Undo", 0, count("pause_undo_button"))
        assertEquals("no quiet-so-far indicator", 0, count("pause_noise_indicator"))
    }

    // spec: parent-alerts/extending-quiet-is-capped-at-30-minutes-remaining
    @Test
    fun thePlusTenButtonExtendsQuiet() = runComposeUiTest {
        val c = showQuietMonitor()
        onNodeWithTag("quiet_extend_button").performClick()
        waitForIdle()
        assertTrue("extends: ${c.calls}", "extendPause" in c.calls)
    }
}
