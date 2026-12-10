package org.guardedsleep.app.ui.common

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.model.LinkUi
import org.guardedsleep.app.ui.theme.LocalSafetyColors

/** What the bar says and how it looks, decided once from the link (see [statusPresentation]). */
private class StatusPresentation(
    val kind: StatusKind?,
    val headline: String,
    val sub: String?,
    val glyph: Glyph,
    /** The state word alone, for screen readers and tests: the state never rests on colour. */
    val stateWord: String?,
) {
    val style = kind?.style() ?: StatusStyle.ALERT
    val assertive = kind?.assertive() ?: true
    val loud = kind?.loud() == true
    val showsExclaim = loud || kind == StatusKind.NEEDS_USER || kind == null
}

@Composable
private fun statusPresentation(
    link: LinkUi,
    name: String?,
    backgroundProtection: Boolean,
): StatusPresentation {
    val kind = if (backgroundProtection) statusKindOf(link) else null
    val headline =
        if (kind == null) stringResource(R.string.native_ui_fgs_missing_bar)
        else statusHeadlineText(kind, link, name)
    return StatusPresentation(
        kind,
        headline,
        kind?.let { statusSubLine(it) },
        kind?.glyph() ?: Glyph.BROKEN_LINK,
        kind?.let { StateWords[it] }?.let { stringResource(it) },
    )
}

/** Background and foreground of the bar, always from the fixed safety colours. */
@Composable
private fun statusColors(style: StatusStyle): Pair<Color, Color> {
    val safety = LocalSafetyColors.current
    return when (style) {
        StatusStyle.CALM -> safety.okContainer to safety.ok
        StatusStyle.INFO -> safety.infoContainer to safety.info
        StatusStyle.WARN -> safety.warnContainer to safety.warn
        StatusStyle.ALERT -> safety.alertContainer to safety.alert
        StatusStyle.GREY -> safety.greyContainer to safety.onGrey
    }
}

/**
 * The parent's status bar: one component for every parent screen while monitoring
 * (`connection-status` "Parent ambient bar" and "Ambient bar per level"). Connected is neutral with
 * a green frame and background and one symbol (`parent-bar`), the same green in every appearance
 * mode. Every colour comes from the fixed safety colours, never from the scheme. Test tag
 * `parent_bar`, symbol `parent_bar_symbol`.
 */
