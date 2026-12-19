@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertContentDescriptionContains
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.runComposeUiTest
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.model.ListenMode
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.PauseUi
import org.guardedsleep.app.ui.model.PeerStatusUi
import org.guardedsleep.app.ui.model.ReadinessIssue
import org.guardedsleep.app.ui.model.SettingsState
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.ParentMonitorScreen
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * The parent monitor during a pause of noise alerts (`rework-noise-alerting` 5.1, `parent-alerts`).
 * The state is the contract's [PauseUi]; the UI only renders it. Nodes are selected by test id.
 */
class PauseMonitorTests : ShotBase() {
    private val settings = SettingsState(talkCoachSeen = true)

    // Wall clock of the test env is 02:14 UTC: a 10-minute pause started at 03:30 ends at 03:40.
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

    private fun ComposeUiTest.assertThere(tag: String) =
        assertTrue("$tag is not shown", onAllNodesWithTagCount(tag) > 0)

    private fun ComposeUiTest.onAllNodesWithTagCount(tag: String) =
        onAllNodes(androidx.compose.ui.test.hasTestTag(tag)).fetchSemanticsNodes().size

    // spec: parent-alerts/monitor-view-during-a-pause
    @Test
    fun theMonitorShowsStatusAQuietIndicatorAndThePauseBanner() = runComposeUiTest {
        val c =
            connectedMonitor(
                ParentMonitorState(level = 0.2f, pause = PauseUi(untilWallMs = WALL + 10 * minute)),
                settings,
            )
        show { ParentMonitorScreen(c, {}) }
        assertThere("parent_monitor")
        assertThere("pause_banner")
        assertThere("pause_noise_indicator")
    }

    // spec: parent-alerts/banner-sentence-names-the-time
    @Test
    fun theBannerNamesTheEndTimeAndTheQuietMinutes() = runComposeUiTest {
        val c =
            connectedMonitor(
                ParentMonitorState(pause = PauseUi(untilWallMs = at0340, quietMs = 2 * minute)),
                settings,
            )
        show { ParentMonitorScreen(c, {}) }
        assertThere("pause_banner")
        // The status line states the rule once; the banner keeps the noise line and the chips.
        val sentence = text(this, "status_line")
        assertTrue(
            "the status line names the end time 3:40 (any locale format): $sentence",
            sentence.contains("3:40"),
        )
        assertTrue(
            "the status line names the 2 minutes of quiet: $sentence",
            sentence.contains("2 min"),
        )
    }

    // spec: parent-alerts/a-pause-that-ends-by-itself-is-announced
    @Test
    fun theNoteShowsWhileItsTimeRunsAndThenTheStatusLineReturns() = runComposeUiTest {
        val running =
            connectedMonitor(
                ParentMonitorState(pauseEndedNoteUntilWallMs = WALL + 5_000L),
                settings,
            )
        show { ParentMonitorScreen(running, {}) }
        assertThere("pause_ended_note")
        assertTrue(text(this, "pause_ended_note").isNotBlank())
        assertEquals(0, onAllNodesWithTagCount("status_line"))
    }

    // spec: parent-alerts/a-pause-that-ends-by-itself-is-announced
    @Test
    fun anExpiredNoteIsGone() = runComposeUiTest {
        val over =
            connectedMonitor(ParentMonitorState(pauseEndedNoteUntilWallMs = WALL - 1L), settings)
        show { ParentMonitorScreen(over, {}) }
        assertEquals(0, onAllNodesWithTagCount("pause_ended_note"))
        assertThere("status_line")
    }

    // spec: parent-alerts/four-notices-at-once
    @Test
    fun fourNoticesIncludingThePauseShowTwoBannersAndAPlusTwoMoreRow() = runComposeUiTest {
        val c =
            connectedMonitor(
                ParentMonitorState(
                    peer = PeerStatusUi(micSilent = true, batteryPct = 14, charging = false),
                    readiness = listOf(ReadinessIssue.ALARM_VOLUME_ZERO),
                    pause = PauseUi(untilWallMs = WALL + 10 * minute),
                ),
                settings,
            )
        show { ParentMonitorScreen(c, {}) }
        assertThere("parent_banner_mic_silent")
        assertThere("parent_banner_alarm_volume_zero")
        // The battery notice and the pause are the two folded ones.
        onNodeWithTag("parent_banner_more").assertContentDescriptionContains("2", substring = true)
        assertEquals(0, onAllNodesWithTagCount("pause_banner"))
    }

    // spec: parent-alerts/listening-while-paused
    @Test
    fun listenDuringAPauseKeepsThePauseBanner() = runComposeUiTest {
        val c =
            connectedMonitor(
                ParentMonitorState(pause = PauseUi(untilWallMs = WALL + 10 * minute)),
                settings,
            )
        show { ParentMonitorScreen(c, {}) }
        onNodeWithTag("parent_listen").performClick()
        waitForIdle()
        assertEquals(ListenMode.ON, c.parentFlow.value.listen)
        // Listening does not end the pause: the banner and the pause stay.
        assertThere("pause_banner")
        assertEquals(WALL + 10 * minute, c.parentFlow.value.pause?.untilWallMs)
    }
}
