package org.guardedsleep.app.ui.screens

import android.Manifest
import android.content.Context
import android.content.pm.PackageManager
import android.os.Build
import androidx.activity.compose.BackHandler
import androidx.activity.compose.ManagedActivityResultLauncher
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.annotation.StringRes
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.core.content.ContextCompat
import androidx.lifecycle.compose.LifecycleResumeEffect
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.AppCard
import org.guardedsleep.app.ui.common.Body
import org.guardedsleep.app.ui.common.ControlLabel
import org.guardedsleep.app.ui.common.Glyph
import org.guardedsleep.app.ui.common.GlyphIcon
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.common.PrimaryButton
import org.guardedsleep.app.ui.common.QuietButton
import org.guardedsleep.app.ui.common.RowState
import org.guardedsleep.app.ui.common.ScreenRoot
import org.guardedsleep.app.ui.common.ScrollColumn
import org.guardedsleep.app.ui.common.SecondaryButton
import org.guardedsleep.app.ui.common.SystemSettings
import org.guardedsleep.app.ui.common.Title
import org.guardedsleep.app.ui.common.rememberPermissionRequest
import org.guardedsleep.app.ui.model.AppController
import org.guardedsleep.app.ui.model.DeviceCheck
import org.guardedsleep.app.ui.model.DeviceCheckReason
import org.guardedsleep.app.ui.model.MailboxReach
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.theme.LocalAppColors
import org.guardedsleep.app.ui.theme.StateColors

enum class SetupRow {
    MIC,
    BACKGROUND,
    SILENCE,
    NOTIFICATIONS,
    LOCK_SCREEN,
    DND_BYPASS,
}

data class SetupChecks(val states: Map<SetupRow, RowState> = emptyMap()) {
    operator fun get(r: SetupRow): RowState = states[r] ?: RowState.TODO
}

/** What the checklist can do: run a row's action, or finish and go back. */
class SetupActions(
    val onAction: (SetupRow) -> Unit,
    val onContinue: () -> Unit,
    /** The row for this device's own name; null hides it (previews). */
    val deviceName: DeviceNameUi? = null,
)

/** The baby device check: the result, why it is not OK, the mailbox probes and the retry. */
class DeviceCheckUi(
    val check: DeviceCheck,
    val reasons: List<DeviceCheckReason> = emptyList(),
    val mailboxes: List<MailboxReach> = emptyList(),
    /** Shows "Check again" next to a finished device check; null hides it (previews). */
    val onAgain: (() -> Unit)? = null,
)

/** The talk-back switch of the baby's checklist row (hidden in previews). */
class TalkBackUi(val enabled: Boolean, val onChange: (Boolean) -> Unit)

/** This device's own name: the same setting as the Settings row (`device-setup`). */
class DeviceNameUi(
    val name: String,
    val suggestion: String?,
    val onChange: (String) -> Unit,
)

/** Saves the device name; the Settings overview and both checklists share it. */
internal fun AppController.setDeviceName(name: String) = updateSettings {
    it.copy(deviceName = name)
}

/** The device name row's state for [controller]: the stored name and the system suggestion. */
@Composable
fun rememberDeviceNameUi(controller: AppController): DeviceNameUi =
    DeviceNameUi(
        controller.settings.collectAsState().value.deviceName,
        controller.systemDeviceNameSuggestion,
        controller::setDeviceName,
    )

/** Starts what a row's button stands for: a permission dialog or the matching system screen. */
private class SetupRequests(
    private val ctx: Context,
    private val requestMic: () -> Unit,
    private val notifications: ManagedActivityResultLauncher<String, Boolean>,
) {
    fun run(row: SetupRow, state: RowState) {
        when (row) {
            SetupRow.MIC -> mic(state)
            SetupRow.NOTIFICATIONS -> notification(state)
            SetupRow.LOCK_SCREEN ->
                SystemSettings.launch(ctx, SystemSettings.fullScreenIntentSettings(ctx))
            SetupRow.SILENCE,
            SetupRow.DND_BYPASS -> SystemSettings.launch(ctx, SystemSettings.dndAccess())
            SetupRow.BACKGROUND ->
                SystemSettings.launch(ctx, SystemSettings.batteryOptimization(ctx))
        }
    }

    private fun mic(state: RowState) {
        if (state == RowState.BLOCKED) SystemSettings.launch(ctx, SystemSettings.appDetails(ctx))
        else requestMic()
    }

    private fun notification(state: RowState) {
        if (Build.VERSION.SDK_INT >= 33 && state != RowState.BLOCKED) {
            notifications.launch(Manifest.permission.POST_NOTIFICATIONS)
        } else {
            SystemSettings.launch(ctx, SystemSettings.notificationSettings(ctx))
        }
    }
}

