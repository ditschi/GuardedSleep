@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertTextContains
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.runComposeUiTest
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.model.AppState
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.LinkUi
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.PauseUi
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.TalkUi
import org.guardedsleep.app.ui.model.TalkUnavailable
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.ParentMonitorScreen
import org.guardedsleep.app.ui.theme.AppScheme
import org.guardedsleep.app.ui.theme.EmberScheme
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.guardedsleep.app.ui.theme.SafetyColors
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** The level 1 tint of the parent monitor (`connection-status` "Level 1 tints the monitor"). */
class LevelOneMonitorTests : ShotBase() {
    private val app =
        AppState(
            role = Role.PARENT,
            onboardingDone = true,
            permissionsIntroDone = true,
            paired = true,
            monitoring = true,
            peerName = "Nursery",
        )

    private fun down(level: Int, agoMs: Long, phase: LinkPhase = LinkPhase.RECONNECTING): LinkUi =
        link(phase, level, agoMs).let {
            if (phase == LinkPhase.CONNECTING) it.copy(lastAliveElapsedMs = null) else it
        }

    private fun monitor(link: LinkUi) =
        ParentMonitorState(link = link, talk = TalkUi.Unavailable(TalkUnavailable.NOT_CONNECTED))

    private fun ComposeUiTest.show(c: FakeAppController, scheme: AppScheme = AppScheme.DUSK) =
        setContent {
            CompositionLocalProvider(LocalUiEnv provides TestEnv) {
                GuardedSleepTheme(Theme.DARK, scheme = scheme) {
                    ParentMonitorScreen(c, onSettings = {})
                }
            }
        }

    private fun ComposeUiTest.ground(): Color = onRoot().dominantColor()

    private fun assertSameColor(expected: Color, actual: Color) =
        assertEquals(expected.toArgb().toUInt().toString(16), actual.toArgb().toUInt().toString(16))

    private fun ComposeUiTest.count(tag: String) =
        onAllNodes(androidx.compose.ui.test.hasTestTag(tag), useUnmergedTree = true)
            .fetchSemanticsNodes()
            .size

    // spec: connection-status/outage-reaches-level-1
    @Test
    fun at25SecondsTheMonitorTakesTheWarningPaletteWithAHeadline() = runComposeUiTest {
        show(FakeAppController(app, parent = monitor(down(1, 25_000))))
        assertSameColor(Color(0xFF1C1008), ground())
        onNodeWithTag("parent_warning").assertIsDisplayed()
        onNodeWithTag("parent_warning_headline", useUnmergedTree = true)
            .assertTextContains("No connection")
        onNodeWithTag("parent_warning_line", useUnmergedTree = true)
            .assertTextContains("You can't hear the child.")
        onNodeWithTag("parent_warning_duration", useUnmergedTree = true).assertTextContains("25 s")
        onNodeWithTag("parent_listen").assertIsNotEnabled()
        onNodeWithTag("parent_talk").assertIsNotEnabled()
    }

    // spec: connection-status/level-1-at-night-failure
    // spec: ui-appearance/orange-stage-at-night-failure
    @Test
    fun nightModeDoesNotChangeTheWarningPalette() = runComposeUiTest {
        show(FakeAppController(app, parent = monitor(down(1, 25_000))), AppScheme.EMBER)
        assertSameColor(Color(0xFF1C1008), ground())
    }

    // spec: connection-status/outage-reaches-level-2
    @Test
    fun level2IsNotTinted() = runComposeUiTest {
        show(FakeAppController(app, parent = monitor(down(2, 70_000))), AppScheme.EMBER)
        assertSameColor(EmberScheme.background, ground())
        assertEquals(0, count("parent_warning"))
    }

    // spec: connection-status/link-back-during-level-1
    @Test
    fun theSchemeReturnsAtOnceWhenTheLinkIsBack() = runComposeUiTest {
        val c = FakeAppController(app, parent = monitor(down(1, 25_000)))
        show(c, AppScheme.EMBER)
        assertSameColor(Color(0xFF1C1008), ground())
        c.parentFlow.value = ParentMonitorState(link = Connected, restoredAfterMs = 40_000)
        waitForIdle()
        assertSameColor(EmberScheme.background, ground())
        assertEquals(0, count("parent_warning"))
    }

    // spec: connection-status/never-connected-in-this-run
    @Test
    fun aNeverConnectedLinkTakesTheSamePalette() = runComposeUiTest {
        show(FakeAppController(app, parent = monitor(down(1, 25_000, LinkPhase.CONNECTING))))
        assertSameColor(Color(0xFF1C1008), ground())
        onNodeWithTag("parent_bar")
            .assert(
                SemanticsMatcher.expectValue(
                    SemanticsProperties.StateDescription,
                    "Not connected yet",
                )
            )
        onNodeWithTag("parent_warning").assertIsDisplayed()
    }

    // spec: connection-status/quiet-runs-when-level-1-starts
    @Test
    fun aRunningQuietMoreAndStopStayUsable() = runComposeUiTest {
        val state = monitor(down(1, 25_000)).copy(pause = PauseUi(untilWallMs = WALL + 600_000L))
        show(FakeAppController(app, parent = state))
        onNodeWithTag("status_line").assertIsDisplayed()
        onNodeWithTag("alert_pause_button").assertIsEnabled()
        onNodeWithTag("parent_overflow").assertIsEnabled()
        onNodeWithTag("parent_stop").assertIsEnabled()
    }

    // spec: connection-status/tinted-monitor-next-to-the-battery-alert-failure
    @Test
    fun theHeadlineCarriesTheBrokenLinkAndPinsNoFilledAction() = runComposeUiTest {
        show(FakeAppController(app, parent = monitor(down(1, 25_000))))
        onNodeWithTag("parent_warning_symbol", useUnmergedTree = true).assertExists()
        assertEquals(0, count("alert_strip"))
    }

    @Test
    fun theWarningPaletteKeepsTheContrastFloor() {
        val p = SafetyColors.linkWarning
        for (ground in listOf(p.background, p.ground, p.raised)) {
            for (text in listOf(p.text, p.muted, p.accent)) {
                val ratio = (text.luminance() + 0.05f) / (ground.luminance() + 0.05f)
                assertTrue("$text on $ground is $ratio:1", ratio >= 4.5f)
            }
        }
    }
}
