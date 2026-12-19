@file:OptIn(androidx.compose.foundation.layout.ExperimentalLayoutApi::class)

package org.guardedsleep.app.ui.screens

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.BannerSpec
import org.guardedsleep.app.ui.common.Glyph
import org.guardedsleep.app.ui.common.MinTouch
import org.guardedsleep.app.ui.common.formatTime
import org.guardedsleep.app.ui.common.gatedFor
import org.guardedsleep.app.ui.model.AppController
import org.guardedsleep.app.ui.model.PauseUi

/** The pause banner's duration choices (`parent-alerts` "Banner changes the duration"). */
private val PauseDurations = listOf(5, 10, 30)

/**
 * The pause banner: the sentence with the end time and the quiet minutes, the three durations, End,
 * and the noise indicator. It renders the contract's [PauseUi]; the core decides everything.
 */
@Composable
internal fun pauseBannerSpec(ctx: BannerContext, controller: AppController): BannerSpec {
    val pause = ctx.p.pause ?: PauseUi(untilWallMs = ctx.wall)
    val quietMinutes = (pause.quietMs / 60_000L).toInt()
    return BannerSpec(
        ctx.banner,
        stringResource(
            R.string.native_ui_pause_banner_until,
            formatTime(pause.untilWallMs),
            quietMinutes.toString(),
        ),
        null,
        Glyph.PAUSE,
        extra = { PauseControls(pause, ctx.wall, controller) },
    )
}

@Composable
private fun PauseControls(pause: PauseUi, wall: Long, controller: AppController) {
    Column(Modifier.padding(top = 4.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
        Text(
            stringResource(
                if (pause.noiseSeen) R.string.native_ui_pause_noise_indicator_noise
                else R.string.native_ui_pause_noise_indicator_quiet
            ),
            // Its own node, so the banner's merged semantics keep the test id.
            Modifier.semantics(mergeDescendants = true) {}.testTag("pause_noise_indicator"),
            // Set explicitly: the banner's inherited content colour is dark on the dark card.
            color = MaterialTheme.colorScheme.onSurface,
            style = MaterialTheme.typography.bodyMedium,
        )
        FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            PauseDurations.forEach { minutes ->
                PauseChip(
                    stringResource(R.string.native_ui_pause_minutes, minutes.toString()),
                    // What the button does, with the clock time it leads to.
                    stringResource(
                        R.string.native_ui_pause_consequence_until,
                        formatTime(wall + minutes * 60_000L),
                    ),
                    "pause_duration_$minutes",
                ) {
                    controller.changePause(minutes)
                }
            }
            PauseChip(
                stringResource(R.string.native_ui_pause_end),
                stringResource(R.string.native_ui_pause_consequence_end),
                "pause_end_button",
            ) {
                controller.endPause()
            }
        }
    }
}

@Composable
private fun PauseChip(label: String, sub: String, tag: String, onClick: () -> Unit) {
    val content = MaterialTheme.colorScheme.onSurface
    Box(
        Modifier.heightIn(min = MinTouch)
            .widthIn(min = MinTouch)
            .border(BorderStroke(1.5.dp, content), RoundedCornerShape(24.dp))
            .clickable(role = Role.Button, onClick = gatedFor(tag, onClick))
            .padding(horizontal = 14.dp)
            .testTag(tag),
        contentAlignment = Alignment.Center,
    ) {
        Column(horizontalAlignment = Alignment.CenterHorizontally) {
            Text(
                label,
                style = MaterialTheme.typography.labelLarge,
                fontWeight = FontWeight.Bold,
                color = content,
                maxLines = 1,
            )
            Text(
                sub,
                style = MaterialTheme.typography.bodySmall,
                color = content,
                maxLines = 1,
            )
        }
    }
}