/** S02 (baby) / S03 (parent): one checklist screen, every row = status + button into the system. */
@Composable
fun SetupScreen(controller: AppController, role: Role, onBack: () -> Unit) {
    val ctx = LocalContext.current
    val app = controller.app.collectAsState().value
    var refresh by remember { mutableIntStateOf(0) }
    LifecycleResumeEffect(Unit) {
        refresh++
        // The baby device check runs in the background and never blocks the checklist.
        if (role == Role.BABY) controller.runDeviceCheck()
        onPauseOrDispose {}
    }
    val checks = remember(refresh) { readSetupChecks(ctx, role) }
    val requestMic = rememberPermissionRequest(Manifest.permission.RECORD_AUDIO) { refresh++ }
    val notifLauncher =
        rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { granted ->
            refresh++
            if (!granted) SystemSettings.launch(ctx, SystemSettings.notificationSettings(ctx))
        }
    val requests = SetupRequests(ctx, requestMic, notifLauncher)
    BackHandler(onBack = onBack)
    SetupContent(
        role,
        checks,
        SetupActions(
            { row -> requests.run(row, checks[row]) },
            onBack,
            rememberDeviceNameUi(controller),
        ),
        DeviceCheckUi(
            app.deviceCheck,
            app.deviceCheckReasons,
            app.deviceCheckMailboxes,
            onAgain = { controller.runDeviceCheck(force = true) },
        ),
        TalkBackUi(controller.settings.collectAsState().value.talkBackEnabled) { on ->
            controller.updateSettings { it.copy(talkBackEnabled = on) }
        },
    )
}

private fun readSetupChecks(ctx: android.content.Context, role: Role): SetupChecks {
    fun granted(p: String) =
        ContextCompat.checkSelfPermission(ctx, p) == PackageManager.PERMISSION_GRANTED
    fun st(ok: Boolean, blockedWhenDenied: Boolean = false) =
        if (ok) RowState.DONE else if (blockedWhenDenied) RowState.BLOCKED else RowState.TODO
    return SetupChecks(
        mapOf(
            SetupRow.MIC to st(granted(Manifest.permission.RECORD_AUDIO)),
            SetupRow.BACKGROUND to st(SystemSettings.batteryUnrestricted(ctx)),
            SetupRow.SILENCE to st(SystemSettings.dndAccessGranted(ctx)),
            SetupRow.NOTIFICATIONS to st(SystemSettings.notificationsEnabled(ctx)),
            SetupRow.LOCK_SCREEN to st(SystemSettings.fullScreenAllowed(ctx)),
            SetupRow.DND_BYPASS to st(SystemSettings.dndAccessGranted(ctx)),
        )
    )
}

/** One checklist row: its state key, test tag, texts and whether continuing needs it. */
private class SetupRowSpec(
    val row: SetupRow,
    val tag: String,
    @StringRes val title: Int,
    @StringRes val why: Int,
    val required: Boolean = false,
)

private val BabyRows =
    listOf(
        SetupRowSpec(
            SetupRow.MIC,
            "setup_row_mic",
            R.string.native_ui_setup_mic_title,
            R.string.native_ui_setup_mic_why,
            required = true,
        ),
        SetupRowSpec(
            SetupRow.BACKGROUND,
            "setup_row_background",
            R.string.native_ui_setup_background_title,
            R.string.native_ui_setup_background_why,
        ),
        SetupRowSpec(
            SetupRow.SILENCE,
            "setup_row_silence",
            R.string.native_ui_setup_silence_title,
            R.string.native_ui_setup_silence_why,
        ),
    )

