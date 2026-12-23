package org.guardedsleep.app.ui.screens

import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.res.stringResource
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleEventObserver
import androidx.lifecycle.compose.LocalLifecycleOwner
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.Body
import org.guardedsleep.app.ui.common.ControlLabel
import org.guardedsleep.app.ui.common.KioskWakeBrightness
import org.guardedsleep.app.ui.common.PrimaryButton
import org.guardedsleep.app.ui.common.SecondaryButton
import org.guardedsleep.app.ui.common.SheetOverlay
import org.guardedsleep.app.ui.common.WindowBrightness
import org.guardedsleep.app.ui.model.AppController
import org.guardedsleep.app.ui.model.InviteRefusalUi
import org.guardedsleep.app.ui.model.InviteUi

private val BABY_JOINED_TAGS =
    JoinedTags("baby_invite_dialog", "baby_invite_add", "baby_invite_decline")

/** What the baby unit's invite screen needs besides the invite: the clock and the places. */
internal class BabyInviteView(val elapsed: Long, val placesFull: Boolean)

/**
 * The unlocked baby unit's own invite (`baby-unit-invite`), over "Manage parent devices". The code
 * is only a picture: no copy, share or save action. While the code or the question is in front the
 * core is told every few seconds (the platform sends the sign); leaving the front ends the invite.
 */
@Composable
internal fun BabyInviteOverlay(invite: InviteUi, view: BabyInviteView, controller: AppController) {
    InviteInFront(invite.isLive(), controller)
    var bright by remember { mutableStateOf(false) }
    // About 10 % like the kiosk; only the person's tap raises it. Leaving restores the window.
    if (invite.isLive()) WindowBrightness(inviteBrightness(bright))
    when (invite) {
        InviteUi.Requesting -> Unit
        is InviteUi.Showing ->
            SheetOverlay(
                "baby_invite_screen",
                stringResource(R.string.native_ui_connections_add_parent),
                controller::cancelBabyInvite,
            ) {
                if (view.placesFull) {
                    Body(
                        stringResource(R.string.native_ui_invite_places_hint),
                        tag = "baby_invite_places_hint",
                    )
                }
                InviteCode(
                    invite,
                    view.elapsed,
                    stringResource(R.string.native_ui_invite_baby_scan_hint),
                    "baby_invite_code",
                )
                SecondaryButton(
                    ControlLabel(
                        stringResource(R.string.native_ui_pair_baby_brighter),
                        "baby_invite_brighter",
                    ),
                    { bright = !bright },
                )
                SecondaryButton(
                    ControlLabel(
                        stringResource(R.string.native_ui_invite_cancel),
                        "baby_invite_cancel",
                    ),
                    controller::cancelBabyInvite,
                )
            }
        is InviteUi.Joined -> JoinedDialog(invite, controller::answerBabyInvite, BABY_JOINED_TAGS)
        is InviteUi.Refused -> BabyRefused(invite.reason, controller)
    }
}

@Composable
private fun BabyRefused(reason: InviteRefusalUi, controller: AppController) {
    SheetOverlay(
        "baby_invite_screen",
        stringResource(R.string.native_ui_connections_add_parent),
        controller::cancelBabyInvite,
    ) {
        Body(refusalText(reason), tag = "baby_invite_refused")
        if (reason.canTryAgain()) {
            PrimaryButton(
                ControlLabel(
                    stringResource(R.string.native_ui_invite_new_code),
                    "baby_invite_new_code",
                ),
                controller::addParentDevice,
            )
        }
        SecondaryButton(
            ControlLabel(stringResource(R.string.native_ui_invite_ok), "baby_invite_refused_ok"),
            controller::cancelBabyInvite,
        )
    }
}

/** A new code helps when the old one ran out or nobody answered; a full list does not. */
private fun InviteRefusalUi.canTryAgain() =
    this == InviteRefusalUi.EXPIRED ||
        this == InviteRefusalUi.UNANSWERED ||
        this == InviteRefusalUi.BURNED

/** The window level while the code or the question is up: the kiosk's, or the brighter one. */
internal fun inviteBrightness(bright: Boolean): Float = qrBrightness(bright) ?: KioskWakeBrightness

internal fun InviteUi.isLive() = this is InviteUi.Showing || this is InviteUi.Joined

/**
 * Tells the controller while the code or the question is in front, and that it left: the pause
 * covers the power key and a lock; nothing waits to come back.
 */
@Composable
private fun InviteInFront(live: Boolean, controller: AppController) {
    val owner = LocalLifecycleOwner.current
    DisposableEffect(owner, controller, live) {
        if (!live) return@DisposableEffect onDispose {}
        val observer = LifecycleEventObserver { _, event ->
            when (event) {
                Lifecycle.Event.ON_RESUME -> controller.babyInviteInFront(true)
                Lifecycle.Event.ON_PAUSE -> controller.babyInviteInFront(false)
                else -> Unit
            }
        }
        owner.lifecycle.addObserver(observer)
        onDispose {
            owner.lifecycle.removeObserver(observer)
            controller.babyInviteInFront(false)
        }
    }
}
