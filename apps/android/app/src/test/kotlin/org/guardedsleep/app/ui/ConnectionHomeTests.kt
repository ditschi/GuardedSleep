@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsOff
import androidx.compose.ui.test.assertIsOn
import androidx.compose.ui.test.assertTextContains
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.runComposeUiTest
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.screens.HomeScreen
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** The connection rows on the parent and baby home (`device-setup` scenarios). */
class ConnectionHomeTests : ShotBase() {
    @Test
    fun withOneSavedPairingTheHomeShowsItsRowAndSetUpNewDevices() = runComposeUiTest {
        show { HomeScreen(FakeAppController(app = oneConnectionApp), {}) }
        onNodeWithTag("connection_row_parent_1").assertIsDisplayed()
        onNodeWithTag("home_new_pairing_parent").performScrollTo().assertIsDisplayed()
    }

    @Test
    fun withTwoBothRowsStartTheirOwnConnectionAndSetUpStaysOffered() = runComposeUiTest {
        val c = FakeAppController(app = twoConnectionsApp)
        show { HomeScreen(c, {}) }
        onNodeWithTag("home_connection_name_parent_1", useUnmergedTree = true)
            .assertTextContains("Home")
        onNodeWithTag("home_connection_name_parent_2", useUnmergedTree = true)
            .assertTextContains("Travel")
        onNodeWithTag("connection_row_parent_2").performClick()
        assertEquals(listOf("startConnection:PARENT:2"), c.calls)
        // Set-up is always offered; two of five saved is no cap line.
        onNodeWithTag("home_new_pairing_parent").assertExists()
        onNodeWithTag("home_cap_line_parent").assertDoesNotExist()
        // Only a parent pairing: the baby role is a card of its own with its set-up button.
        onNodeWithTag("home_role_card_baby").assertExists()
        onNodeWithTag("home_new_pairing_baby").assertExists()
    }

    @Test
    fun theRowButtonsSitOnTheSameLineAsTheNameAndTheRowStaysLow() = runComposeUiTest {
        show { HomeScreen(FakeAppController(app = oneConnectionApp), {}) }
        val row =
            onNodeWithTag("connection_row_parent_1").performScrollTo().getUnclippedBoundsInRoot()
        val name =
            onNodeWithTag("home_connection_name_parent_1", useUnmergedTree = true)
                .getUnclippedBoundsInRoot()
        listOf("connection_rename_button_parent_1", "connection_forget_button_parent_1").forEach {
            val b = onNodeWithTag(it, useUnmergedTree = true).getUnclippedBoundsInRoot()
            assertTrue("$it starts at the name's line: $b vs $name", b.top < name.bottom)
            assertTrue("$it is at least 48 dp high", b.bottom - b.top >= 48.dp)
        }
        assertTrue("the row is at most 72 dp high: $row", row.bottom - row.top <= 72.dp)
    }

    @Test
    fun theDefaultRoleStarExposesTheSelectedState() = runComposeUiTest {
        val app = bothRolesConnectionsApp.copy(defaultRole = Role.BABY)
        show { HomeScreen(FakeAppController(app = app), {}) }
        onNodeWithTag("role_default_star_baby").performScrollTo().assertIsOn()
        onNodeWithTag("role_default_star_parent").performScrollTo().assertIsOff()
    }

    @Test
    fun renameAndForgetOnTheRowActOnItsOwnRole() = runComposeUiTest {
        val c = FakeAppController(app = bothRolesConnectionsApp)
        show { HomeScreen(c, {}) }
        renameConnection("connection_rename_button_baby_1", "!")
        assertEquals("renameConnection:BABY:1", c.calls.last())
        assertEquals("!Travel cot", c.appFlow.value.babyConnections.single().name)
        assertEquals("Home", c.appFlow.value.parentConnections.first().name)

        forgetConnection("connection_forget_button_baby_1")
        assertEquals("forgetConnection:BABY:1", c.calls.last())
        assertEquals(emptyList<String>(), c.appFlow.value.babyConnections.map { it.id.value })
        assertEquals(listOf("1", "2"), c.appFlow.value.parentConnections.map { it.id.value })
    }

    @Test
    fun anEmptyNameIsRejectedInTheRenameDialog() = runComposeUiTest {
        val c = FakeAppController(app = oneConnectionApp)
        show { HomeScreen(c, {}) }
        onNodeWithTag("connection_rename_button_parent_1").performScrollTo().performClick()
        onNodeWithTag("rename_dialog_save").performClick()
        onNodeWithTag("rename_dialog").assertIsDisplayed()
        assertEquals(emptyList<String>(), c.calls)
    }

    @Test
    fun aSavedConnectionDoesNotScanOnEntry() = runComposeUiTest {
        val c = FakeAppController(app = oneConnectionApp)
        show { HomeScreen(c, {}, autoScanned = false) }
        waitForIdle()
        assertEquals(emptyList<String>(), c.calls)
    }

    @Test
    fun theBabyHomeDoesNotScanOnEntry() = runComposeUiTest {
        val baby = FakeAppController(app = noConnectionsApp.copy(role = Role.BABY))
        show { HomeScreen(baby, {}, autoScanned = false) }
        waitForIdle()
        assertEquals(emptyList<String>(), baby.calls)
    }

    @Test
    fun homeHasNoDefaultOrAutoConnectControlsAndNoOpenAtStartLink() = runComposeUiTest {
        show { HomeScreen(FakeAppController(app = twoConnectionsApp), {}) }
        onNodeWithTag("home_auto_connect").assertDoesNotExist()
        onNodeWithTag("role_default_toggle").assertDoesNotExist()
        onNodeWithTag("switch_mode").assertDoesNotExist()
        onNodeWithTag("home_open_at_start").assertDoesNotExist()
    }
}
