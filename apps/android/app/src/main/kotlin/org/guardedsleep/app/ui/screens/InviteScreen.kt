package org.guardedsleep.app.ui.screens

import androidx.annotation.StringRes
import androidx.compose.foundation.Image
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.size
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.FilterQuality
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.em
import androidx.compose.ui.unit.sp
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
import org.guardedsleep.app.ui.theme.LocalAppColors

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
                InviteCode(
                    invite,
                    elapsed,
                    stringResource(R.string.native_ui_invite_scan_hint),
                    PARENT_TAGS,
                )
                CancelButton(controller)
            }
        is InviteUi.Joined -> JoinedDialog(invite, controller::confirmInvite, PARENT_TAGS)
        is InviteUi.Refused ->
            InviteRefusedSheet(
                invite.reason,
                PARENT_TAGS,
                controller::cancelInvite,
            )
    }
}

@Composable
private fun CancelButton(controller: AppController) {
    SecondaryButton(
        ControlLabel(stringResource(R.string.native_ui_invite_cancel), "invite_cancel"),
        controller::cancelInvite,
    )
}

/** The picture, what to do with it and the time left; shared with the baby unit's own invite. */
@Composable
internal fun InviteCode(invite: InviteUi.Showing, elapsed: Long, hint: String, tags: InviteTags) {
    // Same inverted picture as the baby unit's code; the text itself never reaches a view.
    val qr = remember(invite) { renderQr(invite.text, bright = false) }
    Box(Modifier.fillMaxWidth(), contentAlignment = Alignment.Center) {
        if (qr != null) {
            Image(
                qr,
                contentDescription = stringResource(R.string.native_ui_invite_qr_alt),
                filterQuality = FilterQuality.None,
                modifier = Modifier.size(280.dp).testTag(tags.code),
            )
        }
    }
    Body(hint, tag = "invite_hint")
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

/** The test tags of an invite's screens: the parent's and the baby unit's differ. */
internal class InviteTags(
    val screen: String,
    @StringRes val title: Int,
    val code: String,
    val dialog: String,
    val add: String,
    val decline: String,
    val refused: String,
    val refusedOk: String,
    val newCode: String,
)

private val PARENT_TAGS =
    InviteTags(
        "invite_screen",
        R.string.native_ui_invite_title,
        "invite_qr",
        "invite_dialog",
        "invite_dialog_add",
        "invite_dialog_decline",
        "invite_refused",
        "invite_refused_ok",
        "invite_new_code",
    )

/** The baby unit's own invite (`baby-unit-invite`). */
internal val BABY_TAGS =
    InviteTags(
        "baby_invite_screen",
        R.string.native_ui_connections_add_parent,
        "baby_invite_code",
        "baby_invite_dialog",
        "baby_invite_add",
        "baby_invite_decline",
        "baby_invite_refused",
        "baby_invite_refused_ok",
        "baby_invite_new_code",
    )

/** Why the invite ended, with "New code" only when [onRetry] is given and a new code helps. */
@Composable
internal fun InviteRefusedSheet(
    reason: InviteRefusalUi,
    tags: InviteTags,
    onOk: () -> Unit,
    onRetry: (() -> Unit)? = null,
) {
    SheetOverlay(tags.screen, stringResource(tags.title), onOk) {
        Body(refusalText(reason), tag = tags.refused)
        if (onRetry != null && reason.canTryAgain()) {
            PrimaryButton(
                ControlLabel(stringResource(R.string.native_ui_invite_new_code), tags.newCode),
                onRetry,
            )
        }
        SecondaryButton(
            ControlLabel(stringResource(R.string.native_ui_invite_ok), tags.refusedOk),
            onOk,
        )
    }
}

/** A new code helps when the old one ran out or nobody answered; a full list does not. */
private fun InviteRefusalUi.canTryAgain() =
    this == InviteRefusalUi.EXPIRED ||
        this == InviteRefusalUi.UNANSWERED ||
        this == InviteRefusalUi.BURNED

/**
 * The check code of a device that wants to join: one node; the label stays in the body style, only
 * the code is big with its digits apart (design D4). The code is styled where the catalogue string
 * puts it, so the wording and the order of any locale stay as translated.
 */
@Composable
private fun CheckCode(check: String) {
    val spoken = stringResource(R.string.native_ui_invite_check, check.toList().joinToString(" "))
    val line = stringResource(R.string.native_ui_invite_check, check)
    val big = SpanStyle(fontSize = CHECK_CODE_SP.sp, letterSpacing = CHECK_CODE_SPACING_EM.em)
    val text = buildAnnotatedString {
        append(line)
        val at = line.lastIndexOf(check)
        if (at >= 0) addStyle(big, at, at + check.length)
    }
    Text(
        text,
        Modifier.fillMaxWidth().testTag("invite_check").semantics { contentDescription = spoken },
        style = MaterialTheme.typography.bodyLarge,
        color = LocalAppColors.current.secondaryText,
        textAlign = TextAlign.Center,
    )
}

/** At least 32 sp so it reads across a dark room, with the digits spread apart. */
internal const val CHECK_CODE_SP = 32
private const val CHECK_CODE_SPACING_EM = 0.25f

/** Add and Not this device have the same size: neither is the nudged answer. */
@Composable
internal fun JoinedDialog(invite: InviteUi.Joined, answer: (Boolean) -> Unit, tags: InviteTags) {
    val decline = { answer(false) }
    DialogFrame(
        tags.dialog,
        stringResource(R.string.native_ui_invite_dialog_title, invite.deviceName),
        decline,
    ) {
        CheckCode(invite.check)
        Body(stringResource(R.string.native_ui_invite_check_hint), tag = "invite_check_hint")
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            PrimaryButton(
                ControlLabel(stringResource(R.string.native_ui_invite_add), tags.add),
                { answer(true) },
                Modifier.weight(1f),
            )
            SecondaryButton(
                ControlLabel(stringResource(R.string.native_ui_invite_decline), tags.decline),
                decline,
                Modifier.weight(1f),
            )
        }
    }
}

@Composable
internal fun refusalText(reason: InviteRefusalUi): String =
    stringResource(
        when (reason) {
            InviteRefusalUi.BUSY -> R.string.native_ui_invite_refused_busy
            InviteRefusalUi.FULL -> R.string.native_ui_invite_refused_full
            InviteRefusalUi.UNAVAILABLE -> R.string.native_ui_invite_refused_unavailable
            InviteRefusalUi.BURNED -> R.string.native_ui_invite_refused_burned
            InviteRefusalUi.EXPIRED -> R.string.native_ui_invite_refused_expired
            InviteRefusalUi.UNNAMED -> R.string.native_ui_invite_refused_unnamed
            InviteRefusalUi.UNSUPPORTED -> R.string.native_ui_invite_refused_unsupported
            InviteRefusalUi.UNANSWERED -> R.string.native_ui_invite_refused_unanswered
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
