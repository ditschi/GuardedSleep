@file:OptIn(androidx.compose.foundation.layout.ExperimentalLayoutApi::class)

package org.guardedsleep.app.ui.screens

import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.AdaptiveButtonRow
import org.guardedsleep.app.ui.common.AppCard
import org.guardedsleep.app.ui.common.BannerStack
import org.guardedsleep.app.ui.common.Body
import org.guardedsleep.app.ui.common.ButtonTone
import org.guardedsleep.app.ui.common.ControlLabel
import org.guardedsleep.app.ui.common.Glyph
import org.guardedsleep.app.ui.common.GlyphIcon
import org.guardedsleep.app.ui.common.ListenButton
import org.guardedsleep.app.ui.common.ListenStyle
import org.guardedsleep.app.ui.common.ListenUi
import org.guardedsleep.app.ui.common.MetaLine
import org.guardedsleep.app.ui.common.PrimaryButton
import org.guardedsleep.app.ui.common.QuietBar
import org.guardedsleep.app.ui.common.QuietBarSpec
import org.guardedsleep.app.ui.common.QuietButton
import org.guardedsleep.app.ui.common.RestoredCard
import org.guardedsleep.app.ui.common.SecondaryButton
import org.guardedsleep.app.ui.common.SoundHistory
import org.guardedsleep.app.ui.common.SoundStrip
import org.guardedsleep.app.ui.common.StripState
import org.guardedsleep.app.ui.common.TalkHandlers
import org.guardedsleep.app.ui.common.TalkStatus
import org.guardedsleep.app.ui.common.TalkStatusActions
import org.guardedsleep.app.ui.common.TalkStatusView
import org.guardedsleep.app.ui.common.TalkTile
import org.guardedsleep.app.ui.common.formatClock
import org.guardedsleep.app.ui.common.formatDurationWords
import org.guardedsleep.app.ui.common.formatTime
import org.guardedsleep.app.ui.common.outageStartElapsedMs
import org.guardedsleep.app.ui.common.peerDisplayName
import org.guardedsleep.app.ui.model.AppController
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.ListenMode
import org.guardedsleep.app.ui.model.OtherParentUi
import org.guardedsleep.app.ui.model.SilenceStatus
import org.guardedsleep.app.ui.theme.SafetyColors
import org.guardedsleep.app.ui.theme.StateColors

/**
 * The scrolling middle: cards and banners, the hero line and sound strip, the way out of an outage.
 */
@Composable
internal fun ColumnScope.MonitorMiddle(
    frame: MonitorFrame,
    controller: AppController,
    ui: MonitorUi,
    bars: List<Float>,
) {
    // Always names the monitored baby device, connected or not (`connection-status`).
    Body(
        stringResource(
            R.string.native_ui_monitor_monitoring,
            peerDisplayName(frame.app.peerName, parentSide = true),
        ),
        tag = "monitor_monitored_name",
    )
    if (frame.linkWarned) LinkWarningBox(frame)
    MiddleCards(frame, controller, ui)
    MiddleStatus(frame, ui, bars)
    ConnectionActions(frame, controller, ui)
    ManageEntry(frame.p.manageEntry, controller, ui)
    SensitivityEntry(frame.p.sensitivity, controller)
    InviteEntry(frame.p.inviteEntry, controller)
}

/** The framed headline of the tinted monitor (`connection-status` level 1). */
@Composable
private fun LinkWarningBox(frame: MonitorFrame) {
    val palette = SafetyColors.linkWarning
    val down =
        (frame.elapsed - (frame.p.link.outageStartElapsedMs() ?: frame.elapsed)).coerceAtLeast(0L)
    AppCard(
        Modifier.border(2.dp, palette.accent, MaterialTheme.shapes.medium)
            .testTag("parent_warning"),
        container = palette.raised,
    ) {
        Row(
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            GlyphIcon(Glyph.EXCLAIM, palette.accent)
            Text(
                stringResource(R.string.native_ui_conn_alert_cant_hear),
                Modifier.testTag("parent_warning_line"),
                color = palette.text,
                style = MaterialTheme.typography.bodyLarge,
            )
        }
        Row(
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            GlyphIcon(Glyph.BROKEN_LINK, palette.accent, Modifier.testTag("parent_warning_symbol"))
            Text(
                stringResource(R.string.native_ui_status_no_connection),
                Modifier.testTag("parent_warning_headline").semantics { heading() },
                color = palette.text,
                style = MaterialTheme.typography.headlineMedium,
            )
        }
        Text(
            formatDurationWords(down),
            Modifier.testTag("parent_warning_duration"),
            color = palette.muted,
            style = MaterialTheme.typography.titleMedium,
        )
    }
}

