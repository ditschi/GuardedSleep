@file:OptIn(androidx.compose.foundation.layout.ExperimentalLayoutApi::class)

package org.guardedsleep.app.ui.screens

import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.delay
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.AdaptiveButtonRow
import org.guardedsleep.app.ui.common.AppCard
import org.guardedsleep.app.ui.common.Body
import org.guardedsleep.app.ui.common.ControlLabel
import org.guardedsleep.app.ui.common.PrimaryButton
import org.guardedsleep.app.ui.common.QuietButton
import org.guardedsleep.app.ui.common.RenameDialog
import org.guardedsleep.app.ui.common.SecondaryButton
import org.guardedsleep.app.ui.common.SheetOverlay
import org.guardedsleep.app.ui.common.StopDialogKind
import org.guardedsleep.app.ui.common.StopMonitoringDialog
import org.guardedsleep.app.ui.common.connectionLabel
import org.guardedsleep.app.ui.common.formatMinutes
import org.guardedsleep.app.ui.model.AlertOutput
import org.guardedsleep.app.ui.model.AppController
import org.guardedsleep.app.ui.model.ConnectionPath
import org.guardedsleep.app.ui.model.NightMode
import org.guardedsleep.app.ui.model.NightSchedule
import org.guardedsleep.app.ui.model.OutputUi
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.ReadinessIssue
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.SilenceRequest
import org.guardedsleep.app.ui.model.SilenceStatus
import org.guardedsleep.app.ui.model.StartVolumeUi
import org.guardedsleep.app.ui.theme.LocalAppColors

/** The sheet or dialog [MonitorUi.sheet] asks for, drawn inside the box under the bars. */
@Composable
internal fun MonitorSheets(
    frame: MonitorFrame,
    controller: AppController,
    ui: MonitorUi,
    onSettings: () -> Unit,
) {
    when (val sheet = ui.sheet) {
        null -> Unit
        ParentSheet.MORE -> MoreSheet(frame, controller, ui, onSettings)
        ParentSheet.RENAME -> RenameInUseDialog(frame, controller, ui)
        ParentSheet.STOP,
        ParentSheet.CHOOSE_OTHER -> StopSheet(sheet, frame, controller, ui)
        else -> InfoSheet(sheet, frame, controller, ui)
    }
}

@Composable
private fun InfoSheet(
    sheet: ParentSheet,
    frame: MonitorFrame,
    controller: AppController,
    ui: MonitorUi,
) {
    val dismiss = { ui.sheet = null }
    when (sheet) {
        ParentSheet.SILENCE -> SilenceSheet(frame.p, controller, dismiss)
        ParentSheet.PROBE -> ProbeSheet(frame, controller, ui)
        ParentSheet.READINESS ->
            ReadinessSheet(
                frame.p,
                controller,
                onProbe = { ui.sheet = ParentSheet.PROBE },
                onDismiss = dismiss,
            )
        ParentSheet.HELP -> HelpSheet(dismiss)
        ParentSheet.BANNERS -> BannerListSheet(frame.banners.folded, dismiss)
        ParentSheet.ALERT_SETTING ->
            AlertSettingSheet(controller, frame.runningAlertSetting, dismiss)
        else -> Unit
    }
}

/** The stop confirmation, or the one that leads back to the saved connections. */
@Composable
private fun StopSheet(
    sheet: ParentSheet,
    frame: MonitorFrame,
    controller: AppController,
    ui: MonitorUi,
) {
    val choosing = sheet == ParentSheet.CHOOSE_OTHER
    StopMonitoringDialog(
        name = frame.name,
        kind = if (choosing) StopDialogKind.CHOOSE_OTHER else StopDialogKind.STOP,
        onConfirm = {
            ui.sheet = null
            // Stops monitoring; Home always lists the saved connections.
            if (choosing) controller.chooseAnotherConnection() else controller.stopMonitoring()
        },
        onDismiss = { ui.sheet = null },
    )
}

/**
 * Monitor options: the night mode, the test alert, Settings and, after an automatic start, the way
 * back to Home. There is no connection switch while monitoring; Stop monitoring sits apart, below a
 * gap and a rule, and always confirms.
 */
