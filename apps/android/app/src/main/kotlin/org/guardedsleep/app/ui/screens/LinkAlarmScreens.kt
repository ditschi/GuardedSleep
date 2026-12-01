package org.guardedsleep.app.ui.screens

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.AlertAction
import org.guardedsleep.app.ui.common.AlertActionSpec
import org.guardedsleep.app.ui.common.AlertCounter
import org.guardedsleep.app.ui.common.AlertDetails
import org.guardedsleep.app.ui.common.AlertFrame
import org.guardedsleep.app.ui.common.AlertHeadline
import org.guardedsleep.app.ui.common.AlertNote
import org.guardedsleep.app.ui.common.AlertSentence
import org.guardedsleep.app.ui.common.AlertSlots
import org.guardedsleep.app.ui.common.AlertStripLine
import org.guardedsleep.app.ui.common.AlertTemplate
import org.guardedsleep.app.ui.common.ControlLabel
import org.guardedsleep.app.ui.common.Glyph
import org.guardedsleep.app.ui.common.PrimaryButton
import org.guardedsleep.app.ui.common.QuietButton
import org.guardedsleep.app.ui.common.RestoredCard
import org.guardedsleep.app.ui.common.ScreenRoot
import org.guardedsleep.app.ui.common.StatusBar
import org.guardedsleep.app.ui.common.StopMonitoringDialog
import org.guardedsleep.app.ui.common.customPeerName
import org.guardedsleep.app.ui.common.rememberElapsedNow
import org.guardedsleep.app.ui.common.statusHeadlineText
import org.guardedsleep.app.ui.common.statusKindOf
import org.guardedsleep.app.ui.model.AppController
import org.guardedsleep.app.ui.model.BabyBattery
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.theme.LocalSafetyColors
import org.guardedsleep.app.ui.theme.StateColors

private enum class AlarmVariant {
    LOST,
    STOPPED,
    BATTERY,
    NEEDS_PAIRING,
    RESTORED,
    NO_BACKGROUND,
}

private fun ParentMonitorState.batteryCritical(): Boolean {
    val battery = peer.batteryPct ?: return false
    return battery < BabyBattery.CRITICAL_PCT && peer.charging != true
}

private fun alarmVariantOf(backgroundProtection: Boolean, p: ParentMonitorState): AlarmVariant =
    when {
        !backgroundProtection -> AlarmVariant.NO_BACKGROUND
        p.link.phase == LinkPhase.PEER_STOPPED -> AlarmVariant.STOPPED
        p.link.phase == LinkPhase.FAILED_NEEDS_USER -> AlarmVariant.NEEDS_PAIRING
        p.link.phase != LinkPhase.CONNECTED -> AlarmVariant.LOST
        p.batteryCritical() -> AlarmVariant.BATTERY
        else -> AlarmVariant.RESTORED
    }

/** S11: full-screen connection alarm, baby-stopped notice, battery critical, "connected again". */
@Composable
fun LinkAlarmContent(controller: AppController, onClose: () -> Unit) {
    val p = controller.parent.collectAsState().value
    val app = controller.app.collectAsState().value
    val name = customPeerName(app.peerName)
    val elapsed by rememberElapsedNow()
    val variant = alarmVariantOf(app.backgroundProtection, p)
    when (variant) {
        AlarmVariant.LOST -> ConnectionAlert(controller, name, elapsed, onClose)
        AlarmVariant.BATTERY -> BatteryAlert(p, name, onClose)
        else -> LinkNoticeContent(controller, variant, name, onClose)
    }
}

/**
 * Frame 31: the baby device's battery is almost empty (below 5 %, not charging). The amber palette
 * keeps red for "you can't hear the child"; this alert is not snoozable and has one action that
 * closes it. Low battery (below 15 %) and "no longer charging" are banners on the monitor.
 */
@Composable
private fun BatteryAlert(p: ParentMonitorState, name: String?, onClose: () -> Unit) {
    val palette = LocalSafetyColors.current.batteryCritical
    val pct = p.peer.batteryPct ?: 0
    val stripText = statusHeadlineText(statusKindOf(p.link), p.link, name)
    ScreenRoot("parent_link_alarm", background = palette.background) {
        AlertTemplate(
            AlertFrame("battery_alert_template", palette),
            AlertHeadline(
                stringResource(R.string.native_ui_battery_alert_label),
                stringResource(R.string.native_ui_battery_alert_headline),
                "link_alarm_title",
            ),
            details =
                AlertDetails(
                    counter =
                        AlertCounter(
                            stringResource(R.string.native_ui_monitor_battery_short, pct),
                            stringResource(R.string.native_ui_battery_alert_counter_label),
                            stringResource(R.string.native_ui_battery_alert_counter_a11y, pct),
                            tag = "battery_alert_counter",
                        ),
                    sentence =
                        AlertSentence(
                            stringResource(R.string.native_ui_battery_alert_sentence),
                            "link_alarm_body",
                        ),
                ),
            slots =
                AlertSlots(
                    strip = { AlertStripLine(palette, Glyph.BATTERY, stripText) },
                    body = {
                        AlertNote(
                            stringResource(R.string.native_ui_battery_alert_silent_note),
                            "battery_alert_silent_note",
                            palette,
                        )
                    },
                    action = {
                        AlertAction(
                            AlertActionSpec(
                                stringResource(R.string.native_ui_battery_alert_action),
                                "battery_alert_ok",
                                sub = stringResource(R.string.native_ui_battery_alert_action_sub),
                            ),
                            palette,
                            onClose,
                        )
                    },
                ),
        )
    }
}

