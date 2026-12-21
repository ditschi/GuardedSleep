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
import org.guardedsleep.app.ui.common.Glyph
import org.guardedsleep.app.ui.common.GlyphButton
import org.guardedsleep.app.ui.common.GlyphLabel
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.common.ScreenRoot
import org.guardedsleep.app.ui.common.ScrollColumn
import org.guardedsleep.app.ui.common.Title
import org.guardedsleep.app.ui.common.rememberElapsedNow
import org.guardedsleep.app.ui.model.AppController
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
    val env = LocalUiEnv.current
    val now by rememberElapsedNow()
    val timer = remember { IdleTimer { env.elapsedNow() } }
    LaunchedEffect(timer.secondsLeft(now), env.ticking) {
        if (shouldAutoLock(env.ticking, timer.secondsLeft(now), keepAwake = false)) {
            controller.setKioskLocked(true)
        }
    }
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
        CapSheetHost(controller, dialogs)
        HomeDialogs(controller, dialogs)
    }
}
