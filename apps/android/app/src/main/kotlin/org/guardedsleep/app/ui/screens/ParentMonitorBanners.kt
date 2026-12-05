@file:OptIn(androidx.compose.foundation.layout.ExperimentalLayoutApi::class)

package org.guardedsleep.app.ui.screens

import android.content.Context
import android.content.Intent
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.AppCard
import org.guardedsleep.app.ui.common.BannerCard
import org.guardedsleep.app.ui.common.BannerSpec
import org.guardedsleep.app.ui.common.ControlLabel
import org.guardedsleep.app.ui.common.Glyph
import org.guardedsleep.app.ui.common.Headline
import org.guardedsleep.app.ui.common.PrimaryButton
import org.guardedsleep.app.ui.common.QuietButton
import org.guardedsleep.app.ui.common.SheetOverlay
import org.guardedsleep.app.ui.common.SystemSettings
import org.guardedsleep.app.ui.common.formatDuration
import org.guardedsleep.app.ui.common.formatDurationWords
import org.guardedsleep.app.ui.common.formatTime
import org.guardedsleep.app.ui.common.headlineOf
import org.guardedsleep.app.ui.model.AlertOutput
import org.guardedsleep.app.ui.model.AlertStyle
import org.guardedsleep.app.ui.model.AppController
import org.guardedsleep.app.ui.model.Banner
import org.guardedsleep.app.ui.model.BannerKind
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.LoudnessWords
import org.guardedsleep.app.ui.model.MissedEventsUi
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.ReadinessIssue
import org.guardedsleep.app.ui.model.SettingsState
import org.guardedsleep.app.ui.model.SilenceStatus
import org.guardedsleep.app.ui.theme.LocalAppColors

/** What a banner's copy depends on: the banner itself and the state it reports on. */
internal class BannerContext(
    val banner: Banner,
    val p: ParentMonitorState,
    val settings: SettingsState,
    val wall: Long,
    val paused: Boolean,
)

/** The banner of the stack as copy plus action; the readiness fixes open the matching setting. */
@Composable
internal fun bannerSpec(
    ctx: BannerContext,
    controller: AppController,
    onSilence: () -> Unit,
    onProbe: () -> Unit,
): BannerSpec {
    val b = ctx.banner
    return when (b.kind) {
        BannerKind.SECURITY ->
            BannerSpec(
                b,
                stringResource(R.string.native_ui_parent_security_title),
                stringResource(R.string.native_ui_parent_security_body),
                Glyph.EXCLAIM,
            )
        BannerKind.MIC_SILENT -> micSilentBanner(b)
        BannerKind.READINESS -> readinessBanner(ctx, controller, onProbe)
        BannerKind.BABY_BATTERY_LOW ->
            BannerSpec(
                b,
                stringResource(
                    R.string.native_ui_battery_baby_low,
                    (ctx.p.peer.batteryPct ?: 0).toString(),
                ),
                glyph = Glyph.BATTERY,
            )
        BannerKind.SILENCE ->
            BannerSpec(
                b,
                stringResource(silenceBannerRes(ctx.p.peer.silence)),
                glyph = Glyph.BELL,
                actionLabel = stringResource(R.string.native_ui_banner_fix),
                onAction = onSilence,
            )
        else -> stateBanner(ctx, controller)
    }
}

/** The banners about this phone's own state: unit warnings, a weak link, a pause, vibrate only. */
@Composable
private fun stateBanner(ctx: BannerContext, controller: AppController): BannerSpec {
    val b = ctx.banner
    return when (b.kind) {
        BannerKind.UNIT_WARNING ->
            BannerSpec(
                b,
                stringResource(
                    UnitWarnings[b.id.removePrefix("unit_warning_")] ?: UnitWarningDefault
                ),
            )
        BannerKind.WEAK_CONNECTION ->
            BannerSpec(b, stringResource(R.string.native_ui_link_weak), glyph = Glyph.BROKEN_LINK)
        BannerKind.PAUSED -> pauseBannerSpec(ctx, controller)
        else -> vibrateOnlyBanner(ctx, controller)
    }
}

private val UnitWarnings =
    mapOf(
        "page_hidden" to R.string.native_ui_parent_unit_warning_page_hidden,
        "wake_lock_off" to R.string.native_ui_parent_unit_warning_wake_lock_off,
    )
private val UnitWarningDefault = R.string.native_ui_parent_unit_warning_resumed_from_sleep

private fun silenceBannerRes(status: SilenceStatus) =
    when (status) {
        SilenceStatus.SCREEN_MAY_LIGHT -> R.string.native_ui_silence_screen_may_light
        SilenceStatus.MAY_BUZZ -> R.string.native_ui_silence_may_vibrate
        else -> R.string.native_ui_silence_may_ring
    }

