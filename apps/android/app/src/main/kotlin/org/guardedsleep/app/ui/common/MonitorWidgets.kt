@file:OptIn(androidx.compose.foundation.layout.ExperimentalLayoutApi::class)

package org.guardedsleep.app.ui.common

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsPropertyReceiver
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.hideFromAccessibility
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.onClick
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.testTag
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.model.Banner
import org.guardedsleep.app.ui.model.BannerKind
import org.guardedsleep.app.ui.model.BannerLevel
import org.guardedsleep.app.ui.model.NightMode
import org.guardedsleep.app.ui.model.bannerLevel
import org.guardedsleep.app.ui.theme.LocalSafetyColors

/*
 * The calm monitor's parts (`redesign-calm-ui` design sections 3, 6, 7 and 11): the banner stack,
 * the sound strip, the tool row, the dock tiles and the pause snackbar. They render what the
 * screen hands them; ranking, thresholds and timers live in the contract and the core.
 */

// ---- banners -----------------------------------------------------------------------------------

/** One banner as shown: copy and action already resolved by the screen. */
data class BannerSpec(
    val banner: Banner,
    val title: String,
    val body: String? = null,
    val glyph: Glyph = Glyph.EXCLAIM,
    val actionLabel: String? = null,
    val onAction: (() -> Unit)? = null,
    /** More controls under the copy (the pause banner's durations, End and noise indicator). */
    val extra: (@Composable () -> Unit)? = null,
)

private class BannerColors(val container: Color, val content: Color)

/**
 * Banners take the fixed safety colours, never the colour scheme, so night mode cannot recolour a
 * warning. A paused alert is neutral (blue is reserved for connecting), "Vibrate only" is a note.
 */
@Composable
private fun bannerColors(kind: BannerKind): BannerColors {
    val safety = LocalSafetyColors.current
    val scheme = MaterialTheme.colorScheme
    return when (kind) {
        BannerKind.SECURITY -> BannerColors(safety.alertContainer, safety.alert)
        BannerKind.MIC_SILENT,
        BannerKind.READINESS,
        BannerKind.BABY_BATTERY_LOW,
        BannerKind.SILENCE,
        BannerKind.UNIT_WARNING,
        BannerKind.WEAK_CONNECTION -> BannerColors(safety.warnContainer, safety.warn)
        BannerKind.PAUSED,
        BannerKind.GENTLE_ALERTS -> BannerColors(scheme.surfaceContainerHighest, scheme.onSurface)
    }
}

/** The stable test id of a banner; the weak-link chip keeps its id across the web and the app. */
private fun bannerTag(banner: Banner): String =
    when (banner.kind) {
        BannerKind.PAUSED -> "pause_banner"
        BannerKind.GENTLE_ALERTS -> "gentle_alerts_banner"
        BannerKind.WEAK_CONNECTION -> "link_weak_chip"
        else -> "parent_banner_" + banner.id
    }

/** A new banner of warning level or higher is announced once, when it appears. */
private fun SemanticsPropertyReceiver.announce(level: BannerLevel) {
    when (level) {
        BannerLevel.ALERT -> liveRegion = LiveRegionMode.Assertive
        BannerLevel.WARN -> liveRegion = LiveRegionMode.Polite
        BannerLevel.INFO,
        BannerLevel.NOTE -> Unit
    }
}

