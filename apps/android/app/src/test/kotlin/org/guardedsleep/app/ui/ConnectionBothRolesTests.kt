@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.assertTextContains
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.runComposeUiTest
import org.guardedsleep.app.ui.common.limitName
import org.guardedsleep.app.ui.screens.SettingsCallbacks
import org.guardedsleep.app.ui.screens.SettingsPage
import org.guardedsleep.app.ui.screens.SettingsScreen
import org.junit.Assert.assertEquals
import org.junit.Test

/** Settings -> Connections with parent and baby connections side by side, and the name limit. */
class ConnectionBothRolesTests : ShotBase() {
    @Test
    fun settingsConnectionsListsBothRolesUnderTheirHeaders() = runComposeUiTest {
        show {
            SettingsScreen(
                FakeAppController(app = bothRolesConnectionsApp),
                SettingsCallbacks({}, {}, {}),
                initialPage = SettingsPage.CONNECTIONS,
            )
        }
        onNodeWithTag("settings_group_paired_parent").assertIsDisplayed()
        onNodeWithTag("settings_group_paired_baby").performScrollTo().assertIsDisplayed()
        onNodeWithTag("settings_connection_name_parent_2").assertTextContains("Travel")
        onNodeWithTag("settings_connection_name_baby_1")
            .performScrollTo()
            .assertTextContains("Travel cot")
    }

    @Test
    fun renameAndForgetActOnTheRowsOwnRole() = runComposeUiTest {
        val c = FakeAppController(app = bothRolesConnectionsApp)
        showSettings(c, SettingsPage.CONNECTIONS)
        renameConnection("settings_connection_rename_baby_1", "!")
        assertEquals("renameConnection:BABY:1", c.calls.last())
        assertEquals("!Travel cot", c.appFlow.value.babyConnections.single().name)
        assertEquals("Home", c.appFlow.value.parentConnections.first().name)

        forgetConnection("settings_connection_forget_baby_1")
        assertEquals("forgetConnection:BABY:1", c.calls.last())
        assertEquals(emptyList<String>(), c.appFlow.value.babyConnections.map { it.id.value })
        assertEquals(listOf("1", "2"), c.appFlow.value.parentConnections.map { it.id.value })
    }

    @Test
    fun bothRolesAreReadOnlyWhileMonitoring() = runComposeUiTest {
        val c = FakeAppController(app = bothRolesConnectionsApp.copy(monitoring = true))
        showSettings(c, SettingsPage.CONNECTIONS)
        onNodeWithTag("settings_connections_read_only").assertIsDisplayed()
        onNodeWithTag("settings_connection_rename_baby_1").assertDoesNotExist()
        onNodeWithTag("settings_connection_forget_baby_1").assertDoesNotExist()
        onNodeWithTag("settings_connection_rename_parent_1").assertDoesNotExist()
    }

    @Test
    fun theOverviewGroupsBothRolesAndMarksOnlyTheSessionRolesConnection() = runComposeUiTest {
        val c = FakeAppController(app = bothRolesConnectionsApp.copy(monitoring = true))
        showSettings(c)
        onNodeWithTag("settings_connections_role_parent", useUnmergedTree = true)
            .assertIsDisplayed()
        onNodeWithTag("settings_connections_role_baby", useUnmergedTree = true).assertIsDisplayed()
        onNodeWithTag("settings_connection_row_baby_1", useUnmergedTree = true).assertIsDisplayed()
        // One connection is in use: the parent's, not the baby row of the same id.
        onNodeWithTag("settings_connection_in_use").assertIsDisplayed()
    }

    @Test
    fun openAtStartOffersTheBabyDefaultNextToTheParentOnes() = runComposeUiTest {
        val c = FakeAppController(app = bothRolesConnectionsApp)
        show {
            SettingsScreen(
                c,
                SettingsCallbacks({}, {}, {}),
                initialPage = SettingsPage.OPEN_AT_START,
            )
        }
        onNodeWithTag("settings_baby_default_1").performScrollTo().assertIsSelected().performClick()
        assertEquals("setDefaultConnection:BABY:1", c.calls.last())
    }

    @Test
    fun theNameLimitCountsCodePointsNotChars() {
        val emoji = "\uD83D\uDE34" // two chars, one code point
        assertEquals(emoji.repeat(30), limitName(emoji.repeat(30)))
        assertEquals(emoji.repeat(30), limitName(emoji.repeat(40)))
        assertEquals("a".repeat(30), limitName("a".repeat(31)))
    }
}