@Composable
private fun micSilentBanner(b: Banner): BannerSpec =
    if (b.id == "mic_permission_lost")
        BannerSpec(
            b,
            stringResource(R.string.native_ui_parent_unit_warning_mic_permission_lost),
            glyph = Glyph.MIC,
        )
    else
        BannerSpec(
            b,
            stringResource(R.string.native_ui_banner_mic_silent_title),
            stringResource(R.string.native_ui_banner_mic_silent_body),
            Glyph.MIC,
        )

@Composable
private fun readinessBanner(
    ctx: BannerContext,
    controller: AppController,
    onProbe: () -> Unit,
): BannerSpec {
    val issue = ctx.p.readiness.first()
    val (title, body) = readinessCopy(issue, ctx.p.ownBatteryPct)
    val action = readinessFixAction(issue, controller, onProbe)
    return BannerSpec(
        ctx.banner,
        title,
        body,
        if (issue == ReadinessIssue.PARENT_BATTERY_LOW) Glyph.BATTERY else Glyph.BELL,
        stringResource(R.string.native_ui_banner_fix).takeIf { action != null },
        action,
    )
}

@Composable
private fun vibrateOnlyBanner(ctx: BannerContext, controller: AppController): BannerSpec {
    val minutes = ctx.settings.discreetEscalation.minutes
    val bodyRes =
        when {
            minutes == null -> R.string.native_ui_alert_style_body_never
            ctx.paused -> R.string.native_ui_alert_style_body_after_pause
            else -> R.string.native_ui_alert_style_body_no_sound
        }
    val args = if (minutes != null && ctx.paused) arrayOf<Any>(minutes) else emptyArray()
    return BannerSpec(
        ctx.banner,
        stringResource(R.string.native_ui_alert_style_vibrate_title),
        stringResource(bodyRes, *args),
        Glyph.ZZ,
        stringResource(R.string.native_ui_alert_style_turn_sound_on),
        { controller.updateSettings { it.copy(alertStyle = AlertStyle.SOUND) } },
    )
}

/** The notices folded into "+N more", listed in rank order. */
@Composable
internal fun BannerListSheet(folded: List<BannerSpec>, onDismiss: () -> Unit) {
    SheetOverlay("sheet_banners", stringResource(R.string.native_ui_banner_list_title), onDismiss) {
        folded.forEach { BannerCard(it) }
        PrimaryButton(
            ControlLabel(stringResource(R.string.native_ui_common_ok), "sheet_banners_ok"),
            onDismiss,
            modifier = Modifier.fillMaxWidth(),
        )
    }
}

/** The system settings a readiness fix opens, by item. */
private val ReadinessSettingsIntents: Map<ReadinessIssue, (Context) -> Intent> =
    mapOf(
        ReadinessIssue.NOTIFICATIONS_BLOCKED to SystemSettings::notificationSettings,
        ReadinessIssue.FULL_SCREEN_BLOCKED to SystemSettings::fullScreenIntentSettings,
        ReadinessIssue.ALARM_VOLUME_ZERO to { SystemSettings.soundSettings() },
        ReadinessIssue.ALARM_VOLUME_LOW to { SystemSettings.soundSettings() },
        ReadinessIssue.DND_BYPASS_MISSING to { SystemSettings.dndAccess() },
        ReadinessIssue.SILENT_MODE to { SystemSettings.soundSettings() },
        ReadinessIssue.DND_ON to { SystemSettings.dndAccess() },
        ReadinessIssue.BATTERY_OPTIMIZED to SystemSettings::batteryOptimization,
    )

/**
 * What "Fix" does for a readiness item: open the matching system setting, switch the alert output
 * or open the test sheet; null when nothing can be done from here. Banner and sheet share it, each
 * with its own label.
 */
@Composable
internal fun readinessFixAction(
    issue: ReadinessIssue,
    controller: AppController,
    onProbe: () -> Unit,
): (() -> Unit)? {
    val ctx = LocalContext.current
    val intent = ReadinessSettingsIntents[issue]
    return when {
        intent != null -> {
            { SystemSettings.launch(ctx, intent(ctx)) }
        }
        issue == ReadinessIssue.HEADPHONES_CONNECTED ||
            issue == ReadinessIssue.BLUETOOTH_OUTPUT -> {
            {
                controller.updateSettings { it.copy(alertOutput = AlertOutput.SPEAKER_ONLY) }
            }
        }
        issue == ReadinessIssue.NEVER_TESTED -> onProbe
        else -> null
    }
}

