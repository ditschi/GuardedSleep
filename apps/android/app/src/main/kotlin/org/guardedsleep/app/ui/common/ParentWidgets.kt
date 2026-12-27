package org.guardedsleep.app.ui.common

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.model.ListenMode
import org.guardedsleep.app.ui.model.Sensitivity
import org.guardedsleep.app.ui.theme.LocalAppColors

/** One meter reading: the sound level (0..1) against the alert threshold. */
data class SoundReading(val level: Float, val threshold: Float)

/** Level label for the screen reader and the legend: never raw numbers (§6.1). */
@Composable
fun levelLabel(reading: SoundReading): String =
    stringResource(
        when {
            reading.level < reading.threshold * 0.5f -> R.string.native_ui_parent_level_quiet
            reading.level < reading.threshold -> R.string.native_ui_parent_level_some
            else -> R.string.native_ui_parent_level_loud
        }
    )

/** Bar meter (7 bars, >= 120 dp) with a dashed threshold line; flat when [live] is false. */
@Composable
fun SoundMeter(
    reading: SoundReading,
    live: Boolean,
    modifier: Modifier = Modifier,
    tag: String = "parent_meter",
    alarm: Boolean = false,
    height: androidx.compose.ui.unit.Dp = 120.dp,
) {
    val threshold = reading.threshold
    val shown = if (live) reading.level.coerceIn(0f, 1f) else 0f
    // Bars and tick share the slider's decibel scale (`Sensitivity.meterFraction`).
    val shownFraction = Sensitivity.meterFraction(shown)
    val tick = Sensitivity.meterFraction(threshold)
    val desc =
        stringResource(
            R.string.native_ui_parent_meter_a11y,
            levelLabel(SoundReading(shown, threshold)),
        )
    val colors = LocalAppColors.current
    val weights = remember { floatArrayOf(0.6f, 0.8f, 1.0f, 0.9f, 1.0f, 0.8f, 0.6f) }
    val track = MaterialTheme.colorScheme.surfaceVariant
    val okColor = colors.ok
    val hot = if (alarm) colors.bad else colors.warn
    Canvas(
        modifier
            .fillMaxWidth()
            .height(maxOf(height, 120.dp))
            .semantics { contentDescription = desc }
            .testTag(tag)
    ) {
        val n = weights.size
        val gap = 10.dp.toPx()
        val bw = (size.width - gap * (n - 1)) / n
        val thresholdY = size.height * (1f - tick)
        for (i in 0 until n) {
            val x = i * (bw + gap)
            drawRoundRect(track, Offset(x, 0f), Size(bw, size.height), CornerRadius(8.dp.toPx()))
            val fill = (shownFraction * weights[i]).coerceIn(0f, 1f)
            if (fill > 0f) {
                val h = size.height * fill
                val c = if (shown >= threshold && live) hot else okColor
                drawRoundRect(c, Offset(x, size.height - h), Size(bw, h), CornerRadius(8.dp.toPx()))
            }
        }
        drawLine(
            colors.secondaryText,
            Offset(0f, thresholdY),
            Offset(size.width, thresholdY),
            2.dp.toPx(),
            pathEffect = PathEffect.dashPathEffect(floatArrayOf(14f, 10f)),
        )
    }
}

/** What the listen button needs to know: the mode and whether the baby is reachable. */
data class ListenUi(val mode: ListenMode, val connected: Boolean) {
    val on = connected && mode == ListenMode.ON
}

private enum class ListenView {
    UNAVAILABLE,
    ON,
    IDLE;

    companion object {
        fun of(listen: ListenUi) =
            when {
                !listen.connected -> UNAVAILABLE
                listen.on -> ON
                else -> IDLE
            }
    }
}

private class ListenTexts(val label: Int, val sub: Int)

private val ListenWords =
    mapOf(
        ListenView.UNAVAILABLE to
            ListenTexts(R.string.native_ui_listen_disabled, R.string.native_ui_listen_disabled_sub),
        ListenView.ON to
            ListenTexts(R.string.native_ui_listen_on, R.string.native_ui_listen_on_sub),
        ListenView.IDLE to
            ListenTexts(R.string.native_ui_listen_idle, R.string.native_ui_listen_idle_sub),
    )

/** Button, label and knob colours of one [ListenView]. */
private class ListenPalette(
    val container: Color,
    val content: Color,
    val knobBg: Color,
    val knobFg: Color,
)

