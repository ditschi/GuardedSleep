package org.guardedsleep.app.ui.common

import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.tween
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.waitForUpOrCancellation
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.sizeIn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.State
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.input.pointer.AwaitPointerEventScope
import androidx.compose.ui.input.pointer.PointerInputChange
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.CustomAccessibilityAction
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.customActions
import androidx.compose.ui.semantics.disabled
import androidx.compose.ui.semantics.progressBarRangeInfo
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.withTimeoutOrNull
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.TalkDeny
import org.guardedsleep.app.ui.model.TalkEnd
import org.guardedsleep.app.ui.model.TalkUi
import org.guardedsleep.app.ui.model.TalkUnavailable
import org.guardedsleep.app.ui.theme.LocalAppColors

/** Hold time before a press counts (listen: 150 ms): a deliberate hold, never a stray tap. */
private const val HOLD_MS = 500L

/** The last seconds of the limit get a countdown and a haptic. */
private const val COUNTDOWN_SECONDS = 5

internal fun secondsLeft(untilMs: Long, clocks: Clocks): Int =
    (((untilMs - clocks.elapsedMs).coerceAtLeast(0) + 999) / 1000).toInt()

/** Seconds until a running talk reaches its limit; null when no talk is running. */
private fun TalkUi.secondsToLimit(clocks: Clocks): Int? =
    (this as? TalkUi.Talking)?.let { secondsLeft(it.untilElapsedMs, clocks) }

/** One instant on the two clocks the screens read: elapsed realtime and wall time. */
data class Clocks(val elapsedMs: Long, val wallMs: Long)

/** What a press on the talk tile does: start or end the talk, and show a hint line. */
class TalkHandlers(val onPress: (Boolean) -> Unit, val onHint: (Int?) -> Unit)

/** How the tile looks: its words, colours and whether it is a status slot instead of a button. */
private class TalkLook(
    val label: String,
    val sub: String?,
    val container: Color,
    val content: Color,
    val status: Boolean,
)

private fun idleOrDisabledRes(talk: TalkUi) =
    if (talk is TalkUi.Unavailable && talk.reason == TalkUnavailable.NOT_CONNECTED)
        R.string.native_ui_talk_disabled
    else R.string.native_ui_talk_idle

/** The label of the tile for the talk state; [againAt] is the clock time of a known cooldown. */
@Composable
private fun talkLabel(talk: TalkUi, clocks: Clocks, againAt: String?, listenUntil: Long?): String {
    val left = talk.secondsToLimit(clocks)
    val counting = left != null && left <= COUNTDOWN_SECONDS
    // After a release the baby is listened to for a while: the tile says so, with the seconds.
    val listenLeft =
        listenUntil?.let { secondsLeft(it, clocks) }?.takeIf { talk is TalkUi.Idle && it > 0 }
    if (listenLeft != null)
        return stringResource(R.string.native_ui_talk_tile_listening, listenLeft)
    val res =
        when {
            againAt != null -> R.string.native_ui_talk_again
            talk is TalkUi.Requesting -> R.string.native_ui_talk_requesting
            counting -> R.string.native_ui_talk_release_in
            talk is TalkUi.Talking -> R.string.native_ui_talk_speaking
            else -> idleOrDisabledRes(talk)
        }
    return if (counting) stringResource(res, left ?: 0) else stringResource(res)
}

@Composable
private fun talkColors(talk: TalkUi, status: Boolean): Pair<Color, Color> {
    val scheme = MaterialTheme.colorScheme
    return when {
        status -> Color.Transparent to scheme.onSurface
        talk is TalkUi.Unavailable ->
            scheme.surfaceContainerLow to LocalAppColors.current.secondaryText
        talk is TalkUi.Talking -> scheme.tertiary to scheme.onTertiary
        else -> scheme.tertiaryContainer to scheme.onTertiaryContainer
    }
}

@Composable
private fun talkLook(talk: TalkUi, clocks: Clocks, listenUntil: Long?): TalkLook {
    val retryAt = talk.budgetWaitUntil()
    val againAt = retryAt?.let { formatTime(elapsedToWall(it, clocks.elapsedMs, clocks.wallMs)) }
    val status = againAt != null
    val (container, content) = talkColors(talk, status)
    return TalkLook(
        talkLabel(talk, clocks, againAt, listenUntil),
        againAt?.let { stringResource(R.string.native_ui_talk_again_at, it) },
        container,
        content,
        status,
    )
}

