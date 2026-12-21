package org.guardedsleep.app.ui.common

import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.waitForUpOrCancellation
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.input.pointer.AwaitPointerEventScope
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.progressBarRangeInfo
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.withTimeoutOrNull

/** The hold of "Stay with the child" (`parent-alerts`): one second, longer than a tap. */
internal const val STAY_HOLD_MS = 1000L

/**
 * A press that must last [holdMs]: [onHeld] fires once the time is up, a lift before it calls
 * [onShortTap]. [holding] shows the ring while the finger stays down.
 */
internal suspend fun AwaitPointerEventScope.holdFor(
    holdMs: Long,
    holding: (Boolean) -> Unit,
    onShortTap: () -> Unit,
    onHeld: () -> Unit,
) {
    awaitFirstDown()
    holding(true)
    val early =
        try {
            withTimeoutOrNull(holdMs) { waitForUpOrCancellation() }
        } finally {
            holding(false)
        }
    if (early != null) {
        onShortTap()
        return
    }
    onHeld()
    // Wait for the lift so the held press does not start a second hold.
    waitForUpOrCancellation()
}

/** The hold made visible: a ring that fills over [durationMs]; static when motion is reduced. */
@Composable
internal fun HoldRing(modifier: Modifier, color: Color, durationMs: Long, tag: String) {
    val still = LocalUiEnv.current.reduceMotion
    val progress = remember { Animatable(if (still) 1f else 0f) }
    LaunchedEffect(still) {
        if (!still) progress.animateTo(1f, tween(durationMs.toInt(), easing = LinearEasing))
    }
    val value = progress.value
    Canvas(
        modifier
            .semantics { progressBarRangeInfo = ProgressBarRangeInfo(value, 0f..1f) }
            .testTag(tag)
    ) {
        val stroke = 4.dp.toPx()
        drawArc(
            color,
            startAngle = -90f,
            sweepAngle = 360f * value,
            useCenter = false,
            topLeft = Offset(stroke / 2, stroke / 2),
            size = Size(size.width - stroke, size.height - stroke),
            style = Stroke(stroke),
        )
    }
}
