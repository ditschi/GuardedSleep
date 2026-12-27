package org.guardedsleep.app.ui.common

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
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

/** The bar's colours; [fill] is null for the connected bar, which lies on the surface. */
private class BarColors(val fill: Color?, val symbol: Color, val words: Color = symbol)

/** Stages take the fixed safety colours; connected is a line with a green symbol. */
@Composable
private fun statusColors(style: StatusStyle): BarColors {
    val safety = LocalSafetyColors.current
    return when (style) {
        StatusStyle.CALM -> BarColors(null, safety.ok, MaterialTheme.colorScheme.onBackground)
        StatusStyle.INFO -> BarColors(safety.infoContainer, safety.info)
        StatusStyle.WARN -> BarColors(safety.warnContainer, safety.warn)
        StatusStyle.ALERT -> BarColors(safety.alertContainer, safety.alert)
        StatusStyle.GREY -> BarColors(safety.greyContainer, safety.onGrey)
    }
}

/** What the bar holds at its right end besides the outage duration. */
data class StatusBarEnd(
    /** The baby device's battery, shown while it is known. */
    val babyBattery: BatteryReading? = null,
    /** Opens "More", a button at the end of the bar; only the monitor has one. */
    val onMore: (() -> Unit)? = null,
)

/**
 * The parent's status bar: one component for every parent screen while monitoring
 * (`connection-status` "Parent ambient bar" and "Ambient bar per level"). Connected is a line on
 * the surface, without frame and fill: the words in the scheme's text colour, one symbol in the
 * fixed safety green, the same in every appearance mode. Every other state is filled with its fixed
 * safety colour, so a filled bar always means a change. Test tag `parent_bar`, symbol
 * `parent_bar_symbol`.
 */
@Composable
fun StatusBar(
    link: LinkUi,
    name: String?,
    modifier: Modifier = Modifier,
    backgroundProtection: Boolean = true,
    tag: String = "parent_bar",
    end: StatusBarEnd = StatusBarEnd(),
) {
    val (babyBattery, onMore) = end
    val view = statusPresentation(link, name, backgroundProtection)
    val colors = statusColors(view.style)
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
            .then(colors.fill?.let { Modifier.background(it, shape) } ?: Modifier)
            .then(
                if (view.style == StatusStyle.WARN)
                    Modifier.border(BorderStroke(2.dp, colors.symbol), shape)
                else Modifier
            )
            .heightIn(min = 52.dp)
            .padding(
                start = 14.dp,
                end = if (onMore == null) 14.dp else 4.dp,
                top = if (onMore == null) 8.dp else 2.dp,
                bottom = if (onMore == null) 8.dp else 2.dp,
            ),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(11.dp),
    ) {
        StatusBarIcons(view, colors.symbol, tag)
        StatusBarWords(view, colors.words, Modifier.weight(1f))
        if (babyBattery != null) BabyBatteryLabel(babyBattery, colors.words)
        if (view.loud) OutageDuration(link, colors.words)
        if (onMore != null) MoreButton(colors.words, onMore)
    }
}

@Composable
private fun MoreButton(fg: Color, onClick: () -> Unit) {
    val label = stringResource(R.string.native_ui_common_more)
    Box(
        Modifier.size(48.dp)
            .clip(CircleShape)
            .clickable(role = Role.Button, onClick = gatedFor("parent_overflow", onClick))
            .semantics { contentDescription = label }
            .testTag("parent_overflow"),
        contentAlignment = Alignment.Center,
    ) {
        GlyphIcon(Glyph.DOTS, fg, size = 24.dp)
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