private val ParentRows =
    listOf(
        SetupRowSpec(
            SetupRow.NOTIFICATIONS,
            "setup_row_notifications",
            R.string.native_ui_setup_notifications_title,
            R.string.native_ui_setup_notifications_why,
            required = true,
        ),
        SetupRowSpec(
            SetupRow.LOCK_SCREEN,
            "setup_row_lockscreen",
            R.string.native_ui_setup_lock_screen_title,
            R.string.native_ui_setup_lock_screen_why,
        ),
        SetupRowSpec(
            SetupRow.DND_BYPASS,
            "setup_row_dnd_bypass",
            R.string.native_ui_setup_dnd_bypass_title,
            R.string.native_ui_setup_dnd_bypass_why,
        ),
        SetupRowSpec(
            SetupRow.BACKGROUND,
            "setup_row_background",
            R.string.native_ui_setup_background_title,
            R.string.native_ui_setup_background_why,
        ),
    )

/** What the rows read: the checks and the rows put off for now. */
private class SetupProgress(val checks: SetupChecks, val skipped: Set<String>)

/** What a row's buttons do: run its action, or put it off. */
private class RowActions(val onAction: (SetupRow) -> Unit, val onSkip: (SetupRow) -> Unit)

@Composable
fun SetupContent(
    role: Role,
    checks: SetupChecks,
    actions: SetupActions,
    deviceCheck: DeviceCheckUi = DeviceCheckUi(DeviceCheck.UNKNOWN),
    /** Baby: the talk-back switch of the checklist row; null hides the row (previews). */
    talkBack: TalkBackUi? = null,
) {
    val required = if (role == Role.BABY) SetupRow.MIC else SetupRow.NOTIFICATIONS
    var skipped by rememberSaveable { mutableStateOf(setOf<String>()) }
    val canContinue = checks[required] == RowState.DONE
    val progress = SetupProgress(checks, skipped)
    val rowActions = RowActions(actions.onAction) { skipped = skipped + it.name }
    ScreenRoot(if (role == Role.BABY) "baby_setup" else "parent_setup") {
        ScrollColumn {
            Title(stringResource(R.string.native_ui_setup_title), "setup_title")
            if (role == Role.BABY) {
                BabyChecklist(progress, rowActions, deviceCheck, talkBack)
            } else {
                ParentRows.forEach { CheckRow(it, progress, rowActions) }
                AppCard(Modifier.testTag("parent_single_point_of_failure")) {
                    Body(stringResource(R.string.native_ui_setup_parent_single_point_of_failure))
                }
                AppCard(Modifier.testTag("setup_limits_card")) {
                    Body(
                        stringResource(R.string.native_ui_setup_limits_body),
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
            }
            actions.deviceName?.let {
                AppCard(Modifier.testTag("setup_row_device_name")) {
                    DeviceNameRow(it, "setup_device_name")
                }
            }
            ContinueControls(role, canContinue, actions.onContinue)
        }
    }
}

@Composable
private fun BabyChecklist(
    progress: SetupProgress,
    actions: RowActions,
    deviceCheck: DeviceCheckUi,
    talkBack: TalkBackUi?,
) {
    BabyRows.forEach { CheckRow(it, progress, actions) }
    if (talkBack != null) {
        AppCard(Modifier.testTag("setup_row_talk")) {
            Body(stringResource(R.string.native_ui_talk_baby_checklist))
            SwitchRow(
                ControlLabel(
                    stringResource(R.string.native_ui_talk_baby_switch),
                    "setup_talk_toggle",
                ),
                talkBack.enabled,
                talkBack.onChange,
            )
        }
    }
    BatterySafetyCard()
    DeviceCheckRow(deviceCheck)
}

/**
 * Battery safety advice (`device-setup` "Battery safety copy"); the baby pairing screen shows it
 * too.
 */
@Composable
private fun BatterySafetyCard() {
    AppCard(Modifier.testTag("setup_row_safety")) {
        Row(
            horizontalArrangement = Arrangement.spacedBy(10.dp),
            verticalAlignment = Alignment.Top,
        ) {
            GlyphIcon(Glyph.BATTERY, LocalAppColors.current.warn)
            Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                Body(
                    stringResource(R.string.native_ui_setup_safety_body),
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                Body(stringResource(R.string.native_ui_setup_charging_tip))
            }
        }
    }
}

@Composable
private fun ContinueControls(role: Role, canContinue: Boolean, onContinue: () -> Unit) {
    if (!canContinue) {
        Body(
            stringResource(
                if (role == Role.BABY) R.string.native_ui_setup_mic_required
                else R.string.native_ui_setup_notifications_required
            ),
            tag = "setup_required_note",
            color = LocalAppColors.current.bad,
        )
    }
    PrimaryButton(
        ControlLabel(stringResource(R.string.native_ui_common_continue), "setup_continue"),
        onContinue,
        enabled = canContinue,
    )
}

@Composable
private fun CheckRow(spec: SetupRowSpec, progress: SetupProgress, actions: RowActions) {
    val row = spec.row
    val state = progress.checks[row]
    val isSkipped = progress.skipped.contains(row.name) && state != RowState.DONE
    val open = state != RowState.DONE && state != RowState.CHECKING && !isSkipped
    ChecklistCard(
        ChecklistTexts(spec.tag, spec.title, spec.why),
        state,
        showSkipped = isSkipped,
        buttons =
            if (open) {
                {
                    SecondaryButton(
                        ControlLabel(
                            stringResource(R.string.native_ui_common_allow),
                            spec.tag + "_allow",
                        ),
                        { actions.onAction(row) },
                    )
                    if (!spec.required) {
                        QuietButton(
                            ControlLabel(
                                stringResource(R.string.native_ui_common_later),
                                "setup_skip_row_" + row.name.lowercase(),
                            ),
                            { actions.onSkip(row) },
                        )
                    }
                }
            } else null,
    )
}

/** The test tag, title and reason of a checklist card. */
internal class ChecklistTexts(val tag: String, @StringRes val title: Int, @StringRes val why: Int)

/**
 * A checklist card: the state badge, title and reason, a "skipped" note, and the [buttons] row
 * below (absent when nothing is left to do). Shared by the first-start permissions and the set-up
 * check.
 */
@Composable
internal fun ChecklistCard(
    texts: ChecklistTexts,
    state: RowState,
    showSkipped: Boolean,
    buttons: (@Composable () -> Unit)?,
) {
    val stateText = stateText(state)
    AppCard(
        Modifier.testTag(texts.tag).semantics(mergeDescendants = true) {
            stateDescription = stateText
        }
    ) {
        Row(
            horizontalArrangement = Arrangement.spacedBy(12.dp),
            verticalAlignment = Alignment.Top,
        ) {
            StateBadge(state)
            Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                Text(
                    stringResource(texts.title),
                    style = MaterialTheme.typography.titleMedium,
                    fontWeight = FontWeight.SemiBold,
                    color = MaterialTheme.colorScheme.onSurface,
                )
                Body(
                    stringResource(texts.why),
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                if (showSkipped) {
                    Body(
                        stringResource(R.string.native_ui_setup_skipped),
                        tag = texts.tag + "_skipped",
                    )
                }
            }
        }
        if (buttons != null) Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) { buttons() }
    }
}

private val DeviceCheckTexts =
    mapOf(
        DeviceCheck.UNKNOWN to
            (RowState.CHECKING to R.string.native_ui_setup_device_check_checking),
        DeviceCheck.OK to (RowState.DONE to R.string.native_ui_setup_device_check_ok),
        DeviceCheck.LIMITED to (RowState.TODO to R.string.native_ui_setup_device_check_limited),
        DeviceCheck.NOT_RECOMMENDED to
            (RowState.TODO to R.string.native_ui_setup_device_check_not_recommended),
    )

@Composable
private fun DeviceCheckRow(ui: DeviceCheckUi) {
    val (state, text) = DeviceCheckTexts.getValue(ui.check)
    AppCard(Modifier.testTag("setup_row_device_check")) {
        Row(
            horizontalArrangement = Arrangement.spacedBy(12.dp),
            verticalAlignment = Alignment.Top,
        ) {
            StateBadge(state)
            Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                Body(stringResource(text), color = MaterialTheme.colorScheme.onSurfaceVariant)
                for (reason in ui.reasons) {
                    Body(
                        stringResource(reasonText(reason)),
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        modifier =
                            Modifier.testTag(
                                "setup_device_check_reason_" + reason.name.lowercase()
                            ),
                    )
                }
                if (ui.mailboxes.isNotEmpty()) MailboxSummary(ui.mailboxes)
                val onAgain = ui.onAgain
                if (onAgain != null && ui.check != DeviceCheck.UNKNOWN) {
                    QuietButton(
                        ControlLabel(
                            stringResource(R.string.native_ui_setup_device_check_again),
                            "setup_device_check_again",
                        ),
                        onAgain,
                    )
                }
            }
        }
    }
}

