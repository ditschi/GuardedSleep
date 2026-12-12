package org.guardedsleep.app.ui.screens

import androidx.compose.foundation.Image
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.FilterQuality
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleEventObserver
import androidx.lifecycle.compose.LocalLifecycleOwner
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.Body
import org.guardedsleep.app.ui.common.ControlLabel
import org.guardedsleep.app.ui.common.DialogFrame
import org.guardedsleep.app.ui.common.PrimaryButton
import org.guardedsleep.app.ui.common.SecondaryButton
import org.guardedsleep.app.ui.common.SheetOverlay
import org.guardedsleep.app.ui.model.AppController
import org.guardedsleep.app.ui.model.InviteEntryUi
import org.guardedsleep.app.ui.model.InviteRefusalUi
import org.guardedsleep.app.ui.model.InviteUi

/** The invite lives 5 minutes; the core ends it, this only draws the time left. */
private const val INVITE_WINDOW_MS = 5 * 60 * 1000L

/**
 * "Invite a parent device" on the monitor. The tap only asks the controller: the platform checks
 * the lock fact at that moment and the core decides the rest (`parent-invite` "Unlocked device
 * only"). Without a secure screen lock the entry says so and does nothing.
 */
@Composable
internal fun InviteEntry(entry: InviteEntryUi, controller: AppController) {
    if (entry == InviteEntryUi.HIDDEN) return
    val available = entry == InviteEntryUi.AVAILABLE
    SecondaryButton(
        ControlLabel(
            stringResource(
                if (entry == InviteEntryUi.NEEDS_UPDATE) R.string.native_ui_invite_needs_update
                else R.string.native_ui_invite_entry
            ),
            "invite_entry",
        ),
        onClick = { if (available) controller.requestInvite() },
        modifier = Modifier.fillMaxWidth(),
        enabled = available,
    )
    if (entry == InviteEntryUi.NEEDS_SCREEN_LOCK) {
        Body(stringResource(R.string.native_ui_invite_no_lock), tag = "invite_no_lock")
    }
}

/**
 * The invite in progress, drawn over the monitor. It ends the invite when the screen leaves the
 * front (power key, another app, back) and shows no copy, share or save action: the code is only a
 * picture and the window is secure (`MainActivity`).
 */
@Composable
internal fun InviteOverlay(invite: InviteUi, elapsed: Long, controller: AppController) {
    EndOnLeaving(controller)
    when (invite) {
        InviteUi.Requesting ->
            SheetOverlay(
                "invite_screen",
                stringResource(R.string.native_ui_invite_title),
                controller::cancelInvite,
            ) {
                Body(
                    stringResource(R.string.native_ui_invite_requesting),
                    tag = "invite_requesting",
                )
                CancelButton(controller)
            }
        is InviteUi.Showing ->
            SheetOverlay(
                "invite_screen",
                stringResource(R.string.native_ui_invite_title),
                controller::cancelInvite,
            ) {
                InviteCode(invite, elapsed)
                CancelButton(controller)
            }
        is InviteUi.Joined -> JoinedDialog(invite, controller)
        is InviteUi.Refused ->
            SheetOverlay(
                "invite_screen",
                stringResource(R.string.native_ui_invite_title),
                controller::cancelInvite,
            ) {
                Body(refusalText(invite.reason), tag = "invite_refused")
                SecondaryButton(
                    ControlLabel(stringResource(R.string.native_ui_invite_ok), "invite_refused_ok"),
                    controller::cancelInvite,
                )
            }
    }
}

@Composable
private fun CancelButton(controller: AppController) {
    SecondaryButton(
        ControlLabel(stringResource(R.string.native_ui_invite_cancel), "invite_cancel"),
        controller::cancelInvite,
    )
}

@Composable
private fun InviteCode(invite: InviteUi.Showing, elapsed: Long) {
    // Same inverted picture as the baby unit's code; the text itself never reaches a view.
    val qr = remember(invite) { renderQr(invite.text, bright = false) }
    Box(Modifier.fillMaxWidth(), contentAlignment = Alignment.Center) {
        if (qr != null) {
            Image(
                qr,
                contentDescription = stringResource(R.string.native_ui_invite_qr_alt),
                filterQuality = FilterQuality.None,
                modifier = Modifier.size(280.dp).testTag("invite_qr"),
            )
        }
    }
    Body(stringResource(R.string.native_ui_invite_scan_hint), tag = "invite_hint")
    val left =
        (INVITE_WINDOW_MS - (elapsed - invite.shownAtElapsedMs)).coerceIn(0, INVITE_WINDOW_MS)
    val seconds = left / 1000
    Body(
        stringResource(
            R.string.native_ui_invite_countdown,
            "%d:%02d".format(seconds / 60, seconds % 60),
        ),
        tag = "invite_countdown",
    )
}

/** Add and Not this device have the same size: neither is the nudged answer. */
@Composable
private fun JoinedDialog(invite: InviteUi.Joined, controller: AppController) {
    val decline = { controller.confirmInvite(false) }
    DialogFrame(
        "invite_dialog",
        stringResource(R.string.native_ui_invite_dialog_title, invite.deviceName),
        decline,
    ) {
        Body(
            stringResource(R.string.native_ui_invite_check, invite.check),
            tag = "invite_check",
        )
        Body(stringResource(R.string.native_ui_invite_check_hint), tag = "invite_check_hint")
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            PrimaryButton(
                ControlLabel(stringResource(R.string.native_ui_invite_add), "invite_dialog_add"),
                { controller.confirmInvite(true) },
                Modifier.weight(1f),
            )
            SecondaryButton(
                ControlLabel(
                    stringResource(R.string.native_ui_invite_decline),
                    "invite_dialog_decline",
                ),
                decline,
                Modifier.weight(1f),
            )
        }
    }
}

@Composable
private fun refusalText(reason: InviteRefusalUi): String =
    stringResource(
        when (reason) {
            InviteRefusalUi.NO_MORE_CHANGES -> R.string.native_ui_invite_refused_no_more_changes
            InviteRefusalUi.BUSY -> R.string.native_ui_invite_refused_busy
            InviteRefusalUi.FULL -> R.string.native_ui_invite_refused_full
            InviteRefusalUi.UNAVAILABLE -> R.string.native_ui_invite_refused_unavailable
            InviteRefusalUi.BURNED -> R.string.native_ui_invite_refused_burned
            InviteRefusalUi.EXPIRED -> R.string.native_ui_invite_refused_expired
            InviteRefusalUi.UNNAMED -> R.string.native_ui_invite_refused_unnamed
            InviteRefusalUi.UNSUPPORTED -> R.string.native_ui_invite_refused_unsupported
        }
    )

/**
 * The invite ends the moment its screen leaves the front or goes away: the baby unit is told and
 * the code is cleared. A pause covers the power key and a lock; nothing waits to come back.
 */
@Composable
private fun EndOnLeaving(controller: AppController) {
    val owner = LocalLifecycleOwner.current
    DisposableEffect(owner, controller) {
        val observer = LifecycleEventObserver { _, event ->
            if (event == Lifecycle.Event.ON_PAUSE) controller.cancelInvite()
        }
        owner.lifecycle.addObserver(observer)
        onDispose {
            owner.lifecycle.removeObserver(observer)
            controller.cancelInvite()
        }
    }
}
