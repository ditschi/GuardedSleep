package org.guardedsleep.app.journey

import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.SemanticsMatcher
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.Role
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * The connection row on Home (`manage-saved-connections` slice 2, `device-setup` and `pairing`):
 * pencil, trash and ⋮ in every row, no Start pill, the row starts the connection, the rename
 * dialog. Nodes are selected by the test ids of design §8 only; the typed names are test data.
 */
class ConnectionRowJourneyTest : JourneyHost() {
    // spec: device-setup/rename-and-forget-are-visible-in-the-row
    @Test
    fun everyParentRowShowsItsButtonsAndNothingStarts() {
        val ids = homeWithSavedConnections(Role.PARENT, 3)

        ids.forEach { id ->
            awaitShown(Device.PARENT, "connection_row_parent_$id")
            assertShown(Device.PARENT, "home_connection_name_parent_$id")
            assertShown(Device.PARENT, "connection_last_used_parent_$id")
            assertNotShown(Device.PARENT, "home_start_parent_$id")
            assertShown(Device.PARENT, "connection_rename_button_parent_$id")
            assertShown(Device.PARENT, "connection_forget_button_parent_$id")
            assertShown(Device.PARENT, "connection_menu_button_parent_$id")
        }
        val first = ids.first()
        // A tap on the pencil, the trash or the ⋮ starts nothing.
        tap(Device.PARENT, "connection_rename_button_parent_$first")
        awaitShown(Device.PARENT, "rename_dialog")
        tap(Device.PARENT, "rename_dialog_cancel")
        awaitGone(Device.PARENT, "rename_dialog")
        tap(Device.PARENT, "connection_forget_button_parent_$first")
        awaitShown(Device.PARENT, "dialog_forget")
        tap(Device.PARENT, "dialog_forget_cancel")
        tap(Device.PARENT, "connection_menu_button_parent_$first")
        awaitShown(Device.PARENT, "connection_auto_connect_item")
        assertFalse(phones.parent.app.value.monitoring)
        assertEquals(ids.size, phones.parent.app.value.connections.size)
    }

    // spec: device-setup/row-starts-the-connection
    @Test
    fun aTapOnTheRowOutsideItsButtonsStartsThatConnection() {
        val ids = homeWithSavedConnections(Role.PARENT, 3)
        val chosen = ids[1]

        tap(Device.PARENT, "connection_row_parent_$chosen")

        awaitShown(Device.PARENT, "parent_monitor")
        assertTrue(phones.parent.app.value.monitoring)
        assertEquals(chosen, phones.parent.app.value.connections.single { it.selected }.id.value)
    }

    // spec: device-setup/baby-only-device
    @Test
    fun theStartButtonStartsTheBabyRoleExactlyAsTheRowOfTheLastUsedParentDeviceDoes() {
        chooseRoleAndFinishSetup(Device.BABY, Role.BABY)
        awaitShown(Device.BABY, "baby_pair_cancel")
        tap(Device.BABY, "baby_pair_cancel")
        // The second saved parent device is the last used one, not the default. The days lie before
        // the fake clock's today, else the platform reads them as never used.
        phones.seedSavedPairings(Role.BABY, 2, lastUsedDays = listOf(19_000, 19_001))
        restart(Device.BABY)
        awaitShown(Device.BABY, "home_baby_start")
        val lastUsed = phones.baby.app.value.connections[1].id.value

        tap(Device.BABY, "connection_row_baby_$lastUsed")
        stepUntil("the row started") { phones.baby.app.value.monitoring }
        val byRow = phones.baby.app.value
        stopMonitoring(Device.BABY)
        awaitShown(Device.BABY, "home_baby_start")

        tap(Device.BABY, "home_baby_start")
        stepUntil("the button started") { phones.baby.app.value.monitoring }
        val byButton = phones.baby.app.value

        assertEquals(byRow.role, byButton.role)
        assertEquals(byRow.connections, byButton.connections)
        assertEquals(byRow.peerName, byButton.peerName)
        assertEquals(lastUsed, byButton.connections.single { it.selected }.id.value)
    }

