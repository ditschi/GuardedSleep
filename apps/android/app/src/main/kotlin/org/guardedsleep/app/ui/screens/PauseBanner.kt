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
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.BannerSpec
import org.guardedsleep.app.ui.common.Glyph
import org.guardedsleep.app.ui.common.MinTouch
import org.guardedsleep.app.ui.common.gatedFor
import org.guardedsleep.app.ui.model.AppController

/**
 * The Quiet banner (`one-quiet-rule`): the rule in one sentence, "+10 min" and the Quiet chip that
 * ends Quiet. The time is in the status line; the core decides the end and the breakthrough.
 */
@Composable
internal fun pauseBannerSpec(ctx: BannerContext, controller: AppController): BannerSpec =
    BannerSpec(
        ctx.banner,
        stringResource(R.string.native_ui_pause_rule),
        null,
        Glyph.PAUSE,
        titleTag = "pause_rule",
        extra = { PauseControls(controller) },
    )

@Composable
private fun PauseControls(controller: AppController) {
    Column(Modifier.padding(top = 4.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
        FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            PauseChip(stringResource(R.string.native_ui_pause_extend), "quiet_extend_button") {
                controller.extendPause()
            }
            PauseChip(stringResource(R.string.native_ui_pause_chip), "quiet_chip") {
                controller.endPause()
            }
        }
    }
}

@Composable
private fun PauseChip(label: String, tag: String, onClick: () -> Unit) {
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
        Text(
            label,
            style = MaterialTheme.typography.labelLarge,
            fontWeight = FontWeight.Bold,
            color = content,
            maxLines = 1,
        )
    }
}