@Composable
private fun MoreSheet(
    frame: MonitorFrame,
    controller: AppController,
    ui: MonitorUi,
    onSettings: () -> Unit,
) {
    SheetOverlay(
        "sheet_more",
        stringResource(R.string.native_ui_common_more),
        { ui.sheet = null },
    ) {
        NightChoices(frame.settings.nightMode, controller)
        frame.p.connectionPath?.let { path ->
            Body(
                stringResource(connectionPathRes(path)),
                tag = "diag_connection_path",
            )
        }
        Spacer(Modifier.height(8.dp))
        SecondaryButton(
            ControlLabel(stringResource(R.string.native_ui_probe_button), "parent_probe"),
            { ui.sheet = ParentSheet.PROBE },
            modifier = Modifier.fillMaxWidth(),
        )
        SecondaryButton(
            ControlLabel(
                stringResource(R.string.native_ui_monitor_rename_this),
                "monitor_more_rename",
            ),
            { ui.sheet = ParentSheet.RENAME },
            modifier = Modifier.fillMaxWidth(),
        )
        if (frame.connected) {
            SecondaryButton(
                ControlLabel(
                    stringResource(R.string.native_ui_connections_let_another_join),
                    "parent_let_another_join",
                ),
                {
                    ui.sheet = null
                    controller.letAnotherParentJoin()
                },
                modifier = Modifier.fillMaxWidth(),
            )
        }
        SecondaryButton(
            ControlLabel(stringResource(R.string.native_ui_common_settings), "parent_settings"),
            {
                ui.sheet = null
                onSettings()
            },
            modifier = Modifier.fillMaxWidth(),
        )
        if (frame.app.autoStarted && frame.verified) {
            Spacer(Modifier.height(8.dp))
            SecondaryButton(
                ControlLabel(
                    stringResource(R.string.native_ui_connections_choose_another),
                    "menu_choose_other_connection",
                ),
                { ui.sheet = ParentSheet.CHOOSE_OTHER },
                modifier = Modifier.fillMaxWidth(),
            )
        }
        Spacer(Modifier.height(16.dp))
        HorizontalDivider()
        Spacer(Modifier.height(8.dp))
        SecondaryButton(
            ControlLabel(stringResource(R.string.native_ui_parent_stop), "parent_stop"),
            { ui.sheet = ParentSheet.STOP },
            modifier = Modifier.fillMaxWidth(),
            destructive = true,
        )
    }
}

/**
 * Renames the connection in use, a session action: the link is not touched and the name stays on
 * this phone. There is no forget here; that exists on Home only (`device-setup`).
 */
@Composable
private fun RenameInUseDialog(frame: MonitorFrame, controller: AppController, ui: MonitorUi) {
    val list = frame.app.connections
    val inUse = list.firstOrNull { it.selected }
    if (inUse == null) {
        LaunchedEffect(Unit) { ui.sheet = null }
        return
    }
    RenameDialog(
        initial = connectionLabel(inUse, list, Role.PARENT),
        onSave = { controller.renameConnection(Role.PARENT, inUse.id, it) },
        onDismiss = { ui.sheet = null },
    )
}

private fun connectionPathRes(path: ConnectionPath): Int =
    when (path) {
        ConnectionPath.LAN -> R.string.native_ui_connection_path_lan
        ConnectionPath.INTERNET -> R.string.native_ui_connection_path_internet
        ConnectionPath.RELAYED -> R.string.native_ui_connection_path_relayed
    }

/** The same Off, On, Automatic choice as Settings › Display. */
@Composable
private fun NightChoices(current: NightMode, controller: AppController) {
    Text(
        stringResource(R.string.native_ui_settings_night_title),
        Modifier.semantics { heading() },
        style = MaterialTheme.typography.titleMedium,
        color = MaterialTheme.colorScheme.onSurface,
    )
    NightMode.entries.forEach { mode ->
        ChoiceRow(
            ControlLabel(nightModeLabel(mode), "more_night_" + mode.name.lowercase()),
            current == mode,
        ) {
            controller.updateSettings { st -> NightSchedule.withMode(st, mode) }
        }
    }
}

