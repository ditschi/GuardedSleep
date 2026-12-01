package org.guardedsleep.app.ui.common

import androidx.compose.animation.core.FastOutSlowInEasing
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue

/** Slow alpha pulse; static when the user (or a test) asks for reduced motion. */
@Composable
fun pulseAlpha(from: Float, to: Float, periodMs: Int): Float {
    if (LocalUiEnv.current.reduceMotion) return to
    val t = rememberInfiniteTransition()
    val v by
        t.animateFloat(
            from,
            to,
            infiniteRepeatable(
                tween(periodMs / 2, easing = FastOutSlowInEasing),
                RepeatMode.Reverse,
            ),
        )
    return v
}