    // spec: device-setup/travelling
    @Test
    fun aTapOnAnotherRowStartsItForThisSessionOnlyAndKeepsTheDefault() {
        val ids = homeWithSavedConnections(Role.PARENT, 3)
        val default = ids[0]
        val travelling = ids[2]
        phones.parent.setDefaultConnection(Role.PARENT, ConnectionId(default))
        step(0)

        tap(Device.PARENT, "connection_row_parent_$travelling")
        awaitShown(Device.PARENT, "parent_monitor")
        assertEquals(
            travelling,
            phones.parent.app.value.connections.single { it.selected }.id.value,
        )

        stopMonitoring(Device.PARENT)
        // The default mark never moved.
        assertEquals(default, phones.parent.app.value.connections.single { it.isDefault }.id.value)
        assertEquals(default, phones.parent.app.value.connections.single { it.selected }.id.value)

        // The next start, the automatic way, uses the default pairing and not the one just used.
        phones.parent.setDefaultRole(Role.PARENT)
        restart(Device.PARENT)
        awaitShown(Device.PARENT, "parent_monitor")
        assertEquals(default, phones.parent.app.value.connections.single { it.selected }.id.value)
    }

    // spec: device-setup/menu-holds-only-the-automatic-start
    @Test
    fun theMoreMenuHoldsOnlyConnectAutomatically() {
        val ids = homeWithSavedConnections(Role.PARENT, 3)
        val id = ids.first()

        tap(Device.PARENT, "connection_menu_button_parent_$id")

        awaitShown(Device.PARENT, "connection_auto_connect_item")
        // The menu is a window of its own: its items are the tagged nodes outside both phones.
        assertEquals(
            "the menu holds one item and neither Rename nor Forget",
            listOf("connection_auto_connect_item"),
            tagsOutsideBothPhones(),
        )
        tap(Device.PARENT, "connection_auto_connect_item")
        assertEquals(id, phones.parent.app.value.connections.single { it.isDefault }.id.value)
        assertFalse(phones.parent.app.value.monitoring)
    }

    // spec: device-setup/rename-from-the-row
    @Test
    fun thePencilRenamesTheConnectionAndStartsNothing() {
        val ids = homeWithSavedConnections(Role.PARENT, 3)
        val id = ids.first()

        tap(Device.PARENT, "connection_rename_button_parent_$id")
        awaitShown(Device.PARENT, "rename_dialog")
        type(Device.PARENT, "rename_dialog_field", GRANDMAS_HOUSE)
        tap(Device.PARENT, "rename_dialog_save")

        awaitGone(Device.PARENT, "rename_dialog")
        assertText(Device.PARENT, "home_connection_name_parent_$id", GRANDMAS_HOUSE)
        assertFalse(phones.parent.app.value.monitoring)
        awaitShown(Device.PARENT, "home")
    }

    // spec: device-setup/empty-name-refused
    @Test
    fun anEmptyNameDisablesSaveAndKeepsTheSavedName() {
        val ids = homeWithSavedConnections(Role.PARENT, 3)
        val id = ids.first()
        phones.parent.renameConnection(Role.PARENT, ConnectionId(id), GRANDMAS)
        step(0)

        tap(Device.PARENT, "connection_rename_button_parent_$id")
        awaitShown(Device.PARENT, "rename_dialog")
        type(Device.PARENT, "rename_dialog_field", "")

        assertFalse(
            "Save is disabled for an empty name",
            isEnabled(Device.PARENT, "rename_dialog_save"),
        )
        tap(Device.PARENT, "rename_dialog_cancel")
        assertText(Device.PARENT, "home_connection_name_parent_$id", GRANDMAS)
    }

    // spec: pairing/renamed-connection
    @Test
    fun aRenamedConnectionShowsInTheList() {
        val ids = homeWithSavedConnections(Role.PARENT, 3)
        val id = ids.first()

        tap(Device.PARENT, "connection_rename_button_parent_$id")
        awaitShown(Device.PARENT, "rename_dialog")
        type(Device.PARENT, "rename_dialog_field", OLD_PHONE)
        tap(Device.PARENT, "rename_dialog_save")
        awaitGone(Device.PARENT, "rename_dialog")
        assertText(Device.PARENT, "home_connection_name_parent_$id", OLD_PHONE)
    }

