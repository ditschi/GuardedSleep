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
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.layout.layout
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
    val outline: Color,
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
        outline = scheme.primary,
        over = LocalSafetyColors.current.noise.accent,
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
 * The last minute of sound across the full width (`ui-appearance` "The monitor leads with the state
 * words"): a floor fill up to the dashed line labelled "Alarm", sound above the line as a filled
 * shape in the noise alert's accent, below it an outline. Without live levels it keeps its flat or
 * hatched drawing and draws no line. [history] bars are oldest first, 0..1.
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
        modifier.fillMaxWidth().semantics { contentDescription = a11y }.testTag(tag),
        verticalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        Box(Modifier.fillMaxWidth().height(StripHeight)) {
            Canvas(Modifier.fillMaxWidth().height(StripHeight)) {
                if (live) drawLevels(history, colors) else drawNoData(history, state, colors)
            }
            if (note != null) StripNote(note, colors.base, Modifier.align(Alignment.Center))
            if (live) AlarmLabel(history.threshold)
        }
        if (live) {
            Text(
                stringResource(R.string.native_ui_monitor_alert_line),
                Modifier.padding(horizontal = 6.dp).testTag("parent_strip_alert_line"),
                style = MaterialTheme.typography.bodyMedium,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }
        StripTimeLabels()
    }
}

private val StripHeight = 150.dp
private val FloorInset = 6.dp

/** The word on the alert line, sitting on top of it at the left edge. */
@Composable
private fun AlarmLabel(threshold: Float) {
    Text(
        stringResource(R.string.native_ui_monitor_alarm_label),
        Modifier.layout { measurable, constraints ->
                val label = measurable.measure(constraints.copy(minWidth = 0, minHeight = 0))
                val floor = constraints.maxHeight - FloorInset.roundToPx()
                val line = floor - (floor * Sensitivity.meterFraction(threshold)).toInt()
                layout(label.width, label.height) {
                    label.place(0, (line - label.height).coerceAtLeast(0))
                }
            }
            .padding(horizontal = 6.dp)
            .testTag("parent_strip_alarm_label"),
        style = MaterialTheme.typography.labelMedium,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
    )
}

private fun DrawScope.drawLevels(history: SoundHistory, colors: StripColors) {
    val floor = size.height - FloorInset.toPx()
    fun at(p: StripPoint) = Offset(p.x * size.width, floor * (1f - p.y))
    fun path(points: List<StripPoint>) =
        Path().apply {
            points.forEachIndexed { i, p ->
                val o = at(p)
                if (i == 0) moveTo(o.x, o.y) else lineTo(o.x, o.y)
            }
        }
    // Levels and line share the slider's decibel scale (`Sensitivity.meterFraction`).
    val threshold = Sensitivity.meterFraction(history.threshold)
    val shape = stripShape(history.bars.map { Sensitivity.meterFraction(it) }, threshold)
    val lineY = floor * (1f - threshold)
    drawRect(colors.base, Offset(0f, lineY), Size(size.width, floor - lineY))
    drawPath(path(shape.line), colors.outline, style = Stroke(2.dp.toPx()))
    shape.above.forEach { drawPath(path(it).apply { close() }, colors.over) }
    drawLine(colors.horizon, Offset(0f, floor), Offset(size.width, floor), 2.dp.toPx())
    drawLine(
        colors.line,
        Offset(0f, lineY),
        Offset(size.width, lineY),
        2.dp.toPx(),
        pathEffect = PathEffect.dashPathEffect(floatArrayOf(14f, 10f)),
    )
}

/** Nothing comes in: flat stubs on the card, hatched where that is not "offline". */
private fun DrawScope.drawNoData(history: SoundHistory, state: StripState, colors: StripColors) {
    drawRoundRect(colors.base, cornerRadius = CornerRadius(24.dp.toPx()))
    if (state == StripState.MIC_SILENT || state == StripState.UNKNOWN) drawHatch(colors.hatch)
    val n = history.bars.size.coerceAtLeast(1)
    val gap = 2.dp.toPx()
    val bw = (size.width - gap * (n - 1)) / n
    val floor = size.height - FloorInset.toPx()
    val h = 3.dp.toPx()
    history.bars.indices.forEach { i ->
        drawRoundRect(
            colors.low.copy(alpha = 0.3f),
            Offset(i * (bw + gap), floor - h),
            Size(bw, h),
            CornerRadius(3.dp.toPx()),
        )
    }
    drawLine(colors.horizon, Offset(0f, floor), Offset(size.width, floor), 2.dp.toPx())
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
    Row(
        Modifier.fillMaxWidth().padding(horizontal = 6.dp),
        horizontalArrangement = Arrangement.SpaceBetween,
    ) {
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
