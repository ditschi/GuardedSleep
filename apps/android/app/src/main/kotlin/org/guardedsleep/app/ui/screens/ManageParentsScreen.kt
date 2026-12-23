package org.guardedsleep.app.ui.screens

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.BabyQuiet
import org.guardedsleep.app.ui.common.Body
import org.guardedsleep.app.ui.common.ControlLabel
import org.guardedsleep.app.ui.common.Glyph
import org.guardedsleep.app.ui.common.GlyphButton
import org.guardedsleep.app.ui.common.GlyphLabel
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.common.ScreenRoot
import org.guardedsleep.app.ui.common.ScrollColumn
import org.guardedsleep.app.ui.common.SecondaryButton
import org.guardedsleep.app.ui.common.Title
import org.guardedsleep.app.ui.common.rememberElapsedNow
import org.guardedsleep.app.ui.model.AppController
import org.guardedsleep.app.ui.model.AppState
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.connectionCap

/**
 * The parent devices of this baby device, opened from the unlocked baby screen. It is the Home list
 * itself (rename, forget when not connected, manager switch), laid over the running monitor, so
 * monitoring never stops. It shares the baby screen's 30 s idle lock: locking closes it (the
 * navigator drops the overlay on the lock).
 */
@Composable
internal fun ManageParentsScreen(controller: AppController, onBack: () -> Unit) {
    val app by controller.app.collectAsState()
    val baby by controller.baby.collectAsState()
    val env = LocalUiEnv.current
    val now by rememberElapsedNow()
    val timer = remember { IdleTimer { env.elapsedNow() } }
    // The code or the question of an invite keeps the kiosk open (the core ends the invite after
    // at most 7 minutes); every end starts the 30 s lock again.
    val inviteLive = baby.invite?.isLive() == true
    LaunchedEffect(timer.secondsLeft(now), env.ticking, inviteLive) {
        if (shouldAutoLock(env.ticking, timer.secondsLeft(now), keepAwake = inviteLive)) {
            controller.setKioskLocked(true)
        }
    }
    LaunchedEffect(inviteLive) { if (!inviteLive) timer.touch() }
    val dialogs = remember { RowDialogs() }
    BackHandler(onBack = onBack)
    ScreenRoot("manage_parents", Modifier.pointerInput(Unit) { watchTouches(timer) }) {
        ScrollColumn(verticalArrangement = Arrangement.spacedBy(14.dp)) {
            Row(
                Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(4.dp),
            ) {
                GlyphButton(
                    GlyphLabel(
                        Glyph.BACK,
                        stringResource(R.string.native_ui_common_back),
                        "manage_parents_back",
                    ),
                    onBack,
                )
                Title(
                    stringResource(R.string.native_ui_connections_manage_parents),
                    "manage_parents_title",
                )
            }
            if (app.monitoring) AddParentDevice(app, controller)
            RoleList(
                controller,
                HomeRoleSpec(
                    Role.BABY,
                    app.connectionsOf(Role.BABY),
                    cap = app.connectionCap(Role.BABY),
                ),
                dialogs,
            )
        }
        baby.invite?.let { invite ->
            val placesFull = (baby.parentDevices?.connected ?: 0) >= LISTENING_PLACES
            // No click sound and no vibration anywhere in the flow (kiosk rule).
            BabyQuiet { BabyInviteOverlay(invite, BabyInviteView(now, placesFull), controller) }
        }
        CapSheetHost(controller, dialogs)
        HomeDialogs(controller, dialogs)
    }
}

/** A baby unit serves two connected parent devices at once. */
private const val LISTENING_PLACES = 2

/**
 * "Add parent device": the baby unit shows a code of its own while it keeps monitoring. Not a
 * `manage_` row: it needs no unlock of a parent. With every place saved it says why it is gone.
 */
@Composable
private fun AddParentDevice(app: AppState, controller: AppController) {
    val cap = app.connectionCap(Role.BABY)
    if (app.connectionsOf(Role.BABY).size >= cap) {
        Body(
            stringResource(R.string.native_ui_connections_cap_title_baby, cap),
            tag = "baby_add_parent_cap",
        )
        return
    }
    SecondaryButton(
        ControlLabel(stringResource(R.string.native_ui_connections_add_parent), "baby_add_parent"),
        controller::addParentDevice,
        Modifier.fillMaxWidth(),
    )
}
