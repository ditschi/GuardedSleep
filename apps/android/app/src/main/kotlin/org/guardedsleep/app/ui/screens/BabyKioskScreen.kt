package org.guardedsleep.app.ui.screens

import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.snap
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.waitForUpOrCancellation
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.State
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.input.pointer.AwaitPointerEventScope
import androidx.compose.ui.input.pointer.PointerInputChange
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.CustomAccessibilityAction
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.customActions
import androidx.compose.ui.semantics.invisibleToUser
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.delay
import kotlinx.coroutines.withTimeoutOrNull
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.BabyQuiet
import org.guardedsleep.app.ui.common.Glyph
import org.guardedsleep.app.ui.common.GlyphIcon
import org.guardedsleep.app.ui.common.KioskMark
import org.guardedsleep.app.ui.common.LocalOverKeyguard
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.common.OnOverKeyguard
import org.guardedsleep.app.ui.common.ScreenRoot
import org.guardedsleep.app.ui.common.WindowBrightness
import org.guardedsleep.app.ui.common.formatDuration
import org.guardedsleep.app.ui.common.gated
import org.guardedsleep.app.ui.common.kioskAttention
import org.guardedsleep.app.ui.common.kioskBrightness
import org.guardedsleep.app.ui.common.kioskMarkShape
import org.guardedsleep.app.ui.common.rememberElapsedNow
import org.guardedsleep.app.ui.common.setupConfirmRemaining
import org.guardedsleep.app.ui.model.AppController
import org.guardedsleep.app.ui.model.AppState
import org.guardedsleep.app.ui.model.BabyMonitorState
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.ParentChipUi
import org.guardedsleep.app.ui.theme.SafetyColors
import org.guardedsleep.app.ui.theme.StateColors

/** How long a touch-wake stays up before the screen goes back to minimum brightness. */
private const val KioskWakeMs = 6000L

/** What the touch on the kiosk has done: woken the panel, started a slide, asked to unlock. */
@Stable
private class KioskTouch {
    var woken by mutableStateOf(false)
    var wakeKey by mutableIntStateOf(0)
    var unlockProgress by mutableFloatStateOf(0f)
    var unlocking by mutableStateOf(false)
    var confirmUnlock by mutableStateOf(false)

    val touched
        get() = woken || unlocking || confirmUnlock

    fun wake() {
        woken = true
        wakeKey++
    }
}

/** Hold [500 ms] and slide up to unlock; a shorter touch only wakes the panel. */
private suspend fun AwaitPointerEventScope.kioskGesture(
    touch: KioskTouch,
    onUnlock: State<() -> Unit>,
) {
    val down = awaitFirstDown()
    touch.wake()
    val early = withTimeoutOrNull(500) { waitForUpOrCancellation() }
    if (early != null || currentEvent.changes.none { it.pressed }) return
    touch.unlocking = true
    slideToUnlock(down, touch, onUnlock)
    touch.unlocking = false
    touch.unlockProgress = 0f
}

private suspend fun AwaitPointerEventScope.slideToUnlock(
    down: PointerInputChange,
    touch: KioskTouch,
    onUnlock: State<() -> Unit>,
) {
    val unlockPx = 140.dp.toPx()
    while (true) {
        val c = awaitPointerEvent().changes.firstOrNull() ?: break
        if (!c.pressed) break
        touch.unlockProgress = ((down.position.y - c.position.y) / unlockPx).coerceIn(0f, 1f)
        if (touch.unlockProgress >= 1f) {
            onUnlock.value()
            break
        }
        c.consume()
    }
}

/** What the kiosk shows this frame; the panel parts read it. */
private class KioskFrame(
    val b: BabyMonitorState,
    val app: AppState,
    val touched: Boolean,
    val confirmLeft: Int?,
    val infoAlpha: Float,
    val elapsedNow: Long,
    val overKeyguard: Boolean,
) {
    val battery = ownBattery(b)
    val attention = kioskAttention(battery, b.chargerSeen)
    // Over the lock screen the connection name stays out: the neutral label shows instead.
    val connection = if (overKeyguard) null else app.connections.firstOrNull { it.selected }?.name
    val showDetails = (touched || confirmLeft != null) && !b.parentTalking
}

/** No background service: the calm dim frame of level 2 (never sound), instead of the bar. */
private fun BabyMonitorState.withoutBackgroundService(app: AppState): BabyMonitorState =
    if (!app.backgroundProtection) copy(link = link.copy(phase = LinkPhase.RECONNECTING, level = 2))
    else this

/**
 * S08: black locked screen at minimum brightness. A dim status line and one mark along the top edge
 * (a short bar, a dashed edge or a pulsing frame) are always visible; a touch wakes a dim panel and
 * hold-and-slide-up unlocks. The set-up confirmation shows for 60 s from the first contact. During
 * a talk only the talk indicator shows. No sound, no haptics, no flashes.
 */
