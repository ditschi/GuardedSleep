@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertContentDescriptionEquals
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsNotFocused
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.runComposeUiTest
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.unit.sp
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleOwner
import androidx.lifecycle.LifecycleRegistry
import androidx.lifecycle.compose.LocalLifecycleOwner
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.model.AppState
import org.guardedsleep.app.ui.model.BabyMonitorState
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.ConnectionUi
import org.guardedsleep.app.ui.model.InviteRefusalUi
import org.guardedsleep.app.ui.model.InviteUi
import org.guardedsleep.app.ui.model.ParentDevicesUi
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.ManageParentsScreen
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** "Add parent device" on the unlocked baby unit (`baby-unit-invite`, slice 1). */
class BabyInviteUiTest : ShotBase() {
    private fun saved(count: Int) =
        (1..count).map {
            ConnectionUi(ConnectionId("$it"), "Parent $it", isDefault = false, selected = it == 1)
        }

    private fun babyApp(monitoring: Boolean = true, savedCount: Int = 1) =
        AppState(
            role = Role.BABY,
            onboardingDone = true,
            paired = true,
            monitoring = monitoring,
            babyConnections = saved(savedCount),
        )

    private fun ComposeUiTest.layoutOf(tag: String): TextLayoutResult {
        val results = mutableListOf<TextLayoutResult>()
        onNodeWithTag(tag)
            .fetchSemanticsNode()
            .config
            .getOrNull(SemanticsActions.GetTextLayoutResult)
            ?.action
            ?.invoke(results)
        return results.first()
    }

    private fun ComposeUiTest.screen(
        app: AppState = babyApp(),
        baby: BabyMonitorState = BabyMonitorState(),
    ): FakeAppController {
        val controller = FakeAppController(app = app, baby = baby)
        setContent {
            CompositionLocalProvider(LocalUiEnv provides TestEnv) {
                GuardedSleepTheme(Theme.DARK) { ManageParentsScreen(controller, onBack = {}) }
            }
        }
        return controller
    }

    // spec: parent-invite/grandma-is-added-at-the-cot
    @Test
    fun theButtonAsksTheControllerAndNothingElse() = runComposeUiTest {
        val controller = screen()
        onNodeWithTag("baby_add_parent").performClick()
        assertEquals(listOf("addParentDevice"), controller.calls)
    }

    // spec: parent-invite/no-parent-device-is-connected
    @Test
    fun theButtonIsThereOnlyWhileMonitoring() = runComposeUiTest {
        screen(app = babyApp(monitoring = false))
        onNodeWithTag("baby_add_parent").assertDoesNotExist()
    }

    // spec: parent-invite/ten-parent-devices-saved-failure
    @Test
    fun withTenSavedTheCapTextReplacesTheButton() = runComposeUiTest {
        screen(app = babyApp(savedCount = 10))
        onNodeWithTag("baby_add_parent").assertDoesNotExist()
        onNodeWithTag("baby_add_parent_cap")
            .assertTextEquals("This device already has 10 parent devices")
    }

    // spec: parent-invite/no-copy-no-share
    @Test
    fun theCodeScreenHasCancelAndNoCopyShareOrSave() = runComposeUiTest {
        val controller =
            screen(baby = BabyMonitorState(invite = InviteUi.Showing("secret-text", 0L)))
        onNodeWithTag("baby_invite_screen").assertIsDisplayed()
        onNodeWithTag("baby_invite_code").assertIsDisplayed()
        for (tag in listOf("invite_copy", "invite_share", "invite_save", "invite_text")) {
            onNodeWithTag(tag).assertDoesNotExist()
        }
        // No default focus on an answer: nothing was tapped.
        assertTrue(controller.calls.none { it.startsWith("answerBabyInvite") })
        onNodeWithTag("baby_invite_cancel").performClick()
        assertTrue(controller.calls.contains("cancelBabyInvite"))
    }

    // spec: parent-invite/the-screen-stops-reporting-failure-guard
    @Test
    fun theCodeScreenTellsTheControllerItIsInFront() = runComposeUiTest {
        val controller =
            screen(baby = BabyMonitorState(invite = InviteUi.Showing("secret-text", 0L)))
        waitForIdle()
        assertTrue(controller.calls.contains("babyInviteInFront true"))
    }