/** The silence state as the sheet and the meta line see it: a web unit never reports one. */
internal fun ParentMonitorState.effectiveSilence(): SilenceStatus =
    if (peer.isWebClient) SilenceStatus.UNKNOWN else peer.silence

private fun silenceTitleRes(p: ParentMonitorState): Int =
    when (p.effectiveSilence()) {
        SilenceStatus.SILENT -> R.string.native_ui_silence_silent
        SilenceStatus.SCREEN_MAY_LIGHT -> R.string.native_ui_silence_screen_may_light
        SilenceStatus.MAY_BUZZ -> R.string.native_ui_silence_may_vibrate
        SilenceStatus.MAY_RING,
        SilenceStatus.NO_ACCESS -> R.string.native_ui_silence_may_ring
        SilenceStatus.UNKNOWN ->
            if (p.peer.isWebClient) R.string.native_ui_silence_web_unknown
            else R.string.native_ui_silence_unknown
    }

@Composable
private fun SilenceSheet(p: ParentMonitorState, controller: AppController, onDismiss: () -> Unit) {
    val s = p.effectiveSilence()
    val title = stringResource(silenceTitleRes(p))
    SheetOverlay("sheet_silence", title, onDismiss) {
        SilenceExplanation(s, p.peer.isWebClient, p.peer.nextAlarmMinutes)
        SilenceRequestNote(p.silenceRequest)
        val canApply =
            s == SilenceStatus.SCREEN_MAY_LIGHT ||
                s == SilenceStatus.MAY_BUZZ ||
                s == SilenceStatus.MAY_RING
        if (canApply && p.silenceRequest != SilenceRequest.PENDING) {
            SilenceApplyButton(s == SilenceStatus.SCREEN_MAY_LIGHT) {
                controller.requestSilenceBaby()
            }
        }
    }
}

@Composable
private fun SilenceExplanation(status: SilenceStatus, webClient: Boolean, nextAlarmMin: Int?) {
    when (status) {
        SilenceStatus.NO_ACCESS ->
            Body(
                stringResource(R.string.native_ui_silence_no_access),
                tag = "sheet_silence_no_access",
            )
        SilenceStatus.UNKNOWN -> {
            Body(stringResource(R.string.native_ui_silence_manual), tag = "sheet_silence_manual")
            if (webClient) {
                Body(
                    stringResource(R.string.native_ui_silence_web_hint),
                    tag = "sheet_silence_web_hint",
                )
            }
        }
        else -> Unit
    }
    // Quiet mode never covers alarm clocks or emergency alerts, so this holds in every state.
    Body(
        stringResource(R.string.native_ui_silence_alarms_still_ring),
        tag = "sheet_silence_caveat",
    )
    if (nextAlarmMin != null) {
        Body(
            stringResource(R.string.native_ui_silence_next_alarm, formatMinutes(nextAlarmMin)),
            tag = "sheet_silence_next_alarm",
        )
    }
}

@Composable
private fun SilenceRequestNote(request: SilenceRequest) {
    when (request) {
        SilenceRequest.PENDING ->
            Body(stringResource(R.string.native_ui_silence_pending), tag = "sheet_silence_pending")
        SilenceRequest.FAILED -> {
            Body(
                stringResource(R.string.native_ui_silence_failed),
                tag = "sheet_silence_failed",
                color = LocalAppColors.current.bad,
            )
            Body(stringResource(R.string.native_ui_silence_manual))
        }
        else -> Unit
    }
}

@Composable
private fun SilenceApplyButton(full: Boolean, onApply: () -> Unit) {
    PrimaryButton(
        ControlLabel(
            stringResource(
                if (full) R.string.native_ui_silence_apply_full
                else R.string.native_ui_silence_apply
            ),
            if (full) "sheet_silence_apply_full" else "sheet_silence_apply",
        ),
        onApply,
    )
}

/** The test alert's three steps: explain and run, wait five seconds, ask what the parent felt. */
private enum class ProbeStage {
    INTRO,
    RUNNING,
    QUESTION,
    PAIRED,
}

