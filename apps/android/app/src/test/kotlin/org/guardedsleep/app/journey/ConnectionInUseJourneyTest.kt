package org.guardedsleep.app.journey

import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.Role
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * Managing while monitoring (`manage-saved-connections` slice 5, `device-setup`): the monitor's
 * More sheet renames the connection in use and offers no forget. Nodes are selected by test id.
 */
class ConnectionInUseJourneyTest : JourneyHost() {
    /** Names connection [id] "Nursery" and starts monitoring it. */
    private fun monitorNursery(id: String) {
        phones.parent.renameConnection(Role.PARENT, ConnectionId(id), NURSERY)
        step(0)
        tap(Device.PARENT, "connection_row_parent_$id")
        awaitShown(Device.PARENT, "parent_monitor")
    }

    // spec: device-setup/rename-the-connection-in-use
    // The "Monitoring <name>" line (monitor_monitored_name) is slice 8a.
    @Test
    fun theMonitorsMoreSheetRenamesTheConnectionInUseWithoutInterruption() {
        val ids = homeWithSavedConnections(Role.PARENT, 3)
        val id = ids.first()
        monitorNursery(id)

        tap(Device.PARENT, "parent_overflow")
        awaitShown(Device.PARENT, "monitor_more_rename")
        tap(Device.PARENT, "monitor_more_rename")
        awaitShown(Device.PARENT, "rename_dialog")
        type(Device.PARENT, "rename_dialog_field", LEOS_ROOM)
        tap(Device.PARENT, "rename_dialog_save")

        awaitGone(Device.PARENT, "rename_dialog")
        assertEquals(
            LEOS_ROOM,
            phones.parent.app.value.connections.single { it.id.value == id }.name,
        )
        assertTrue("monitoring continues", phones.parent.app.value.monitoring)
        assertShown(Device.PARENT, "parent_monitor")
    }

    // spec: device-setup/no-forget-offered-in-the-monitor
    // spec: device-setup/rename-entry-is-only-for-the-connection-in-use
    @Test
    fun theMoreSheetOffersTheRenameOfTheConnectionInUseAndNoForget() {
        val ids = homeWithSavedConnections(Role.PARENT, 3)
        val id = ids.first()
        monitorNursery(id)

        tap(Device.PARENT, "parent_overflow")
        awaitShown(Device.PARENT, "sheet_more")

        assertShown(Device.PARENT, "monitor_more_rename")
        val tags = tagsOn(Device.PARENT)
        assertTrue("no forget entry in $tags", tags.none { it.contains("forget") })
        assertTrue(
            "no rename or forget of another connection in $tags",
            ids.drop(1).none { other -> tags.any { it.endsWith("_$other") } },
        )
        tap(Device.PARENT, "monitor_more_rename")
        awaitShown(Device.PARENT, "rename_dialog")
        val field = node(Device.PARENT, "rename_dialog_field").fetchSemanticsNode().config
        assertEquals(NURSERY, field.getOrNull(SemanticsProperties.EditableText)?.text)
    }

    private companion object {
        const val NURSERY = "Nursery"
        const val LEOS_ROOM = "Leo's room"
    }
}