    // spec: pairing/renamed-connection
    @Test
    fun aRenamedConnectionIsSentToNoPeerFrame() {
        firstRunAndPair()
        val id = phones.parent.app.value.connections.single().id

        phones.parent.renameConnection(Role.PARENT, id, OLD_PHONE)
        step(30_000)

        val name = OLD_PHONE.toByteArray(Charsets.UTF_8)
        val leaked =
            phones.carriedFrames.filter { indexOf(it.toByteArray(Charsets.UTF_8), name) >= 0 }
        assertTrue("no frame the network carried contains the name: $leaked", leaked.isEmpty())
        assertTrue("frames were carried at all", phones.carriedFrames.isNotEmpty())
    }

    // spec: device-setup/home-list-ends-with-the-hint-and-forget-all
    @Test
    fun theHomeListEndsWithTheHintAndForgetAllAndSettingsHasNoConnectionsPage() {
        homeWithSavedConnections(Role.PARENT, 3)

        awaitShown(Device.PARENT, "home_lost_device_hint")
        awaitShown(Device.PARENT, "home_forget_all")
        tap(Device.PARENT, "settings_gear")
        awaitShown(Device.PARENT, "settings")
        assertNotShown(Device.PARENT, "settings_connections")
    }

    // spec: device-setup/row-on-the-baby-device
    @Test
    fun aBabyRowHasPencilAndTrashButNoMoreMenu() {
        val ids = homeWithSavedConnections(Role.BABY, 2)

        ids.forEach { id ->
            awaitShown(Device.BABY, "connection_row_baby_$id")
            assertShown(Device.BABY, "connection_rename_button_baby_$id")
            assertShown(Device.BABY, "connection_forget_button_baby_$id")
            assertNotShown(Device.BABY, "connection_menu_button_baby_$id")
        }
        assertNotShown(Device.BABY, "connection_auto_connect_item")
    }

    private fun indexOf(haystack: ByteArray, needle: ByteArray): Int =
        (0..haystack.size - needle.size).firstOrNull { i ->
            needle.indices.all { haystack[i + it] == needle[it] }
        } ?: -1

    /** The tags of every node in a window of its own (menus, dialogs), sorted. */
    private fun tagsOutsideBothPhones(): List<String> =
        compose
            .onAllNodes(
                SemanticsMatcher("tagged outside both phones") { node ->
                    node.config.contains(SemanticsProperties.TestTag) &&
                        generateSequence(node) { it.parent }
                            .none {
                                it.config.getOrNull(SemanticsProperties.TestTag) in
                                    setOf(Device.BABY.tag, Device.PARENT.tag)
                            }
                }
            )
            .fetchSemanticsNodes()
            .map { it.config[SemanticsProperties.TestTag] }
            .sorted()

    private companion object {
        const val GRANDMAS = "Grandma's"
        const val GRANDMAS_HOUSE = "Grandma's house"
        const val OLD_PHONE = "Home – old phone"
    }
}

/**
 * Home of [role] with [count] saved connections, the way a device that paired earlier shows it: the
 * role is chosen, the pairings are on disk, the app starts again. Returns the connection ids.
 */
fun JourneyHost.homeWithSavedConnections(role: Role, count: Int): List<String> {
    val device = if (role == Role.BABY) Device.BABY else Device.PARENT
    chooseRoleAndFinishSetup(device, role)
    val cancel = if (role == Role.BABY) "baby_pair_cancel" else "parent_pair_cancel"
    awaitShown(device, cancel)
    tap(device, cancel)
    phones.seedSavedPairings(role, count)
    restart(device)
    awaitShown(device, "home")
    val controller = if (role == Role.BABY) phones.baby else phones.parent
    val ids = controller.app.value.connections.map { it.id.value }
    awaitShown(device, "connection_row_${role.name.lowercase()}_${ids.first()}")
    return ids
}
