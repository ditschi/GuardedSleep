package org.guardedsleep.app.ui.screens

import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.AlertAction
import org.guardedsleep.app.ui.common.AlertActionSpec
import org.guardedsleep.app.ui.common.AlertCounter
import org.guardedsleep.app.ui.common.AlertDetails
import org.guardedsleep.app.ui.common.AlertFrame
import org.guardedsleep.app.ui.common.AlertHeadline
import org.guardedsleep.app.ui.common.AlertNote
import org.guardedsleep.app.ui.common.AlertProgress
import org.guardedsleep.app.ui.common.AlertSentence
import org.guardedsleep.app.ui.common.AlertSlots
import org.guardedsleep.app.ui.common.AlertStage
import org.guardedsleep.app.ui.common.AlertStripLine
import org.guardedsleep.app.ui.common.AlertTemplate
import org.guardedsleep.app.ui.common.CauseCard
import org.guardedsleep.app.ui.common.ControlLabel
import org.guardedsleep.app.ui.common.Glyph
import org.guardedsleep.app.ui.common.QuietButton
import org.guardedsleep.app.ui.common.ScreenRoot
import org.guardedsleep.app.ui.common.StatusKind
import org.guardedsleep.app.ui.common.StopDialogKind
import org.guardedsleep.app.ui.common.StopMonitoringDialog
import org.guardedsleep.app.ui.common.SystemSettings
import org.guardedsleep.app.ui.common.alertStageOf
import org.guardedsleep.app.ui.common.elapsedToWall
import org.guardedsleep.app.ui.common.formatClock
import org.guardedsleep.app.ui.common.formatTime
import org.guardedsleep.app.ui.common.outageStartElapsedMs
import org.guardedsleep.app.ui.common.rememberWallNow
import org.guardedsleep.app.ui.common.spokenDuration
import org.guardedsleep.app.ui.common.statusHeadlineText
import org.guardedsleep.app.ui.common.statusKindOf
import org.guardedsleep.app.ui.model.AppController
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.LinkUi
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.ReadinessIssue
import org.guardedsleep.app.ui.theme.AlertPalette
import org.guardedsleep.app.ui.theme.LocalSafetyColors

/** The core's link state read on one clock: the stage and every time the screen shows. */
private class ConnectionFacts(
    p: ParentMonitorState,
    val name: String?,
    val elapsed: Long,
    val wall: Long,
) {
    val link: LinkUi = p.link
    val dndBypassMissing = ReadinessIssue.DND_BYPASS_MISSING in p.readiness
    val stage = alertStageOf(link, elapsed)
    val firstConnection = link.phase == LinkPhase.CONNECTING

    // The core's times, read on the same clock as the core and shown as the device formats them.
    @Composable
    private fun wallText(atElapsedMs: Long?) = atElapsedMs?.let {
        formatTime(elapsedToWall(it, elapsed, wall))
    }

    @Composable fun nextLoudAt() = wallText(link.nextLevelAtElapsedMs)

    @Composable fun pausedAt() = wallText(link.acknowledgedUntilElapsedMs)

    val downMs = ((link.outageStartElapsedMs()?.let { elapsed - it }) ?: 0L).coerceAtLeast(0L)
}

@Composable
private fun connectionPalette(stage: AlertStage): AlertPalette =
    if (stage == AlertStage.LOUD) LocalSafetyColors.current.loudAlarm
    else LocalSafetyColors.current.noConnection

@Composable
private fun connectionLabel(stage: AlertStage): String =
    stringResource(
        when (stage) {
            AlertStage.VIBRATING -> R.string.native_ui_conn_alert_label_vibrating
            AlertStage.LOUD -> R.string.native_ui_conn_alert_label_loud
            AlertStage.PAUSED -> R.string.native_ui_conn_alert_label_paused
        }
    )

@Composable
private fun connectionHeadline(f: ConnectionFacts): String =
    when (f.stage) {
        AlertStage.VIBRATING ->
            if (f.firstConnection) statusHeadlineText(StatusKind.COULDNT_CONNECT, f.link, f.name)
            else stringResource(R.string.native_ui_conn_alert_headline_check)
        AlertStage.LOUD -> statusHeadlineText(StatusKind.STILL_NO_CONNECTION, f.link, f.name)
        AlertStage.PAUSED ->
            stringResource(
                R.string.native_ui_conn_alert_next_back,
                f.pausedAt() ?: formatTime(f.wall),
            )
    }

@Composable
private fun connectionSentence(f: ConnectionFacts): String =
    when (f.stage) {
        AlertStage.VIBRATING -> vibratingSentence(f)
        AlertStage.LOUD -> stringResource(R.string.native_ui_conn_alert_go_now)
        AlertStage.PAUSED -> stringResource(R.string.native_ui_conn_alert_paused_body)
    }

@Composable
private fun vibratingSentence(f: ConnectionFacts): String {
    val lead =
        stringResource(
            if (f.firstConnection) R.string.native_ui_conn_alert_never_started
            else R.string.native_ui_conn_alert_cant_hear
        )
    val next = f.nextLoudAt() ?: return lead
    return lead + " " + stringResource(R.string.native_ui_conn_alert_next_loud, next)
}

@Composable
private fun connectionCounter(f: ConnectionFacts) =
    AlertCounter(
        formatClock(f.downMs),
        stringResource(R.string.native_ui_conn_alert_counter_label),
        stringResource(R.string.native_ui_conn_alert_counter_a11y, spokenDuration(f.downMs)),
        tag = "link_alarm_since",
    )

