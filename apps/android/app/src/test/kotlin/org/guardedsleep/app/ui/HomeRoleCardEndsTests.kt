@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.runComposeUiTest
import org.guardedsleep.app.ui.model.Role
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * What closes a Home role card and the page: the cap line and add button, the hint and Forget all.
 */
class HomeRoleCardEndsTests : HomeRoleCardsBase() {
    // spec: device-setup/a-full-role-is-explained
    @Test
    fun theCapLineIsAboveTheAddButtonInsideTheCardAndTheButtonOpensTheSheet() = runComposeUiTest {
        val c = home(noConnectionsApp.copy(paired = true, parentConnections = rows(5)))

        assertTrue(
            "cap line before button",
            top("home_cap_line_parent") < top("home_new_pairing_parent"),
        )
        val card = onNodeWithTag("home_role_card_parent").getUnclippedBoundsInRoot()
        val button = onNodeWithTag("home_new_pairing_parent").getUnclippedBoundsInRoot()
        assertTrue("button inside its card", button.bottom <= card.bottom && button.top >= card.top)
        onNodeWithTag("home_new_pairing_parent").assertTextEquals("Add another baby device")
        onNodeWithTag("home_new_pairing_parent").performClick()
        onNodeWithTag("cap_sheet_parent").assertExists()
        assertEquals(emptyList<String>(), c.calls.filter { it.startsWith("setUp") })
    }

    // spec: device-setup/forget-all-at-the-end-of-the-home-list
    @Test
    fun theLostDeviceHintAndForgetAllAppearOnceAfterTheLastCard() = runComposeUiTest {
        home(both)

        onNodeWithTag("home_lost_device_hint").assertExists()
        onNodeWithTag("home_forget_all").assertExists()
        onAllNodesWithTag("home_lost_device_hint").assertCountEquals(1)
        onAllNodesWithTag("home_forget_all").assertCountEquals(1)
        val lastCard = maxOf(top("home_role_card_baby"), top("home_role_card_parent"))
        assertTrue("after the last card", top("home_lost_device_hint") > lastCard)
        assertTrue("privacy last", top("home_privacy") > top("home_forget_all"))
    }

    // spec: device-setup/forget-all-at-the-end-of-the-home-list
    @Test
    fun withoutAnyRowThereIsNoForgetAll() = runComposeUiTest {
        home(noConnectionsApp.copy(role = Role.BABY))

        onNodeWithTag("home_forget_all").assertDoesNotExist()
        onNodeWithTag("home_lost_device_hint").assertDoesNotExist()
        onNodeWithTag("home_role_card_baby").assertExists()
        onNodeWithTag("home_role_card_parent").assertExists()
    }
}
