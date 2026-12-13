package org.guardedsleep.app.journey

import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.Role

/** The user flows the journeys share, each a sequence of taps and waits by test tag. */

/**
 * The first start of [device]: leave the permission screen with everything put off (Continue), then
 * choose [role]; the pairing screen of the role follows without another checklist.
 */
fun JourneyHost.chooseRoleAndFinishSetup(device: Device, role: Role) {
    awaitShown(device, "permissions_screen")
    tap(device, "permissions_continue")
    awaitShown(device, "role_title")
    tap(device, if (role == Role.BABY) "role_baby" else "role_parent")
}

/**
 * First run on both phones with pairing by pasted code: the code is read from the baby's code text
 * node and typed into the parent's paste field, the path a user takes without a camera. Ends with
 * both phones monitoring and connected.
 */
fun JourneyHost.firstRunAndPair() {
    chooseRoleAndFinishSetup(Device.BABY, Role.BABY)
    chooseRoleAndFinishSetup(Device.PARENT, Role.PARENT)
    pairWithPastedCode()
    awaitConnected()
}

/** Baby shows its invite, parent pastes and submits it (both already on their pairing screens). */
fun JourneyHost.pasteInviteCode() {
    awaitShown(Device.BABY, "baby_pair")
    awaitShown(Device.PARENT, "parent_pair")
    tap(Device.BABY, "baby_pair_show_text")
    awaitShown(Device.BABY, "baby_pair_code_text")
    val code = text(Device.BABY, "baby_pair_code_text")
    type(Device.PARENT, "parent_pair_paste_field", code)
    tap(Device.PARENT, "parent_pair_paste_submit")
}

/** As [pasteInviteCode], then both roles finish the name step and the baby monitors. */
fun JourneyHost.pairWithPastedCode() {
    pasteInviteCode()
    // The name step follows the pairing on both roles; Done keeps the stored name.
    for (device in listOf(Device.BABY, Device.PARENT)) {
        awaitShown(device, "pairing_name_step")
        tap(device, "pairing_name_done")
    }
    awaitShown(Device.BABY, "baby_monitor")
    awaitShown(Device.PARENT, "parent_monitor")
}

/** Both phones monitor and the link is up on both sides. */
fun JourneyHost.awaitConnected() {
    stepUntil("both sides connected", timeoutMs = 30_000) {
        phones.baby.baby.value.link.phase == LinkPhase.CONNECTED &&
            phones.parent.parent.value.link.phase == LinkPhase.CONNECTED
    }
}

/** Stops monitoring through the stop button and its confirmation. */
fun JourneyHost.stopMonitoring(device: Device) {
    // The parent's stop sits in the "more" sheet.
    if (device == Device.PARENT) tap(device, "parent_overflow")
    val stop = if (device == Device.BABY) "baby_stop" else "parent_stop"
    // Sheets and dialogs animate in on the Compose clock.
    awaitShown(device, stop)
    tap(device, stop)
    awaitShown(device, "dialog_stop_confirm")
    tap(device, "dialog_stop_confirm")
    awaitShown(device, "home")
}

/** Starts monitoring with the saved connection [id] of [device]'s own role, from Home. */
fun JourneyHost.startFromHome(device: Device, id: String = "1") {
    val row = "connection_row_" + (if (device == Device.BABY) "baby_" else "parent_") + id
    awaitShown(device, row)
    tap(device, row)
    awaitShown(device, if (device == Device.BABY) "baby_monitor" else "parent_monitor")
}