@Composable
private fun ProbeSheet(frame: MonitorFrame, controller: AppController, ui: MonitorUi) {
    var stage by remember { mutableStateOf(ProbeStage.INTRO) }
    // Whether the first question was answered "Yes"; kept in the sheet only, never stored.
    var heard by remember { mutableStateOf(true) }
    LaunchedEffect(stage) {
        if (stage == ProbeStage.RUNNING) {
            delay(5000)
            stage = ProbeStage.QUESTION
        }
    }
    // The measured band lives only while the sheet does; the contract model is cleared on leaving
    // (a rotation too), and nothing here is saved.
    DisposableEffect(Unit) { onDispose { controller.closeTestSheet() } }
    SheetOverlay(
        "sheet_probe",
        stringResource(R.string.native_ui_probe_title),
        { ui.sheet = null },
    ) {
        when (stage) {
            ProbeStage.INTRO ->
                ProbeIntro(frame, controller) {
                    controller.requestTestAlert()
                    stage = ProbeStage.RUNNING
                }
            ProbeStage.RUNNING ->
                Body(stringResource(R.string.native_ui_probe_running), tag = "sheet_probe_running")
            ProbeStage.QUESTION ->
                ProbeQuestion(controller, ui, asksAboutDevices = frame.settings.alertWearables) {
                    heard = it
                    stage = ProbeStage.PAIRED
                }
            ProbeStage.PAIRED -> PairedQuestion(ui, heard)
        }
        if (stage != ProbeStage.INTRO) {
            frame.p.testStartVolume?.let {
                Body(stringResource(startVolumeText(it)), tag = "sheet_probe_start_volume")
            }
        }
    }
}

private fun startVolumeText(volume: StartVolumeUi): Int =
    when (volume) {
        StartVolumeUi.FIXED -> R.string.native_ui_probe_volume_fixed
        StartVolumeUi.NOT_WORKING -> R.string.native_ui_probe_volume_not_working
        StartVolumeUi.QUIET -> R.string.native_ui_probe_volume_quiet
        StartVolumeUi.NORMAL -> R.string.native_ui_probe_volume_normal
        StartVolumeUi.LOUD -> R.string.native_ui_probe_volume_loud
        StartVolumeUi.VERY_LOUD -> R.string.native_ui_probe_volume_very_loud
    }

@Composable
private fun ProbeIntro(frame: MonitorFrame, controller: AppController, onRun: () -> Unit) {
    Body(stringResource(R.string.native_ui_probe_body))
    val settings by controller.settings.collectAsState()
    // Offered until it is dismissed, then never again; the setting itself lives in Settings.
    if (!settings.adaptStartVolume && !settings.adaptOfferDismissed) {
        Body(stringResource(R.string.native_ui_adapt_volume_offer), tag = "sheet_probe_adapt_offer")
        QuietButton(
            ControlLabel(
                stringResource(R.string.native_ui_adapt_volume_offer_dismiss),
                "sheet_probe_adapt_offer_dismiss",
            ),
            { controller.updateSettings { it.copy(adaptOfferDismissed = true) } },
        )
    }
    Body(
        stringResource(
            R.string.native_ui_probe_setting,
            alertSettingName(controller, frame.runningAlertSetting),
        ),
        tag = "sheet_probe_style",
    )
    Body(
        stringResource(
            R.string.native_ui_probe_output,
            stringResource(
                if (frame.settings.alertOutput == AlertOutput.SPEAKER_ONLY)
                    R.string.native_ui_settings_output_speaker
                else R.string.native_ui_settings_output_default
            ),
        ),
        tag = "sheet_probe_output",
    )
    if (!frame.connected) {
        Body(
            stringResource(R.string.native_ui_probe_local_only),
            tag = "sheet_probe_local_only",
            color = LocalAppColors.current.warn,
        )
    }
    PrimaryButton(
        ControlLabel(stringResource(R.string.native_ui_probe_run), "sheet_probe_run"),
        onRun,
    )
}

