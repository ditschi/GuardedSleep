@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsNotSelected
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.assertTextContains
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.runComposeUiTest
import org.guardedsleep.app.ui.screens.SettingsCallbacks
import org.guardedsleep.app.ui.screens.SettingsPage
import org.guardedsleep.app.ui.screens.SettingsScreen
import org.junit.Assert.assertEquals
import org.junit.Test

/** Settings -> Connections for a parent: list, rename, forget, read-only while monitoring. */
class ConnectionSettingsTests : ShotBase() {
    @Test
    fun settingsListsEachConnectionWithRenameAndForget() = runComposeUiTest {
        val c = FakeAppController(app = twoConnectionsApp)
        showSettings(c, SettingsPage.CONNECTIONS)
        // The default has one home, Open at start (frame 22: no default toggle here).
        onNodeWithTag("settings_connection_default_1").assertDoesNotExist()

        renameConnection("settings_connection_rename_parent_2", "Gran")
        assertEquals("renameConnection:PARENT:2", c.calls.last())
        assertEquals("GranTravel", c.appFlow.value.connections[1].name)
        onNodeWithTag("dialog_rename_connection").assertDoesNotExist()

        forgetConnection("settings_connection_forget_parent_1")
        assertEquals("forgetConnection:PARENT:1", c.calls.last())
        assertEquals(listOf("2"), c.appFlow.value.connections.map { it.id.value })
    }

    @Test
    fun openAtStartMarksTheAutomaticStartConnectionAndCanClearOrChangeIt() = runComposeUiTest {
        val c = FakeAppController(app = twoConnectionsApp)
        show {
            SettingsScreen(
                c,
                SettingsCallbacks({}, {}, {}),
                initialPage = SettingsPage.OPEN_AT_START,
            )
        }
        onNodeWithTag("settings_auto_none").performScrollTo().assertIsNotSelected()
        onNodeWithTag("settings_connection_default_1").performScrollTo().assertIsSelected()
        onNodeWithTag("settings_connection_default_2").performScrollTo().performClick()
        assertEquals("setDefaultConnection:PARENT:2", c.calls.last())
        onNodeWithTag("settings_auto_none").performScrollTo().performClick()
        assertEquals("clearDefaultConnection:PARENT", c.calls.last())
        onNodeWithTag("settings_auto_none").assertIsSelected()
    }

    @Test
    fun settingsShowsTheConnectionsOnTheOverviewAndOpensThePageWhenIdle() = runComposeUiTest {
        val c = FakeAppController(app = twoConnectionsApp)
        showSettings(c)
        // The card is one button, so its rows only exist in the unmerged tree.
        onNodeWithTag("settings_connection_row_parent_1", useUnmergedTree = true)
            .assertIsDisplayed()
        onNodeWithTag("settings_connection_row_parent_2", useUnmergedTree = true)
            .assertIsDisplayed()
        onNodeWithTag("settings_connection_in_use").assertDoesNotExist()
        onNodeWithTag("settings_connections_read_only").assertDoesNotExist()
        onNodeWithTag("settings_connections").performClick()
        onNodeWithTag("settings_group_paired_parent").assertIsDisplayed()
        onNodeWithTag("settings_connection_rename_parent_2").assertIsDisplayed()
    }

    @Test
    fun whileMonitoringTheConnectionsAreReadOnlyAndTheOneInUseIsMarked() = runComposeUiTest {
        val c = FakeAppController(app = twoConnectionsApp.copy(monitoring = true))
        showSettings(c)
        onNodeWithTag("settings_connections_read_only")
            .assertIsDisplayed()
            .assertTextContains("Stop monitoring to change connections", substring = true)
        onNodeWithTag("settings_connection_in_use").assertIsDisplayed()
        // The overview rows are not a way into the editable page any more.
        onNodeWithTag("settings_connections").performClick()
        onNodeWithTag("settings_group_paired_parent").assertDoesNotExist()
        onNodeWithTag("settings_connection_rename_parent_1").assertDoesNotExist()
    }

    @Test
    fun theConnectionsPageIsReadOnlyIfMonitoringStartsMeanwhile() = runComposeUiTest {
        val c = FakeAppController(app = twoConnectionsApp.copy(monitoring = true))
        showSettings(c, SettingsPage.CONNECTIONS)
        onNodeWithTag("settings_connections_read_only").assertIsDisplayed()
        onNodeWithTag("settings_connection_rename_parent_1").assertDoesNotExist()
        onNodeWithTag("settings_connection_forget_parent_1").assertDoesNotExist()
    }

    @Test
    fun anEmptyNameIsRejectedInTheDialog() = runComposeUiTest {
        val c = FakeAppController(app = oneConnectionApp)
        showSettings(c, SettingsPage.CONNECTIONS)
        onNodeWithTag("settings_connection_name_parent_1").performScrollTo().assertIsDisplayed()
        onNodeWithTag("settings_connection_rename_parent_1").performScrollTo().performClick()
        onNodeWithTag("rename_connection_save").performClick()
        onNodeWithTag("dialog_rename_connection").assertIsDisplayed()
        onNodeWithTag("settings_connection_forget_parent_1").assertExists()
    }
}
