@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.runComposeUiTest
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.model.InviteEntryUi
import org.guardedsleep.app.ui.model.InviteRefusalUi
import org.guardedsleep.app.ui.model.InviteUi
import org.guardedsleep.app.ui.model.ManageEntryUi
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.ParentMonitorScreen
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** "Invite a parent device" on the monitor (`parent-invites-parent`, slice 5). */
class InviteUiTest : ShotBase() {
    private fun state(entry: InviteEntryUi, invite: InviteUi? = null) =
        ParentMonitorState(
            link = Connected,
            manageEntry = ManageEntryUi.AVAILABLE,
            inviteEntry = entry,
            invite = invite,
        )

    private fun ComposeUiTest.parent(p: ParentMonitorState): FakeAppController {
        val controller = FakeAppController(app = monitoringNursery, parent = p)
        setContent {
            CompositionLocalProvider(LocalUiEnv provides TestEnv) {
                GuardedSleepTheme(Theme.DARK) { ParentMonitorScreen(controller, {}) }
            }
        }
        return controller
    }

    // spec: parent-invite/mum-invites-from-her-own-phone
    @Test
    fun theEntryAsksTheControllerAndNothingElse() = runComposeUiTest {
        val controller = parent(state(InviteEntryUi.AVAILABLE))
        onNodeWithTag("invite_entry").performClick()
        assertEquals(listOf("requestInvite"), controller.calls)
    }

    // spec: parent-invite/no-secure-screen-lock-failure-guard
    @Test
    fun withoutAScreenLockTheEntryOnlySaysSo() = runComposeUiTest {
        val controller = parent(state(InviteEntryUi.NEEDS_SCREEN_LOCK))
        onNodeWithTag("invite_no_lock")
            .assertTextEquals("Set a screen lock to invite a parent device")
        onNodeWithTag("invite_entry").assertIsNotEnabled()
        assertTrue(controller.calls.isEmpty())
    }

    // spec: parent-invite/old-baby-unit
    @Test
    fun anOldBabyUnitSaysToUpdateAndOffersNothing() = runComposeUiTest {
        parent(state(InviteEntryUi.NEEDS_UPDATE))
        onNodeWithTag("invite_entry").assertIsNotEnabled()
    }

    // spec: parent-invite/web-client
    @Test
    fun aHiddenEntryShowsNothing() = runComposeUiTest {
        parent(state(InviteEntryUi.HIDDEN))
        onNodeWithTag("invite_entry").assertDoesNotExist()
    }

    // spec: parent-invite/no-copy-no-share
    // spec: pairing/no-send-action
    @Test
    fun theCodeScreenHasCancelAndNoCopyShareOrSave() = runComposeUiTest {
        val controller =
            parent(state(InviteEntryUi.AVAILABLE, InviteUi.Showing("guardedsleep-invite-text", 0L)))
        onNodeWithTag("invite_screen").assertIsDisplayed()
        onNodeWithTag("invite_qr").assertIsDisplayed()
        for (tag in listOf("invite_copy", "invite_share", "invite_save", "invite_text")) {
            onNodeWithTag(tag).assertDoesNotExist()
        }
        onNodeWithTag("invite_cancel").performClick()
        assertEquals(listOf("cancelInvite"), controller.calls)
    }

    // spec: parent-invite/mum-adds-grandma-s-tablet
    @Test
    fun theConfirmationNamesTheDeviceAndItsCode() = runComposeUiTest {
        val controller =
            parent(state(InviteEntryUi.AVAILABLE, InviteUi.Joined("Grandma's tablet", "4821")))
        onNodeWithTag("invite_dialog_title").assertTextEquals("Grandma's tablet wants to join")
        onNodeWithTag("invite_check").assertTextEquals("Code: 4821")
        onNodeWithTag("invite_dialog_add").performClick()
        onNodeWithTag("invite_dialog_decline").performClick()
        assertEquals(listOf("confirmInvite true", "confirmInvite false"), controller.calls)
    }

    // spec: parent-invite/two-devices-race-attack
    @Test
    fun aRefusalIsToldInPlainWords() = runComposeUiTest {
        parent(state(InviteEntryUi.AVAILABLE, InviteUi.Refused(InviteRefusalUi.BURNED)))
        onNodeWithTag("invite_refused").assertTextEquals("Two devices tried to join. Start again.")
    }
}