@Composable
fun BabyKioskScreen(controller: AppController) {
    val kioskApp = controller.app.collectAsState().value
    val b = controller.baby.collectAsState().value.withoutBackgroundService(kioskApp)
    val env = LocalUiEnv.current
    val now by rememberElapsedNow()
    val touch = remember { KioskTouch() }
    // Every way to the controls asks the system for an unlock first over the lock screen.
    val unlock = gated { controller.setKioskLocked(false) }
    val onUnlock = rememberUpdatedState(unlock)
    KioskWakeEffect(touch, env.ticking)
    OnOverKeyguard { touch.confirmUnlock = false }
    val confirmLeft = setupConfirmRemaining(b.firstContactElapsedMs, now)
    val awake = touch.touched || confirmLeft != null
    // The minimum, except the confirmation and a touch-wake; a talk keeps the minimum.
    WindowBrightness(kioskBrightness(awake, b.parentTalking))
    val fadeSpec = if (env.reduceMotion) snap<Float>() else tween(1200)
    val infoAlpha by animateFloatAsState(if (awake && !b.parentTalking) 1f else 0f, fadeSpec)
    val frame =
        KioskFrame(
            b,
            kioskApp,
            touch.touched,
            confirmLeft,
            infoAlpha,
            env.elapsedNow(),
            LocalOverKeyguard.current,
        )
    BabyQuiet {
        ScreenRoot(
            "baby_kiosk",
            Modifier.kioskSemantics(touch).pointerInput(Unit) {
                awaitEachGesture { kioskGesture(touch, onUnlock) }
            },
            background = StateColors.KioskBlack,
        ) {
            if (b.parentTalking) KioskTalking() else KioskIdleLine(frame, env.reduceMotion)
            KioskDetails(frame)
            if (touch.unlocking) KioskUnlockZone(touch.unlockProgress)
            if (touch.confirmUnlock) KioskUnlockDialog(touch, onUnlock)
        }
    }
}

/** A touch-wake goes back to the minimum after [KioskWakeMs], unless the clock is frozen. */
@Composable
private fun KioskWakeEffect(touch: KioskTouch, ticking: Boolean) {
    LaunchedEffect(touch.wakeKey) {
        if (touch.woken && ticking) {
            delay(KioskWakeMs)
            touch.woken = false
        }
    }
}

@Composable
private fun KioskUnlockDialog(touch: KioskTouch, onUnlock: State<() -> Unit>) {
    UnlockBabyDialog(
        onConfirm = {
            touch.confirmUnlock = false
            onUnlock.value()
        },
        onDismiss = { touch.confirmUnlock = false },
    )
}

/**
 * A screen reader cannot hold and slide, so its action asks first: a stray double tap must not open
 * the controls.
 */
@Composable
private fun Modifier.kioskSemantics(touch: KioskTouch): Modifier {
    val a11y = stringResource(R.string.native_ui_kiosk_a11y_label)
    val unlockLabel = stringResource(R.string.native_ui_kiosk_unlock_action)
    return semantics {
        contentDescription = a11y
        customActions =
            listOf(
                CustomAccessibilityAction(unlockLabel) {
                    touch.wake()
                    touch.confirmUnlock = true
                    true
                }
            )
    }
}

/**
 * Static and dim and alone: it never wakes the screen, pulses or animates (`talk-back` "Baby device
 * shows who talks"); the status line and the mark hide.
 */