@Composable
fun BannerCard(spec: BannerSpec, modifier: Modifier = Modifier) {
    val colors = bannerColors(spec.banner.kind)
    val level = bannerLevel(spec.banner.kind)
    val tag = bannerTag(spec.banner)
    Row(
        modifier
            .fillMaxWidth()
            .heightIn(min = 62.dp)
            .background(colors.container, RoundedCornerShape(18.dp))
            .padding(start = 14.dp, end = 10.dp, top = 8.dp, bottom = 8.dp)
            .semantics(mergeDescendants = true) { announce(level) }
            .testTag(tag),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        GlyphIcon(spec.glyph, colors.content, size = 24.dp)
        Column(Modifier.weight(1f)) {
            Text(
                spec.title,
                style = MaterialTheme.typography.titleSmall,
                fontWeight = FontWeight.Bold,
                color = colors.content,
            )
            if (spec.body != null)
                Text(spec.body, style = MaterialTheme.typography.bodyMedium, color = colors.content)
            spec.extra?.invoke()
        }
        if (spec.actionLabel != null && spec.onAction != null) {
            Box(
                Modifier.heightIn(min = MinTouch)
                    .widthIn(min = MinTouch)
                    .border(BorderStroke(1.5.dp, colors.content), RoundedCornerShape(24.dp))
                    .clickable(role = Role.Button, onClick = gated(spec.onAction))
                    .padding(horizontal = 14.dp)
                    .testTag(tag + "_action"),
                contentAlignment = Alignment.Center,
            ) {
                Text(
                    spec.actionLabel,
                    style = MaterialTheme.typography.labelLarge,
                    fontWeight = FontWeight.Bold,
                    color = colors.content,
                    maxLines = 1,
                )
            }
        }
    }
}

/**
 * The ranked banners: the first [shown] and one "+N more" row for the rest (a plain 48 dp text link
 * opening the list; its accessibility label names the folded notices).
 */
@Composable
fun BannerStack(
    shown: List<BannerSpec>,
    folded: List<BannerSpec>,
    onMore: () -> Unit,
    modifier: Modifier = Modifier,
) {
    if (shown.isEmpty()) return
    Column(modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        shown.forEach { BannerCard(it) }
        if (folded.isNotEmpty()) {
            val notices = folded.joinToString(", ") { it.title }
            val a11y =
                pluralStringResource(
                    R.plurals.native_ui_banner_more_a11y,
                    folded.size,
                    folded.size,
                    notices,
                )
            Box(
                Modifier.heightIn(min = MinTouch)
                    .clickable(role = Role.Button, onClick = gated(onMore))
                    .semantics { contentDescription = a11y }
                    .padding(horizontal = 8.dp)
                    .testTag("parent_banner_more"),
                contentAlignment = Alignment.CenterStart,
            ) {
                Text(
                    stringResource(R.string.native_ui_banner_more, folded.size),
                    Modifier.clearAndSetSemantics {},
                    style = MaterialTheme.typography.titleSmall,
                    fontWeight = FontWeight.Bold,
                    color = MaterialTheme.colorScheme.primary,
                )
            }
        }
    }
}

// ---- tool row ----------------------------------------------------------------------------------

/**
 * The alert setting chip: its label is the state sentence of the running session; a tap opens the
 * choice.
 */
data class AlertChipSpec(
    val label: String,
    /** The sentence plus what a tap does, for screen readers. */
    val a11y: String,
    /** The scope of a change, a second line under the sentence. */
    val sub: String,
    val onClick: () -> Unit,
)

/**
 * The tool row under the status bar (frames 45 and 47): the alert chip (it ellipsizes before
 * anything else is cut), the night control (icon only when off or above 1.15x text, icon plus "On"
 * or "Auto" otherwise) and the settings gear, which is laid out first among the fixed controls and
 * never shrinks. From 1.5x text the chip takes row 1 and night plus gear sit right-aligned on
 * row 2. Traversal order: alert chip, night, settings (the status bar comes before this row).
 */
@Composable
fun ToolRow(
    alert: AlertChipSpec?,
    night: Pair<NightMode, () -> Unit>?,
    onSettings: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val fontScale = LocalDensity.current.fontScale
    val stacked = fontScale >= 1.5f
    val chip: @Composable (Modifier) -> Unit = { m ->
        if (alert != null) AlertChip(alert, m)
    }
    val controls: @Composable () -> Unit = {
        if (night != null) NightButton(night.first, night.second, labelled = fontScale <= 1.15f)
        ToolIconButton(
            Glyph.GEAR,
            stringResource(R.string.native_ui_common_settings),
            "settings_gear",
            onSettings,
        )
    }
    if (stacked) {
        Column(
            modifier.fillMaxWidth().padding(horizontal = 16.dp).testTag("parent_tool_row"),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            chip(Modifier)
            Row(
                Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(8.dp, Alignment.End),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                controls()
            }
        }
    } else {
        Row(
            modifier.fillMaxWidth().padding(horizontal = 16.dp).testTag("parent_tool_row"),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            // The fixed controls are measured before the weighted chip, so the chip takes the rest
            // and its
            // sentence wraps instead of being cut.
            chip(Modifier.weight(1f))
            controls()
        }
    }
}

