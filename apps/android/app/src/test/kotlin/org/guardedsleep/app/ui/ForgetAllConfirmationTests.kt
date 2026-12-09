@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.runComposeUiTest
import org.guardedsleep.app.fixtures.ConnectionUi
import org.guardedsleep.app.ui.screens.HomeScreen
import org.junit.Assert.assertEquals
import org.junit.Test
import org.robolectric.RuntimeEnvironment

/**
 * The "Forget all connections" confirmation (`manage-saved-connections` slice 8, `device-setup`).
 * Nodes are selected by test id; the copy is the English master (design §7).
 */
class ForgetAllConfirmationTests : ShotBase() {
    private fun saved(n: Int) = (1..n).map { ConnectionUi("$it", "Device $it", false, it == 1) }

    // Baby devices are the parent role's slots, parent devices the baby role's.
    private val threeAndTwo =
        bothRolesConnectionsApp.copy(parentConnections = saved(3), babyConnections = saved(2))

    private fun androidx.compose.ui.test.ComposeUiTest.openForgetAll(c: FakeAppController) {
        show { HomeScreen(c, {}) }
        onNodeWithTag("home_forget_all_parent").performScrollTo().performClick()
    }

    // spec: device-setup/forget-all-confirmation
    @Test
    fun theConfirmationNamesHowManyBabyAndParentDevicesAreForgotten() = runComposeUiTest {
        val c = FakeAppController(app = threeAndTwo)
        openForgetAll(c)

        onNodeWithTag("dialog_forget_all").assertIsDisplayed()
        onNodeWithText("Forget all connections?").assertIsDisplayed()
        onNodeWithTag("dialog_forget_all_body")
            .assertTextEquals(
                "This device forgets 3 baby devices and 2 parent devices. To connect again, " +
                    "scan new codes. The other devices still remember this device."
            )
        onNodeWithTag("dialog_forget_all_cancel").assertTextEquals("Keep")
        onNodeWithTag("dialog_forget_all_confirm").assertTextEquals("Forget all")
        assertEquals(emptyList<String>(), c.calls)
    }

    // spec: device-setup/forget-all-confirmation
    @Test
    fun theBodyUsesTheSingularForOneDevice() = runComposeUiTest {
        val c =
            FakeAppController(
                app =
                    bothRolesConnectionsApp.copy(
                        parentConnections = saved(1),
                        babyConnections = saved(1),
                    )
            )
        openForgetAll(c)

        onNodeWithTag("dialog_forget_all_body")
            .assertTextEquals(
                "This device forgets 1 baby device and 1 parent device. To connect again, " +
                    "scan new codes. The other devices still remember this device."
            )
    }

    private fun assertEqualButtons(fontScale: Float) {
        RuntimeEnvironment.setFontScale(fontScale)
        runComposeUiTest {
            openForgetAll(FakeAppController(app = threeAndTwo))
            val keep = onNodeWithTag("dialog_forget_all_cancel").fetchSemanticsNode().size
            val all = onNodeWithTag("dialog_forget_all_confirm").fetchSemanticsNode().size
            assertEquals("button width at font scale $fontScale", keep.width, all.width)
            assertEquals("button height at font scale $fontScale", keep.height, all.height)
        }
    }

    // spec: device-setup/forget-all-confirmation
    @Test fun keepAndForgetAllAreEquallySizedAtNormalFontScale() = assertEqualButtons(1f)

    // spec: device-setup/forget-all-confirmation
    @Test fun keepAndForgetAllAreEquallySizedAtDoubleFontScale() = assertEqualButtons(2f)

    // spec: device-setup/forget-all-confirmation
    @Test
    fun keepClosesTheDialogAndForgetsNothing() = runComposeUiTest {
        val c = FakeAppController(app = threeAndTwo)
        openForgetAll(c)

        onNodeWithTag("dialog_forget_all_cancel").performClick()

        onNodeWithTag("dialog_forget_all").assertDoesNotExist()
        assertEquals(emptyList<String>(), c.calls)
    }

    // spec: device-setup/forget-all-confirmation
    @Test
    fun forgetAllAsksTheControllerOnceAndClosesTheDialog() = runComposeUiTest {
        val c = FakeAppController(app = threeAndTwo)
        openForgetAll(c)

        onNodeWithTag("dialog_forget_all_confirm").performClick()

        onNodeWithTag("dialog_forget_all").assertDoesNotExist()
        assertEquals(listOf("forgetAll"), c.calls)
    }

    // spec: pairing/deletion-that-fails-is-reported-failure
    @Test
    fun aFailedForgetAllSaysSoAndStaysOpen() = runComposeUiTest {
        val c = FakeAppController(app = threeAndTwo).also { it.forgetAllResult = false }
        openForgetAll(c)

        onNodeWithTag("dialog_forget_all_confirm").performClick()

        onNodeWithText("Not every connection could be forgotten. Try again.").assertIsDisplayed()
        onNodeWithTag("dialog_forget_all").assertIsDisplayed()
    }
}
