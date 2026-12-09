@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import android.view.accessibility.AccessibilityEvent
import android.view.accessibility.AccessibilityManager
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
import org.guardedsleep.app.ui.model.AppState
import org.guardedsleep.app.ui.screens.HomeScreen
import org.junit.Assert.assertEquals
import org.junit.Test
import org.robolectric.RuntimeEnvironment
import org.robolectric.Shadows.shadowOf

/**
 * The forget confirmations (`manage-saved-connections` slice 4, `device-setup`): what the trash
 * opens and says. Nodes are selected by test id; the copy is the English master (design §7).
 */
class ForgetConfirmationTests : ShotBase() {
    private val grandmas =
        bothRolesConnectionsApp.copy(
            connections =
                listOf(ConnectionUi("1", "Grandma's", isDefault = false, selected = true)),
            parentConnections =
                listOf(ConnectionUi("1", "Grandma's", isDefault = false, selected = true)),
        )

    private fun ComposeUiTest.openForget(app: AppState, trashTag: String): FakeAppController {
        val c = FakeAppController(app = app)
        show { HomeScreen(c, {}) }
        onNodeWithTag(trashTag).performScrollTo().performClick()
        return c
    }

    // spec: device-setup/trash-never-forgets-on-the-first-tap
    @Test
    fun theTrashOpensTheConfirmationAndForgetsNothing() = runComposeUiTest {
        val c = openForget(grandmas, "connection_forget_button_parent_1")

        onNodeWithTag("dialog_forget").assertIsDisplayed()
        onNodeWithText("Forget Grandma's?").assertIsDisplayed()
        assertEquals(emptyList<String>(), c.calls.filter { it.startsWith("forgetConnection") })
        onNodeWithTag("connection_row_parent_1").assertExists()
        // Keep closes it and still forgets nothing.
        onNodeWithTag("dialog_forget_cancel").performClick()
        onNodeWithTag("dialog_forget").assertDoesNotExist()
        assertEquals(emptyList<String>(), c.calls.filter { it.startsWith("forgetConnection") })
    }

    // spec: device-setup/forget-a-baby-device-on-the-parent
    @Test
    fun theParentSideBodySaysANewCodeIsNeededAndTheBabyDeviceStillKnowsThisOne() =
        runComposeUiTest {
            openForget(grandmas, "connection_forget_button_parent_1")

            onNodeWithTag("dialog_forget_body")
                .assertTextEquals(
                    "This device stops using Grandma's. To use it again, scan a new code. " +
                        "The baby device still knows this device: forget it there too."
                )
            onNodeWithTag("dialog_forget_cancel").assertTextEquals("Keep")
            onNodeWithTag("dialog_forget_confirm").assertTextEquals("Forget")
        }

    // spec: device-setup/forget-a-parent-device-on-the-baby
    @Test
    fun theBabySideBodySaysTheParentDeviceIsNotToldAndOnlySeesTheStop() = runComposeUiTest {
        val app =
            grandmas.copy(
                babyConnections =
                    listOf(ConnectionUi("1", "Dad's phone", isDefault = true, selected = true))
            )
        openForget(app, "connection_forget_button_baby_1")

        onNodeWithText("Forget Dad's phone?").assertIsDisplayed()
        onNodeWithTag("dialog_forget_body")
            .assertTextEquals(
                "Dad's phone can no longer listen. It is not told and only sees that this baby " +
                    "device stopped. To use it again, show a new code."
            )
        onNodeWithTag("dialog_forget_cancel").assertTextEquals("Keep")
        onNodeWithTag("dialog_forget_confirm").assertTextEquals("Forget")
    }

    // spec: device-setup/forget-the-default-connection
    @Test
    fun forgettingTheDefaultAddsTheNoteAndAnotherOneDoesNot() = runComposeUiTest {
        val default =
            grandmas.copy(
                connections =
                    listOf(ConnectionUi("1", "Grandma's", isDefault = true, selected = true)),
                parentConnections =
                    listOf(ConnectionUi("1", "Grandma's", isDefault = true, selected = true)),
            )
        openForget(default, "connection_forget_button_parent_1")
        onNodeWithTag("dialog_forget_default_note")
            .assertTextEquals("Grandma's won't connect automatically any more.")
    }

