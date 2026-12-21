package org.guardedsleep.app.ui.screens

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.PointerInputScope
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.AdaptiveButtonRow
import org.guardedsleep.app.ui.common.AmbientBar
import org.guardedsleep.app.ui.common.AmbientSpec
import org.guardedsleep.app.ui.common.AppCard
import org.guardedsleep.app.ui.common.BabyQuiet
import org.guardedsleep.app.ui.common.BannerCard
import org.guardedsleep.app.ui.common.BannerSpec
import org.guardedsleep.app.ui.common.Body
import org.guardedsleep.app.ui.common.ControlLabel
import org.guardedsleep.app.ui.common.Glyph
import org.guardedsleep.app.ui.common.GlyphButton
import org.guardedsleep.app.ui.common.GlyphIcon
import org.guardedsleep.app.ui.common.GlyphLabel
import org.guardedsleep.app.ui.common.LocalOverKeyguard
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.common.PrimaryButton
import org.guardedsleep.app.ui.common.QuietButton
import org.guardedsleep.app.ui.common.ScreenRoot
import org.guardedsleep.app.ui.common.ScrollColumn
import org.guardedsleep.app.ui.common.SecondaryButton
import org.guardedsleep.app.ui.common.SoundReading
import org.guardedsleep.app.ui.common.Tone
import org.guardedsleep.app.ui.common.rememberElapsedNow
import org.guardedsleep.app.ui.model.AppController
import org.guardedsleep.app.ui.model.AppState
import org.guardedsleep.app.ui.model.BabyMonitorState
import org.guardedsleep.app.ui.model.Banner
import org.guardedsleep.app.ui.model.BannerKind
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.theme.LocalAppColors
import org.guardedsleep.app.ui.theme.LocalSafetyColors
import org.guardedsleep.app.ui.theme.StateColors

internal const val AutoLockSeconds = 30

/** Ends the awake screen after [AutoLockSeconds] without a touch. */
@Stable
internal class IdleTimer(private val elapsedNow: () -> Long) {
    var lastTouch by mutableLongStateOf(elapsedNow())

    fun touch() {
        lastTouch = elapsedNow()
    }

    fun secondsLeft(now: Long): Int =
        (AutoLockSeconds - (now - lastTouch) / 1000).toInt().coerceIn(0, AutoLockSeconds)
}

/** The idle time ran out, and the dev-only keep-awake switch is not holding the screen open. */
internal fun shouldAutoLock(ticking: Boolean, secondsLeft: Int, keepAwake: Boolean): Boolean =
    ticking && secondsLeft == 0 && !keepAwake

/** Every touch, in the initial pass so no child can hide it, restarts the idle timer. */
internal suspend fun PointerInputScope.watchTouches(timer: IdleTimer) {
    awaitPointerEventScope {
        while (true) {
            awaitPointerEvent(PointerEventPass.Initial)
            timer.touch()
        }
    }
}

/** S07: baby phone awake (after unlock or before the first auto-lock). Dark theme only, silent. */
@Composable
fun BabyMonitorScreen(
    controller: AppController,
    onSettings: () -> Unit,
    onManageParents: () -> Unit = {},
) {
    val b = controller.baby.collectAsState().value
    val app = controller.app.collectAsState().value
    val env = LocalUiEnv.current
    val now by rememberElapsedNow()
    val timer = remember { IdleTimer { env.elapsedNow() } }
    var confirmStop by remember { mutableStateOf(false) }
    var confirmForget by remember { mutableStateOf(false) }
    val left = timer.secondsLeft(now)
    // Dev builds only: `devSettings` is null in release builds, so the 30 s lock always applies.
    val keepAwake = controller.devSettings?.state?.collectAsState()?.value?.keepAwake == true
    LaunchedEffect(left, env.ticking, keepAwake) {
        if (shouldAutoLock(env.ticking, left, keepAwake)) controller.setKioskLocked(true)
    }
    BabyQuiet {
        ScreenRoot("baby_monitor", Modifier.pointerInput(Unit) { watchTouches(timer) }) {
            ScrollColumn(verticalArrangement = Arrangement.spacedBy(14.dp)) {
                BabyHeader(b, onSettings)
                BabyConnectedTo(b) { confirmForget = true }
                BabySecurityWarning(b)
                if (!app.backgroundProtection) FgsMissing(controller)
                if (b.link.phase == LinkPhase.FAILED_NEEDS_USER) {
                    PrimaryButton(
                        ControlLabel(
                            stringResource(R.string.native_ui_link_pair_again),
                            "baby_pair_again",
                        ),
                        { controller.startPairing() },
                    )
                }
                b.removalNotice?.let { RemovalNoticeCard(it, controller::acknowledgeRemovalNotice) }
                b.quietSendMegabytes?.let { QuietSendNotice(it) { controller.dismissQuietSend() } }
                LockControls(controller, left)
                // The one Stop entry, right below the primary Lock action and above the facts; the
                // unlock swipe that opens this screen and the confirmation guard accidental touch.
                BabyButtons { confirmStop = true }
                BabyFacts(b, app)
                SilenceNotes(b, controller)
                MicSection(b)
                ParentDeviceButtons(onManageParents)
                Body(
                    stringResource(R.string.native_ui_kiosk_unlocked_hint),
                    tag = "baby_unlocked_hint",
                )
            }
            if (confirmForget) {
                ForgetConnectionDialog(
                    spec = ForgetSpec(b.parentName.orEmpty(), Role.BABY, isDefault = false),
                    onConfirm = {
                        confirmForget = false
                        controller.forgetPairing()
                    },
                    onDismiss = { confirmForget = false },
                )
            }
            if (confirmStop) {
                StopBabyDialog(
                    onConfirm = {
                        confirmStop = false
                        controller.stopMonitoring()
                    },
                    onDismiss = { confirmStop = false },
                )
            }
        }
    }
}