@Composable
private fun BoxScope.KioskTalking() {
    val text = StateColors.KioskText
    Row(
        Modifier.align(Alignment.TopCenter).padding(top = 12.dp).testTag("baby_talking"),
        horizontalArrangement = Arrangement.spacedBy(6.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        GlyphIcon(Glyph.MIC, text, size = 14.dp)
        Text(
            stringResource(R.string.native_ui_talk_baby_talking),
            style = MaterialTheme.typography.bodySmall,
            color = text,
        )
    }
}

/** The always-visible mark and line; the touch-wake panel replaces the line while it shows. */
@Composable
private fun BoxScope.KioskIdleLine(frame: KioskFrame, reduceMotion: Boolean) {
    val b = frame.b
    val notMonitoring = b.parentChip == ParentChipUi.NOT_MONITORING
    KioskMark(
        kioskMarkShape(b.link),
        frame.attention != null,
        reduceMotion,
        split = notMonitoring,
    )
    // The chip stays when the touch-wake panel replaces the line: the same words, bright or dimmed.
    Column(
        Modifier.align(Alignment.BottomCenter)
            .fillMaxWidth()
            .padding(start = 20.dp, end = 20.dp, bottom = 44.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        ParentChip(b.parentChip)
        KioskStatusColumn(frame, b)
    }
}

/** The status line, the attention line and the touch hint: the part the wake panel replaces. */
@Composable
private fun KioskStatusColumn(frame: KioskFrame, b: BabyMonitorState) {
    Column(
        Modifier.alpha(1f - frame.infoAlpha)
            .then(if (frame.showDetails) Modifier.semantics { invisibleToUser() } else Modifier),
        verticalArrangement = Arrangement.spacedBy(8.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        KioskLine(
            linkGlyph(b.link),
            kioskStatusText(b.link, frame.connection),
            "baby_status",
            iconTag = "baby_kiosk_link_icon",
        )
        if (frame.attention != null && frame.battery != null) {
            KioskLine(
                Glyph.BATTERY,
                kioskAttentionText(frame.attention, frame.battery),
                "baby_kiosk_attention",
            )
        }
        Text(
            stringResource(R.string.native_ui_kiosk_touch_hint),
            Modifier.testTag("baby_kiosk_touch_hint"),
            style = MaterialTheme.typography.bodyMedium,
            color = StateColors.KioskText,
        )
    }
}

/**
 * The parent chip above the status line: a dot in a fixed kiosk mark colour and words in the fixed
 * kiosk text colour, so the same words show dimmed and touch-woken (`connection-status` "Baby
 * status line"). The state is told by the words, not by the hue.
 */
@Composable
private fun ParentChip(chip: ParentChipUi) {
    val (tag, text, dot) =
        when (chip) {
            ParentChipUi.MONITORING ->
                Triple(
                    "baby_chip_monitoring",
                    R.string.native_ui_kiosk_chip_monitoring,
                    SafetyColors.kioskOk,
                )
            ParentChipUi.WAITING ->
                Triple(
                    "baby_chip_waiting",
                    R.string.native_ui_kiosk_chip_waiting,
                    StateColors.KioskText,
                )
            ParentChipUi.NOT_MONITORING ->
                Triple(
                    "baby_chip_not_monitoring",
                    R.string.native_ui_kiosk_chip_not_monitoring,
                    SafetyColors.kioskWarn,
                )
        }
    Row(
        Modifier.testTag(tag),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(Modifier.size(8.dp).background(dot, CircleShape))
        Text(
            stringResource(text),
            style = MaterialTheme.typography.bodyMedium,
            color = StateColors.KioskText,
        )
    }
}

/** An icon and a line of the idle status, in the dim kiosk text colour. */
@Composable
private fun KioskLine(glyph: Glyph, text: String, tag: String, iconTag: String? = null) {
    val iconModifier = iconTag?.let { Modifier.testTag(it) } ?: Modifier
    Row(
        horizontalArrangement = Arrangement.spacedBy(10.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        GlyphIcon(glyph, StateColors.KioskText, iconModifier, size = 20.dp)
        Text(
            text,
            Modifier.testTag(tag),
            style = MaterialTheme.typography.titleSmall,
            fontWeight = FontWeight.SemiBold,
            color = StateColors.KioskText,
            textAlign = TextAlign.Center,
        )
    }
}

/** The touch-wake panel: icon, headline, the lost or countdown lines and the info rows. */
@Composable
private fun KioskDetails(frame: KioskFrame) {
    val b = frame.b
    val connected = b.link.phase == LinkPhase.CONNECTED
    Column(
        Modifier.fillMaxSize()
            .alpha(frame.infoAlpha)
            .padding(horizontal = 24.dp)
            .padding(top = 56.dp, bottom = 24.dp)
            .then(if (frame.showDetails) Modifier else Modifier.semantics { invisibleToUser() }),
        verticalArrangement = Arrangement.spacedBy(8.dp, Alignment.Top),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        GlyphIcon(
            if (connected) Glyph.CHECK else linkGlyph(b.link),
            StateColors.KioskText,
            Modifier.testTag("baby_kiosk_detail_icon"),
            size = 40.dp,
        )
        KioskHeadline(frame, connected)
        KioskNotes(frame)
        if (frame.touched) KioskPanelRows(frame)
    }
}

/** Connected: the set-up confirmation, naming the parent device; otherwise the state. */
@Composable
private fun KioskHeadline(frame: KioskFrame, connected: Boolean) {
    val b = frame.b
    val parentName = b.parentName?.takeIf { it.isNotEmpty() && !frame.overKeyguard }
    val text =
        when {
            !connected -> babyStatusText(b.link)
            parentName != null -> stringResource(R.string.native_ui_kiosk_connected_to, parentName)
            else -> stringResource(R.string.native_ui_kiosk_connected_to_default)
        }
    KioskText(text, "baby_kiosk_headline", MaterialTheme.typography.headlineSmall, bold = true)
    if (b.link.phase == LinkPhase.PEER_STOPPED) {
        KioskText(
            stringResource(R.string.native_ui_baby_status_parent_stopped_waiting),
            "baby_kiosk_stopped_waiting",
            MaterialTheme.typography.titleMedium,
        )
    }
    if (connected) {
        KioskText(
            kioskStatusText(b.link, frame.connection),
            "baby_kiosk_substatus",
            MaterialTheme.typography.titleMedium,
        )
    }
}

@Composable
private fun KioskText(text: String, tag: String, style: TextStyle, bold: Boolean = false) {
    Text(
        text,
        Modifier.testTag(tag),
        style = style,
        fontWeight = if (bold) FontWeight.SemiBold else null,
        color = StateColors.KioskText,
        textAlign = TextAlign.Center,
    )
}

/** The last contact of a link that is down for good reason: level 2 and up, not stopped. */
private fun BabyMonitorState.lostAliveMs(): Long? =
    link.lastAliveElapsedMs?.takeIf {
        link.level >= 2 && link.phase != LinkPhase.PEER_STOPPED && link.phase != LinkPhase.CONNECTED
    }

@Composable
private fun KioskNotes(frame: KioskFrame) {
    val lastAlive = frame.b.lostAliveMs()
    if (lastAlive != null) {
        KioskText(
            stringResource(
                R.string.native_ui_kiosk_lost_body,
                formatDuration(frame.elapsedNow - lastAlive),
            ),
            "baby_kiosk_lost_body",
            MaterialTheme.typography.bodyMedium,
        )
    }
    // The countdown is plain text, never a live region: it must not talk at night.
    if (frame.confirmLeft != null) {
        KioskText(
            stringResource(R.string.native_ui_kiosk_dims_in, frame.confirmLeft.toString()),
            "baby_kiosk_dims_in",
            MaterialTheme.typography.bodyMedium,
        )
    }
}

@Composable
private fun ColumnScope.KioskPanelRows(frame: KioskFrame) {
    val b = frame.b
    val text = StateColors.KioskText
    Spacer(Modifier.height(8.dp))
    HorizontalDivider(color = text.copy(alpha = 0.3f))
    InfoRow(
        InfoLine(
            stringResource(R.string.native_ui_kiosk_row_connection),
            if (frame.connection != null)
                stringResource(R.string.native_ui_kiosk_connection_value, frame.connection)
            else stringResource(R.string.native_ui_common_baby_unit_default),
            "baby_row_connection",
        )
    )
    InfoRow(
        InfoLine(
            stringResource(R.string.native_ui_kiosk_row_parent),
            parentDeviceValue(b, frame.app),
            "baby_peer",
        )
    )
    InfoRow(
        InfoLine(
            stringResource(R.string.native_ui_kiosk_row_last_talk),
            lastTalkValue(b.lastTalk),
            "baby_last_talk",
        )
    )
    b.parentDevices?.let { ParentDevicesRow(it) }
    if (frame.battery != null) {
        InfoRow(
            InfoLine(
                stringResource(R.string.native_ui_kiosk_row_this_device),
                thisDeviceValue(frame.battery),
                "baby_kiosk_battery",
            )
        )
    }
    if (b.parentListening) {
        KioskListening()
    }
    if (b.silenceApplied == true) {
        KioskText(
            stringResource(R.string.native_ui_silence_explainer),
            "quiet_explainer",
            MaterialTheme.typography.bodyMedium,
        )
    }
    Spacer(Modifier.weight(1f))
    KioskText(
        stringResource(R.string.native_ui_kiosk_unlock_hint),
        "baby_kiosk_hint",
        MaterialTheme.typography.bodyMedium,
    )
}

@Composable
private fun KioskListening() {
    Text(
        stringResource(R.string.native_ui_baby_parent_listening),
        Modifier.testTag("baby_listening"),
        style = MaterialTheme.typography.bodyMedium,
        color = StateColors.KioskText,
    )
}

@Composable
private fun BoxScope.KioskUnlockZone(progress: Float) {
    Box(
        Modifier.align(Alignment.BottomCenter)
            .padding(bottom = 48.dp)
            .size(width = 160.dp, height = 56.dp)
            .background(
                lerp(Color(0xFF1A1A1A), Color(0xFF3A3A3A), progress),
                RoundedCornerShape(28.dp),
            )
            .testTag("baby_kiosk_unlock_zone"),
        contentAlignment = Alignment.Center,
    ) {
        Text(
            stringResource(R.string.native_ui_kiosk_unlock_zone),
            color = StateColors.KioskText,
            style = MaterialTheme.typography.bodyMedium,
        )
    }
}
