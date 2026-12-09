package org.guardedsleep.app.journey

import org.guardedsleep.app.ui.model.Role
import org.junit.Assert.assertEquals
import org.junit.Test

/**
 * The "Name this device" step at the end of pairing and the Settings row for the name of this
 * device (`manage-saved-connections` slice 8b, `device-setup` "Name step at the end of pairing").
 * Nodes are selected by the test ids of design §8 only.
 */
class NameStepJourneyTest : JourneyHost() {
    private fun pairBothToTheNameStep() {
        chooseRoleAndFinishSetup(Device.BABY, Role.BABY)
        chooseRoleAndFinishSetup(Device.PARENT, Role.PARENT)
        awaitShown(Device.BABY, "baby_pair")
        awaitShown(Device.PARENT, "parent_pair")
        tap(Device.BABY, "baby_pair_show_text")
        awaitShown(Device.BABY, "baby_pair_code_text")
        val code = text(Device.BABY, "baby_pair_code_text")
        type(Device.PARENT, "parent_pair_paste_field", code)
        tap(Device.PARENT, "parent_pair_paste_submit")
        awaitShown(Device.BABY, "pairing_name_step")
        awaitShown(Device.PARENT, "pairing_name_step")
    }

    // spec: device-setup/name-at-the-end-of-pairing
    @Test
    fun bothRolesShowTheNameStepWithTheStoredNameAndDoneKeepsIt() {
        pairBothToTheNameStep()
        // The baby is on the step before its kiosk lock.
        assertNotShownKiosk()

        assertEquals("Parent device", text(Device.BABY, "pairing_name_field"))
        assertEquals("Baby device", text(Device.PARENT, "pairing_name_field"))
        tap(Device.BABY, "pairing_name_done")
        tap(Device.PARENT, "pairing_name_done")

        awaitShown(Device.BABY, "baby_monitor")
        awaitShown(Device.PARENT, "parent_monitor")
        assertEquals("Parent device", phones.baby.app.value.connections.single().name)
        assertEquals("Baby device", phones.parent.app.value.connections.single().name)
    }

    // spec: device-setup/name-step-on-the-baby-device
    // spec: device-setup/name-at-the-end-of-pairing
    @Test
    fun leavingTheNameStepWithoutDoneKeepsTheStoredName() {
        pairBothToTheNameStep()
        type(Device.PARENT, "pairing_name_field", "Typed but not confirmed")

        // Leaving: the app starts again with what is on disk.
        restart(Device.PARENT)
        restart(Device.BABY)

        assertEquals("Baby device", phones.parent.app.value.connections.single().name)
        assertEquals("Parent device", phones.baby.app.value.connections.single().name)
    }

    // spec: device-setup/both-roles-have-the-setting
    @Test
    fun settingsOfBothRolesOfferTheNameOfThisDevice() {
        for ((role, device) in listOf(Role.PARENT to Device.PARENT, Role.BABY to Device.BABY)) {
            homeWithSavedConnections(role, 1)
            tap(device, "home_settings")
            awaitShown(device, "settings_device_name")
        }
    }

    private fun assertNotShownKiosk() = assertNotShown(Device.BABY, "baby_kiosk_unlock_zone")
}