@Composable
private fun ColumnScope.MiddleCards(frame: MonitorFrame, controller: AppController, ui: MonitorUi) {
    val p = frame.p
    val restoredAfterMs = p.restoredAfterMs
    if (restoredAfterMs != null) {
        // Until OK: the card never dismisses itself, a new outage replaces it.
        RestoredCard(restoredAfterMs, p.missed, { controller.dismissRestored() })
    }
    if (!frame.app.backgroundProtection) FgsMissingCard(controller)
    if (p.connectionPrompt) ConnectionPromptCard(controller)
    if (p.link.stalePairingHint) {
        Body(
            stringResource(R.string.native_ui_link_stale_pairing_hint),
            tag = "parent_stale_pairing_hint",
        )
    }
    if (restoredAfterMs == null) {
        p.missed?.let { MissedCard(it, frame.wall) { controller.dismissMissedEvents() } }
    }
    p.removalNotice?.let { RemovalNoticeCard(it) { controller.acknowledgeRemovalNotice() } }
    BannerStack(
        frame.banners.shown,
        frame.banners.folded,
        onMore = { ui.sheet = ParentSheet.BANNERS },
    )
    LinkLines(frame)
    ChildStateCards(p, controller)
    AlertSettingRisk(controller, frame.runningAlertSetting)
}

/** The 5-minute question of the not-connected chain: a card, no full-screen, no alarm colour. */
@Composable
private fun ConnectionPromptCard(controller: AppController) {
    AppCard(Modifier.testTag("parent_connection_prompt")) {
        Text(
            stringResource(R.string.native_notif_prompt_title),
            style = MaterialTheme.typography.titleMedium,
            fontWeight = FontWeight.SemiBold,
        )
        Body(stringResource(R.string.native_notif_prompt_text))
        Body(
            stringResource(R.string.native_ui_troubleshoot_baby_device_hint),
            tag = "parent_prompt_baby_hint",
        )
        AdaptiveButtonRow {
            PrimaryButton(
                ControlLabel(
                    stringResource(R.string.native_notif_action_keep_trying),
                    "parent_prompt_keep_trying",
                ),
                { controller.keepTrying() },
            )
            SecondaryButton(
                ControlLabel(
                    stringResource(R.string.native_notif_action_stop_monitoring),
                    "parent_prompt_stop",
                ),
                { controller.stopMonitoring() },
            )
        }
    }
}

@Composable
private fun FgsMissingCard(controller: AppController) {
    AppCard(Modifier.testTag("parent_fgs_missing"), container = StateColors.Red) {
        Row(
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            GlyphIcon(Glyph.EXCLAIM, StateColors.OnState)
            Text(
                stringResource(R.string.native_ui_fgs_missing_bar),
                color = StateColors.OnState,
                style = MaterialTheme.typography.titleMedium,
                fontWeight = FontWeight.SemiBold,
            )
        }
        Text(
            stringResource(R.string.native_ui_fgs_missing_body),
            color = StateColors.OnState,
            style = MaterialTheme.typography.bodyLarge,
        )
        PrimaryButton(
            ControlLabel(stringResource(R.string.native_ui_fgs_missing_fix), "parent_fgs_fix"),
            { controller.startMonitoring() },
        )
    }
}

@Composable
private fun ColumnScope.MiddleStatus(frame: MonitorFrame, ui: MonitorUi, bars: List<Float>) {
    val p = frame.p
    Hero(p, frame.elapsed, frame.wall)
    OutputLines(p.output, frame.settings.alertOutput)
    SoundStrip(
        SoundHistory(bars, p.babyThreshold ?: frame.settings.threshold),
        when {
            !frame.connected -> StripState.OFFLINE
            p.peer.micSilent == true -> StripState.MIC_SILENT
            !p.levelKnown -> StripState.UNKNOWN
            else -> StripState.LIVE
        },
    )
    metaText(p, frame.settings, frame.connected)?.let {
        MetaLine(it, { ui.sheet = ParentSheet.SILENCE })
    }
    // A separate row: the meta line stays one short line (`device-setup` "Quiet mode explanation").
    if (frame.connected && p.effectiveSilence() == SilenceStatus.SILENT) {
        Body(stringResource(R.string.native_ui_silence_explainer), tag = "quiet_explainer")
    }
    p.otherParent?.let { OtherParentLine(it) }
}

/** A quiet line about the other parent device; it never touches the ambient bar. */
@Composable
private fun OtherParentLine(state: OtherParentUi) {
    Body(
        stringResource(
            if (state == OtherParentUi.CONNECTED) R.string.native_ui_monitor_other_parent_connected
            else R.string.native_ui_monitor_other_parent_absent
        ),
        tag = "other_parent_line",
    )
}

/** A link that has stopped for good: the peer ended it or only pairing again can help. */
private fun LinkPhase.endsRetries() =
    this == LinkPhase.PEER_STOPPED || this == LinkPhase.FAILED_NEEDS_USER

/**
 * The buttons for an outage: another connection, pair again, help, try now and the alarm answer.
 */