@Composable
private fun connectionProgress(stage: AlertStage) =
    when (stage) {
        AlertStage.VIBRATING ->
            AlertProgress(3, 4, stringResource(R.string.native_ui_conn_alert_progress_vibrating))
        AlertStage.LOUD ->
            AlertProgress(4, 4, stringResource(R.string.native_ui_conn_alert_progress_loud))
        AlertStage.PAUSED ->
            AlertProgress(3, 4, stringResource(R.string.native_ui_conn_alert_progress_paused))
    }

/** The two confirmations this screen can raise (the stop button, "wrong connection"). */
private enum class ConnectionDialog {
    STOP,
    WRONG_CONNECTION,
}

/**
 * Frames 12, 13, 25 and 26: the connection alert on the shared template. The stage (vibrating,
 * loud, paused) and every time come from the core's level, `next_level_at_ms` and
 * `acknowledged_until`; this screen has no threshold of its own.
 */
@Composable
internal fun ConnectionAlert(
    controller: AppController,
    name: String?,
    elapsed: Long,
    onClose: () -> Unit,
) {
    val p = controller.parent.collectAsState().value
    val wall by rememberWallNow()
    var dialog by remember { mutableStateOf<ConnectionDialog?>(null) }
    val facts = ConnectionFacts(p, name, elapsed, wall)
    val palette = connectionPalette(facts.stage)
    val stripText = statusHeadlineText(statusKindOf(p.link), p.link, name)
    ScreenRoot("parent_link_alarm", background = palette.background) {
        AlertTemplate(
            AlertFrame("link_alarm_template", palette, hazard = facts.stage == AlertStage.LOUD),
            AlertHeadline(
                connectionLabel(facts.stage),
                connectionHeadline(facts),
                "link_alarm_title",
            ),
            details =
                AlertDetails(
                    counter = connectionCounter(facts),
                    sentence = AlertSentence(connectionSentence(facts), "link_alarm_sentence"),
                    progress = connectionProgress(facts.stage),
                ),
            slots =
                AlertSlots(
                    strip = { AlertStripLine(palette, Glyph.BROKEN_LINK, stripText) },
                    body = {
                        ConnectionBody(controller, facts, palette) {
                            dialog = ConnectionDialog.WRONG_CONNECTION
                        }
                    },
                    quiet = {
                        QuietButton(
                            ControlLabel(
                                stringResource(R.string.native_ui_parent_stop),
                                "link_alarm_stop",
                            ),
                            { dialog = ConnectionDialog.STOP },
                        )
                    },
                    action =
                        if (facts.stage == AlertStage.PAUSED) null
                        else {
                            {
                                AlertAction(
                                    AlertActionSpec(
                                        stringResource(R.string.native_ui_link_alarm_ack),
                                        "link_alarm_ack",
                                    ),
                                    palette,
                                    { controller.acknowledgeAlarm() },
                                )
                            }
                        },
                ),
        )
        ConnectionDialogs(
            dialog,
            name,
            onConfirm = {
                dialog = null
                controller.confirm(it)
                onClose()
            },
            onDismiss = { dialog = null },
        )
    }
}

@Composable
private fun ConnectionBody(
    controller: AppController,
    facts: ConnectionFacts,
    palette: AlertPalette,
    onWrongConnection: () -> Unit,
) {
    val link = facts.link
    CauseCard(
        link.causeHint,
        palette,
        onTryNow = { controller.tryReconnectNow() },
        placesTaken = link.placesTaken,
    )
    if (link.stalePairingHint) {
        AlertNote(
            stringResource(R.string.native_ui_link_stale_pairing_hint),
            "link_alarm_stale_hint",
            palette,
        )
    }
    if (facts.stage == AlertStage.LOUD) {
        LoudAlarmNotes(facts.dndBypassMissing, palette)
    }
    if (facts.firstConnection) {
        // The way back to the saved connections; from this screen (level 2 and up) it goes through
        // the stop confirmation, so a running alarm is never left by one tap.
        QuietButton(
            ControlLabel(
                stringResource(R.string.native_ui_conn_alert_wrong_connection),
                "link_alarm_wrong_connection",
            ),
            onWrongConnection,
        )
    }
}

/** The loud alarm only passes Do Not Disturb with the bypass grant. */
@Composable
private fun LoudAlarmNotes(dndBypassMissing: Boolean, palette: AlertPalette) {
    if (!dndBypassMissing) {
        AlertNote(
            stringResource(R.string.native_ui_conn_alert_dnd_note),
            "link_alarm_dnd_note",
            palette,
        )
        return
    }
    val ctx = LocalContext.current
    AlertNote(
        stringResource(R.string.native_ui_conn_alert_dnd_missing),
        "link_alarm_dnd_note",
        palette,
    )
    QuietButton(
        ControlLabel(stringResource(R.string.native_ui_conn_alert_dnd_open), "link_alarm_dnd_open"),
        { SystemSettings.launch(ctx, SystemSettings.dndAccess()) },
    )
}

@Composable
private fun ConnectionDialogs(
    dialog: ConnectionDialog?,
    name: String?,
    onConfirm: (ConnectionDialog) -> Unit,
    onDismiss: () -> Unit,
) {
    when (dialog) {
        ConnectionDialog.STOP ->
            StopMonitoringDialog(
                name = name,
                onConfirm = { onConfirm(dialog) },
                onDismiss = onDismiss,
            )
        ConnectionDialog.WRONG_CONNECTION ->
            StopMonitoringDialog(
                name = name,
                kind = StopDialogKind.CHOOSE_OTHER,
                onConfirm = { onConfirm(dialog) },
                onDismiss = onDismiss,
            )
        null -> Unit
    }
}

/** Confirming a dialog runs its core action; the caller then closes the screen. */
private fun AppController.confirm(dialog: ConnectionDialog) {
    when (dialog) {
        ConnectionDialog.STOP -> stopMonitoring()
        ConnectionDialog.WRONG_CONNECTION -> chooseAnotherConnection()
    }
}
