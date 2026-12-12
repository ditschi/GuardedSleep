@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.runComposeUiTest
import androidx.compose.ui.unit.height
import androidx.compose.ui.unit.width
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.LocalManageGate
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.common.ManageAccess
import org.guardedsleep.app.ui.common.ManageGate
import org.guardedsleep.app.ui.model.BabyMonitorState
import org.guardedsleep.app.ui.model.ManageAnswerUi
import org.guardedsleep.app.ui.model.ManageEntryUi
import org.guardedsleep.app.ui.model.ManagePlaceUi
import org.guardedsleep.app.ui.model.ManagePlacesUi
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.BabyMonitorScreen
import org.guardedsleep.app.ui.screens.ParentMonitorScreen
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** "Manage places" on the manager's device (`parent-manager-role`, slice 5). */
class ManagePlacesUiTest : ShotBase() {
    private val mum = place(1, "Mum's phone", 1).copy(connected = true, manager = true, you = true)
    private val dad = place(2, "Dad's phone", 2).copy(connected = true)
    private val tablet = place(3, "Grandma's tablet", 3).copy(removable = true)

    private fun place(id: Long, name: String, position: Int) =
        ManagePlaceUi(id, name, position, false, false, false, false)

    private fun manager(
        places: List<ManagePlaceUi> = listOf(mum, dad, tablet),
        answer: ManageAnswerUi? = null,
    ) =
        ParentMonitorState(
            link = Connected,
            manageEntry = ManageEntryUi.AVAILABLE,
            places = ManagePlacesUi(places, connected = 2, changesLeft = 3, answer = answer),
        )

    private fun ComposeUiTest.parent(
        controller: FakeAppController,
        access: ManageAccess = ManageAccess.ALLOWED,
    ) = setContent {
        CompositionLocalProvider(
            LocalUiEnv provides TestEnv,
            LocalManageGate provides ManageGate { access },
        ) {
            GuardedSleepTheme(Theme.DARK) { ParentMonitorScreen(controller, {}) }
        }
    }

    private fun fake(state: ParentMonitorState) =
        FakeAppController(app = monitoringNursery, parent = state)

    private fun ComposeUiTest.open() = onNodeWithTag("manage_places_entry").performClick()

    // spec: parent-manager/looking-at-the-places
    @Test
    fun theListNamesEachDeviceWithItsStateAndOffersRemoveOnlyWhereTheBabyAccepts() =
        runComposeUiTest {
            val controller = fake(manager())
            parent(controller)
            open()
            assertEquals(listOf("requestManagePlaces"), controller.calls)
            onNodeWithTag("manage_place_1")
                .assertTextEquals("Mum's phone (this device) · Manager · Connected")
            onNodeWithTag("manage_place_2").assertTextEquals("Dad's phone · Connected")
            onNodeWithTag("manage_place_3").assertTextEquals("Grandma's tablet · Not connected")
            onNodeWithTag("manage_remove_3").assertIsDisplayed()
            onNodeWithTag("manage_remove_1").assertDoesNotExist()
            onNodeWithTag("manage_remove_2").assertDoesNotExist()
        }

    // spec: parent-manager/empty-device-name
    @Test
    fun aDeviceWithoutANameShowsItsPosition() = runComposeUiTest {
        parent(fake(manager(listOf(mum, dad, place(3, "", 3)))))
        open()
        onNodeWithTag("manage_place_3").assertTextEquals("Parent device 3 · Not connected")
    }

    // spec: parent-manager/dialog-text
    @Test
    fun theDialogNamesTheDeviceAndOffersEqualKeepAndRemove() = runComposeUiTest {
        val controller = fake(manager())
        parent(controller)
        open()
        onNodeWithTag("manage_remove_3").performClick()
        onNodeWithTag("manage_dialog_title").assertTextEquals("Remove Grandma's tablet?")
        onNodeWithTag("manage_dialog_body").assertIsDisplayed()
        val keep = onNodeWithTag("manage_dialog_keep").getUnclippedBoundsInRoot()
        val remove = onNodeWithTag("manage_dialog_remove").getUnclippedBoundsInRoot()
        assertEquals(keep.width.value, remove.width.value, 0.01f)
        assertEquals(keep.height.value, remove.height.value, 0.01f)
        assertEquals(listOf("requestManagePlaces"), controller.calls)
        onNodeWithTag("manage_dialog_remove").performClick()
        assertEquals(listOf("requestManagePlaces", "removeParentDevice 3"), controller.calls)
    }

    // spec: parent-manager/unlock-first
    @Test
    fun overTheLockScreenNothingIsListedOrSentUntilTheUserTapsAgain() = runComposeUiTest {
        val controller = fake(manager())
        parent(controller, ManageAccess.NEEDS_UNLOCK)
        open()
        assertTrue(controller.calls.isEmpty())
        onNodeWithTag("manage_places_screen").assertDoesNotExist()
        onNodeWithTag("manage_places_unlock")
            .assertTextEquals(str(R.string.native_ui_manage_unlock_first))
    }

    // spec: parent-manager/no-screen-lock-set-failure-guard
    @Test
    fun withoutASecureScreenLockTheScreenSaysSoAndSendsNothing() = runComposeUiTest {
        val controller = fake(manager())
        parent(controller, ManageAccess.NO_SECURE_LOCK)
        open()
        onNodeWithTag("manage_places_no_lock")
            .assertTextEquals(str(R.string.native_ui_manage_no_lock))
        assertTrue(controller.calls.isEmpty())
    }

    // spec: parent-manager/removal-loop-attack
    @Test
    fun aRefusedFourthChangeSaysNoMoreChangesTonight() = runComposeUiTest {
        parent(fake(manager(answer = ManageAnswerUi.NO_MORE_CHANGES)))
        open()
        onNodeWithTag("manage_places_answer").assertTextEquals("No more changes tonight")
    }

    // spec: parent-manager/old-baby-unit
    @Test
    fun anOldBabyUnitMakesTheEntrySayUpdateAndSendsNothing() = runComposeUiTest {
        val controller =
            fake(ParentMonitorState(link = Connected, manageEntry = ManageEntryUi.NEEDS_UPDATE))
        parent(controller)
        onNodeWithTag("manage_places_entry").assertTextEquals("Update the baby device to use this")
        open()
        assertTrue(controller.calls.isEmpty())
    }

    // spec: parent-manager/dad-s-phone-is-dark
    @Test
    fun theParentNoticeStaysUntilItIsAcknowledged() = runComposeUiTest {
        val controller = fake(ParentMonitorState(link = Connected, removalNotice = 2))
        parent(controller)
        onNodeWithTag("removal_notice_title").assertTextEquals("A parent device was removed")
        onNodeWithTag("removal_notice_count").assertTextEquals("Tonight: 2 changes")
        onNodeWithTag("removal_notice_ok").performClick()
        assertEquals(listOf("acknowledgeRemovalNotice"), controller.calls)
        onNodeWithTag("removal_notice_title").assertDoesNotExist()
    }

    // spec: parent-manager/removal-loop-attack
    @Test
    fun theBabyUnitShowsHowManyChangesWereMadeTonight() = runComposeUiTest {
        val controller =
            FakeAppController(app = BabyApp, baby = BabyMonitorState(removalNotice = 3))
        setContent {
            CompositionLocalProvider(LocalUiEnv provides TestEnv) {
                GuardedSleepTheme(Theme.DARK) { BabyMonitorScreen(controller, {}) }
            }
        }
        onNodeWithTag("removal_notice_count").assertTextEquals("Tonight: 3 changes")
    }
}
