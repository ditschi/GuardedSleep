package org.guardedsleep.app.ui.common

import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.model.NoisePause
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.TalkDeny
import org.guardedsleep.app.ui.model.TalkEnd
import org.guardedsleep.app.ui.model.TalkPermission
import org.guardedsleep.app.ui.model.TalkUi
import org.guardedsleep.app.ui.model.TalkUnavailable
import org.guardedsleep.app.ui.theme.LocalAppColors

private val UnavailableTexts =
    mapOf(
        TalkUnavailable.OFF to R.string.native_ui_talk_msg_off,
        TalkUnavailable.OTHER_TALKING to R.string.native_ui_talk_msg_busy,
        TalkUnavailable.UNSUPPORTED to R.string.native_ui_talk_msg_unsupported,
        TalkUnavailable.MUTED to R.string.native_ui_talk_msg_muted,
        TalkUnavailable.NOT_CONNECTED to R.string.native_ui_talk_msg_not_connected,
    )

private val DeniedTexts =
    mapOf(
        TalkDeny.OFF to R.string.native_ui_talk_msg_off,
        TalkDeny.UNSUPPORTED to R.string.native_ui_talk_msg_unsupported,
        TalkDeny.MUTED to R.string.native_ui_talk_msg_muted,
        TalkDeny.BUSY to R.string.native_ui_talk_msg_busy,
        TalkDeny.RATE to R.string.native_ui_talk_msg_rate,
        TalkDeny.UNKNOWN to R.string.native_ui_talk_msg_unknown,
    )

@Composable
private fun TalkStatusView.cooldownText(retryAtElapsedMs: Long?): String =
    stringResource(
        R.string.native_ui_talk_msg_cooldown,
        secondsLeft(retryAtElapsedMs ?: clocks.elapsedMs, clocks),
    )

/** The reason line for a disabled button or a denial, null when there is nothing to say. */
@Composable
private fun TalkStatusView.reasonText(): String? =
    when (val talk = p.talk) {
        is TalkUi.Unavailable ->
            UnavailableTexts[talk.reason]?.let { stringResource(it) }
                ?: cooldownText(talk.retryAtElapsedMs)
        is TalkUi.Denied ->
            DeniedTexts[talk.reason]?.let { stringResource(it) }
                ?: cooldownText(talk.retryAtElapsedMs)
        else -> null
    }

private val EndTexts =
    mapOf(
        TalkEnd.LIMIT to R.string.native_ui_talk_msg_end_limit,
        TalkEnd.NO_ANSWER to R.string.native_ui_talk_msg_end_no_answer,
        TalkEnd.LINK_LOST to R.string.native_ui_talk_msg_end_link_lost,
        TalkEnd.MIC_FAILED to R.string.native_ui_talk_msg_end_mic_failed,
        TalkEnd.ALERT to R.string.native_ui_talk_msg_end_alert,
        TalkEnd.SWITCHED_OFF to R.string.native_ui_talk_msg_end_switched_off,
    )

/** What [TalkStatus] reports on: the state, the clock, the hint line and the coach mark. */
class TalkStatusView(
    val p: ParentMonitorState,
    val clocks: Clocks,
    val hint: Int?,
    val coachVisible: Boolean,
)

/** What the notices and the permission sheet can do. */
class TalkStatusActions(
    val onKeepListening: () -> Unit,
    val onExtendListen: () -> Unit,
    val onStopListening: () -> Unit,
    val onPermissionResult: (Boolean) -> Unit,
    val onPermissionDismiss: () -> Unit,
    val onCoachDismiss: () -> Unit,
)

/**
 * What the talk panel says above the dock: the status line "Listening is paused while you talk",
 * why talk is unavailable or was denied, how the last talk ended, the noise pause, the silent
 * microphone and unconfirmed notices, the coach mark and the Listen line. A visible text only: no
 * live region, so nothing is spoken into the open microphone.
 */
@Composable
fun TalkStatus(
    view: TalkStatusView,
    actions: TalkStatusActions,
    modifier: Modifier = Modifier,
) {
    val p = view.p
    Column(
        modifier.fillMaxWidth(),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        TalkLeadNotices(view, actions.onCoachDismiss)
        TalkSideNotices(p)
        if (p.talk.budgetWaitUntil() != null) ListenOffer(actions.onKeepListening)
        p.listenUntilElapsedMs?.let {
            ListenCountdown(it, view.clocks, actions.onExtendListen, actions.onStopListening)
        }
    }
    if (p.talkPermission != TalkPermission.NONE) {
        TalkPermissionSheet(
            p.talkPermission,
            actions.onPermissionResult,
            actions.onPermissionDismiss,
        )
    }
}

/** The coach mark, the paused-listening status, why talk is off, how it ended and the hint. */
@Composable
private fun TalkLeadNotices(view: TalkStatusView, onCoachDismiss: () -> Unit) {
    val talk = view.p.talk
    if (view.coachVisible) {
        AppCard(Modifier.testTag("coach_talk"), onClick = onCoachDismiss) {
            Text(
                stringResource(R.string.native_ui_talk_coach),
                style = MaterialTheme.typography.bodyLarge,
            )
        }
    }
    if (talk is TalkUi.Requesting || talk is TalkUi.Talking) {
        // A status, not a disabled control: detection is paused on the baby device meanwhile.
        Body(
            stringResource(R.string.native_ui_talk_paused_listening),
            tag = "parent_talk_listening_paused",
            color = MaterialTheme.colorScheme.onSurface,
        )
    }
    view.reasonText()?.let {
        Body(
            it,
            tag =
                if (talk is TalkUi.Unavailable) "parent_talk_unavailable_reason"
                else "parent_talk_state",
            color =
                if (talk is TalkUi.Denied) MaterialTheme.colorScheme.error
                else LocalAppColors.current.secondaryText,
        )
    }
    view.p.talkEnd
        ?.let { EndTexts[it] }
        ?.let {
            Body(
                stringResource(it),
                tag = "parent_talk_state",
                color = LocalAppColors.current.secondaryText,
            )
        }
    view.hint?.let { Body(stringResource(it), tag = "parent_talk_hint") }
}

