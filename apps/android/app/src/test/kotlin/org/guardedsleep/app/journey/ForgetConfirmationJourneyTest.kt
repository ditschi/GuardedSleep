package org.guardedsleep.app.journey

import androidx.compose.ui.semantics.getOrNull
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.Role
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Test

/**
 * The forget confirmation on Home (`manage-saved-connections` slice 4, `device-setup`): the trash
 * only asks, Keep forgets nothing, Forget removes exactly that connection.
 */
class ForgetConfirmationJourneyTest : JourneyHost() {
    // spec: device-setup/trash-never-forgets-on-the-first-tap
    @Test
    fun theTrashAsksFirstAndKeepForgetsNothing() {
        val ids = homeWithSavedConnections(Role.PARENT, 2)
        phones.parent.renameConnection(Role.PARENT, ConnectionId(ids[0]), "Grandma's")
        step(0)

        tap(Device.PARENT, "connection_forget_button_parent_${ids[0]}")
        awaitShown(Device.PARENT, "dialog_forget")
        assertEquals("Forget Grandma's?", paneTitleOf(Device.PARENT, "dialog_forget"))
        assertEquals(ids, phones.parent.app.value.connections.map { it.id.value })

        tap(Device.PARENT, "dialog_forget_cancel")
        awaitGone(Device.PARENT, "dialog_forget")
        assertEquals(ids, phones.parent.app.value.connections.map { it.id.value })
        assertFalse(phones.parent.app.value.monitoring)
    }

    // spec: device-setup/forget-a-baby-device-on-the-parent
    @Test
    fun forgetOnTheParentRemovesOnlyThatBabyDevice() {
        val ids = homeWithSavedConnections(Role.PARENT, 2)

        tap(Device.PARENT, "connection_forget_button_parent_${ids[0]}")
        awaitShown(Device.PARENT, "dialog_forget")
        assertShown(Device.PARENT, "dialog_forget_body")
        tap(Device.PARENT, "dialog_forget_confirm")

        awaitGone(Device.PARENT, "dialog_forget")
        assertEquals(listOf(ids[1]), phones.parent.app.value.connections.map { it.id.value })
    }

    // spec: device-setup/forget-a-parent-device-on-the-baby
    @Test
    fun theBabyDeviceBodyHoldsTheNotToldSentence() {
        val ids = homeWithSavedConnections(Role.BABY, 2)

        tap(Device.BABY, "connection_forget_button_baby_${ids[0]}")
        awaitShown(Device.BABY, "dialog_forget")

        val body = text(Device.BABY, "dialog_forget_body")
        assertEquals(
            "the parent device is told nothing",
            true,
            body.contains("It is not told and only sees that this baby device stopped."),
        )
        assertEquals(ids, phones.baby.app.value.connections.map { it.id.value })
    }

    private fun paneTitleOf(device: Device, tag: String): String? =
        node(device, tag)
            .fetchSemanticsNode()
            .config
            .getOrNull(androidx.compose.ui.semantics.SemanticsProperties.PaneTitle)
}
