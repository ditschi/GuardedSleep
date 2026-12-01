@file:OptIn(androidx.compose.ui.ExperimentalComposeUiApi::class)

package org.guardedsleep.app.ui.common

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.ui.theme.LocalSafetyColors
import org.guardedsleep.app.ui.theme.StateColors

/** Visual weight of a state, always paired with a glyph and text. */
enum class Tone {
    OK,
    INFO,
    WARN,
    BAD,
    NEUTRAL,
    SNOOZE,
}

@Composable
@ReadOnlyComposable
fun Tone.container(): Color =
    when (this) {
        Tone.OK -> StateColors.Green
        Tone.INFO -> LocalSafetyColors.current.info
        Tone.WARN -> StateColors.Orange
        Tone.BAD -> StateColors.Red
        Tone.NEUTRAL -> StateColors.Grey
        Tone.SNOOZE -> StateColors.Amber
    }

/** Text and glyph colour that reads on [container]; the light info blue needs dark content. */
@Composable
@ReadOnlyComposable
fun Tone.onContainer(): Color =
    if (this == Tone.INFO) LocalSafetyColors.current.onInfo else StateColors.OnState

/** What an [AmbientBar] shows: glyph, words and tone, and how a screen reader announces it. */
data class AmbientSpec(
    val glyph: Glyph,
    val text: String,
    val tone: Tone,
    val tag: String,
    val assertive: Boolean = false,
    val extra: Glyph? = null,
    val subText: String? = null,
)

/** Full-width ambient bar: colour + glyph + text, a live region for screen readers. */
@Composable
fun AmbientBar(spec: AmbientSpec, modifier: Modifier = Modifier) {
    val (glyph, text, tone, tag, assertive, extra, subText) = spec
    Row(
        modifier
            .fillMaxWidth()
            .background(tone.container())
            .heightIn(min = 56.dp)
            .padding(horizontal = Gutter, vertical = 10.dp)
            .semantics(mergeDescendants = true) {
                liveRegion = if (assertive) LiveRegionMode.Assertive else LiveRegionMode.Polite
            }
            .testTag(tag),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        GlyphIcon(glyph, tone.onContainer(), size = 28.dp)
        if (extra != null) GlyphIcon(extra, tone.onContainer(), size = 22.dp)
        Column(Modifier.weight(1f)) {
            Text(
                text,
                style = MaterialTheme.typography.titleLarge,
                color = tone.onContainer(),
                fontWeight = FontWeight.SemiBold,
            )
            if (subText != null)
                Text(
                    subText,
                    style = MaterialTheme.typography.bodyMedium,
                    color = tone.onContainer(),
                )
        }
    }
}
