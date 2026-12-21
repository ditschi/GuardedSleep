@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.runComposeUiTest
import org.guardedsleep.app.ui.common.Clocks
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.common.TalkHandlers
import org.guardedsleep.app.ui.common.TalkStatus
import org.guardedsleep.app.ui.common.TalkStatusActions
import org.guardedsleep.app.ui.common.TalkStatusView
import org.guardedsleep.app.ui.common.TalkTile
import org.guardedsleep.app.ui.model.ListenMode
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.TalkUi
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * `one-quiet-rule` slice 2, Android side: the one Listen shows "Listening, {seconds} s" with "+1
 * min" and "Stop"; the talk tile no longer counts a Listen of its own. The platform window is
 * `TalkModelTest`.
 */
class TalkListeningTileTests : ShotBase() {
    // The Listen runs until 65.0 s on the elapsed clock of these tests.
    private val listenEnd = 65_000L

    private fun ComposeUiTest.tile(p: ParentMonitorState, nowMs: Long) = setContent {
        CompositionLocalProvider(LocalUiEnv provides TestEnv) {
            GuardedSleepTheme(Theme.DARK) {
                TalkTile(
                    p,
                    Clocks(elapsedMs = nowMs, wallMs = nowMs),
                    TalkHandlers({}, {}),
                    Modifier,
                )
            }
        }
    }

    private fun listening(talk: TalkUi = TalkUi.Idle) =
        ParentMonitorState(
            link = Connected,
            talk = talk,
            listen = ListenMode.ON,
            listenUntilElapsedMs = listenEnd,
        )

    private fun ComposeUiTest.line(p: ParentMonitorState, nowMs: Long, actions: TalkStatusActions) =
        setContent {
            CompositionLocalProvider(LocalUiEnv provides TestEnv) {
                GuardedSleepTheme(Theme.DARK) {
                    TalkStatus(TalkStatusView(p, Clocks(nowMs, nowMs), null, false), actions)
                }
            }
        }

    private val noActions = TalkStatusActions({}, {}, {}, {}, {}, {})

    // spec: talk-back/hold-5-s-without-an-alert
    @Test
    fun afterTheReleaseTheTileReadsHoldToTalkAndTheLineCountsTheListen() = runComposeUiTest {
        setContent {
            CompositionLocalProvider(LocalUiEnv provides TestEnv) {
                GuardedSleepTheme(Theme.DARK) {
                    val clocks = Clocks(5_000, 5_000)
                    TalkTile(listening(), clocks, TalkHandlers({}, {}), Modifier)
                    TalkStatus(TalkStatusView(listening(), clocks, null, false), noActions)
                }
            }
        }
        onNodeWithText("Hold to talk", useUnmergedTree = true).assertIsDisplayed()
        onNodeWithText("Listening, 60 s", useUnmergedTree = true).assertIsDisplayed()
    }

    // spec: audio-monitoring/forgotten-open-microphone
    @Test
    fun theLineCountsDownTheCoresEnd() = runComposeUiTest {
        line(listening(), 8_000, noActions)
        onNodeWithText("Listening, 57 s", useUnmergedTree = true).assertIsDisplayed()
        onNodeWithTag("listen_extend_button").assertIsDisplayed()
        onNodeWithTag("listen_stop_button").assertIsDisplayed()
    }

    // spec: audio-monitoring/forgotten-open-microphone
    @Test
    fun withoutAListenThereIsNoLine() = runComposeUiTest {
        line(ParentMonitorState(link = Connected), 5_000, noActions)
        onNodeWithTag("listen_extend_button").assertDoesNotExist()
        onNodeWithTag("listen_stop_button").assertDoesNotExist()
    }

    // spec: talk-back/release-near-the-end-of-a-listen
    @Test
    fun anIdleTileDuringTheListenReadsHoldToTalk() = runComposeUiTest {
        tile(listening(), nowMs = 62_000)
        onNodeWithText("Hold to talk", useUnmergedTree = true).assertIsDisplayed()
    }

    // spec: talk-back/release-near-the-end-of-a-listen
    @Test
    fun aPressDuringTheListenShowsTheRequestingState() = runComposeUiTest {
        tile(listening(talk = TalkUi.Requesting), nowMs = 62_000)
        onNodeWithText("One moment…", useUnmergedTree = true).assertIsDisplayed()
    }

    // spec: audio-monitoring/forgotten-open-microphone
    @Test
    fun plusOneMinuteAsksTheControllerToExtend() = runComposeUiTest {
        val c = showConnectedMonitor(ParentMonitorState(listenUntilElapsedMs = ELAPSED + 60_000L))
        onNodeWithTag("listen_extend_button").assertIsDisplayed().performClick()
        assertTrue(c.calls.contains("extendListen"))
    }

    // spec: audio-monitoring/forgotten-open-microphone
    @Test
    fun stopTurnsTheListenOff() = runComposeUiTest {
        val c = showConnectedMonitor(ParentMonitorState(listenUntilElapsedMs = ELAPSED + 60_000L))
        onNodeWithTag("listen_stop_button").assertIsDisplayed().performClick()
        assertTrue(c.calls.contains("setListen:OFF"))
    }
}