/** Title and sub-line of each readiness item (banner copy). */
private val ReadinessBannerCopy =
    mapOf(
        ReadinessIssue.NOTIFICATIONS_BLOCKED to
            (R.string.native_ui_banner_ready_notifications_title to
                R.string.native_ui_banner_ready_notifications_body),
        ReadinessIssue.FULL_SCREEN_BLOCKED to
            (R.string.native_ui_banner_ready_full_screen_title to
                R.string.native_ui_banner_ready_full_screen_body),
        ReadinessIssue.ALARM_VOLUME_ZERO to
            (R.string.native_ui_banner_ready_alarm_volume_zero_title to
                R.string.native_ui_banner_ready_alarm_volume_zero_body),
        ReadinessIssue.ALARM_VOLUME_LOW to
            (R.string.native_ui_banner_ready_alarm_volume_low_title to
                R.string.native_ui_banner_ready_alarm_volume_low_body),
        ReadinessIssue.DND_BYPASS_MISSING to
            (R.string.native_ui_banner_ready_dnd_title to R.string.native_ui_banner_ready_dnd_body),
        ReadinessIssue.BATTERY_OPTIMIZED to
            (R.string.native_ui_banner_ready_battery_title to
                R.string.native_ui_banner_ready_battery_body),
        ReadinessIssue.PARENT_BATTERY_LOW to
            (R.string.native_ui_banner_ready_parent_battery_title to
                R.string.native_ui_banner_ready_parent_battery_body),
        ReadinessIssue.HEADPHONES_CONNECTED to
            (R.string.native_ui_banner_ready_headphones_title to
                R.string.native_ui_banner_ready_headphones_body),
        ReadinessIssue.SILENT_MODE to
            (R.string.native_ui_banner_ready_silent_mode_title to
                R.string.native_ui_banner_ready_silent_mode_body),
        ReadinessIssue.DND_ON to
            (R.string.native_ui_banner_ready_dnd_on_title to
                R.string.native_ui_banner_ready_dnd_on_body),
        ReadinessIssue.BLUETOOTH_OUTPUT to
            (R.string.native_ui_banner_ready_bluetooth_title to
                R.string.native_ui_banner_ready_bluetooth_body),
        ReadinessIssue.NEVER_TESTED to
            (R.string.native_ui_banner_ready_never_tested_title to
                R.string.native_ui_banner_ready_never_tested_body),
    )

@Composable
private fun readinessCopy(issue: ReadinessIssue, ownBatteryPct: Int?): Pair<String, String> {
    val (t, b) = ReadinessBannerCopy.getValue(issue)
    return stringResource(t) to stringResource(b)
}

/** "Baby device in Quiet mode · Alerts tested 21:30"; null when there is nothing to say. */
@Composable
internal fun metaText(p: ParentMonitorState, settings: SettingsState, connected: Boolean): String? {
    if (!connected) return null
    val parts = listOfNotNull(silenceMeta(p), settings.lastTestWallMs?.let { testedMeta(it) })
    return parts.joinToString(" · ").ifEmpty { null }
}

@Composable
private fun testedMeta(wallMs: Long) =
    stringResource(R.string.native_ui_monitor_alerts_tested, formatTime(wallMs))

@Composable
private fun silenceMeta(p: ParentMonitorState): String? =
    when (p.effectiveSilence()) {
        SilenceStatus.SILENT -> stringResource(R.string.native_ui_silence_silent)
        SilenceStatus.UNKNOWN ->
            stringResource(
                if (p.peer.isWebClient) R.string.native_ui_silence_web_unknown
                else R.string.native_ui_silence_unknown
            )
        // The banner says it, with its fix.
        else -> null
    }

/** The words of each headline kind; the screen formats the times. */
@Composable
private fun heroText(headline: Headline): String =
    when (headline) {
        is Headline.NoContactKind -> noContactText(headline)
        is Headline.SoundKind -> soundText(headline)
        is Headline.CalmKind -> calmText(headline)
    }

@Composable
private fun noContactText(headline: Headline.NoContactKind): String =
    when (headline) {
        is Headline.LastHeard ->
            stringResource(R.string.native_ui_parent_last_heard, formatTime(headline.atWallMs))
        Headline.CantHear -> stringResource(R.string.native_ui_monitor_cant_hear)
        Headline.NoContact -> stringResource(R.string.native_ui_parent_no_contact_yet)
    }

@Composable
private fun soundText(headline: Headline.SoundKind): String =
    when (headline) {
        is Headline.SoundPaused ->
            stringResource(
                R.string.native_ui_parent_sound_snoozed,
                formatTime(headline.sinceWallMs),
            )
        is Headline.SoundSince ->
            stringResource(R.string.native_ui_parent_sound_since, formatTime(headline.sinceWallMs))
    }

