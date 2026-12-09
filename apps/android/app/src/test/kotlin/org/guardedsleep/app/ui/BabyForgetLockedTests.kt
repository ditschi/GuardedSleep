@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.runComposeUiTest
import org.guardedsleep.app.fixtures.ConnectionUi
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.screens.HomeScreen
import org.junit.Assert.assertEquals
import org.junit.Test

/**
 * The baby unit's parent list while it monitors (`baby-hub-five-parents` slice 6, `device-setup`): a
 * parent that is not connected can be forgotten, a connected one shows the note instead of the
 * trash. Nodes are selected by test id (design §8).
 */
class BabyForgetLockedTests : ShotBase() {
    private val monitoringBaby =
        bothRolesConnectionsApp.copy(
            role = Role.BABY,
            monitoring = true,
            babyConnections =
                listOf(
                    ConnectionUi("1", "Dad's phone", isDefault = true, selected = true)
                        .copy(connected = true),
                    ConnectionUi("2", "Mum's phone", isDefault = false, selected = false),
                ),
        )

    // Home is unreachable while monitoring; the unlocked parent list of the kiosk screen reuses
    // these rows.
    // spec: device-setup/connected-parent-cannot-be-forgotten
    @Test
    fun aConnectedParentShowsTheNoteInsteadOfTheTrash() = runComposeUiTest {
        val c = FakeAppController(app = monitoringBaby)
        show { HomeScreen(c, {}) }

        onNodeWithTag("connection_connected_note_baby_1").performScrollTo().assertIsDisplayed()
        onNodeWithTag("connection_forget_button_baby_1").assertDoesNotExist()
        onNodeWithTag("connection_baby_monitoring_dialog").assertDoesNotExist()
    }

    // spec: device-setup/forget-a-parent-that-is-not-connected-during-the-night
    @Test
    fun aParentThatIsNotConnectedOpensTheForgetConfirmationAndForgetsOnConfirm() =
        runComposeUiTest {
            val c = FakeAppController(app = monitoringBaby)
            show { HomeScreen(c, {}) }

            onNodeWithTag("connection_forget_button_baby_2").performScrollTo().performClick()

            onNodeWithTag("connection_baby_monitoring_dialog").assertDoesNotExist()
            onNodeWithTag("dialog_forget").assertIsDisplayed()
            onNodeWithText("Forget Mum's phone?").assertIsDisplayed()
            onNodeWithTag("dialog_forget_confirm").performClick()
            assertEquals(
                1,
                c.calls.count { it == "forgetConnection:BABY:2" },
            )
            onNodeWithTag("connection_connected_note_baby_2").assertDoesNotExist()
        }
}