/**
 * Who the baby is connected to: every connected parent device by its saved name, or that nobody is.
 * Over the lock screen only the count shows. "Not my device" is the way out when a connected device
 * is not the owner's.
 */
@Composable
private fun BabyConnectedTo(b: BabyMonitorState, onNotMine: () -> Unit) {
    val names = b.connectedNames.names
    val unnamed = stringResource(R.string.native_ui_common_parent_unit_default)
    val text =
        when {
            names.isEmpty() -> stringResource(R.string.native_ui_kiosk_connected_none)
            LocalOverKeyguard.current ->
                pluralStringResource(
                    R.plurals.native_ui_kiosk_parents_connected,
                    names.size,
                    names.size,
                )
            else ->
                stringResource(
                    R.string.native_ui_kiosk_connected_names,
                    names.joinToString(stringResource(R.string.native_ui_kiosk_names_separator)) {
                        it.ifBlank { unnamed }
                    },
                )
        }
    Body(text, tag = "baby_connected_to", color = MaterialTheme.colorScheme.onSurface)
    if (names.isEmpty()) return
    QuietButton(
        ControlLabel(
            stringResource(R.string.native_ui_connection_not_my_device),
            "baby_not_my_device",
        ),
        onNotMine,
    )
}

/** A refused parent attempt; safety colours only, like the parent's banner. */
@Composable
private fun BabySecurityWarning(b: BabyMonitorState) {
    if (!b.securityWarning) return
    Column(Modifier.testTag("baby_security_warning")) {
        BannerCard(
            BannerSpec(
                Banner(BannerKind.SECURITY),
                stringResource(R.string.native_ui_parent_security_title),
                stringResource(R.string.native_ui_parent_security_body),
                Glyph.EXCLAIM,
            )
        )
    }
}

@Composable
private fun BabyHeader(b: BabyMonitorState, onSettings: () -> Unit) {
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Row(
            horizontalArrangement = Arrangement.spacedBy(12.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            GlyphIcon(linkGlyph(b.link), LocalAppColors.current.secondaryText, size = 32.dp)
            Text(
                babyStatusText(b.link),
                Modifier.weight(1f).testTag("baby_status"),
                style = MaterialTheme.typography.headlineMedium,
                fontWeight = FontWeight.Bold,
                color = MaterialTheme.colorScheme.onBackground,
            )
            // The one way into Settings (`device-setup`, "Settings gear is the only route").
            GlyphButton(
                GlyphLabel(
                    Glyph.GEAR,
                    stringResource(R.string.native_ui_common_settings),
                    "settings_gear",
                ),
                onSettings,
            )
        }
        if (b.link.phase == LinkPhase.PEER_STOPPED) {
            Text(
                stringResource(R.string.native_ui_baby_status_parent_stopped_waiting),
                Modifier.testTag("baby_stopped_waiting"),
                style = MaterialTheme.typography.bodyLarge,
                color = LocalAppColors.current.secondaryText,
            )
        }
    }
}

@Composable
private fun FgsMissing(controller: AppController) {
    AmbientBar(
        AmbientSpec(
            Glyph.EXCLAIM,
            stringResource(R.string.native_ui_fgs_missing_bar),
            Tone.BAD,
            "baby_fgs_missing",
        )
    )
    Body(stringResource(R.string.native_ui_fgs_missing_body), tag = "baby_fgs_body")
    PrimaryButton(
        ControlLabel(stringResource(R.string.native_ui_fgs_missing_fix), "baby_fgs_fix"),
        { controller.startMonitoring() },
    )
}

