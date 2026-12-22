@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertContentDescriptionContains
import androidx.compose.ui.test.center
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.runComposeUiTest
import org.guardedsleep.app.ui.model.ChildModeUi
import org.guardedsleep.app.ui.model.ChildStateUi
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.PauseUi
import org.guardedsleep.app.ui.model.PeerStatusUi
import org.guardedsleep.app.ui.model.ReadinessIssue
import org.guardedsleep.app.ui.screens.ParentMonitorScreen
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * The child state on the parent monitor (`one-quiet-rule`, `parent-alerts`): the state card with
 * its 1 s hold, the hint of a short tap and the banner row. The state is the contract's; the UI
 * only renders it. Nodes are selected by test id. The Compose test clock drives the hold.
 */
class ChildStateUiTests : ShotBase() {
    private val minute = 60_000L
    private val visit = ChildStateUi(ChildModeUi.VISIT, untilWallMs = WALL + 7 * minute)

    private fun ComposeUiTest.card(state: ChildStateUi = visit): FakeAppController =
        connectedParent(ParentMonitorState(childState = state)).also {
            showDark { ParentMonitorScreen(it, {}) }
        }

    private fun ComposeUiTest.text(tag: String): String =
        onNodeWithTag(tag)
            .fetchSemanticsNode()
            .config
            .getOrNull(SemanticsProperties.Text)
            .orEmpty()
            .joinToString("") { it.text }

    // spec: parent-alerts/staying-from-the-state-card
    @Test
    fun aHoldOfOneSecondOnTheStateCardStartsStaying() = runComposeUiTest {
        val c = card()
        mainClock.autoAdvance = false
        onNodeWithTag("child_state_stay").performTouchInput { down(center) }
        mainClock.advanceTimeBy(1_100)
        assertEquals(
            "staying starts after the hold: ${c.calls}",
            1,
            c.calls.count { it == "stayWithTheChild" },
        )
        onNodeWithTag("child_state_stay").performTouchInput { up() }
    }

    // spec: parent-alerts/a-short-tap-does-not-start-staying
    @Test
    fun aShortTapStartsNothingAndShowsTheHint() = runComposeUiTest {
        val c = card()
        mainClock.autoAdvance = false
        onNodeWithTag("child_state_stay").performTouchInput { down(center) }
        mainClock.advanceTimeBy(400)
        onNodeWithTag("child_state_stay").performTouchInput { up() }
        mainClock.autoAdvance = true
        waitForIdle()
        assertTrue("nothing starts: ${c.calls}", "stayWithTheChild" !in c.calls)
        assertEquals("Hold to stay with the child", text("child_state_stay_hint"))
    }

    // spec: parent-alerts/staying-with-a-screen-reader
    @Test
    fun theScreenReaderActionArmsAndTheSecondOneStarts() = runComposeUiTest {
        val c = card()
        onNodeWithTag("child_state_stay").performSemanticsAction(SemanticsActions.OnClick)
        waitForIdle()
        assertTrue("the first activation only arms: ${c.calls}", "stayWithTheChild" !in c.calls)
        assertEquals("Activate again within 5 s to stay", text("child_state_stay_hint"))
        onNodeWithTag("child_state_stay").performSemanticsAction(SemanticsActions.OnClick)
        waitForIdle()
        assertEquals(
            "the second one starts: ${c.calls}",
            1,
            c.calls.count { it == "stayWithTheChild" },
        )
    }

    // spec: parent-alerts/four-notices-at-once
    @Test
    fun fourNoticesShowTwoBannersQuietAndAPlusOneMoreRow() = runComposeUiTest {
        val c =
            connectedParent(
                ParentMonitorState(
                    peer = PeerStatusUi(micSilent = true, batteryPct = 14, charging = false),
                    readiness = listOf(ReadinessIssue.ALARM_VOLUME_ZERO),
                    pause = PauseUi(untilWallMs = WALL + 10 * minute),
                )
            )
        showDark { ParentMonitorScreen(c, {}) }
        onNodeWithTag("parent_banner_mic_silent").assertExists()
        onNodeWithTag("parent_banner_alarm_volume_zero").assertExists()
        onNodeWithTag("parent_banner_baby_battery_low").assertDoesNotExist()
        onNodeWithTag("pause_banner").assertExists()
        onNodeWithTag("parent_banner_more").assertContentDescriptionContains("1", substring = true)
    }
}
