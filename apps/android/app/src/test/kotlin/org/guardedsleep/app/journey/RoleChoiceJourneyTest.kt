package org.guardedsleep.app.journey

import org.guardedsleep.app.ui.model.Role
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * `simplify-navigation` slice 1 (`device-setup`): the default star on each role header, the
 * one-line other role and the missing "Open at start" link, as the user sees them on the parent
 * phone. Nodes are selected by the stable ids of the design ("Test ids") only.
 */
class RoleChoiceJourneyTest : JourneyHost() {
    /** The parent phone holds one parent and one baby pairing and shows its Home. */
    private fun bothRolesHome() {
        homeWithSavedConnections(Role.PARENT, 1)
        phones.seedSavedPairings(Role.BABY, 1, onDeviceOf = Role.PARENT)
        restart(Device.PARENT)
        awaitShown(Device.PARENT, "home")
        awaitShown(Device.PARENT, "home_connections_baby")
    }

    // spec: device-setup/making-baby-the-default
    // spec: device-setup/both-roles-paired
    @Test
    fun tappingTheOutlineStarOnTheBabyHeaderMakesBabyTheDefault() {
        bothRolesHome()
        awaitShown(Device.PARENT, "role_default_star_parent")
        assertShown(Device.PARENT, "role_default_star_baby")
        assertShown(Device.PARENT, "home_new_pairing_baby")

        tap(Device.PARENT, "role_default_star_baby")
        step(0)
        assertEquals(Role.BABY, phones.parent.app.value.defaultRole)

        restart(Device.PARENT)
        awaitShown(Device.PARENT, "home")
        assertEquals(Role.BABY, phones.parent.app.value.role)
    }

    // spec: device-setup/no-link-on-home
    @Test
    fun homeHasNoOpenAtStartLinkWithBothRolesPaired() {
        bothRolesHome()
        assertNotShown(Device.PARENT, "home_open_at_start")
    }

    // spec: device-setup/parent-only
    @Test
    fun withOnlyAParentPairingHomeShowsTheBabyCardWithItsAddButton() {
        homeWithSavedConnections(Role.PARENT, 1)
        awaitShown(Device.PARENT, "home_new_pairing_baby")
        // One paired role: no favourite to choose, so no star.
        assertNotShown(Device.PARENT, "role_default_star_parent")
        assertNotShown(Device.PARENT, "role_default_star_baby")

        tap(Device.PARENT, "home_new_pairing_baby")

        awaitShown(Device.PARENT, "baby_pair")
    }

    // spec: device-setup/only-paired-roles-offered
    @Test
    fun openAtStartOffersOnlyTheRolesThatArePaired() {
        homeWithSavedConnections(Role.PARENT, 1)
        tap(Device.PARENT, "settings_gear")
        awaitShown(Device.PARENT, "settings_row_open_at_start")
        tap(Device.PARENT, "settings_row_open_at_start")

        awaitShown(Device.PARENT, "start_mode_parent")
        assertNotShown(Device.PARENT, "start_mode_baby")
        assertNotShown(Device.PARENT, "start_mode_ask")
    }

    // spec: device-setup/returning-user
    @Test
    fun aTapOnTheBabyRowStartsTheBabyUnitWithThatPairing() {
        bothRolesHome()
        assertShown(Device.PARENT, "home_role_header_parent")
        assertShown(Device.PARENT, "home_role_header_baby")

        val babyId = phones.parent.app.value.babyConnections.single().id.value
        tap(Device.PARENT, "connection_row_baby_$babyId")

        awaitShown(Device.PARENT, "baby_monitor")
        assertEquals(Role.BABY, phones.parent.app.value.role)
        assertTrue(phones.parent.app.value.monitoring)
    }

    // spec: device-setup/first-parent-start
    @Test
    fun choosingParentOnTheFirstStartOpensTheScanDirectly() {
        chooseRoleAndFinishSetup(Device.PARENT, Role.PARENT)
        awaitShown(Device.PARENT, "parent_pair_cancel")
    }

    // spec: device-setup/scanning-cancelled-with-another-role-paired
    @Test
    fun cancellingTheScanWithOnlyABabyPairingShowsTheBabyHomeWithTheParentLine() {
        chooseRoleAndFinishSetup(Device.BABY, Role.BABY)
        awaitShown(Device.BABY, "baby_pair_cancel")
        tap(Device.BABY, "baby_pair_cancel")
        phones.seedSavedPairings(Role.BABY, 1)
        restart(Device.BABY)
        awaitShown(Device.BABY, "home")
        awaitShown(Device.BABY, "home_new_pairing_parent")
        tap(Device.BABY, "home_new_pairing_parent")

        awaitShown(Device.BABY, "parent_pair_cancel")
    }

    // spec: device-setup/default-role-baby-switching-to-parent
    @Test
    fun withBabyAsTheDefaultOneTapOnTheParentRowStartsIt() {
        bothRolesHome()
        phones.parent.setDefaultRole(Role.BABY)
        step(0)
        tap(Device.PARENT, "connection_row_parent_1")
        awaitShown(Device.PARENT, "parent_monitor")
        assertEquals(Role.PARENT, phones.parent.app.value.role)
    }

    // spec: device-setup/first-start
    @Test
    fun theFirstStartRoleChoiceOffersSettingsAndBackReturnsToIt() {
        awaitShown(Device.PARENT, "permissions_screen")
        tap(Device.PARENT, "permissions_continue")
        awaitShown(Device.PARENT, "role_title")
        assertShown(Device.PARENT, "settings_gear")

        tap(Device.PARENT, "settings_gear")
        awaitShown(Device.PARENT, "settings_this_device")
        tap(Device.PARENT, "settings_back")

        awaitShown(Device.PARENT, "role_title")
    }
}
