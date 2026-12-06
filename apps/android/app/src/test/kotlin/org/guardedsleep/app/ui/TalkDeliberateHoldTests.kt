@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.foundation.layout.Column
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.hapticfeedback.HapticFeedback
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.center
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.runComposeUiTest
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.Clocks
import org.guardedsleep.app.ui.common.ListenButton
import org.guardedsleep.app.ui.common.ListenUi
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.common.TalkHandlers
import org.guardedsleep.app.ui.common.TalkTile
import org.guardedsleep.app.ui.model.ListenMode
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * `talk-back-deliberate-hold` slice 1: the talk tile starts a talk only after a 500 ms hold, shows
 * the hold as a ring and ticks at the press. The clock is the Compose test clock (`mainClock`).
 */
class TalkDeliberateHoldTests : ShotBase() {
    private class Recorded {
        val presses = mutableListOf<Boolean>()
        val hints = mutableListOf<Int?>()
        val haptics = mutableListOf<HapticFeedbackType>()
    }

    private fun ComposeUiTest.tile(reduceMotion: Boolean, withListen: Boolean = false): Recorded {
        val rec = Recorded()
        val haptic =
            object : HapticFeedback {
                override fun performHapticFeedback(hapticFeedbackType: HapticFeedbackType) {
                    rec.haptics += hapticFeedbackType
                }
            }
        setContent {
            CompositionLocalProvider(
                LocalUiEnv provides TestEnv.copy(reduceMotion = reduceMotion),
                LocalHapticFeedback provides haptic,
            ) {
                GuardedSleepTheme(Theme.DARK) {
                    Column {
                        if (withListen) ListenButton(ListenUi(ListenMode.OFF, true), {})
                        TalkTile(
                            ParentMonitorState(link = Connected),
                            Clocks(ELAPSED, ELAPSED),
                            TalkHandlers({ rec.presses += it }, { rec.hints += it }),
                            Modifier,
                        )
                    }
                }
            }
        }
        return rec
    }

    private fun ComposeUiTest.ringProgress(): Float? =
        onNodeWithTag("parent_talk_ring")
            .fetchSemanticsNode()
            .config
            .getOrNull(SemanticsProperties.ProgressBarRangeInfo)
            ?.current

    // spec: talk-back/press-shorter-than-the-hold
    @Test
    fun aPressOf400msSendsNothingAndShowsTheHint() = runComposeUiTest {
        val rec = tile(reduceMotion = false)
        mainClock.autoAdvance = false
        onNodeWithTag("parent_talk").performTouchInput { down(center) }
        mainClock.advanceTimeBy(400)
        onNodeWithTag("parent_talk").performTouchInput { up() }
        waitForIdle()
        assertEquals(emptyList<Boolean>(), rec.presses)
        assertEquals(listOf<Int?>(R.string.native_ui_talk_tap_hint), rec.hints)
    }

    // spec: talk-back/press-reaches-the-hold
    @Test
    fun aPressOf500msRequestsTheTalk() = runComposeUiTest {
        val rec = tile(reduceMotion = false)
        mainClock.autoAdvance = false
        onNodeWithTag("parent_talk").performTouchInput { down(center) }
        mainClock.advanceTimeBy(520)
        assertEquals(listOf(true), rec.presses)
        onNodeWithTag("parent_talk").performTouchInput { up() }
        waitForIdle()
        assertEquals(listOf(true, false), rec.presses)
    }

    // spec: talk-back/ring-during-the-hold
    @Test
    fun aRingFillsFromThePressAndOneTickIsFeltAtThePress() = runComposeUiTest {
        val rec = tile(reduceMotion = false)
        mainClock.autoAdvance = false
        onNodeWithTag("parent_talk_ring").assertDoesNotExist()
        onNodeWithTag("parent_talk").performTouchInput { down(center) }
        waitForIdle()
        assertEquals("one tick at the press", 1, rec.haptics.size)
        mainClock.advanceTimeBy(250)
        onNodeWithTag("parent_talk_ring").assertExists()
        val half = ringProgress() ?: -1f
        assertTrue("ring at 250 ms of 500 ms should be about half, was $half", half in 0.35f..0.65f)
        mainClock.advanceTimeBy(100)
        val later = ringProgress() ?: -1f
        assertTrue("ring must keep filling ($half -> $later)", later > half)
        onNodeWithTag("parent_talk").performTouchInput { up() }
        mainClock.advanceTimeBy(32)
        onNodeWithTag("parent_talk_ring").assertDoesNotExist()
    }

    // spec: talk-back/reduced-motion
    @Test
    fun withReducedMotionTheRingIsStatic() = runComposeUiTest {
        tile(reduceMotion = true)
        mainClock.autoAdvance = false
        onNodeWithTag("parent_talk").performTouchInput { down(center) }
        mainClock.advanceTimeBy(100)
        onNodeWithTag("parent_talk_ring").assertExists()
        val early = ringProgress()
        mainClock.advanceTimeBy(250)
        assertEquals("a static indicator does not animate", early, ringProgress())
        onNodeWithTag("parent_talk").performTouchInput { up() }
    }

    // spec: talk-back/press-that-began-on-listen-failure
    @Test
    fun aPressThatBeganOnListenNeverRequestsATalk() = runComposeUiTest {
        val rec = tile(reduceMotion = false, withListen = true)
        val from = onNodeWithTag("parent_listen").fetchSemanticsNode().boundsInRoot.center
        val to = onNodeWithTag("parent_talk").fetchSemanticsNode().boundsInRoot.center
        onRoot().performTouchInput {
            down(Offset(from.x, from.y))
            moveTo(Offset(to.x, to.y))
        }
        mainClock.advanceTimeBy(700)
        onRoot().performTouchInput { up() }
        waitForIdle()
        assertEquals(emptyList<Boolean>(), rec.presses)
    }
}