@Composable
private fun ProbeQuestion(
    controller: AppController,
    ui: MonitorUi,
    asksAboutDevices: Boolean,
    onAskAboutDevices: (heard: Boolean) -> Unit,
) {
    Text(
        stringResource(R.string.native_ui_probe_question),
        Modifier.testTag("sheet_probe_question"),
        style = MaterialTheme.typography.titleLarge,
        color = MaterialTheme.colorScheme.onSurface,
    )
    AdaptiveButtonRow {
        PrimaryButton(
            ControlLabel(stringResource(R.string.native_ui_common_yes), "sheet_probe_yes"),
            {
                controller.reportTestResult(true)
                if (asksAboutDevices) onAskAboutDevices(true) else ui.sheet = null
            },
        )
        PrimaryButton(
            ControlLabel(stringResource(R.string.native_ui_common_no), "sheet_probe_no"),
            {
                controller.reportTestResult(false)
                if (asksAboutDevices) onAskAboutDevices(false) else ui.sheet = ParentSheet.READINESS
            },
        )
    }
}

/**
 * "Did your watch or other device react?" (`parent-alerts` "Test alert asks about paired devices").
 * The answer is not stored and changes no setting; "No" shows the help text.
 */
@Composable
private fun PairedQuestion(ui: MonitorUi, heard: Boolean) {
    var helpShown by remember { mutableStateOf(false) }
    val finish = { ui.sheet = if (heard) null else ParentSheet.READINESS }
    Text(
        stringResource(R.string.native_ui_probe_paired_question),
        Modifier.testTag("test_alert_paired_question"),
        style = MaterialTheme.typography.titleLarge,
        color = MaterialTheme.colorScheme.onSurface,
    )
    AdaptiveButtonRow {
        PrimaryButton(
            ControlLabel(stringResource(R.string.native_ui_common_yes), "test_alert_paired_yes"),
            finish,
        )
        PrimaryButton(
            ControlLabel(stringResource(R.string.native_ui_common_no), "test_alert_paired_no"),
            { helpShown = true },
        )
        SecondaryButton(
            ControlLabel(
                stringResource(R.string.native_ui_probe_paired_none),
                "test_alert_paired_none",
            ),
            finish,
        )
    }
    if (helpShown) Body(wearablesHelpText(), tag = "test_alert_paired_help")
}

/** The readiness items with the sheet's own wording of each. */
private val ReadinessLines =
    mapOf(
        ReadinessIssue.NOTIFICATIONS_BLOCKED to R.string.native_ui_readiness_notifications_off,
        ReadinessIssue.ALARM_VOLUME_ZERO to R.string.native_ui_readiness_alarm_volume_zero,
        ReadinessIssue.ALARM_VOLUME_LOW to R.string.native_ui_banner_ready_alarm_volume_low_title,
        ReadinessIssue.FULL_SCREEN_BLOCKED to R.string.native_ui_readiness_lock_screen,
        ReadinessIssue.DND_BYPASS_MISSING to R.string.native_ui_readiness_dnd,
        ReadinessIssue.BATTERY_OPTIMIZED to R.string.native_ui_readiness_battery,
        ReadinessIssue.HEADPHONES_CONNECTED to R.string.native_ui_readiness_headphones,
        ReadinessIssue.SILENT_MODE to R.string.native_ui_banner_ready_silent_mode_title,
        ReadinessIssue.DND_ON to R.string.native_ui_banner_ready_dnd_on_title,
        ReadinessIssue.PARENT_BATTERY_LOW to R.string.native_ui_battery_parent_low_generic,
        ReadinessIssue.NEVER_TESTED to R.string.native_ui_readiness_never_tested,
        ReadinessIssue.OUTPUT_DELIVERY_FAILED to R.string.native_ui_readiness_output_failed,
    )