    // spec: parent-invite/both-places-held
    @Test
    fun withBothPlacesHeldTheCodeSaysTheNewDeviceWaits() = runComposeUiTest {
        screen(
            baby =
                BabyMonitorState(
                    invite = InviteUi.Showing("secret-text", 0L),
                    parentDevices = ParentDevicesUi(connected = 2, total = 2),
                )
        )
        onNodeWithTag("baby_invite_places_hint").assertIsDisplayed()
    }

    // spec: parent-invite/add
    @Test
    fun theConfirmationNamesTheDeviceAndAnswersThroughTheController() = runComposeUiTest {
        val controller =
            screen(baby = BabyMonitorState(invite = InviteUi.Joined("Grandma's tablet", "4821")))
        onNodeWithTag("baby_invite_dialog_title").assertTextEquals("Grandma's tablet wants to join")
        onNodeWithTag("invite_check").assertTextEquals("Code: 4821")
        onNodeWithTag("invite_check").assertContentDescriptionEquals("Code: 4 8 2 1")
        val layout = layoutOf("invite_check")
        val size = layout.layoutInput.text.spanStyles.maxOf { it.item.fontSize.value }.sp
        assertEquals(
            "the label keeps the body style",
            16f,
            layout.layoutInput.style.fontSize.value,
            4f,
        )
        assertTrue("check code is ${size.value} sp", size.value >= 32f)
        onAllNodes(hasTestTag("invite_check")).assertCountEquals(1)
        onNodeWithTag("baby_invite_add").assertIsNotFocused()
        onNodeWithTag("baby_invite_add").performClick()
        onNodeWithTag("baby_invite_decline").performClick()
        assertTrue(controller.calls.contains("answerBabyInvite true"))
        assertTrue(controller.calls.contains("answerBabyInvite false"))
    }

    // spec: parent-invite/nobody-answers-failure
    @Test
    fun anUnansweredCodeOffersANewOne() = runComposeUiTest {
        val controller =
            screen(baby = BabyMonitorState(invite = InviteUi.Refused(InviteRefusalUi.UNANSWERED)))
        onNodeWithTag("baby_invite_refused")
            .assertTextEquals("Nobody confirmed. Show a new code to try again.")
        onNodeWithTag("baby_invite_new_code").performClick()
        assertTrue(controller.calls.contains("addParentDevice"))
    }

    // spec: parent-invite/ten-parent-devices-saved-failure
    @Test
    fun aFullListOffersNoNewCode() = runComposeUiTest {
        screen(baby = BabyMonitorState(invite = InviteUi.Refused(InviteRefusalUi.FULL)))
        onNodeWithTag("baby_invite_new_code").assertDoesNotExist()
    }

    // spec: parent-invite/baby-unit-locked-while-the-code-shows-failure
    @Test
    fun theScreenLeavingTheFrontTellsTheControllerAndNothingMore() = runComposeUiTest {
        val owner =
            object : LifecycleOwner {
                val registry = LifecycleRegistry.createUnsafe(this)
                override val lifecycle: Lifecycle
                    get() = registry
            }
        owner.registry.currentState = Lifecycle.State.RESUMED
        val controller =
            FakeAppController(
                app = babyApp(),
                baby = BabyMonitorState(invite = InviteUi.Showing("secret-text", 0L)),
            )
        setContent {
            CompositionLocalProvider(
                LocalUiEnv provides TestEnv,
                LocalLifecycleOwner provides owner,
            ) {
                GuardedSleepTheme(Theme.DARK) { ManageParentsScreen(controller, onBack = {}) }
            }
        }
        waitForIdle()
        assertTrue(controller.calls.contains("babyInviteInFront true"))
        runOnUiThread { owner.registry.handleLifecycleEvent(Lifecycle.Event.ON_PAUSE) }
        assertTrue(controller.calls.contains("babyInviteInFront false"))
        assertTrue(controller.calls.none { it.startsWith("answerBabyInvite") })
    }
}
