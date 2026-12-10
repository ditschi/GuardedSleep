@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.ui.semantics.Role as SemanticsRole
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.state.ToggleableState
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.runComposeUiTest
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.ui.model.Role
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * Home with one card per role: single role, the star and the order (`device-setup` "Role cards").
 */
class HomeRoleCardsTest : HomeRoleCardsBase() {
    private val parentsOnly = noConnectionsApp.copy(paired = true, parentConnections = rows(1))
    private val babyOnly =
        noConnectionsApp.copy(role = Role.BABY, paired = true, babyConnections = rows(1))

    // spec: device-setup/single-role
    @Test
    fun aPairedBabyRoleShowsBothCardsTheBabyFirstAndNoStar() = runComposeUiTest {
        home(babyOnly)

        onNodeWithTag("home_role_card_baby").assertExists()
        onNodeWithTag("home_role_card_parent").assertExists()
        assertTrue("paired role first", top("home_role_card_baby") < top("home_role_card_parent"))
        onNodeWithTag("home_list_label_baby")
            .performScrollTo()
            .assertTextEquals("Paired parent devices")
        onNodeWithTag("home_new_pairing_baby")
            .performScrollTo()
            .assertTextEquals("Add another parent device")
        // The unpaired card: first-device label, no list label, no empty line, no star.
        onNodeWithTag("home_new_pairing_parent")
            .performScrollTo()
            .assertTextEquals("Add baby device")
        onNodeWithTag("home_list_label_parent").assertDoesNotExist()
        onNodeWithTag("home_empty_parent").assertDoesNotExist()
        onNodeWithTag("role_other_line").assertDoesNotExist()
        onNodeWithTag("role_default_star_baby").assertDoesNotExist()
        onNodeWithTag("role_default_star_parent").assertDoesNotExist()
    }

    // spec: device-setup/single-role
    @Test
    fun theUnpairedCardsButtonSetsThatRoleUp() = runComposeUiTest {
        val c = home(parentsOnly)

        onNodeWithTag("home_new_pairing_baby")
            .performScrollTo()
            .assertTextEquals("Add parent device")
        onNodeWithTag("home_new_pairing_baby").performClick()
        assertEquals(listOf("setUpNewDevices:BABY"), c.calls.filter { it.startsWith("setUp") })
    }

    // spec: device-setup/role-cards
    @Test
    fun bothPairedRolesShowTheDefaultRoleFirstAndTheStarMovesIt() = runComposeUiTest {
        val c = home(both)

        assertTrue("default first", top("home_role_card_baby") < top("home_role_card_parent"))
        onNodeWithTag("home_list_label_baby").assertExists()
        onNodeWithTag("home_list_label_parent").assertExists()

        onNodeWithTag("role_default_star_parent").performScrollTo().performClick()
        assertEquals("setDefaultRole:PARENT", c.calls.last())
        waitForIdle()
        assertTrue("moved up", top("home_role_card_parent") < top("home_role_card_baby"))
    }

    // spec: device-setup/role-cards
    @Test
    fun theFavouriteStarIsASwitchWithItsNameAndStateDescription() = runComposeUiTest {
        home(both)

        val on = onNodeWithTag("role_default_star_baby").performScrollTo().fetchSemanticsNode()
        assertEquals(SemanticsRole.Switch, on.config[SemanticsProperties.Role])
        assertEquals(ToggleableState.On, on.config[SemanticsProperties.ToggleableState])
        assertEquals(
            listOf("Favourite, As baby device"),
            on.config[SemanticsProperties.ContentDescription],
        )
        assertEquals("Opens first", on.config[SemanticsProperties.StateDescription])

        val off = onNodeWithTag("role_default_star_parent").performScrollTo().fetchSemanticsNode()
        assertEquals(ToggleableState.Off, off.config[SemanticsProperties.ToggleableState])
        assertEquals("Open Parent device first", off.config[SemanticsProperties.StateDescription])
        assertTrue(
            "star target is at least 48 dp",
            onNodeWithTag("role_default_star_parent").getUnclippedBoundsInRoot().let {
                it.right - it.left >= 47.9.dp && it.bottom - it.top >= 47.9.dp
            },
        )
    }
}
