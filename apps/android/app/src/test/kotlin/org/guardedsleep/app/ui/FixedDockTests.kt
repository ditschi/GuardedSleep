@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertTextContains
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.runComposeUiTest
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.DpRect
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.model.AppState
import org.guardedsleep.app.ui.model.LevelHistory
import org.guardedsleep.app.ui.model.ListenMode
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.PauseUi
import org.guardedsleep.app.ui.model.PeerStatusUi
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.ParentMonitorScreen
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** The parent monitor's state words, strip and dock (`ui-appearance`, design D3 and D4). */
class FixedDockTests : ShotBase() {
    private val app =
        AppState(
            role = Role.PARENT,
            onboardingDone = true,
            permissionsIntroDone = true,
            paired = true,
            monitoring = true,
            peerName = "Nursery",
        )

    private val calm =
        ParentMonitorState(link = Connected, level = 0.02f, quietSinceWallMs = WALL - 3_600_000L)
    private val noise =
        calm.copy(
            level = 0.8f,
            noiseAlertActive = true,
            noiseSinceWallMs = WALL - 12_000L,
            quietSinceWallMs = null,
        )
    private val quietRunning = calm.copy(pause = PauseUi(untilWallMs = WALL + 600_000L))

    private fun ComposeUiTest.show(
        c: FakeAppController,
        fontScale: Float = 1f,
        history: LevelHistory = LevelHistory(),
    ) = setContent {
        val density = LocalDensity.current
        CompositionLocalProvider(
            LocalUiEnv provides TestEnv,
            LocalDensity provides Density(density.density, fontScale),
        ) {
            GuardedSleepTheme(Theme.DARK) {
                ParentMonitorScreen(c, onSettings = {}, levelHistory = history)
            }
        }
    }

    private fun ComposeUiTest.bounds(tag: String): DpRect =
        onNodeWithTag(tag).assertIsDisplayed().getUnclippedBoundsInRoot()

    private fun ComposeUiTest.dock() =
        listOf("parent_listen", "parent_talk", "alert_pause_button").map { bounds(it) }

    private fun ComposeUiTest.fontSize(tag: String): Float {
        val results = mutableListOf<TextLayoutResult>()
        onNodeWithTag(tag, useUnmergedTree = true)
            .fetchSemanticsNode()
            .config[SemanticsActions.GetTextLayoutResult]
            .action
            ?.invoke(results)
        return results.first().layoutInput.style.fontSize.value
    }

    private fun ComposeUiTest.count(tag: String) =
        onAllNodes(androidx.compose.ui.test.hasTestTag(tag), useUnmergedTree = true)
            .fetchSemanticsNodes()
            .size

    private fun assertOrder(listen: DpRect, talk: DpRect, quiet: DpRect) {
        assertTrue("listen left of talk", listen.right <= talk.left)
        assertEquals(listen.top.value, talk.top.value, 0.5f)
        assertTrue("quiet below", quiet.top >= maxOf(listen.bottom, talk.bottom))
        assertEquals(listen.left.value, quiet.left.value, 0.5f)
        assertEquals(talk.right.value, quiet.right.value, 0.5f)
    }

    // spec: ui-appearance/calm-monitor-dock
    @Test
    fun listenAndTalkShareARowAndQuietIsAFullWidthBarBelow() = runComposeUiTest {
        show(FakeAppController(app, parent = calm))
        val (listen, talk, quiet) = dock()
        assertOrder(listen, talk, quiet)
    }

    // spec: ui-appearance/dock-during-a-noise-alert
    // spec: ui-appearance/dock-while-quiet-runs
    @Test
    fun theControlsKeepTheirBoundsAndQuietChangesItsLook() = runComposeUiTest {
        val c = FakeAppController(app, parent = calm)
        show(c)
        val before = dock()
        val calmFill = onNodeWithTag("alert_pause_button").dominantColor()

        c.parentFlow.value = noise
        waitForIdle()
        assertEquals(before, dock())
        assertNotEquals(calmFill, onNodeWithTag("alert_pause_button").dominantColor())

        c.parentFlow.value = quietRunning
        waitForIdle()
        assertEquals(before, dock())
        onNodeWithTag("alert_pause_button").assertTextContains("Quiet until", substring = true)
    }

    // spec: ui-appearance/dock-at-200-text-failure
    @Test
    fun at200PercentTextTheControlsKeepTheirOrderOnScreen() = runComposeUiTest {
        show(FakeAppController(app, parent = calm), fontScale = 2f)
        val (listen, talk, quiet) = dock()
        assertOrder(listen, talk, quiet)
        val screen = onRoot().getUnclippedBoundsInRoot()
        assertTrue("quiet on screen", quiet.bottom <= screen.bottom)
        assertTrue("listen on screen", listen.top >= screen.top)
    }

    // spec: ui-appearance/stop-and-more-keep-their-own-places
    @Test
    fun stopSitsUnderQuietMoreEndsTheBarAndTheListenLineStandsAbove() = runComposeUiTest {
        val c = FakeAppController(app, parent = calm)
        show(c)
        val before = dock()
        assertTrue("stop below quiet", bounds("parent_stop").top >= before[2].bottom)
        val bar = bounds("parent_bar")
        val more = bounds("parent_overflow")
        assertTrue("more inside the bar", more.top >= bar.top && more.bottom <= bar.bottom)
        assertTrue("more at the end of the bar", bar.right - more.right < more.right - more.left)

        c.parentFlow.value =
            calm.copy(listen = ListenMode.ON, listenUntilElapsedMs = ELAPSED + 60_000L)
        waitForIdle()
        assertTrue("line above the dock", bounds("listen_line").bottom <= before[0].top)
        assertEquals(before, dock())

        onNodeWithTag("parent_overflow").performClick()
        onNodeWithTag("sheet_more").assertIsDisplayed()
    }

    // spec: ui-appearance/quiet-night
    @Test
    fun allQuietIsTheLargestTextWithTheTimeBelowAndTheLineSaysAlarm() = runComposeUiTest {
        show(FakeAppController(app, parent = calm))
        onNodeWithTag("parent_headline").assertTextEquals("All quiet")
        onNodeWithTag("parent_headline_since").assertTextContains("since ", substring = true)
        assertTrue(
            "time below the state",
            bounds("parent_headline_since").top >= bounds("parent_headline").bottom,
        )
        val state = fontSize("parent_headline")
        listOf("parent_headline_since", "monitor_monitored_name").forEach {
            assertTrue("$it is smaller", fontSize(it) < state)
        }
        assertTrue("largest text", state >= 36f)
        onNodeWithTag("parent_strip_alarm_label", useUnmergedTree = true).assertTextEquals("Alarm")
    }

    // spec: ui-appearance/microphone-hears-nothing-under-the-new-headline-failure
    @Test
    fun aSilentMicrophoneNeverReadsAllQuiet() = runComposeUiTest {
        show(FakeAppController(app, parent = calm.copy(peer = PeerStatusUi(micSilent = true))))
        onNodeWithTag("parent_headline").assertTextContains("hear", substring = true)
        assertEquals(0, count("parent_headline_since"))
    }

    // spec: ui-appearance/no-level-data-failure
    @Test
    fun withoutALevelThereIsNoLineAndNoAllQuiet() = runComposeUiTest {
        show(FakeAppController(app, parent = calm.copy(levelKnown = false)))
        assertEquals(0, count("parent_strip_alarm_label"))
        assertEquals(0, count("parent_strip_alert_line"))
        assertEquals(1, count("parent_strip_note"))
        onNodeWithTag("parent_headline").assertTextContains("Monitoring", substring = true)
    }
}
