@file:OptIn(androidx.compose.ui.ExperimentalComposeUiApi::class)

package org.guardedsleep.app.ui.common

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.ui.theme.StateColors

/** The words and the stable test tag of a button. */
data class ControlLabel(val text: String, val tag: String)

/** An icon-only button: the glyph, its accessible name and the stable test tag. */
data class GlyphLabel(val glyph: Glyph, val description: String, val tag: String)

/** The colours of a [PrimaryButton]: the scheme's primary, or the fixed red of an urgent answer. */
enum class ButtonTone {
    PRIMARY,
    ALERT,
}

@Composable
fun PrimaryButton(
    label: ControlLabel,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
    tone: ButtonTone = ButtonTone.PRIMARY,
) {
    val scheme = MaterialTheme.colorScheme
    val container = if (tone == ButtonTone.ALERT) StateColors.Red else scheme.primary
    val content = if (tone == ButtonTone.ALERT) StateColors.OnState else scheme.onPrimary
    Button(
        onClick = gatedFor(label.tag, onClick),
        enabled = enabled,
        modifier = modifier.fillMaxWidth().heightIn(min = PrimaryHeight).testTag(label.tag),
        shape = RoundedCornerShape(20.dp),
        colors = ButtonDefaults.buttonColors(containerColor = container, contentColor = content),
        contentPadding = PaddingValues(horizontal = 20.dp, vertical = 12.dp),
    ) {
        val single = LocalSingleLine.current
        Text(
            label.text,
            style = MaterialTheme.typography.titleLarge,
            textAlign = TextAlign.Center,
            softWrap = !single,
            maxLines = if (single) 1 else Int.MAX_VALUE,
        )
    }
}

@Composable
fun SecondaryButton(
    label: ControlLabel,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
    destructive: Boolean = false,
) {
    val color =
        if (destructive) MaterialTheme.colorScheme.error else MaterialTheme.colorScheme.onBackground
    OutlinedButton(
        onClick = gatedFor(label.tag, onClick),
        enabled = enabled,
        modifier = modifier.heightIn(min = MinTouch).testTag(label.tag),
        border =
            BorderStroke(
                1.5.dp,
                if (enabled) color.copy(alpha = 0.7f) else MaterialTheme.colorScheme.outline,
            ),
        colors = ButtonDefaults.outlinedButtonColors(contentColor = color),
    ) {
        val single = LocalSingleLine.current
        Text(
            label.text,
            style = MaterialTheme.typography.titleMedium,
            textAlign = TextAlign.Center,
            softWrap = !single,
            maxLines = if (single) 1 else Int.MAX_VALUE,
        )
    }
}

/**
 * A 48 dp icon-only button (back, gear). The glyph is decorative, so [description] is the
 * accessible name.
 */
@Composable
fun GlyphButton(
    label: GlyphLabel,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    tint: Color = MaterialTheme.colorScheme.onBackground,
) {
    Row(
        modifier
            .size(MinTouch)
            .clickable(role = Role.Button, onClick = gatedFor(label.tag, onClick))
            .semantics { contentDescription = label.description }
            .testTag(label.tag),
        horizontalArrangement = Arrangement.Center,
        verticalAlignment = Alignment.CenterVertically,
    ) {
        GlyphIcon(label.glyph, tint)
    }
}

@Composable
fun QuietButton(
    label: ControlLabel,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
) {
    TextButton(
        onClick = gatedFor(label.tag, onClick),
        enabled = enabled,
        modifier = modifier.heightIn(min = MinTouch).testTag(label.tag),
    ) {
        Text(label.text, style = MaterialTheme.typography.titleMedium, textAlign = TextAlign.Center)
    }
}