/** One plain line about the connection; the host names stay in the details. */
@Composable
private fun MailboxSummary(mailboxes: List<MailboxReach>) {
    val reachable = mailboxes.count { it.reachable }
    val summary =
        when (reachable) {
            0 -> stringResource(R.string.native_ui_setup_device_check_connection_fails)
            mailboxes.size -> stringResource(R.string.native_ui_setup_device_check_connection_works)
            else ->
                stringResource(
                    R.string.native_ui_setup_device_check_connection_works_some,
                    reachable,
                    mailboxes.size,
                )
        }
    Body(
        summary,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
        modifier = Modifier.testTag("setup_device_check_connection"),
    )
    var expanded by rememberSaveable { mutableStateOf(false) }
    QuietButton(
        ControlLabel(
            stringResource(
                if (expanded) R.string.native_ui_setup_device_check_details_hide
                else R.string.native_ui_setup_device_check_details
            ),
            "setup_device_check_details",
        ),
        { expanded = !expanded },
    )
    if (expanded) {
        mailboxes.forEachIndexed { i, m ->
            Body(
                stringResource(
                    if (m.reachable) R.string.native_ui_setup_device_check_mailbox_reachable
                    else R.string.native_ui_setup_device_check_mailbox_unreachable,
                    m.host,
                ),
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                modifier = Modifier.testTag("setup_device_check_mailbox_$i"),
            )
        }
    }
}

