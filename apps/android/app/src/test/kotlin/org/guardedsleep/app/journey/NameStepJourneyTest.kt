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
        pasteInviteCode()
        awaitShown(Device.BABY, "pairing_name_step")
        awaitShown(Device.PARENT, "pairing_name_step")
    }

    // spec: device-setup/name-at-the-end-of-pairing
    @Test
    fun bothRolesShowTheNameStepWithTheStoredNameAndDoneKeepsIt() {
        pairBothToTheNameStep()
        // The baby is on the step before its kiosk lock.
        assertNotShownKiosk()

        // The title names the other device, never "this device".
        assertEquals("Name the parent device", text(Device.BABY, "pairing_name_title"))
        assertEquals("Name the baby device", text(Device.PARENT, "pairing_name_title"))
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
            tap(device, "settings_gear")
            awaitShown(device, "settings_device_name")
        }
    }

    // spec: device-setup/name-of-this-device-has-one-entry
    @Test
    fun theChecklistOfBothRolesDoesNotRepeatTheName() {
        for ((role, device) in listOf(Role.PARENT to Device.PARENT, Role.BABY to Device.BABY)) {
            homeWithSavedConnections(role, 1)
            tap(device, "settings_gear")
            awaitShown(device, "settings_row_check_setup")
            tap(device, "settings_row_check_setup")
            awaitShown(device, "setup_title")
            assertNotShown(device, "setup_device_name")
            assertNotShown(device, "setup_row_device_name")
        }
    }

    // spec: device-setup/name-of-this-device-has-one-entry
    @Test
    fun theFirstStartPermissionStepDoesNotRepeatTheName() {
        awaitShown(Device.PARENT, "permissions_screen")
        assertNotShown(Device.PARENT, "permissions_device_name")
        assertNotShown(Device.PARENT, "permissions_row_device_name")
    }

    // spec: device-setup/the-system-name-is-only-a-suggestion
    @Test
    fun theSystemNameIsOfferedInSettingsAndStoredOnlyWhenTheUserTapsIt() {
        phones.offerSystemDeviceName(Role.PARENT, "Anna's Pixel")
        homeWithSavedConnections(Role.PARENT, 1)
        tap(Device.PARENT, "settings_gear")
        // Offered, not stored: the stored name stays empty and nothing would be sent.
        awaitShown(Device.PARENT, "settings_device_name_use")
        assertEquals("", phones.parent.settings.value.deviceName)
        tap(Device.PARENT, "settings_device_name_use")
        assertEquals("Anna's Pixel", phones.parent.settings.value.deviceName)
    }

    // spec: device-setup/no-suggestion-without-a-system-name
    @Test
    fun noSuggestionIsShownWithoutASystemName() {
        homeWithSavedConnections(Role.PARENT, 1)
        tap(Device.PARENT, "settings_gear")
        awaitShown(Device.PARENT, "settings_device_name")
        assertNotShown(Device.PARENT, "settings_device_name_use")
    }

    private fun assertNotShownKiosk() = assertNotShown(Device.BABY, "baby_kiosk_unlock_zone")
}