    // spec: device-setup/forget-the-default-connection
    @Test
    fun aConnectionThatIsNotTheDefaultHasNoNote() = runComposeUiTest {
        openForget(grandmas, "connection_forget_button_parent_1")
        onNodeWithTag("dialog_forget").assertIsDisplayed()
        onNodeWithTag("dialog_forget_default_note").assertDoesNotExist()
    }

    private fun assertEqualButtons(fontScale: Float) {
        RuntimeEnvironment.setFontScale(fontScale)
        runComposeUiTest {
            openForget(grandmas, "connection_forget_button_parent_1")
            val keep = onNodeWithTag("dialog_forget_cancel").fetchSemanticsNode().size
            val forget = onNodeWithTag("dialog_forget_confirm").fetchSemanticsNode().size
            assertEquals("button width at font scale $fontScale", keep.width, forget.width)
            assertEquals("button height at font scale $fontScale", keep.height, forget.height)
        }
    }

    // spec: device-setup/forget-a-baby-device-on-the-parent
    @Test fun keepAndForgetAreEquallySizedAtNormalFontScale() = assertEqualButtons(1f)

    // spec: device-setup/forget-a-parent-device-on-the-baby
    @Test fun keepAndForgetAreEquallySizedAtDoubleFontScale() = assertEqualButtons(2f)

    // spec: device-setup/looking-for-how-to-cut-off-a-lost-phone
    @Test
    fun theEndOfEachHomeListSaysHowToCutOffALostDevice() = runComposeUiTest {
        show { HomeScreen(FakeAppController(app = bothRolesConnectionsApp), {}) }
        val hint = "To stop a lost device from listening, forget it on the baby device."
        onNodeWithTag("home_lost_device_hint_parent").performScrollTo().assertTextEquals(hint)
        onNodeWithTag("home_lost_device_hint_baby").performScrollTo().assertTextEquals(hint)
    }

    private fun announcements(): List<String> =
        shadowOf(
                RuntimeEnvironment.getApplication()
                    .getSystemService(AccessibilityManager::class.java)
            )
            .sentAccessibilityEvents
            .filter { it.eventType == AccessibilityEvent.TYPE_ANNOUNCEMENT }
            .map { it.text.joinToString() }

    // spec: device-setup/dialog-outdated-at-confirm-failure
    @Test
    fun aRefusedForgetIsNotAnnouncedAndClosesTheDialog() = runComposeUiTest {
        shadowOf(
                RuntimeEnvironment.getApplication()
                    .getSystemService(AccessibilityManager::class.java)
            )
            .setEnabled(true)
        val c = FakeAppController(app = grandmas).also { it.refuseForget = true }
        show { HomeScreen(c, {}) }
        onNodeWithTag("connection_forget_button_parent_1").performScrollTo().performClick()

        onNodeWithTag("dialog_forget_confirm").performClick()

        onNodeWithTag("dialog_forget").assertDoesNotExist()
        assertEquals(1, c.calls.count { it.startsWith("forgetConnection") })
        assertEquals(emptyList<String>(), announcements())
    }

    // spec: device-setup/trash-never-forgets-on-the-first-tap
    @Test
    fun aForgetThatWorksIsAnnounced() = runComposeUiTest {
        shadowOf(
                RuntimeEnvironment.getApplication()
                    .getSystemService(AccessibilityManager::class.java)
            )
            .setEnabled(true)
        val c = FakeAppController(app = grandmas)
        show { HomeScreen(c, {}) }
        onNodeWithTag("connection_forget_button_parent_1").performScrollTo().performClick()

        onNodeWithTag("dialog_forget_confirm").performClick()

        assertEquals(listOf("Grandma's forgotten"), announcements())
    }
}