private fun reasonText(reason: DeviceCheckReason): Int = DeviceCheckReasonTexts.getValue(reason)

private val DeviceCheckReasonTexts =
    mapOf(
        DeviceCheckReason.MIC_PERMISSION_MISSING to
            R.string.native_ui_setup_device_check_mic_permission_missing,
        DeviceCheckReason.MIC_SILENT to R.string.native_ui_setup_device_check_mic_silent,
        DeviceCheckReason.BATTERY_UNHEALTHY to
            R.string.native_ui_setup_device_check_battery_unhealthy,
        DeviceCheckReason.BATTERY_LOW_NOT_CHARGING to
            R.string.native_ui_setup_device_check_battery_low_not_charging,
        DeviceCheckReason.NO_MAILBOX_REACHABLE to
            R.string.native_ui_setup_device_check_no_mailbox_reachable,
        DeviceCheckReason.NOT_CHARGING to R.string.native_ui_setup_device_check_not_charging,
        DeviceCheckReason.BATTERY_OPTIMIZED to
            R.string.native_ui_setup_device_check_battery_optimized,
        DeviceCheckReason.DND_ACCESS_MISSING to
            R.string.native_ui_setup_device_check_dnd_access_missing,
        DeviceCheckReason.SOME_MAILBOXES_UNREACHABLE to
            R.string.native_ui_setup_device_check_some_mailboxes_unreachable,
        DeviceCheckReason.ROOM_NEAR_THRESHOLD to
            R.string.native_ui_setup_device_check_room_near_threshold,
    )

@Composable
private fun stateText(state: RowState) =
    stringResource(
        when (state) {
            RowState.DONE -> R.string.native_ui_common_state_done
            RowState.TODO -> R.string.native_ui_common_state_todo
            RowState.BLOCKED -> R.string.native_ui_common_state_blocked
            RowState.CHECKING -> R.string.native_ui_common_state_checking
        }
    )

/**
 * done = green check, todo = amber !, blocked = red cross, checking = spinner (static when motion
 * is reduced).
 */
@Composable
fun StateBadge(state: RowState) {
    val (bg, glyph) =
        when (state) {
            RowState.DONE -> StateColors.Green to Glyph.CHECK
            RowState.TODO -> StateColors.Amber to Glyph.EXCLAIM
            RowState.BLOCKED -> StateColors.Red to Glyph.CROSS
            RowState.CHECKING -> StateColors.Grey to Glyph.DOTS
        }
    Box(Modifier.size(36.dp).background(bg, CircleShape), contentAlignment = Alignment.Center) {
        if (state == RowState.CHECKING && !LocalUiEnv.current.reduceMotion) {
            CircularProgressIndicator(Modifier.size(22.dp), color = Color.White, strokeWidth = 2.dp)
        } else {
            GlyphIcon(glyph, StateColors.OnState, size = 20.dp)
        }
    }
}
