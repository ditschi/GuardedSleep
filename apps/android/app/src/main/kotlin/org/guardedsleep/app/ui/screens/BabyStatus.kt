package org.guardedsleep.app.ui.screens

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.BatteryReading
import org.guardedsleep.app.ui.common.Glyph
import org.guardedsleep.app.ui.common.KioskAttention
import org.guardedsleep.app.ui.common.LocalOverKeyguard
import org.guardedsleep.app.ui.common.SoundReading
import org.guardedsleep.app.ui.common.formatDuration
import org.guardedsleep.app.ui.common.formatTime
import org.guardedsleep.app.ui.model.AppState
import org.guardedsleep.app.ui.model.BabyMonitorState
import org.guardedsleep.app.ui.model.CauseHint
import org.guardedsleep.app.ui.model.LastTalkUi
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.LinkUi
import org.guardedsleep.app.ui.model.ParentDevicesUi
import org.guardedsleep.app.ui.model.Sensitivity
import org.guardedsleep.app.ui.theme.LocalAppColors
import org.guardedsleep.app.ui.theme.StateColors

/** The baby phone's own battery as the platform reported it; null before the first reading. */
internal fun ownBattery(b: BabyMonitorState): BatteryReading? =
    b.ownBatteryPct?.let { BatteryReading(it, b.ownPlugged) }

/** The words for the baby-side link state (S07 and the kiosk). */
internal fun babyStatusRes(link: LinkUi): Int =
    when (link.phase) {
        LinkPhase.CONNECTED -> R.string.native_ui_baby_status_connected
        LinkPhase.PEER_STOPPED -> R.string.native_ui_baby_status_parent_stopped
        LinkPhase.FAILED_NEEDS_USER -> R.string.core_pairing_key_mismatch
        LinkPhase.IDLE,
        LinkPhase.STOPPED -> R.string.native_ui_baby_status_waiting
        LinkPhase.CONNECTING,
        LinkPhase.RECONNECTING ->
            when {
                link.causeHint == CauseHint.SIGNAL_TOO_LARGE ->
                    R.string.native_ui_baby_status_signal_too_large
                link.level >= 1 -> R.string.native_ui_baby_status_not_responding
                link.lastAliveElapsedMs == null -> R.string.native_ui_baby_status_waiting
                else -> R.string.native_ui_baby_status_reconnecting
            }
    }

/** Text for the baby-side link line (S07). */
@Composable internal fun babyStatusText(link: LinkUi): String = stringResource(babyStatusRes(link))

/**
 * The kiosk's status line: the state in words, "State · Name" when the connection has a name (a
 * label pattern, never a name inside a sentence). "Listening" while connected.
 */
@Composable
internal fun kioskStatusText(link: LinkUi, name: String?): String {
    val state =
        stringResource(
            if (link.phase == LinkPhase.CONNECTED) R.string.native_ui_kiosk_listening
            else babyStatusRes(link)
        )
    // The key-mismatch text is a whole sentence of its own; a name would only clutter it.
    return if (name == null || link.phase == LinkPhase.FAILED_NEEDS_USER) state
    else stringResource(R.string.native_ui_kiosk_with_name, state, name)
}

private val KioskAttentionTexts =
    mapOf(
        KioskAttention.NOT_CHARGING to R.string.native_ui_kiosk_attention_not_charging,
        KioskAttention.BATTERY_LOW to R.string.native_ui_kiosk_attention_battery_low,
        KioskAttention.BATTERY_CRITICAL to R.string.native_ui_kiosk_attention_battery_critical,
    )

/** The needs-attention line under the status line. */
@Composable
internal fun kioskAttentionText(reason: KioskAttention, battery: BatteryReading): String =
    stringResource(KioskAttentionTexts.getValue(reason), battery.pct.toString())

internal fun linkGlyph(link: LinkUi) =
    when (link.phase) {
        LinkPhase.CONNECTED -> Glyph.LINK
        LinkPhase.PEER_STOPPED,
        LinkPhase.IDLE,
        LinkPhase.STOPPED -> Glyph.PAUSE
        LinkPhase.FAILED_NEEDS_USER -> Glyph.BROKEN_LINK
        LinkPhase.CONNECTING,
        LinkPhase.RECONNECTING -> if (link.level >= 1) Glyph.BROKEN_LINK else Glyph.REFRESH
    }

