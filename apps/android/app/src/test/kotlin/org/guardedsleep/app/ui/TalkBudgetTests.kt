@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.runComposeUiTest
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.SettingsState
import org.guardedsleep.app.ui.model.TalkDeny
import org.guardedsleep.app.ui.model.TalkUi
import org.guardedsleep.app.ui.model.TalkUnavailable
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.ParentMonitorScreen
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * The parent's side of the talk budget (`talk-then-listen` slice 2, `talk-back` "Talk budget"): a
 * used-up budget says when talk-back is available again and offers Listen. Selects by test tag.
 */
class TalkBudgetTests : ShotBase() {
    private fun ComposeUiTest.show(p: ParentMonitorState): FakeAppController {
        val c = connectedMonitor(p, SettingsState(talkCoachSeen = true))
        setContent {
            CompositionLocalProvider(LocalUiEnv provides TestEnv) {
                GuardedSleepTheme(Theme.DARK) { ParentMonitorScreen(c, {}) }
            }
        }
        return c
    }

    // spec: talk-back/budget-used-up
    @Test
    fun aBudgetDenialShowsWhenTalkIsAvailableAgainAndOffersListen() = runComposeUiTest {
        val c = show(ParentMonitorState(talk = TalkUi.Denied(TalkDeny.BUDGET, ELAPSED + 60_000L)))
        onNodeWithTag("parent_talk").assert(hasText(str(R.string.native_ui_talk_again)))
        onNodeWithTag("parent_talk_listen_offer").assertIsDisplayed().performClick()
        assertTrue(c.calls.contains("setListen:ON"))
    }

    // spec: talk-back/budget-used-up
    @Test
    fun theBudgetWaitFromTheBabyStatusOffersListenToo() = runComposeUiTest {
        show(
            ParentMonitorState(
                talk = TalkUi.Unavailable(TalkUnavailable.COOLDOWN, ELAPSED + 60_000L)
            )
        )
        onNodeWithTag("parent_talk").assert(hasText(str(R.string.native_ui_talk_again)))
        onNodeWithTag("parent_talk_listen_offer").assertIsDisplayed()
    }
}
