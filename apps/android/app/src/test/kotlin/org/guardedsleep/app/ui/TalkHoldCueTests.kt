@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.runComposeUiTest
import androidx.compose.ui.text.TextLayoutResult
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.model.AppState
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.TalkUi
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.ParentMonitorScreen
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config

/** The idle Talk tile reads the short word with the hold cue below, at any text size. */
class TalkHoldCueTests : ShotBase() {
    private val app =
        AppState(
            role = Role.PARENT,
            onboardingDone = true,
            permissionsIntroDone = true,
            paired = true,
            monitoring = true,
            peerName = "Nursery",
        )
    private val idle = ParentMonitorState(link = Connected)

    private fun ComposeUiTest.show(c: FakeAppController, fontScale: Float) {
        RuntimeEnvironment.setFontScale(fontScale)
        setContent {
            CompositionLocalProvider(LocalUiEnv provides TestEnv) {
                GuardedSleepTheme(Theme.DARK) { ParentMonitorScreen(c, onSettings = {}) }
            }
        }
    }

    private fun ComposeUiTest.assertNotCut(tag: String) {
        val results = mutableListOf<TextLayoutResult>()
        onNodeWithTag(tag, useUnmergedTree = true)
            .fetchSemanticsNode()
            .config[SemanticsActions.GetTextLayoutResult]
            .action
            ?.invoke(results)
        val layout = results.first()
        // Not `hasVisualOverflow`: with softWrap off the paragraph is as wide as the constraint
        // while the node is only as wide as the line, so it reports an overflow for whole text.
        assertFalse("$tag is cut", layout.isLineEllipsized(0))
        val line = layout.getLineRight(0) - layout.getLineLeft(0)
        assertTrue("$tag is wider than its box", line <= layout.size.width + 0.5f)
    }

    // spec: ui-appearance/calm-monitor-dock
    @Test
    @Config(qualifiers = "+de")
    fun germanAt200PercentShowsTheWholeLabelAndTheCue() = runComposeUiTest {
        show(FakeAppController(app, parent = idle), fontScale = 2f)
        onNodeWithTag("parent_talk_label", useUnmergedTree = true).assertTextEquals("Sprechen")
        onNodeWithTag("parent_talk_sub", useUnmergedTree = true).assertTextEquals("halten")
        assertNotCut("parent_talk_label")
        assertNotCut("parent_talk_sub")
    }

    // spec: talk-back/start-and-stop-with-talkback
    @Test
    fun theTileIsOneNodeThatSaysTheLabelAndTheCue() = runComposeUiTest {
        show(FakeAppController(app, parent = idle), fontScale = 1f)
        val texts =
            onNodeWithTag("parent_talk")
                .fetchSemanticsNode()
                .config
                .getOrNull(SemanticsProperties.Text)
                ?.map { it.text }
        assertEquals(listOf("Talk", "hold"), texts)
    }

    // spec: ui-appearance/dock-during-a-noise-alert
    @Test
    fun theTileKeepsItsBoundsWhenTheCueGoesAway() = runComposeUiTest {
        val c = FakeAppController(app, parent = idle)
        show(c, fontScale = 1f)
        val before = onNodeWithTag("parent_talk").getUnclippedBoundsInRoot()
        c.parentFlow.value = idle.copy(talk = TalkUi.Talking(untilElapsedMs = ELAPSED + 30_000))
        waitForIdle()
        onNodeWithTag("parent_talk_sub", useUnmergedTree = true).assertDoesNotExist()
        assertEquals(before, onNodeWithTag("parent_talk").getUnclippedBoundsInRoot())
    }
}