/**
 * A filled ring while the microphone is open (static: no pulse to reduce), a thin one for a status.
 */
@Composable
private fun Modifier.talkBorder(talk: TalkUi, status: Boolean): Modifier {
    val scheme = MaterialTheme.colorScheme
    val shape = RoundedCornerShape(22.dp)
    return when {
        talk is TalkUi.Talking -> border(BorderStroke(4.dp, scheme.onTertiary), shape)
        status -> border(BorderStroke(1.5.dp, scheme.outline), shape)
        else -> this
    }
}

/** Haptics replace speech while the microphone is open: grant, 5 s left, and the cut. */
@Composable
private fun TalkHaptics(p: ParentMonitorState, clocks: Clocks) {
    val left = p.talk.secondsToLimit(clocks)
    val haptic = LocalHapticFeedback.current
    val talking = p.talk is TalkUi.Talking
    LaunchedEffect(talking) {
        if (talking) haptic.performHapticFeedback(HapticFeedbackType.LongPress)
    }
    LaunchedEffect(left == COUNTDOWN_SECONDS) {
        if (left == COUNTDOWN_SECONDS) {
            haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
        }
    }
    LaunchedEffect(p.talkEnd) {
        if (p.talkEnd == TalkEnd.LIMIT) haptic.performHapticFeedback(HapticFeedbackType.LongPress)
    }
}

/**
 * The parent's push-to-talk tile in the dock (design section 9): a 500 ms hold, states "One
 * moment…" and "Speak now", haptics at the grant, 5 s before the limit and at the cut, and no live
 * regions: while the microphone is open nothing may be announced into it. A talk that cannot start
 * before a known time says "Talk again at {time}" as an outlined status slot at full contrast,
 * never as a disabled button. Its reasons and notices are [TalkStatus].
 */
@Composable
fun TalkTile(
    p: ParentMonitorState,
    clocks: Clocks,
    handlers: TalkHandlers,
    modifier: Modifier = Modifier,
) {
    val talk = p.talk
    val enabled = talk !is TalkUi.Unavailable
    TalkHaptics(p, clocks)
    val look = talkLook(talk, clocks, p.afterTalkListenUntilElapsedMs)
    val idleLabel = stringResource(R.string.native_ui_talk_idle)
    val startLabel = stringResource(R.string.native_ui_talk_start_action)
    val stopLabel = stringResource(R.string.native_ui_talk_stop_action)
    val handlersState = rememberUpdatedState(handlers)
    val enabledState = rememberUpdatedState(enabled)
    val holding = remember { mutableStateOf(false) }
    val haptic = rememberUpdatedState(LocalHapticFeedback.current)
    Box(modifier) {
        Column(
            Modifier.fillMaxWidth()
                .heightIn(min = 72.dp)
                .background(look.container, RoundedCornerShape(22.dp))
                .talkBorder(talk, look.status)
                .semantics(mergeDescendants = true) {
                    role = Role.Button
                    // Constant while talking: a changing description would be announced.
                    stateDescription = idleLabel
                    if (!enabled) disabled()
                    // A screen reader cannot hold: named actions talk and stop without a hold.
                    customActions =
                        listOf(
                            CustomAccessibilityAction(startLabel) {
                                if (enabledState.value) handlersState.value.onPress(true)
                                enabledState.value
                            },
                            CustomAccessibilityAction(stopLabel) {
                                handlersState.value.onPress(false)
                                true
                            },
                        )
                }
                .pointerInput(Unit) {
                    awaitEachGesture {
                        holdToTalk(enabledState, handlersState, holding) {
                            haptic.value.performHapticFeedback(HapticFeedbackType.SegmentTick)
                        }
                    }
                }
                .padding(horizontal = 4.dp, vertical = 8.dp)
                .testTag("parent_talk"),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.Center,
        ) {
            GlyphIcon(Glyph.MIC, look.content, size = 26.dp)
            TalkTileText(look)
        }
        if (holding.value) HoldRing(Modifier.matchParentSize(), look.content)
        if (talk is TalkUi.Talking) {
            StopButton(Modifier.align(Alignment.CenterEnd)) { handlersState.value.onPress(false) }
        }
    }
}