@Composable
private fun listenPalette(view: ListenView): ListenPalette {
    val scheme = MaterialTheme.colorScheme
    val muted = LocalAppColors.current.secondaryText
    return when (view) {
        ListenView.UNAVAILABLE ->
            ListenPalette(scheme.surfaceVariant, muted, scheme.surfaceContainerHighest, muted)
        ListenView.ON ->
            ListenPalette(scheme.primary, scheme.onPrimary, scheme.onPrimary, scheme.primary)
        ListenView.IDLE ->
            ListenPalette(
                scheme.primaryContainer,
                scheme.onPrimaryContainer,
                scheme.primary,
                scheme.onPrimary,
            )
    }
}

/**
 * Listen as a tap toggle (`audio-monitoring` "Listen mode", design section 7): one tap starts, the
 * whole bar fills and reads "Listening · tap to stop" with a stop square, another tap stops. There
 * is no hold and no slide, so it works one-handed in the dark and with switch access. Unavailable
 * (disabled, with the reason as its sub-line) while not connected. The 60 minute limit lives in the
 * model, not here.
 */
@Composable
fun ListenButton(
    listen: ListenUi,
    onMode: (ListenMode) -> Unit,
    modifier: Modifier = Modifier,
    tag: String = "parent_listen",
    style: ListenStyle = ListenStyle.FULL,
) {
    val view = ListenView.of(listen)
    val words = ListenWords.getValue(view)
    val palette = listenPalette(view)
    val state =
        stringResource(
            if (listen.on) R.string.native_ui_listen_state_on
            else R.string.native_ui_listen_state_off
        )
    val next = if (listen.mode == ListenMode.OFF) ListenMode.ON else ListenMode.OFF
    val base =
        modifier
            .fillMaxWidth()
            .heightIn(min = style.minHeight)
            .background(palette.container, RoundedCornerShape(style.corner))
            .clickable(
                enabled = listen.connected,
                role = Role.Button,
                onClick = gated { onMode(next) },
            )
            .semantics(mergeDescendants = true) { stateDescription = state }
            .padding(horizontal = style.sidePadding, vertical = 10.dp)
            .testTag(tag)
    val glyph = if (listen.on) Glyph.STOP else Glyph.HEADPHONES
    val face = ListenFace(words, palette, glyph)
    if (style == ListenStyle.DOCK) {
        ListenTile(face, base)
    } else {
        ListenRow(face, base, compact = style == ListenStyle.COMPACT)
    }
}

/** Where Listen stands: the large bar, the alert screen's short one, or half of the dock's row. */
enum class ListenStyle(val minHeight: Dp, val corner: Dp, val sidePadding: Dp) {
    FULL(80.dp, 28.dp, 20.dp),
    COMPACT(PrimaryHeight, 28.dp, 20.dp),
    DOCK(96.dp, 22.dp, 8.dp),
}

/** What Listen shows in its current state, in either layout. */
private data class ListenFace(val words: ListenTexts, val palette: ListenPalette, val glyph: Glyph)

@Composable
private fun ListenRow(face: ListenFace, modifier: Modifier, compact: Boolean) {
    val (words, palette, glyph) = face
    Row(
        modifier,
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(14.dp),
    ) {
        Column(Modifier.weight(1f)) {
            Text(
                stringResource(words.label),
                style = MaterialTheme.typography.titleLarge,
                fontWeight = FontWeight.Bold,
                color = palette.content,
            )
            if (!compact) {
                Text(
                    stringResource(words.sub),
                    style = MaterialTheme.typography.bodyMedium,
                    color = palette.content,
                )
            }
        }
        Box(
            Modifier.size(52.dp).background(palette.knobBg, CircleShape),
            contentAlignment = Alignment.Center,
        ) {
            GlyphIcon(glyph, palette.knobFg, size = 28.dp)
        }
    }
}

/** Icon above the words, like Talk beside it. The line count is fixed so the dock never jumps. */
@Composable
private fun ListenTile(face: ListenFace, modifier: Modifier) {
    val (words, palette, glyph) = face
    val lines = if (LocalDensity.current.fontScale >= 1.5f) 3 else 2
    Column(
        modifier,
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.Center,
    ) {
        GlyphIcon(glyph, palette.content, size = 26.dp)
        Text(
            stringResource(words.label),
            style = MaterialTheme.typography.labelLarge,
            fontWeight = FontWeight.Bold,
            color = palette.content,
            textAlign = TextAlign.Center,
        )
        Text(
            stringResource(words.sub),
            style = MaterialTheme.typography.bodySmall,
            color = palette.content,
            textAlign = TextAlign.Center,
            minLines = lines,
            maxLines = lines,
            overflow = TextOverflow.Ellipsis,
        )
    }
}
