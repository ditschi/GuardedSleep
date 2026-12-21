@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.runComposeUiTest
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.model.BabyMonitorState
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.SettingsState
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.BabyMonitorScreen
import org.guardedsleep.app.ui.screens.ParentMonitorScreen
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Assert.assertEquals
import org.junit.Test

/**
 * "Let another parent device join" (`baby-hub-five-parents`, link-supervision "Mum lets grandma
 * join"): the item sits in the parent's More sheet while connected and asks the controller; the
 * core decides the rest. The baby unit has no such button: it offers "Allow" in its Parent devices
 * list (`baby-parent-devices-list`).
 */
class LetAnotherJoinTests : ShotBase() {
    private fun ComposeUiTest.show(content: @Composable () -> Unit) = setContent {
        CompositionLocalProvider(LocalUiEnv provides TestEnv) {
            GuardedSleepTheme(Theme.DARK, forceDark = true, content = content)
        }
    }

    private fun FakeAppController.joinCalls() = calls.count { it == "letAnotherParentJoin" }

    @Test
    fun theParentOffersItWhileConnectedAndTheTapAsksTheController() = runComposeUiTest {
        val c = connectedMonitor(ParentMonitorState(), SettingsState(talkCoachSeen = true))
        show { ParentMonitorScreen(c, {}) }
        onNodeWithTag("parent_overflow").performClick()
        onNodeWithTag("parent_let_another_join").performScrollTo().assertIsDisplayed()
        onNodeWithTag("parent_let_another_join").performClick()
        assertEquals(1, c.joinCalls())
        onNodeWithTag("sheet_more").assertDoesNotExist()
    }

    @Test
    fun theParentDoesNotOfferItWithoutAConnectedLink() = runComposeUiTest {
        val c =
            FakeAppController(
                app = monitoringNursery,
                parent = ParentMonitorState(),
                settings = SettingsState(talkCoachSeen = true),
            )
        show { ParentMonitorScreen(c, {}) }
        onNodeWithTag("parent_overflow").performClick()
        onNodeWithTag("sheet_more").assertIsDisplayed()
        onNodeWithTag("parent_let_another_join").assertDoesNotExist()
    }

    // spec: pairing/join-button-gone-from-the-baby-unit
    @Test
    fun theUnlockedBabyScreenHasNoJoinButtonButTheParentDevicesEntry() = runComposeUiTest {
        val c = FakeAppController(app = BabyApp, baby = BabyMonitorState(link = Connected))
        show { BabyMonitorScreen(c, {}) }
        onNodeWithTag("baby_manage_parents")
            .performScrollTo()
            .assertIsDisplayed()
            .assertTextEquals("Parent devices")
        onNodeWithTag("baby_let_another_join").assertDoesNotExist()
        assertEquals(0, c.joinCalls())
    }
}
