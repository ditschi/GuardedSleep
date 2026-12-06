@file:OptIn(androidx.compose.foundation.layout.ExperimentalLayoutApi::class)

package org.guardedsleep.app.ui.common

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.model.Sensitivity
import org.guardedsleep.app.ui.theme.LocalSafetyColors

enum class StripState {
    LIVE,
    /** Not connected: flat, with "No sound coming in". */
    OFFLINE,
    /** `mic_silent`: hatched, with "Microphone silent". */
    MIC_SILENT,
    /** The baby sent no level: hatched, with "No sound coming in" (not a microphone claim). */
    UNKNOWN,
}

/** The last minute of bars (oldest first, 0..1) against the alert threshold. */
data class SoundHistory(val bars: List<Float>, val threshold: Float) {
    val level
        get() = bars.lastOrNull() ?: 0f
}

/** The colours of the strip, all from the scheme or the fixed safety colours. */
private class StripColors(
    val base: Color,
    val hatch: Color,
    val low: Color,
    val top: Color,
    val over: Color,
    val line: Color,
    val horizon: Color,
)

@Composable
private fun stripColors(): StripColors {
    val scheme = MaterialTheme.colorScheme
    return StripColors(
        base = scheme.surfaceContainer,
        hatch = scheme.surfaceContainerHigh,
        low = scheme.onSurfaceVariant.copy(alpha = 0.45f),
        top = scheme.primary,
        over = LocalSafetyColors.current.warn,
        line = scheme.onSurfaceVariant,
        horizon = scheme.outline,
    )
}

@Composable
private fun stripNote(state: StripState): String? =
    when (state) {
        StripState.LIVE -> null
        StripState.OFFLINE,
        StripState.UNKNOWN -> stringResource(R.string.native_ui_monitor_no_sound)
        StripState.MIC_SILENT -> stringResource(R.string.native_ui_monitor_mic_silent_strip)
    }

/**
 * The last minute of sound rising from a horizon line, with the dashed alert line labelled "A sound
 * above this line sends an alert" (frames 03 to 06). No text sits inside the bars, so nothing
 * collides at large text. [history] bars are oldest first, 0..1.
 */
@Composable
fun SoundStrip(
    history: SoundHistory,
    state: StripState,
    modifier: Modifier = Modifier,
    tag: String = "parent_meter",
) {
    val colors = stripColors()
    val live = state == StripState.LIVE
    val note = stripNote(state)
    val a11y =
        note
            ?: stringResource(
                R.string.native_ui_parent_meter_a11y,
                levelLabel(SoundReading(history.level, history.threshold)),
            )
    Column(
        modifier
            .fillMaxWidth()
            .background(colors.base, RoundedCornerShape(24.dp))
            .padding(horizontal = 16.dp, vertical = 12.dp)
            .semantics { contentDescription = a11y }
            .testTag(tag),
        verticalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        Box(Modifier.fillMaxWidth().height(150.dp)) {
            Canvas(Modifier.fillMaxWidth().height(150.dp)) {
                if (state == StripState.MIC_SILENT || state == StripState.UNKNOWN) {
                    drawHatch(colors.hatch)
                }
                drawBars(history, live, colors)
            }
            if (note != null) StripNote(note, colors.base, Modifier.align(Alignment.Center))
        }
        if (live) {
            Text(
                stringResource(R.string.native_ui_monitor_alert_line),
                Modifier.testTag("parent_strip_alert_line"),
                style = MaterialTheme.typography.bodyMedium,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }
        StripTimeLabels()
    }
}

/** Hatched: nothing comes in, which is not the same as quiet. */
private fun DrawScope.drawHatch(color: Color) {
    val step = 14.dp.toPx()
    var x = -size.height
    while (x < size.width) {
        drawLine(
            color,
            Offset(x, size.height),
            Offset(x + size.height, 0f),
            strokeWidth = 6.dp.toPx(),
        )
        x += step * 2
    }
}

private fun DrawScope.drawBars(history: SoundHistory, live: Boolean, colors: StripColors) {
    val bars = history.bars
    val n = bars.size.coerceAtLeast(1)
    val gap = 2.dp.toPx()
    val bw = (size.width - gap * (n - 1)) / n
    val baseY = size.height - 6.dp.toPx()
    val maxH = baseY
    // Bars and line share the slider's decibel scale (`Sensitivity.meterFraction`).
    val thresholdY = baseY - maxH * Sensitivity.meterFraction(history.threshold)
    bars.forEachIndexed { i, v ->
        val h =
            if (live) (maxH * Sensitivity.meterFraction(v)).coerceAtLeast(3.dp.toPx())
            else 3.dp.toPx()
        val c =
            when {
                !live -> colors.low.copy(alpha = 0.3f)
                v >= history.threshold && v > 0f -> colors.over
                i == n - 1 -> colors.top
                else -> colors.low
            }
        drawRoundRect(c, Offset(i * (bw + gap), baseY - h), Size(bw, h), CornerRadius(3.dp.toPx()))
    }
    drawLine(colors.horizon, Offset(0f, baseY), Offset(size.width, baseY), 2.dp.toPx())
    if (live) {
        drawLine(
            colors.line,
            Offset(0f, thresholdY),
            Offset(size.width, thresholdY),
            2.dp.toPx(),
            pathEffect = PathEffect.dashPathEffect(floatArrayOf(14f, 10f)),
        )
    }
}

@Composable
private fun StripNote(note: String, background: Color, modifier: Modifier) {
    Text(
        note,
        modifier
            .background(background, RoundedCornerShape(8.dp))
            .padding(horizontal = 8.dp, vertical = 2.dp)
            .testTag("parent_strip_note"),
        style = MaterialTheme.typography.titleSmall,
        fontWeight = FontWeight.SemiBold,
        color = MaterialTheme.colorScheme.onSurface,
    )
}

@Composable
private fun StripTimeLabels() {
    val color = MaterialTheme.colorScheme.onSurfaceVariant
    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
        Text(
            stringResource(R.string.native_ui_monitor_last_minute),
            style = MaterialTheme.typography.labelMedium,
            color = color,
        )
        Text(
            stringResource(R.string.native_ui_monitor_now),
            style = MaterialTheme.typography.labelMedium,
            color = color,
        )
    }
}