/** The label of each item's fix button; the parent's own low battery has none. */
private val ReadinessFixLabels =
    mapOf(
        ReadinessIssue.NOTIFICATIONS_BLOCKED to R.string.native_ui_readiness_fix_notifications,
        ReadinessIssue.ALARM_VOLUME_ZERO to R.string.native_ui_banner_fix,
        ReadinessIssue.ALARM_VOLUME_LOW to R.string.native_ui_banner_fix,
        ReadinessIssue.NEVER_TESTED to R.string.native_ui_probe_button,
        ReadinessIssue.FULL_SCREEN_BLOCKED to R.string.native_ui_common_allow,
        ReadinessIssue.DND_BYPASS_MISSING to R.string.native_ui_readiness_fix_dnd,
        ReadinessIssue.BATTERY_OPTIMIZED to R.string.native_ui_readiness_fix_battery,
        ReadinessIssue.HEADPHONES_CONNECTED to R.string.native_ui_common_change,
        ReadinessIssue.SILENT_MODE to R.string.native_ui_banner_fix,
        ReadinessIssue.DND_ON to R.string.native_ui_banner_fix,
    )

@Composable
private fun ReadinessSheet(
    p: ParentMonitorState,
    controller: AppController,
    onProbe: () -> Unit,
    onDismiss: () -> Unit,
) {
    SheetOverlay("sheet_readiness", stringResource(R.string.native_ui_readiness_title), onDismiss) {
        if (p.readiness.isEmpty()) {
            Body(
                stringResource(R.string.native_ui_readiness_ok),
                tag = "sheet_readiness_ok",
                color = LocalAppColors.current.ok,
            )
        }
        p.readiness.forEach { issue ->
            if (issue == ReadinessIssue.BLUETOOTH_OUTPUT) {
                BluetoothReadinessCard(p.output, controller)
            } else {
                ReadinessCard(issue, readinessFixAction(issue, controller, onProbe))
            }
        }
    }
}

/** The Bluetooth warning names the output and offers both fixes. */
@Composable
private fun BluetoothReadinessCard(output: OutputUi, controller: AppController) {
    AppCard(Modifier.testTag("sheet_readiness_bluetooth_output")) {
        Text(
            bluetoothReadinessText(output),
            style = MaterialTheme.typography.titleMedium,
            color = MaterialTheme.colorScheme.onSurface,
        )
        AdaptiveButtonRow {
            SecondaryButton(
                ControlLabel(
                    stringResource(R.string.native_ui_readiness_fix_bluetooth_speaker),
                    "readiness_bluetooth_speaker",
                ),
                {
                    controller.updateSettings { it.copy(alertOutput = AlertOutput.SPEAKER_ONLY) }
                },
            )
            SecondaryButton(
                ControlLabel(
                    stringResource(R.string.native_ui_readiness_fix_bluetooth_keep),
                    "readiness_bluetooth_keep",
                ),
                controller::keepBluetooth,
            )
        }
    }
}

@Composable
private fun ReadinessCard(issue: ReadinessIssue, action: (() -> Unit)?) {
    val fixLabel = ReadinessFixLabels[issue]
    AppCard(Modifier.testTag("sheet_readiness_" + issue.name.lowercase())) {
        Text(
            stringResource(ReadinessLines.getValue(issue)),
            style = MaterialTheme.typography.titleMedium,
            color = MaterialTheme.colorScheme.onSurface,
        )
        if (fixLabel != null && action != null) {
            SecondaryButton(
                ControlLabel(
                    stringResource(fixLabel),
                    "sheet_readiness_fix_" + issue.name.lowercase(),
                ),
                action,
            )
        }
    }
}

@Composable
internal fun HelpSheet(onDismiss: () -> Unit) {
    SheetOverlay(
        "sheet_help_reconnect",
        stringResource(R.string.native_ui_help_reconnect_title),
        onDismiss,
    ) {
        listOf(
                R.string.native_ui_help_reconnect_step1,
                R.string.native_ui_help_reconnect_step2,
                R.string.native_ui_help_reconnect_step3,
            )
            .forEach { Body(stringResource(it), color = MaterialTheme.colorScheme.onSurface) }
        Body(
            stringResource(R.string.native_ui_troubleshoot_ask_to_join),
            tag = "help_ask_to_join",
            color = MaterialTheme.colorScheme.onSurface,
        )
        QuietButton(
            ControlLabel(stringResource(R.string.native_ui_common_ok), "sheet_help_ok"),
            onDismiss,
        )
    }
}
