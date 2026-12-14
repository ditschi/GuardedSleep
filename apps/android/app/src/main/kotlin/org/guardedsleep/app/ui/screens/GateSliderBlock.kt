package org.guardedsleep.app.ui.screens

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.Slider
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.Body
import org.guardedsleep.app.ui.model.Sensitivity

/** What a gate slider reports: the loudness threshold, and whether the finger has lifted. */
internal class GateSliderChange(val threshold: Float, val done: Boolean)

/**
 * The gate threshold slider with its "more / less sensitive" ends, shared by the baby's Detection
 * page and the parent's Sensitivity control. It moves in even steps of loudness (decibels,
 * [Sensitivity]); the left end is the most sensitive one, so the slider runs against the position.
 */
@Composable
internal fun GateSliderBlock(
    threshold: Float,
    tag: String,
    onChange: (GateSliderChange) -> Unit,
) {
    var pos by remember(threshold) { mutableFloatStateOf(1f - Sensitivity.positionOf(threshold)) }
    Slider(
        value = pos,
        onValueChange = {
            pos = it
            onChange(GateSliderChange(Sensitivity.thresholdOf(1f - it), done = false))
        },
        onValueChangeFinished = {
            onChange(GateSliderChange(Sensitivity.thresholdOf(1f - pos), done = true))
        },
        valueRange = 0f..1f,
        modifier = Modifier.testTag(tag),
    )
    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
        Body(stringResource(R.string.native_ui_settings_more_sensitive))
        Body(stringResource(R.string.native_ui_settings_less_sensitive))
    }
}