@Composable
private fun AlertChip(spec: AlertChipSpec, modifier: Modifier) {
    val scheme = MaterialTheme.colorScheme
    val click = gated(spec.onClick)
    // Not merged: the sentence stays a node of its own (tag `alert_state_line`) while the chip
    // carries the one spoken label.
    Row(
        modifier
            .heightIn(min = MinTouch)
            .background(scheme.surfaceContainer, RoundedCornerShape(16.dp))
            .semantics {
                contentDescription = spec.a11y
                role = Role.Button
                onClick {
                    click()
                    true
                }
            }
            .pointerInput(click) { detectTapGestures { click() } }
            .padding(horizontal = 14.dp, vertical = 6.dp)
            .testTag("alert_setting_chip"),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        GlyphIcon(Glyph.BELL, scheme.onSurface, size = 20.dp)
        Column(Modifier.weight(1f, fill = false)) {
            Text(
                spec.label,
                Modifier.semantics {
                    testTag = "alert_state_line"
                    hideFromAccessibility()
                },
                style = MaterialTheme.typography.labelLarge,
                fontWeight = FontWeight.SemiBold,
                color = scheme.onSurface,
            )
            Text(
                spec.sub,
                Modifier.semantics { hideFromAccessibility() },
                style = MaterialTheme.typography.bodySmall,
                color = scheme.onSurfaceVariant,
            )
        }
    }
}

@Composable
private fun ToolIconButton(glyph: Glyph, label: String, tag: String, onClick: () -> Unit) {
    val scheme = MaterialTheme.colorScheme
    Box(
        Modifier.size(MinTouch)
            .background(scheme.surfaceContainer, CircleShape)
            .clickable(role = Role.Button, onClick = gatedFor(tag, onClick))
            .semantics { contentDescription = label }
            .testTag(tag),
        contentAlignment = Alignment.Center,
    ) {
        GlyphIcon(glyph, scheme.onSurfaceVariant, size = 24.dp)
    }
}

@Composable
private fun NightButton(state: NightMode, onClick: () -> Unit, labelled: Boolean) {
    val click = gated(onClick)
    val scheme = MaterialTheme.colorScheme
    val a11y =
        stringResource(
            when (state) {
                NightMode.OFF -> R.string.native_ui_tool_night_a11y_off
                NightMode.ON -> R.string.native_ui_tool_night_a11y_on
                NightMode.AUTO -> R.string.native_ui_tool_night_a11y_auto
            }
        )
    if (state == NightMode.OFF || !labelled) {
        // Icon only: the state travels in the description, and a tint marks "on".
        val tint =
            if (state == NightMode.OFF) scheme.onSurfaceVariant else scheme.onPrimaryContainer
        Box(
            Modifier.size(MinTouch)
                .background(
                    if (state == NightMode.OFF) scheme.surfaceContainer
                    else scheme.primaryContainer,
                    CircleShape,
                )
                .clickable(role = Role.Button, onClick = click)
                .semantics { contentDescription = a11y }
                .testTag("tool_night"),
            contentAlignment = Alignment.Center,
        ) {
            GlyphIcon(Glyph.MOON, tint, size = 24.dp)
        }
    } else {
        Row(
            Modifier.heightIn(min = MinTouch)
                .background(scheme.primaryContainer, RoundedCornerShape(24.dp))
                .clickable(role = Role.Button, onClick = click)
                .semantics { contentDescription = a11y }
                .padding(horizontal = 14.dp)
                .testTag("tool_night"),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(6.dp),
        ) {
            GlyphIcon(Glyph.MOON, scheme.onPrimaryContainer, size = 20.dp)
            Text(
                stringResource(
                    if (state == NightMode.ON) R.string.native_ui_tool_night_on
                    else R.string.native_ui_tool_night_auto
                ),
                style = MaterialTheme.typography.labelLarge,
                fontWeight = FontWeight.SemiBold,
                color = scheme.onPrimaryContainer,
                maxLines = 1,
            )
        }
    }
}