@Composable
private fun ConnectionActions(frame: MonitorFrame, controller: AppController, ui: MonitorUi) {
    val link = frame.p.link
    if (link.phase == LinkPhase.CONNECTING) ChooseOtherButton(link.level, controller, ui)
    if (link.phase == LinkPhase.FAILED_NEEDS_USER) {
        PrimaryButton(
            ControlLabel(stringResource(R.string.native_ui_link_pair_again), "parent_pair_again"),
            { controller.startPairing() },
        )
    }
    if (!frame.connected && link.phase != LinkPhase.FAILED_NEEDS_USER) {
        HelpButtons(link.phase, controller, ui)
    }
    val alarmRunning = link.level >= 2 && !frame.connected && !link.phase.endsRetries()
    if (alarmRunning) AckControls(frame, controller)
}

/**
 * Wrong place (travelling): before the first connection of a run, one tap at levels 0 and 1, the
 * stop confirmation from level 2 (`connection-status`).
 */
@Composable
private fun ChooseOtherButton(level: Int, controller: AppController, ui: MonitorUi) {
    QuietButton(
        ControlLabel(
            stringResource(R.string.native_ui_conn_alert_wrong_connection),
            "parent_choose_other_connection",
        ),
        {
            if (level >= 2) ui.sheet = ParentSheet.CHOOSE_OTHER
            else controller.chooseAnotherConnection()
        },
    )
}

@Composable
private fun HelpButtons(phase: LinkPhase, controller: AppController, ui: MonitorUi) {
    AdaptiveButtonRow {
        SecondaryButton(
            ControlLabel(
                stringResource(R.string.native_ui_help_reconnect_open),
                "parent_help_reconnect",
            ),
            { ui.sheet = ParentSheet.HELP },
        )
        if (phase != LinkPhase.PEER_STOPPED) {
            SecondaryButton(
                ControlLabel(stringResource(R.string.native_ui_link_try_now), "parent_try_now"),
                { controller.tryReconnectNow() },
            )
        }
    }
}

@Composable
private fun AckControls(frame: MonitorFrame, controller: AppController) {
    if (frame.acknowledged) {
        Body(
            stringResource(
                R.string.native_ui_link_alarm_ack_note,
                formatClock(((frame.p.link.acknowledgedUntilElapsedMs ?: 0L) - frame.elapsed)),
            ),
            tag = "parent_ack_note",
        )
    } else {
        PrimaryButton(
            ControlLabel(stringResource(R.string.native_ui_link_alarm_ack), "parent_ack"),
            { controller.acknowledgeAlarm() },
            tone = ButtonTone.ALERT,
        )
    }
}

/** The pinned dock: talk status, Listen beside Talk, Quiet below them, then Stop. */
@Composable
internal fun ColumnScope.MonitorDock(
    frame: MonitorFrame,
    controller: AppController,
    ui: MonitorUi,
) {
    val p = frame.p
    TalkStatus(
        TalkStatusView(
            p,
            frame.clocks,
            ui.talkHint,
            coachVisible = frame.connected && !frame.settings.talkCoachSeen,
        ),
        TalkStatusActions(
            onKeepListening = { controller.setListen(ListenMode.ON) },
            onExtendListen = { controller.extendListen() },
            onStopListening = { controller.setListen(ListenMode.OFF) },
            onPermissionResult = { controller.talkPermissionResult(it) },
            onPermissionDismiss = { controller.dismissTalkPermission() },
            onCoachDismiss = { controller.dismissTalkCoach() },
        ),
    )
    ListenTalkRow(frame, controller, ui)
    QuietBar(
        QuietBarSpec(
            until = p.pause?.takeIf { frame.paused }?.let { formatTime(it.untilWallMs) },
            urgent = p.noiseAlertActive,
        ),
        // One tap starts Quiet for 10 minutes; the banner extends or ends it.
        { if (!frame.paused) controller.startPause() },
    )
    // The one Stop entry: always on screen, outlined (secondary to the three controls), and it
    // only opens the confirmation (`device-setup` "Stopping monitoring on the parent").
    SecondaryButton(
        ControlLabel(stringResource(R.string.native_ui_parent_stop), "parent_stop"),
        { ui.sheet = ParentSheet.STOP },
        modifier = Modifier.fillMaxWidth(),
        destructive = true,
    )
}

/** Listen at the bottom left, Talk at the bottom right, both as high as the higher one. */
@Composable
private fun ListenTalkRow(frame: MonitorFrame, controller: AppController, ui: MonitorUi) {
    Row(
        Modifier.fillMaxWidth().height(IntrinsicSize.Min),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        ListenButton(
            ListenUi(frame.p.listen, frame.connected),
            { controller.setListen(it) },
            Modifier.weight(1f).fillMaxHeight(),
            style = ListenStyle.DOCK,
        )
        TalkTile(
            frame.p,
            frame.clocks,
            TalkHandlers(
                onPress = { pressed ->
                    if (pressed) controller.dismissTalkCoach()
                    controller.setTalk(pressed)
                },
                onHint = { ui.talkHint = it },
            ),
            modifier = Modifier.weight(1f).fillMaxHeight(),
        )
    }
}