/** Horizontal level bar with a threshold tick (S07, baby settings preview). */
@Composable
fun MicLevelBar(
    reading: SoundReading,
    modifier: Modifier = Modifier,
    tag: String = "baby_mic_bar",
) {
    val colors = LocalAppColors.current
    val track = MaterialTheme.colorScheme.surfaceVariant
    Canvas(modifier.fillMaxWidth().height(20.dp).testTag(tag)) {
        drawRoundRect(
            track,
            size = size,
            cornerRadius = androidx.compose.ui.geometry.CornerRadius(10.dp.toPx()),
        )
        // Level and threshold share the slider's decibel scale (`Sensitivity.meterFraction`).
        val w = size.width * Sensitivity.meterFraction(reading.level)
        if (w > 0f) {
            drawRoundRect(
                if (reading.level >= reading.threshold) colors.warn else colors.ok,
                size = Size(w, size.height),
                cornerRadius = androidx.compose.ui.geometry.CornerRadius(10.dp.toPx()),
            )
        }
        val x = size.width * Sensitivity.meterFraction(reading.threshold)
        drawLine(colors.secondaryText, Offset(x, 0f), Offset(x, size.height), 3.dp.toPx())
    }
}

/** What a "label, value" row says and how it is found. */
internal class InfoLine(val label: String, val value: String, val tag: String)

/** The colours of an [InfoLine]; the value takes the label's colour unless given. */
internal class InfoColors(val label: Color, val value: Color = label)

/** One "label, value" row of the touch-wake panel and the unlocked screen. */
@Composable
internal fun InfoRow(
    line: InfoLine,
    modifier: Modifier = Modifier,
    colors: InfoColors = InfoColors(StateColors.KioskText),
) {
    Row(
        modifier
            .fillMaxWidth()
            .padding(vertical = 8.dp)
            .semantics(mergeDescendants = true) {}
            .testTag(line.tag),
        horizontalArrangement = Arrangement.spacedBy(12.dp),
        verticalAlignment = Alignment.Top,
    ) {
        Text(line.label, color = colors.label, style = MaterialTheme.typography.bodyMedium)
        Text(
            line.value,
            Modifier.weight(1f),
            color = colors.value,
            style = MaterialTheme.typography.bodyMedium,
            fontWeight = FontWeight.SemiBold,
            textAlign = TextAlign.End,
        )
    }
}

/**
 * The parent device's name: what it sent, else the saved one, else the plain words. Over the lock
 * screen it is the count of connected parent devices instead, never a name (`lock-screen-status`,
 * design D5); without a count of its own the baby counts the one link it has.
 */
@Composable
internal fun parentDeviceValue(b: BabyMonitorState, app: AppState): String {
    if (LocalOverKeyguard.current) {
        val count = b.parentDevices?.connected ?: if (b.link.phase == LinkPhase.CONNECTED) 1 else 0
        return if (count == 0) stringResource(R.string.native_ui_kiosk_parents_none)
        else pluralStringResource(R.plurals.native_ui_kiosk_parents_connected, count, count)
    }
    return b.parentName?.takeIf { it.isNotEmpty() }
        ?: app.peerName?.takeIf { it.isNotEmpty() }
        ?: stringResource(R.string.native_ui_common_parent_unit_default)
}

/** "Parent devices: 1 of 2 connected"; only when the baby unit has more than one pairing. */
@Composable
internal fun ParentDevicesRow(devices: ParentDevicesUi) {
    InfoRow(
        InfoLine(
            stringResource(R.string.native_ui_kiosk_row_parent_devices),
            stringResource(
                R.string.native_ui_kiosk_parent_devices_value,
                devices.connected.toString(),
                devices.total.toString(),
            ),
            "baby_parent_devices",
        )
    )
}

@Composable
internal fun lastTalkValue(last: LastTalkUi?): String =
    if (last == null) stringResource(R.string.native_ui_kiosk_last_talk_none)
    else
        stringResource(
            R.string.native_ui_kiosk_last_talk_value,
            formatTime(last.atWallMs),
            formatDuration(last.durationMs),
        )

@Composable
internal fun thisDeviceValue(battery: BatteryReading): String =
    stringResource(
        if (battery.charging) R.string.native_ui_kiosk_device_charging
        else R.string.native_ui_kiosk_device_battery,
        battery.pct.toString(),
    )