@Composable
private fun NoisePauseNote(pause: NoisePause?) {
    val res =
        when (pause) {
            NoisePause.YOU -> R.string.native_ui_talk_msg_noise_paused_you
            NoisePause.OTHER -> R.string.native_ui_talk_msg_noise_paused_other
            null -> return
        }
    Body(stringResource(res), tag = "parent_noise_paused")
}

/** The noise pause, the silent microphone and the unconfirmed or uncertain talk. */
@Composable
private fun TalkSideNotices(p: ParentMonitorState) {
    val talk = p.talk
    NoisePauseNote(p.noisePause)
    if (p.talkMicSilent && talk is TalkUi.Talking) {
        Body(stringResource(R.string.native_ui_talk_msg_mic_silent), tag = "parent_talk_mic_silent")
    }
    val active = talk is TalkUi.Requesting || talk is TalkUi.Talking
    if (p.talkUnconfirmed) {
        Body(
            stringResource(R.string.native_ui_talk_msg_unconfirmed),
            tag = "parent_talk_unconfirmed",
        )
    } else if (p.talkAudibleUncertain && !active) {
        Body(stringResource(R.string.native_ui_talk_msg_uncertain), tag = "parent_talk_unconfirmed")
    }
}

/** A tappable, green line that keeps the parent listening to the room. */
@Composable
private fun ListenLine(text: String, tag: String, role: Role?, onClick: () -> Unit) {
    Text(
        text,
        Modifier.clickable(role = role, onClick = gated(onClick)).padding(8.dp).testTag(tag),
        style = MaterialTheme.typography.bodyLarge,
        color = LocalAppColors.current.ok,
        textAlign = TextAlign.Center,
    )
}

/** The wait for the budget is no dead end: the parent can listen to the room meanwhile. */
@Composable
private fun ListenOffer(onListen: () -> Unit) {
    ListenLine(
        stringResource(R.string.native_ui_listen_idle),
        "parent_talk_listen_offer",
        Role.Button,
        onListen,
    )
}

/** The one Listen: the seconds the core still allows, "+1 min" and "Stop" (`audio-monitoring`). */
@Composable
private fun ListenCountdown(
    untilElapsedMs: Long,
    clocks: Clocks,
    onExtend: () -> Unit,
    onStop: () -> Unit,
) {
    Row(verticalAlignment = Alignment.CenterVertically) {
        Text(
            stringResource(R.string.native_ui_listen_line, secondsLeft(untilElapsedMs, clocks)),
            Modifier.testTag("parent_listen_line"),
            style = MaterialTheme.typography.bodyLarge,
        )
        TextButton(onClick = gated(onExtend), Modifier.testTag("listen_extend_button")) {
            Text(stringResource(R.string.native_ui_listen_extend))
        }
        TextButton(onClick = gated(onStop), Modifier.testTag("listen_stop_button")) {
            Text(stringResource(R.string.native_ui_listen_stop))
        }
    }
}

/**
 * The separate microphone step before the first talk (never during a hold): why it is needed, then
 * the system dialog, then "Done" or the way to the device settings.
 */
@Composable
private fun TalkPermissionSheet(
    state: TalkPermission,
    onResult: (Boolean) -> Unit,
    onDismiss: () -> Unit,
) {
    val ctx = LocalContext.current
    val launcher =
        rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission(), onResult)
    SheetOverlay(
        "parent_talk_permission_sheet",
        stringResource(R.string.native_ui_talk_idle),
        onDismiss,
    ) {
        when (state) {
            TalkPermission.NEEDED -> {
                Body(stringResource(R.string.native_ui_talk_perm_body))
                PermissionButton(
                    ControlLabel(
                        stringResource(R.string.native_ui_talk_perm_allow),
                        "parent_talk_permission_allow",
                    )
                ) {
                    launcher.launch(android.Manifest.permission.RECORD_AUDIO)
                }
            }
            TalkPermission.JUST_GRANTED -> {
                Body(
                    stringResource(R.string.native_ui_talk_perm_done),
                    tag = "parent_talk_permission_done",
                )
                PermissionButton(
                    ControlLabel(
                        stringResource(R.string.native_ui_common_ok),
                        "parent_talk_permission_ok",
                    ),
                    onDismiss,
                )
            }
            TalkPermission.REFUSED -> {
                Body(stringResource(R.string.native_ui_talk_perm_refused))
                PermissionButton(
                    ControlLabel(
                        stringResource(R.string.native_ui_talk_perm_settings),
                        "parent_talk_permission_settings",
                    )
                ) {
                    SystemSettings.launch(ctx, SystemSettings.appDetails(ctx))
                    onDismiss()
                }
            }
            TalkPermission.NONE -> Unit
        }
    }
}

@Composable
private fun PermissionButton(label: ControlLabel, onClick: () -> Unit) {
    PrimaryButton(
        label,
        onClick,
        modifier = Modifier.fillMaxWidth(),
    )
}
