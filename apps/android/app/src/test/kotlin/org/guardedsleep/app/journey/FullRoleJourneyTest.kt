package org.guardedsleep.app.journey

import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.Role
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

/**
 * A full role is explained (`manage-saved-connections` slice 6, `device-setup`): the add buttons'
 * labels, the count line and cap sheet at the cap, making room, the baby device that never starts
 * an invite at its cap. Nodes are selected by the test ids of design §8 only.
 */
class FullRoleJourneyTest : JourneyHost() {
    private fun today() = (phones.wallMs() / MS_PER_DAY).toInt()

    /** Home of the parent role with [count] saved connections, the given days last used. */
    private fun parentHome(count: Int, days: List<Int?> = emptyList()): List<String> {
        chooseRoleAndFinishSetup(Device.PARENT, Role.PARENT)
        awaitShown(Device.PARENT, "parent_pair_cancel")
        tap(Device.PARENT, "parent_pair_cancel")
        phones.seedSavedPairings(Role.PARENT, count, days)
        restart(Device.PARENT)
        awaitShown(Device.PARENT, "home")
        // Home shows before the saved list has loaded: wait for the last row.
        awaitShown(Device.PARENT, "connection_row_parent_$count")
        return phones.parent.app.value.connections.map { it.id.value }
    }

    // spec: device-setup/button-labels
    @Test
    fun theAddButtonsNameWhatTheyDo() {
        homeWithSavedConnections(Role.PARENT, 1)

        assertText(Device.PARENT, "home_new_pairing_parent", "Connect to a new baby device")
        assertText(Device.PARENT, "home_new_pairing_baby", "Set up new connection to parent")
    }

    // spec: device-setup/four-saved
    @Test
    fun withFourSavedThereIsNoCountLineAndTheScanOpens() {
        homeWithSavedConnections(Role.PARENT, 4)

        assertNotShown(Device.PARENT, "home_cap_line_parent")
        tap(Device.PARENT, "home_new_pairing_parent")

        awaitShown(Device.PARENT, "parent_pair_cancel")
        assertNotShown(Device.PARENT, "cap_sheet_parent")
    }

    // spec: device-setup/five-saved
    @Test
    fun withFiveSavedTheCountLineShowsAndTheCapSheetOpensInsteadOfTheScan() {
        val ids = parentHome(5)

        assertText(Device.PARENT, "home_cap_line_parent", "5 of 5 saved")
        tap(Device.PARENT, "home_new_pairing_parent")

        awaitShown(Device.PARENT, "cap_sheet_parent")
        assertNotShown(Device.PARENT, "parent_pair_cancel")
        assertNull("no scan was started", phones.parent.pairing.value)
        ids.forEach { assertShown(Device.PARENT, "cap_sheet_forget_$it") }
    }

    // spec: device-setup/five-saved
    @Test
    fun theCapSheetListsTheLeastRecentlyUsedFirstAndNeverUsedBeforeThat() {
        val t = today()
        val ids = parentHome(5, listOf(t - 3, null, t - 10, t - 1, t - 5))
        tap(Device.PARENT, "home_new_pairing_parent")
        awaitShown(Device.PARENT, "cap_sheet_parent")

        val shown = ids.sortedBy {
            node(Device.PARENT, "cap_sheet_forget_$it").fetchSemanticsNode().positionInRoot.y
        }

        assertEquals(listOf(ids[1], ids[2], ids[4], ids[0], ids[3]), shown)
    }

    // spec: device-setup/five-saved
    @Test
    fun eachRowOfTheCapSheetOpensTheForgetConfirmation() {
        val ids = parentHome(5)
        tap(Device.PARENT, "home_new_pairing_parent")
        awaitShown(Device.PARENT, "cap_sheet_parent")

        tap(Device.PARENT, "cap_sheet_forget_${ids[2]}")

        awaitShown(Device.PARENT, "dialog_forget")
        assertEquals(5, phones.parent.app.value.connections.size)
    }

    // spec: device-setup/make-room-for-a-new-device
    @Test
    fun forgettingInTheCapSheetEnablesTheAddActionAndTheScanStartsOnlyOnTap() {
        val ids = parentHome(5)
        phones.parent.renameConnection(Role.PARENT, ConnectionId(ids[3]), TRAVEL_COT)
        step(0)
        tap(Device.PARENT, "home_new_pairing_parent")
        awaitShown(Device.PARENT, "cap_sheet_parent")

        tap(Device.PARENT, "cap_sheet_forget_${ids[3]}")
        awaitShown(Device.PARENT, "dialog_forget")
        tap(Device.PARENT, "dialog_forget_confirm")
        awaitGone(Device.PARENT, "dialog_forget")

        assertEquals(4, phones.parent.app.value.connections.size)
        awaitShown(Device.PARENT, "cap_sheet_new_pairing_parent")
        assertText(
            Device.PARENT,
            "cap_sheet_new_pairing_parent",
            "Connect to a new baby device",
        )
        assertEquals(true, isEnabled(Device.PARENT, "cap_sheet_new_pairing_parent"))
        assertNotShown(Device.PARENT, "parent_pair_cancel")
        tap(Device.PARENT, "cap_sheet_new_pairing_parent")
        awaitShown(Device.PARENT, "parent_pair_cancel")
    }

    // spec: device-setup/baby-device-full
    @Test
    fun aBabyWithFiveSavedShowsTheCountAndTheCapSheetAndStartsNoInvite() {
        homeWithSavedConnections(Role.BABY, 5)

        assertText(Device.BABY, "home_cap_line_baby", "5 of 5 saved")
        tap(Device.BABY, "home_new_pairing_baby")

        awaitShown(Device.BABY, "cap_sheet_baby")
        assertNotShown(Device.BABY, "baby_pair_cancel")
        assertNull("no invite was started", phones.baby.pairing.value)
        assertEquals(5, phones.baby.app.value.connections.size)
    }

    private companion object {
        const val MS_PER_DAY = 86_400_000L
        const val TRAVEL_COT = "Travel cot"
    }
}
