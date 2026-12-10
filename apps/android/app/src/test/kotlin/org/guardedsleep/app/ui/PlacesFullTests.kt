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
import org.guardedsleep.app.ui.model.CauseHint
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.HelpSheet
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.robolectric.RuntimeEnvironment

/**
 * `baby-hub-five-parents` slice 4 (red): the parent device that the baby device refuses because two
 * other parents use it. New copy keys exist from task 4.5, so the copy is looked up by name and a
 * missing key fails the test; every node is selected by `testTag`, never by copy.
 */
class PlacesFullTests : ShotBase() {
    // One saved connection, so Home does not open the scanner on its own.
    private val stopped = oneConnectionApp.copy(peerName = "Nursery", monitoring = false)

    private fun ComposeUiTest.show(content: @Composable () -> Unit) = setContent {
        CompositionLocalProvider(LocalUiEnv provides TestEnv) {
            GuardedSleepTheme(Theme.DARK, content = content)
        }
    }

    /** The English copy of a catalogue key (task 4.5 adds them); fails while the key is missing. */
    private fun copy(resource: String): String {
        val app = RuntimeEnvironment.getApplication()
        val id = app.resources.getIdentifier(resource, "string", app.packageName)
        assertTrue("string resource $resource is missing", id != 0)
        return app.getString(id)
    }

    private fun placesFullRoot(monitoring: Boolean = false) =
        FakeAppController(
            app = stopped.copy(monitoring = monitoring),
            parent = ParentMonitorState(placesFull = true),
        )

    // spec: connection-status/grandma-is-told-she-is-not-listening
    @Test
    fun theNoticeStopsMonitoringAndSaysSoUntilOk() = runComposeUiTest {
        val c = placesFullRoot()
        setContent { CompositionLocalProvider(LocalUiEnv provides TestEnv) { GuardedSleepRoot(c) } }
        onNodeWithTag("parent_places_full_screen").assertIsDisplayed()
        onNodeWithTag("parent_places_full_text")
            .assertTextEquals(copy("native_ui_parent_places_full"))
        onNodeWithTag("parent_places_full_ok").assertIsDisplayed()
    }

    // spec: connection-status/never-looks-monitored-failure
    @Test
    fun theNoticeBeatsTheMonitoringScreenEvenWhileTheAppStillReadsMonitoring() = runComposeUiTest {
        val c = placesFullRoot(monitoring = true)
        setContent { CompositionLocalProvider(LocalUiEnv provides TestEnv) { GuardedSleepRoot(c) } }
        onNodeWithTag("parent_places_full_screen").assertIsDisplayed()
        onNodeWithTag("parent_monitor").assertDoesNotExist()
    }

    // spec: connection-status/after-ok
    @Test
    fun okLeavesTheNoticeForHomeAndNeverShowsTheMonitoringScreen() = runComposeUiTest {
        val c = placesFullRoot()
        setContent { CompositionLocalProvider(LocalUiEnv provides TestEnv) { GuardedSleepRoot(c) } }
        onNodeWithTag("parent_places_full_ok").performClick()
        waitForIdle()
        assertEquals(listOf("acknowledgePlacesFull"), c.calls)
        onNodeWithTag("parent_places_full_screen").assertDoesNotExist()
        onNodeWithTag("parent_monitor").assertDoesNotExist()
        onNodeWithTag("home_connections_parent").assertIsDisplayed()
    }

    // spec: connection-status/mum-learns-why
    @Test
    fun mumsAlarmShowsTheCauseLineWithoutAConnectionName() = runComposeUiTest {
        val link = link(LinkPhase.RECONNECTING, level = 2, agoMs = 70_000).copy(placesTaken = true)
        val c =
            FakeAppController(
                app = stopped.copy(monitoring = true),
                parent = ParentMonitorState(link = link),
            )
        show { LinkAlarmScreen(c, {}) }
        onNodeWithTag("link_alarm_places_taken_line")
            .assertTextEquals(copy("native_ui_parent_places_taken_cause"))
        // Level and sound are unchanged: the alarm still shows its own cause card and no notice.
        onNodeWithTag("link_alarm_cause_card").assertIsDisplayed()
        onNodeWithTag("parent_places_full_screen").assertDoesNotExist()
        assertTrue(
            "the cause line carries no connection name",
            !copy("native_ui_parent_places_taken_cause").contains("Nursery"),
        )
    }

    // spec: connection-status/grandma-missed-the-start
    @Test
    fun theTroubleshooterBeforeTheFirstConnectionListsTheJoinHint() = runComposeUiTest {
        show { HelpSheet {} }
        onNodeWithTag("help_ask_to_join")
            .assertTextEquals(copy("native_ui_troubleshoot_ask_to_join"))
    }

    // spec: connection-status/mum-missed-the-window-after-a-baby-restart
    @Test
    fun theTroubleshooterOfAConnectionAlarmListsTheJoinHint() = runComposeUiTest {
        val link =
            link(LinkPhase.RECONNECTING, level = 2, agoMs = 70_000, cause = CauseHint.PEER_ABSENT)
        val c =
            FakeAppController(
                app = stopped.copy(monitoring = true),
                parent = ParentMonitorState(link = link),
            )
        show { LinkAlarmScreen(c, {}) }
        onNodeWithTag("link_alarm_ask_to_join").performScrollTo().assertIsDisplayed()
    }
}