/** Ends a talk without a release, for a screen-reader user (48 dp or more). */
@Composable
private fun StopButton(modifier: Modifier, onStop: () -> Unit) {
    Box(
        modifier
            .padding(end = 8.dp)
            .sizeIn(minWidth = 48.dp, minHeight = 48.dp)
            .clickable(role = Role.Button, onClick = onStop)
            .testTag("parent_talk_stop"),
        contentAlignment = Alignment.Center,
    ) {
        Text(
            stringResource(R.string.native_ui_talk_stop_button),
            style = MaterialTheme.typography.labelLarge,
            fontWeight = FontWeight.Bold,
            color = MaterialTheme.colorScheme.onTertiary,
        )
    }
}

/** The hold made visible: a ring that fills over [HOLD_MS]; static when motion is reduced. */
@Composable
private fun HoldRing(modifier: Modifier, color: Color) {
    val still = LocalUiEnv.current.reduceMotion
    val progress = remember { Animatable(if (still) 1f else 0f) }
    LaunchedEffect(still) {
        if (!still) progress.animateTo(1f, tween(HOLD_MS.toInt(), easing = LinearEasing))
    }
    val value = progress.value
    Canvas(
        modifier
            .semantics { progressBarRangeInfo = ProgressBarRangeInfo(value, 0f..1f) }
            .testTag("parent_talk_ring")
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

@Composable
private fun TalkTileText(look: TalkLook) {
    Text(
        look.label,
        style = MaterialTheme.typography.labelLarge,
        fontWeight = FontWeight.Bold,
        color = look.content,
        textAlign = TextAlign.Center,
        maxLines = 1,
        softWrap = false,
        overflow = TextOverflow.Ellipsis,
    )
    if (look.sub != null) {
        Text(
            look.sub,
            style = MaterialTheme.typography.labelMedium,
            color = look.content,
            textAlign = TextAlign.Center,
            maxLines = 1,
            softWrap = false,
            overflow = TextOverflow.Ellipsis,
        )
    }
}

/**
 * One press: a tap only shows the hint, a hold of [HOLD_MS] starts the talk until the touch ends.
 */
private suspend fun AwaitPointerEventScope.holdToTalk(
    enabled: State<Boolean>,
    handlers: State<TalkHandlers>,
    holding: MutableState<Boolean>,
    onTick: () -> Unit,
) {
    val down = awaitFirstDown()
    if (!enabled.value) {
        waitForUpOrCancellation()
        return
    }
    onTick()
    holding.value = true
    val early =
        try {
            withTimeoutOrNull(HOLD_MS) { waitForUpOrCancellation() }
        } finally {
            holding.value = false
        }
    if (early != null) {
        // A tap, not a hold.
        handlers.value.onHint(R.string.native_ui_talk_tap_hint)
        return
    }
    if (currentEvent.changes.none { it.pressed }) return
    handlers.value.onHint(null)
    handlers.value.onPress(true)
    try {
        followHold(down) { handlers.value.onHint(it) }
    } finally {
        // Release, a lifted finger that slid off, or a cancelled gesture: the talk always ends
        // with the touch.
        handlers.value.onPress(false)
    }
}

/** Follows the held finger until it lifts; sliding up by 72 dp shows the lock hint. */
private suspend fun AwaitPointerEventScope.followHold(
    down: PointerInputChange,
    onHint: (Int?) -> Unit,
) {
    val lockPx = 72.dp.toPx()
    while (true) {
        val change = awaitPointerEvent().changes.firstOrNull() ?: break
        if (!change.pressed) break
        if (change.position.y - down.position.y <= -lockPx)
            onHint(R.string.native_ui_talk_lock_hint)
        change.consume()
    }
}

/**
 * The elapsed time at which talk is available again, while the budget (or an old cooldown) waits.
 */
internal fun TalkUi.budgetWaitUntil(): Long? =
    when (this) {
        is TalkUi.Unavailable -> retryAtElapsedMs.takeIf { reason == TalkUnavailable.COOLDOWN }
        is TalkUi.Denied -> retryAtElapsedMs.takeIf { reason == TalkDeny.BUDGET }
        else -> null
    }