@Composable
private fun calmText(headline: Headline.CalmKind): String =
    when (headline) {
        is Headline.RoomActive ->
            stringResource(
                R.string.native_ui_parent_room_active_since,
                formatTime(headline.sinceWallMs),
            )
        is Headline.AllQuiet ->
            stringResource(
                R.string.native_ui_parent_all_quiet_since,
                formatTime(headline.sinceWallMs),
            )
        is Headline.SoundAt ->
            stringResource(
                R.string.native_ui_parent_sound_at,
                formatTime(headline.atWallMs),
                formatDuration(headline.durationMs),
            )
        Headline.Monitoring -> stringResource(R.string.native_ui_parent_monitoring_now)
    }

/**
 * The hero: one line that says what the monitor knows, then how long it has been watching. Never
 * "All quiet" while disconnected, while the microphone is silent or when the report is incomplete
 * (the model leaves [ParentMonitorState.quietSinceWallMs] null then).
 */
@Composable
internal fun Hero(p: ParentMonitorState, elapsed: Long, wall: Long) {
    val connected = p.link.phase == LinkPhase.CONNECTED
    val colors = LocalAppColors.current
    val headline = headlineOf(p, elapsed, wall)
    Column(Modifier.fillMaxWidth().padding(horizontal = 6.dp)) {
        Text(
            heroText(headline),
            Modifier.fillMaxWidth()
                .testTag(
                    if (headline is Headline.RoomActive) "room_activity" else "parent_headline"
                )
                .semantics { heading() },
            style = MaterialTheme.typography.headlineMedium.copy(fontWeight = FontWeight.Bold),
            color =
                if (headline is Headline.SoundSince) colors.bad
                else MaterialTheme.colorScheme.onBackground,
        )
        val since = p.monitoringSinceElapsedMs
        if (connected && since != null) {
            Text(
                stringResource(
                    R.string.native_ui_monitor_monitoring_for,
                    formatDurationWords((elapsed - since).coerceAtLeast(0L)),
                ),
                Modifier.testTag("parent_hero_sub"),
                style = MaterialTheme.typography.bodyLarge,
                color = colors.secondaryText,
            )
        }
    }
}

/** The word for how loud the loudest missed sound was. */
private fun loudnessRes(loudest: Float?) =
    when {
        (loudest ?: 0f) < LoudnessWords.SOME_FROM -> R.string.native_ui_parent_level_quiet
        (loudest ?: 0f) < LoudnessWords.LOUD_FROM -> R.string.native_ui_parent_level_some
        else -> R.string.native_ui_parent_level_loud
    }

private fun MissedEventsUi.noneMissed() = complete && count == 0

private fun MissedEventsUi.someMissed() = complete && (count ?: 0) > 0

@Composable
private fun missedText(m: MissedEventsUi, wall: Long): String {
    val end = m.endWallMs ?: wall
    val start = end - m.downMs
    val count = m.count
    if (m.noneMissed()) return stringResource(R.string.native_ui_missed_none)
    if (count != null && m.someMissed()) {
        return pluralStringResource(
            R.plurals.native_ui_missed_some,
            count,
            count,
            formatTime(start),
            formatTime(end),
            stringResource(loudnessRes(m.loudest)),
        )
    }
    val startText = formatTime(start)
    val endText = formatTime(end)
    // A first-trust report has no gap, so both times match: name the time once.
    return if (startText == endText) stringResource(R.string.native_ui_missed_unknown_at, endText)
    else stringResource(R.string.native_ui_missed_unknown, startText, endText)
}

@Composable
internal fun MissedCard(m: MissedEventsUi, wall: Long, onOk: () -> Unit) {
    AppCard(Modifier.testTag("card_missed_events")) {
        Text(
            missedText(m, wall),
            style = MaterialTheme.typography.bodyLarge,
            color = MaterialTheme.colorScheme.onSurface,
        )
        QuietButton(
            ControlLabel(stringResource(R.string.native_ui_common_ok), "card_missed_events_ok"),
            onOk,
        )
    }
}

@Composable
internal fun CoachCard(controller: AppController, onRunTest: () -> Unit) {
    AppCard(
        Modifier.testTag("coach_first_run"),
        container = MaterialTheme.colorScheme.primaryContainer,
    ) {
        val c = MaterialTheme.colorScheme.onPrimaryContainer
        listOf(
                R.string.native_ui_coach_bar,
                R.string.native_ui_coach_listen,
                R.string.native_ui_coach_test,
            )
            .forEach {
                Text(stringResource(it), color = c, style = MaterialTheme.typography.bodyLarge)
            }
        PrimaryButton(
            ControlLabel(stringResource(R.string.native_ui_coach_run_test), "coach_run_test"),
            onRunTest,
        )
        QuietButton(
            ControlLabel(stringResource(R.string.native_ui_common_later), "coach_later"),
            { controller.dismissCoach() },
        )
    }
}
