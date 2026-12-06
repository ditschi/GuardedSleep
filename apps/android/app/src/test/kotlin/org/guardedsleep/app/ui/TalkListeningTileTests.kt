@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.center
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTouchInput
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
import org.junit.Assert.assertEquals
import org.junit.Test

/**
 * `fix-field-test-audio` group 8.2, tile side: after a release the tile itself reads "Listening ·
 * {seconds} s" for the 10 s listen the core starts; the platform window is `TalkModelTest`.
 */
class TalkListeningTileTests : ShotBase() {
    // The listen runs from 5.0 s to 15.0 s on the elapsed clock of these tests.
    private val listenEnd = 15_000L

    private fun ComposeUiTest.tile(
        p: ParentMonitorState,
        nowMs: Long,
        presses: MutableList<Boolean> = mutableListOf(),
    ) = setContent {
        CompositionLocalProvider(LocalUiEnv provides TestEnv) {
            GuardedSleepTheme(Theme.DARK) {
                TalkTile(
                    p,
                    Clocks(elapsedMs = nowMs, wallMs = nowMs),
                    TalkHandlers({ presses += it }, {}),
                    Modifier,
                )
            }
        }
    }

    private fun listening(talk: TalkUi = TalkUi.Idle, mode: ListenMode = ListenMode.OFF) =
        ParentMonitorState(
            link = Connected,
            talk = talk,
            listen = mode,
            afterTalkListenUntilElapsedMs = listenEnd,
        )

    // spec: talk-back/hold-5-s
    @Test
    fun afterReleaseTheTileCountsTheListenDown() = runComposeUiTest {
        tile(listening(), nowMs = 5_000)
        onNodeWithText("Listening · 10 s", useUnmergedTree = true).assertIsDisplayed()
    }

    // spec: talk-back/hold-5-s
    @Test
    fun theTileCountsDownAndThenReturnsToHoldToTalk() = runComposeUiTest {
        tile(listening(), nowMs = 8_000)
        onNodeWithText("Listening · 7 s", useUnmergedTree = true).assertIsDisplayed()
    }

    // spec: talk-back/hold-5-s
    @Test
    fun withoutAListenWindowTheTileReadsHoldToTalk() = runComposeUiTest {
        tile(ParentMonitorState(link = Connected), nowMs = 15_000)
        onNodeWithText("Hold to talk", useUnmergedTree = true).assertIsDisplayed()
    }

    // spec: talk-back/talk-again-while-listening
    @Test
    fun aPressDuringTheListenStartsANewTalkRequest() = runComposeUiTest {
        val presses = mutableListOf<Boolean>()
        tile(listening(), nowMs = 12_000, presses = presses)
        onNodeWithTag("parent_talk").performTouchInput { down(center) }
        mainClock.advanceTimeBy(400)
        onNodeWithTag("parent_talk").performTouchInput { up() }
        waitForIdle()
        assertEquals(listOf(true, false), presses)
    }

    // spec: talk-back/talk-again-while-listening
    @Test
    fun theRequestingLookReplacesTheListeningLook() = runComposeUiTest {
        tile(listening(talk = TalkUi.Requesting), nowMs = 12_000)
        onNodeWithText("One moment…", useUnmergedTree = true).assertIsDisplayed()
        onNodeWithText("Listening · 3 s", useUnmergedTree = true).assertDoesNotExist()
    }

    // spec: talk-back/parent-was-already-listening
    @Test
    fun aParentWhoWasListeningSeesNoCountdown() = runComposeUiTest {
        tile(
            ParentMonitorState(link = Connected, listen = ListenMode.ON),
            nowMs = 5_000,
        )
        onNodeWithText("Hold to talk", useUnmergedTree = true).assertIsDisplayed()
        onNodeWithText("Listening · 10 s", useUnmergedTree = true).assertDoesNotExist()
    }

    // spec: talk-back/keep-listening
    @Test
    fun tappingTheKeepListeningLineAsksForPermanentListening() = runComposeUiTest {
        var kept = 0
        setContent {
            CompositionLocalProvider(LocalUiEnv provides TestEnv) {
                GuardedSleepTheme(Theme.DARK) {
                    TalkStatus(
                        TalkStatusView(listening(), Clocks(8_000, 8_000), null, false),
                        TalkStatusActions({ kept++ }, {}, {}, {}),
                    )
                }
            }
        }
        onNodeWithTag("parent_talk_after_listen").performClick()
        assertEquals(1, kept)
    }
}
