@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.runComposeUiTest
import org.guardedsleep.app.ui.model.AppState
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.ConnectionUi
import org.guardedsleep.app.ui.screens.HomeScreen
import org.junit.Assert.assertEquals
import org.junit.Test

/**
 * A full role is explained (`manage-saved-connections` slice 6, `device-setup`): button labels,
 * count line, cap sheet. Nodes are selected by test id; the copy is the English master (design §7).
 */
class FullRoleTests : ShotBase() {
    private fun rows(n: Int, days: List<Int?> = emptyList(), names: List<String?> = emptyList()) =
        (1..n).map {
            ConnectionUi(
                ConnectionId("$it"),
                names.getOrNull(it - 1),
                isDefault = it == 1,
                selected = it == 1,
                lastUsedDay = days.getOrNull(it - 1),
            )
        }

    private fun parentWith(list: List<ConnectionUi>): AppState =
        noConnectionsApp.copy(
            paired = true,
            connections = list,
            parentConnections = list,
        )

    private fun ComposeUiTest.home(app: AppState): FakeAppController {
        val c = FakeAppController(app = app)
        show { HomeScreen(c, {}) }
        return c
    }

    private fun setUps(c: FakeAppController) = c.calls.filter { it.startsWith("setUpNewDevices") }

    // spec: device-setup/button-labels
    @Test
    fun theAddButtonsNameWhatTheyDo() = runComposeUiTest {
        home(parentWith(rows(1)))

        onNodeWithTag("home_new_pairing_parent")
            .performScrollTo()
            .assertTextEquals("Connect to a new baby device")
        // With only a parent pairing the baby role is one line, not a second button.
        onNodeWithTag("role_other_line")
            .performScrollTo()
            .assertTextEquals("Use this device as a baby device too")
    }

    // spec: device-setup/four-saved
    @Test
    fun withFourSavedThereIsNoCountLineAndTheButtonStartsPairing() = runComposeUiTest {
        val c = home(parentWith(rows(4)))

        onNodeWithTag("home_cap_line_parent").assertDoesNotExist()
        onNodeWithTag("home_new_pairing_parent").performScrollTo().performClick()

        assertEquals(listOf("setUpNewDevices:PARENT"), setUps(c))
        onNodeWithTag("cap_sheet_parent").assertDoesNotExist()
    }

    // spec: device-setup/five-saved
    @Test
    fun withFiveSavedTheButtonStaysAndOpensTheCapSheetInsteadOfPairing() = runComposeUiTest {
        val c = home(parentWith(rows(5)))

        onNodeWithTag("home_cap_line_parent").performScrollTo().assertTextEquals("5 of 5 saved")
        onNodeWithTag("home_new_pairing_parent").performScrollTo().performClick()

        onNodeWithTag("cap_sheet_parent").assertExists()
        onNodeWithText("This device already has 5 baby devices", substring = true).assertExists()
        assertEquals(emptyList<String>(), setUps(c))
    }

    // spec: device-setup/five-saved
    @Test
    fun theCapSheetIsSortedLeastRecentlyUsedFirstAndNeverUsedBeforeThat() = runComposeUiTest {
        val days = listOf(20_797, null, 20_790, 20_799, 20_795)
        home(parentWith(rows(5, days)))
        onNodeWithTag("home_new_pairing_parent").performScrollTo().performClick()

        val order =
            (1..5)
                .map { "$it" }
                .sortedBy {
                    onNodeWithTag("cap_sheet_forget_$it").fetchSemanticsNode().positionInRoot.y
                }

        assertEquals(listOf("2", "3", "5", "1", "4"), order)
    }

    // spec: device-setup/five-saved
    @Test
    fun eachTrashOfTheCapSheetOpensTheForgetConfirmation() = runComposeUiTest {
        val c = home(parentWith(rows(5, names = listOf("A", "B", "C", "D", "E"))))
        onNodeWithTag("home_new_pairing_parent").performScrollTo().performClick()

        onNodeWithTag("cap_sheet_forget_3").performClick()

        onNodeWithTag("dialog_forget").assertExists()
        onNodeWithText("Forget C?").assertExists()
        assertEquals(emptyList<String>(), c.calls.filter { it.startsWith("forgetConnection") })
    }

    // spec: device-setup/make-room-for-a-new-device
    @Test
    fun afterAForgetTheSheetOffersTheAddActionAndPairingStartsOnlyOnTap() = runComposeUiTest {
        val c = home(parentWith(rows(5, names = listOf("A", "B", "C", "Travel cot", "E"))))
        onNodeWithTag("home_new_pairing_parent").performScrollTo().performClick()
        onNodeWithTag("cap_sheet_new_pairing_parent").assertIsNotEnabled()

        onNodeWithTag("cap_sheet_forget_4").performClick()
        onNodeWithTag("dialog_forget_confirm").performClick()

        onNodeWithTag("cap_sheet_new_pairing_parent")
            .assertIsEnabled()
            .assertTextEquals("Connect to a new baby device")
        assertEquals(emptyList<String>(), setUps(c))
        onNodeWithTag("cap_sheet_new_pairing_parent").performClick()
        assertEquals(listOf("setUpNewDevices:PARENT"), setUps(c))
    }

    // spec: device-setup/baby-device-full
    @Test
    fun aBabyWithFiveSavedShowsTheCountAndACapSheetThatSaysShowANewCode() = runComposeUiTest {
        val app = parentWith(rows(1)).copy(babyConnections = rows(5))
        val c = home(app)

        onNodeWithTag("home_cap_line_baby").performScrollTo().assertTextEquals("5 of 5 saved")
        onNodeWithTag("home_new_pairing_baby").performScrollTo().performClick()

        onNodeWithTag("cap_sheet_baby").assertExists()
        onNodeWithText("This device already has 5 parent devices", substring = true).assertExists()
        onNodeWithText("show a new code", substring = true).assertExists()
        assertEquals(emptyList<String>(), setUps(c))
        onNodeWithTag("cap_sheet_new_pairing_baby").assertIsNotEnabled()
    }
}
