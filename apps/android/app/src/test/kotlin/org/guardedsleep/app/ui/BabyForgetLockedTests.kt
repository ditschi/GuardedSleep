@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertTextEquals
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
 * The baby unit's trash while it monitors (`manage-saved-connections` slice 7, `device-setup`): the
 * note dialog replaces the forget confirmation. Nodes are selected by test id (design §8).
 */
class BabyForgetLockedTests : ShotBase() {
    private val monitoringBaby =
        bothRolesConnectionsApp.copy(
            role = Role.BABY,
            monitoring = true,
            babyConnections =
                listOf(
                    ConnectionUi("1", "Dad's phone", isDefault = true, selected = true),
                    ConnectionUi("2", "Mum's phone", isDefault = false, selected = false),
                ),
        )

    private fun ComposeUiTest.assertNoteOnTrashOf(id: String) {
        val c = FakeAppController(app = monitoringBaby)
        show { HomeScreen(c, {}) }

        onNodeWithTag("connection_forget_button_baby_$id").performScrollTo().performClick()

        onNodeWithTag("connection_baby_monitoring_dialog").assertIsDisplayed()
        onNodeWithText("Stop monitoring to forget a parent device.").assertIsDisplayed()
        onNodeWithTag("dialog_forget").assertDoesNotExist()
        onNodeWithTag("connection_baby_monitoring_close").assertTextEquals("Close")
        onNodeWithTag("connection_baby_monitoring_close").performClick()
        onNodeWithTag("connection_baby_monitoring_dialog").assertDoesNotExist()
        assertEquals(emptyList<String>(), c.calls.filter { it.startsWith("forgetConnection") })
    }

    // Home is unreachable while monitoring; `baby-hub-five-parents` reuses this dialog from the
    // baby's unlocked parent list.
    // "No forget while monitoring": unmarked, `baby-hub-five-parents` removes the scenario.
    @Test fun theTrashOfTheFirstParentOpensTheNote() = runComposeUiTest { assertNoteOnTrashOf("1") }

    // "No forget while monitoring": unmarked, `baby-hub-five-parents` removes the scenario.
    @Test
    fun theTrashOfTheSecondParentOpensTheNote() = runComposeUiTest { assertNoteOnTrashOf("2") }
}
