package org.guardedsleep.app.ui

import org.guardedsleep.app.ui.model.AppState
import org.guardedsleep.app.ui.model.BabyMonitorState
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.ConnectionUi
import org.guardedsleep.app.ui.model.InviteRefusalUi
import org.guardedsleep.app.ui.model.InviteUi
import org.guardedsleep.app.ui.model.ParentDevicesUi
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.screens.ManageParentsScreen
import org.junit.Test

/**
 * Roborazzi baselines for `baby-unit-invite` 4.3: the code, the places hint, joined and refused.
 */
class BabyInviteShots : ShotBase() {
    private val app =
        AppState(
            role = Role.BABY,
            onboardingDone = true,
            paired = true,
            monitoring = true,
            babyConnections =
                listOf(
                    ConnectionUi(
                        ConnectionId("1"),
                        "Grandma's tablet",
                        isDefault = false,
                        selected = true,
                        // Same wall clock as the screenshot environment: "Added today at 02:14".
                        addedAtMs = WALL,
                    )
                ),
        )

    private fun invite(baby: BabyMonitorState, name: String) =
        shot(name, ShotLook(role = Role.BABY)) {
            ManageParentsScreen(FakeAppController(app = app, baby = baby), onBack = {})
        }

    @Test
    fun codeWithBrighterButton() =
        invite(
            BabyMonitorState(invite = InviteUi.Showing("shot-text", ELAPSED)),
            "baby_invite/code",
        )

    @Test
    fun codeWithPlacesHint() =
        invite(
            BabyMonitorState(
                invite = InviteUi.Showing("shot-text", ELAPSED),
                parentDevices = ParentDevicesUi(connected = 2, total = 2),
            ),
            "baby_invite/code_places_hint",
        )

    @Test
    fun joinedConfirmation() =
        invite(
            BabyMonitorState(invite = InviteUi.Joined("Grandma's tablet", "4821")),
            "baby_invite/joined",
        )

    @Test
    fun refused() =
        invite(
            BabyMonitorState(invite = InviteUi.Refused(InviteRefusalUi.BURNED)),
            "baby_invite/refused",
        )

    @Test
    fun parentDevicesRowAddedToday() =
        invite(BabyMonitorState(), "baby_invite/parent_devices_added_today")
}