@Composable
fun StatusBar(
    link: LinkUi,
    name: String?,
    modifier: Modifier = Modifier,
    backgroundProtection: Boolean = true,
    tag: String = "parent_bar",
    /** The baby device's battery, shown on the right while it is known. */
    babyBattery: BatteryReading? = null,
) {
    val view = statusPresentation(link, name, backgroundProtection)
    val (bg, fg) = statusColors(view.style)
    val shape = RoundedCornerShape(16.dp)
    val pulse = if (view.loud) pulseAlpha(0.8f, 1f, 2500) else 1f
    Row(
        modifier
            .padding(start = 12.dp, end = 12.dp, top = 4.dp)
            .fillMaxWidth()
            // The tag sits on the whole coloured box, frame included, and carries the state word.
            .testTag(tag)
            .semantics { view.stateWord?.let { stateDescription = it } }
            .alpha(pulse)
            .background(bg, shape)
            .then(
                if (view.style == StatusStyle.WARN || view.style == StatusStyle.CALM)
                    Modifier.border(BorderStroke(2.dp, fg), shape)
                else Modifier
            )
            .heightIn(min = 52.dp)
            .padding(horizontal = 14.dp, vertical = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(11.dp),
    ) {
        StatusBarIcons(view, fg, tag)
        StatusBarWords(view, fg, Modifier.weight(1f))
        if (babyBattery != null) BabyBatteryLabel(babyBattery, fg)
        if (view.loud) OutageDuration(link, fg)
    }
}

@Composable
private fun StatusBarIcons(view: StatusPresentation, fg: Color, tag: String) {
    GlyphIcon(view.glyph, fg, Modifier.testTag("${tag}_symbol"), size = 24.dp)
    if (view.showsExclaim) GlyphIcon(Glyph.EXCLAIM, fg, size = 20.dp)
}

/** Only the stage words are a live region: the ticking duration beside them never is. */
@Composable
private fun StatusBarWords(view: StatusPresentation, fg: Color, modifier: Modifier) {
    val region = if (view.assertive) LiveRegionMode.Assertive else LiveRegionMode.Polite
    Column(modifier.semantics(mergeDescendants = true) { liveRegion = region }) {
        Text(
            view.headline,
            style = MaterialTheme.typography.titleMedium,
            color = fg,
            fontWeight = FontWeight.Bold,
        )
        if (view.sub != null) {
            Text(view.sub, style = MaterialTheme.typography.bodyMedium, color = fg)
        }
    }
}

@Composable
private fun BabyBatteryLabel(battery: BatteryReading, fg: Color) {
    val a11y =
        stringResource(
            if (battery.charging) R.string.native_ui_monitor_battery_charging_a11y
            else R.string.native_ui_monitor_battery_a11y,
            battery.pct,
        )
    Row(
        Modifier.semantics(mergeDescendants = true) { contentDescription = a11y }
            .testTag("parent_bar_battery"),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(4.dp),
    ) {
        if (battery.charging) {
            GlyphIcon(Glyph.BOLT, fg, Modifier.testTag("parent_bar_battery_bolt"), size = 16.dp)
        }
        GlyphIcon(Glyph.BATTERY, fg, Modifier.testTag("parent_bar_battery_icon"), size = 16.dp)
        Text(
            stringResource(R.string.native_ui_monitor_battery_short, battery.pct),
            style = MaterialTheme.typography.titleSmall,
            fontWeight = FontWeight.SemiBold,
            color = fg,
            maxLines = 1,
        )
    }
}

@Composable
private fun OutageDuration(link: LinkUi, fg: Color) {
    val elapsed by rememberElapsedNow()
    val start = link.outageStartElapsedMs() ?: return
    val down = (elapsed - start).coerceAtLeast(0L)
    val spoken = spokenDuration(down)
    Text(
        formatDurationWords(down),
        Modifier.testTag("parent_bar_duration").semantics { contentDescription = spoken },
        style = MaterialTheme.typography.titleSmall,
        color = fg,
    )
}

/**
 * "State · Name" (`redesign-calm-ui` design section 8): the name is never spliced into a sentence.
 */
@Composable
fun statusHeadlineText(kind: StatusKind, link: LinkUi, name: String?): String {
    val stateRes = StateWords[kind]
    if (stateRes == null) return needsUserOrIdleText(kind, link)
    val state = stringResource(stateRes)
    return if (name == null) state
    else stringResource(R.string.native_ui_status_with_name, state, name)
}

/** The stage words of the headline; the two kinds that stand alone, without a name, are absent. */
private val StateWords =
    mapOf(
        StatusKind.CONNECTED to R.string.native_ui_status_connected,
        StatusKind.CONNECTING to R.string.native_ui_status_connecting,
        StatusKind.RECONNECTING to R.string.native_ui_status_reconnecting,
        StatusKind.NOT_CONNECTED_YET to R.string.native_ui_status_not_connected_yet,
        StatusKind.CANT_REACH to R.string.native_ui_status_cant_reach,
        StatusKind.COULDNT_CONNECT to R.string.native_ui_status_couldnt_connect,
        StatusKind.NO_CONNECTION to R.string.native_ui_status_no_connection,
        StatusKind.STILL_NO_CONNECTION to R.string.native_ui_status_still_no_connection,
        StatusKind.STOPPED to R.string.native_ui_status_stopped,
    )

@Composable
private fun needsUserOrIdleText(kind: StatusKind, link: LinkUi): String =
    when {
        kind == StatusKind.IDLE -> stringResource(R.string.native_ui_link_idle)
        link.failureKey == "update_required" -> stringResource(R.string.core_update_required)
        else -> stringResource(R.string.core_pairing_key_mismatch)
    }

@Composable
private fun statusSubLine(kind: StatusKind): String? =
    when (kind) {
        StatusKind.CONNECTING -> stringResource(R.string.native_ui_status_sub_connecting)
        StatusKind.RECONNECTING -> stringResource(R.string.native_ui_status_sub_reconnecting)
        StatusKind.NOT_CONNECTED_YET -> stringResource(R.string.native_ui_status_sub_not_answered)
        StatusKind.CANT_REACH -> stringResource(R.string.native_ui_status_sub_still_trying)
        StatusKind.STOPPED -> stringResource(R.string.native_ui_status_sub_stopped)
        else -> null
    }
