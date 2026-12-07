@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.hapticfeedback.HapticFeedback
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.semantics.CustomAccessibilityAction
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertHeightIsAtLeast
import androidx.compose.ui.test.assertWidthIsAtLeast
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.runComposeUiTest
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.ui.common.Clocks
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.common.TalkHandlers
import org.guardedsleep.app.ui.common.TalkTile
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.TalkEnd
import org.guardedsleep.app.ui.model.TalkUi
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * `talk-back-deliberate-hold` slice 3: a screen-reader user starts and stops a talk with named
 * actions and a Stop button, without holding anything.
 */
class TalkScreenReaderTests : ShotBase() {
    private class Recorded {
        val presses = mutableListOf<Boolean>()
        val haptics = mutableListOf<HapticFeedbackType>()
        var state by mutableStateOf(ParentMonitorState(link = Connected))
        var nowMs by mutableStateOf(ELAPSED)
    }

    private fun ComposeUiTest.tile(): Recorded {
        val rec = Recorded()
        val haptic =
            object : HapticFeedback {
                override fun performHapticFeedback(hapticFeedbackType: HapticFeedbackType) {
                    rec.haptics += hapticFeedbackType
                }
            }
        setContent {
            CompositionLocalProvider(
                LocalUiEnv provides TestEnv,
                LocalHapticFeedback provides haptic,
            ) {
                GuardedSleepTheme(Theme.DARK) {
                    TalkTile(
                        rec.state,
                        Clocks(rec.nowMs, rec.nowMs),
                        TalkHandlers({ rec.presses += it }, {}),
                        Modifier,
                    )
                }
            }
        }
        return rec
    }

    private fun ComposeUiTest.action(label: String): CustomAccessibilityAction {
        val actions =
            onNodeWithTag("parent_talk")
                .fetchSemanticsNode()
                .config
                .getOrNull(SemanticsActions.CustomActions)
        val found = actions?.firstOrNull { it.label == label }
        assertNotNull("the talk tile offers the custom action \"$label\"", found)
        return found!!
    }

    private fun ComposeUiTest.invoke(label: String) {
        val a = action(label)
        runOnUiThread { a.action() }
        waitForIdle()
    }

    private val talking =
        ParentMonitorState(
            link = Connected,
            talk = TalkUi.Talking(untilElapsedMs = ELAPSED + 30_000),
        )

    // spec: talk-back/start-and-stop-with-talkback
    @Test
    fun startTalkingRequestsTheTalkWithoutAHold() = runComposeUiTest {
        val rec = tile()
        invoke("Start talking")
        assertEquals(listOf(true), rec.presses)
    }

    // spec: talk-back/start-and-stop-with-talkback
    @Test
    fun stopTalkingEndsTheTalkAtOnce() = runComposeUiTest {
        val rec = tile()
        rec.state = talking
        waitForIdle()
        invoke("Stop talking")
        assertEquals(listOf(false), rec.presses)
    }

    // spec: talk-back/start-and-stop-with-talkback
    @Test
    fun theStopButtonEndsTheTalkAtOnce() = runComposeUiTest {
        val rec = tile()
        rec.state = talking
        waitForIdle()
        onNodeWithTag("parent_talk_stop").performClick()
        assertEquals(listOf(false), rec.presses)
    }

    // spec: ui-appearance/stop-button-size
    @Test
    fun theStopButtonIsAtLeast48dp() = runComposeUiTest {
        val rec = tile()
        rec.state = talking
        waitForIdle()
        onNodeWithTag("parent_talk_stop").assertWidthIsAtLeast(48.dp).assertHeightIsAtLeast(48.dp)
    }

    // spec: talk-back/screen-reader-talk-reaches-the-cap
    @Test
    fun aScreenReaderTalkGetsTheHapticsAtFiveSecondsLeftAndAtTheCut() = runComposeUiTest {
        val rec = tile()
        invoke("Start talking")
        rec.state = talking
        waitForIdle()
        rec.haptics.clear()
        rec.nowMs = ELAPSED + 25_000
        waitForIdle()
        assertEquals(listOf(HapticFeedbackType.TextHandleMove), rec.haptics)
        rec.haptics.clear()
        rec.state = ParentMonitorState(link = Connected, talkEnd = TalkEnd.LIMIT)
        waitForIdle()
        assertTrue("a haptic marks the cut", HapticFeedbackType.LongPress in rec.haptics)
    }
}