/** The default action: lock the screen again (frame 44), with the auto-lock countdown. */
@Composable
private fun LockControls(controller: AppController, secondsLeft: Int) {
    PrimaryButton(
        ControlLabel(stringResource(R.string.native_ui_baby_lock), "baby_lock"),
        { controller.setKioskLocked(true) },
    )
    Body(
        stringResource(R.string.native_ui_baby_autolock_hint, secondsLeft.toString()),
        tag = "baby_autolock_hint",
    )
}

@Composable
private fun BabyFacts(b: BabyMonitorState, app: AppState) {
    val colors =
        InfoColors(LocalAppColors.current.secondaryText, MaterialTheme.colorScheme.onBackground)
    val battery = ownBattery(b)
    Body(stringResource(R.string.native_ui_baby_monitoring), tag = "baby_monitoring_line")
    if (b.parentListening) {
        Body(stringResource(R.string.native_ui_baby_parent_listening), tag = "baby_listening")
    }
    InfoRow(
        InfoLine(
            stringResource(R.string.native_ui_kiosk_row_parent),
            parentDeviceValue(b, app),
            "baby_peer",
        ),
        colors = colors,
    )
    InfoRow(
        InfoLine(
            stringResource(R.string.native_ui_kiosk_row_last_talk),
            lastTalkValue(b.lastTalk),
            "baby_last_talk",
        ),
        colors = colors,
    )
    if (battery != null) {
        Body(
            stringResource(
                if (battery.charging) R.string.native_ui_baby_battery_charging
                else R.string.native_ui_baby_battery,
                battery.pct.toString(),
            ),
            tag = "baby_battery",
        )
    }
}

/** Whether silence is on, its notes and the restored notice. */
@Composable
private fun SilenceNotes(b: BabyMonitorState, controller: AppController) {
    Body(
        stringResource(
            when {
                b.silenceApplied != true -> R.string.native_ui_baby_silence_off
                b.silenceByParent -> R.string.native_ui_baby_silence_on_by_parent
                else -> R.string.native_ui_baby_silence_on
            }
        ),
        tag = "baby_silence",
    )
    if (!b.dndAccess) {
        Body(
            stringResource(R.string.native_ui_baby_silence_no_access),
            tag = "baby_silence_no_access",
        )
    }
    if (b.silenceRestoredNotice) {
        AppCard(Modifier.testTag("baby_silence_restored")) {
            Body(
                stringResource(R.string.native_ui_baby_silence_restored),
                color = MaterialTheme.colorScheme.onSurface,
            )
            QuietButton(
                ControlLabel(
                    stringResource(R.string.native_ui_common_ok),
                    "baby_silence_restored_ok",
                ),
                { controller.dismissSilenceRestoredNotice() },
            )
        }
    }
}

@Composable
private fun MicSection(b: BabyMonitorState) {
    if (b.micSilent) {
        AppCard(Modifier.testTag("baby_mic_silent"), container = StateColors.Orange) {
            Text(
                stringResource(R.string.native_ui_baby_mic_silent),
                color = StateColors.OnState,
                style = MaterialTheme.typography.bodyLarge,
            )
        }
    }
    Body(stringResource(R.string.native_ui_baby_mic_level), tag = "baby_mic_level")
    MicLevelBar(SoundReading(b.micLevel, b.threshold))
    Spacer(Modifier.height(8.dp))
}

/** The one way to change who may watch: the Parent devices list, with "Allow" on its rows. */
@Composable
private fun ParentDeviceButtons(onManageParents: () -> Unit) {
    SecondaryButton(
        ControlLabel(
            stringResource(R.string.native_ui_connections_manage_parents),
            "baby_manage_parents",
        ),
        onManageParents,
    )
}

@Composable
private fun BabyButtons(onStop: () -> Unit) {
    AdaptiveButtonRow {
        SecondaryButton(
            ControlLabel(stringResource(R.string.native_ui_baby_stop), "baby_stop"),
            onStop,
            destructive = true,
        )
    }
}

/** The browser baby keeps sending while quiet: said once, with the cost, until it is closed. */
@Composable
private fun QuietSendNotice(megabytes: Int, onDismiss: () -> Unit) {
    val safety = LocalSafetyColors.current
    Column(
        Modifier.fillMaxWidth()
            .background(safety.warnContainer, RoundedCornerShape(18.dp))
            .padding(14.dp)
            .testTag("quiet_send_notice"),
        verticalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        Text(
            stringResource(R.string.native_ui_quiet_send_title),
            style = MaterialTheme.typography.titleSmall,
            color = safety.warn,
        )
        Text(
            stringResource(R.string.native_ui_quiet_send_body, megabytes),
            style = MaterialTheme.typography.bodyMedium,
            color = safety.warn,
        )
        SecondaryButton(
            ControlLabel(stringResource(R.string.native_ui_common_ok), "quiet_send_dismiss"),
            onDismiss,
        )
    }
}
