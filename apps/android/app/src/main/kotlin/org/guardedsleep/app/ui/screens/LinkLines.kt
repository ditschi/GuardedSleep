package org.guardedsleep.app.ui.screens

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.Body
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.LinkQuality
import org.guardedsleep.app.ui.model.LinkUi
import org.guardedsleep.app.ui.model.SlowCause
import org.guardedsleep.app.ui.theme.LocalSafetyColors

/**
 * The quiet-room lines under the banners (`quiet-link-no-rtp` 2.5): seconds since the last contact,
 * the slow-link chip, the baby's no-sound note and the diagnostics. They render contract values;
 * the rating and the thresholds come from the core.
 */
@Composable
internal fun LinkLines(frame: MonitorFrame) {
    val p = frame.p
    livenessSeconds(p.link, frame.elapsed)?.let {
        Body(stringResource(R.string.native_ui_link_liveness, it), tag = "link_liveness")
    }
    if (p.link.quality == LinkQuality.SLOW) SlowChip(p.link.slowDelaySeconds, p.link.slowCause)
    if (p.peer.noSound)
        Body(stringResource(R.string.native_ui_link_no_sound), tag = "link_no_sound")
    p.link.rttMs?.let {
        Body(stringResource(R.string.native_ui_link_diagnostics_rtt, it), tag = "diag_rtt")
    }
    p.peer.sendLeakMegabytesPerNight?.let {
        Body(
            stringResource(R.string.native_ui_link_diagnostics_send_leak, it),
            tag = "diag_send_leak",
        )
    }
}

/**
 * Whole seconds since the last contact while connected (the quiet-room liveness line); null when
 * not connected or no contact is known.
 */
internal fun livenessSeconds(link: LinkUi, nowElapsedMs: Long): Int? {
    val last = link.lastAliveElapsedMs ?: return null
    if (link.phase != LinkPhase.CONNECTED) return null
    return ((nowElapsedMs - last) / 1000).toInt().coerceAtLeast(0)
}

/** Slow but alive: a warning-coloured chip, never the alarm colour. */
@Composable
private fun SlowChip(delaySeconds: Int?, cause: SlowCause?) {
    val seconds = delaySeconds ?: return
    val text =
        when (cause) {
            SlowCause.MOBILE_DATA ->
                stringResource(R.string.native_ui_link_slow_mobile_data, seconds)
            SlowCause.RELAYED -> stringResource(R.string.native_ui_link_slow_relayed, seconds)
            null -> stringResource(R.string.native_ui_link_slow, seconds)
        }
    val safety = LocalSafetyColors.current
    Text(
        text,
        Modifier.fillMaxWidth()
            .background(safety.warnContainer, RoundedCornerShape(18.dp))
            .padding(horizontal = 14.dp, vertical = 10.dp)
            .testTag("link_slow_chip"),
        style = MaterialTheme.typography.titleSmall,
        color = safety.warn,
    )
}