/** The other full screens: baby stopped, needs pairing, restored, no service. */
@Composable
private fun LinkNoticeContent(
    controller: AppController,
    variant: AlarmVariant,
    name: String?,
    onClose: () -> Unit,
) {
    val p = controller.parent.collectAsState().value
    val app = controller.app.collectAsState().value
    var confirmStop by remember { mutableStateOf(false) }
    val background =
        if (variant == AlarmVariant.STOPPED) Color(0xFF1F2227) else StateColors.AlertBackground
    ScreenRoot("parent_link_alarm", background = background) {
        Column(Modifier.fillMaxSize()) {
            StatusBar(p.link, name, backgroundProtection = app.backgroundProtection)
            Column(
                Modifier.weight(1f).verticalScroll(rememberScrollState()).padding(16.dp),
                verticalArrangement = Arrangement.spacedBy(14.dp),
                horizontalAlignment = Alignment.CenterHorizontally,
            ) {
                if (variant == AlarmVariant.RESTORED) {
                    RestoredNotice(controller, p, onClose)
                } else {
                    NoticeTexts(variant, name)
                    NoticeActions(controller, variant, onClose) { confirmStop = true }
                }
            }
        }
        if (confirmStop) {
            StopMonitoringDialog(
                name = name,
                onConfirm = {
                    confirmStop = false
                    controller.stopMonitoring()
                    onClose()
                },
                onDismiss = { confirmStop = false },
            )
        }
    }
}

@Composable
private fun RestoredNotice(controller: AppController, p: ParentMonitorState, onClose: () -> Unit) {
    RestoredCard(
        p.restoredAfterMs ?: 0L,
        p.missed,
        {
            controller.dismissRestored()
            onClose()
        },
    )
}

/** The body line of each notice, by variant; absent variants have none. */
private val NoticeBodies =
    mapOf(
        AlarmVariant.STOPPED to R.string.native_ui_link_alarm_stopped_body,
        AlarmVariant.NEEDS_PAIRING to R.string.core_pairing_key_mismatch,
        AlarmVariant.NO_BACKGROUND to R.string.native_ui_fgs_missing_body,
    )

@Composable
private fun NoticeTexts(variant: AlarmVariant, name: String?) {
    val title =
        when (variant) {
            AlarmVariant.STOPPED ->
                if (name != null) stringResource(R.string.native_ui_link_alarm_stopped_title, name)
                else stringResource(R.string.native_ui_link_alarm_stopped_title_default)
            AlarmVariant.NEEDS_PAIRING ->
                stringResource(R.string.native_ui_link_alarm_needs_pairing_title)
            AlarmVariant.NO_BACKGROUND -> stringResource(R.string.native_ui_fgs_missing_bar)
            else -> ""
        }
    Text(
        title,
        Modifier.fillMaxWidth().testTag("link_alarm_title").semantics {
            heading()
            liveRegion = LiveRegionMode.Assertive
        },
        style = MaterialTheme.typography.displaySmall,
        fontWeight = FontWeight.Bold,
        color = Color.White,
        textAlign = TextAlign.Center,
    )
    val body = NoticeBodies[variant] ?: return
    Text(
        stringResource(body),
        Modifier.testTag("link_alarm_body"),
        style = MaterialTheme.typography.titleMedium,
        color = Color(0xFFFFE9E6),
        textAlign = TextAlign.Center,
    )
}

@Composable
private fun NoticeActions(
    controller: AppController,
    variant: AlarmVariant,
    onClose: () -> Unit,
    onStop: () -> Unit,
) {
    when (variant) {
        AlarmVariant.NO_BACKGROUND ->
            NoticeButtons(onClose) {
                PrimaryButton(
                    ControlLabel(
                        stringResource(R.string.native_ui_fgs_missing_fix),
                        "link_alarm_fgs_fix",
                    ),
                    { controller.startMonitoring() },
                )
            }
        AlarmVariant.NEEDS_PAIRING ->
            NoticeButtons(onClose) {
                PrimaryButton(
                    ControlLabel(
                        stringResource(R.string.native_ui_link_pair_again),
                        "link_alarm_pair_again",
                    ),
                    {
                        controller.startPairing()
                        onClose()
                    },
                )
            }
        // The baby device stopped on purpose: the primary answer ends monitoring here too, through
        // the core (which ignores a stale tap). "OK" alone keeps monitoring and waits for the next
        // session.
        AlarmVariant.STOPPED ->
            NoticeButtons(onClose) {
                PrimaryButton(
                    ControlLabel(
                        stringResource(R.string.native_ui_link_alarm_stopped_stop_here),
                        "link_alarm_stop_here",
                    ),
                    {
                        controller.acknowledgePeerStopped()
                        onClose()
                    },
                )
            }
        else -> {
            PrimaryButton(
                ControlLabel(stringResource(R.string.native_ui_common_ok), "link_alarm_ok"),
                onClose,
            )
            QuietButton(
                ControlLabel(stringResource(R.string.native_ui_parent_stop), "link_alarm_stop"),
                onStop,
            )
        }
    }
}

/** A primary action with the plain "OK" beneath it. */
@Composable
private fun NoticeButtons(onOk: () -> Unit, primary: @Composable () -> Unit) {
    primary()
    QuietButton(ControlLabel(stringResource(R.string.native_ui_common_ok), "link_alarm_ok"), onOk)
}
